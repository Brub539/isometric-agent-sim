//! Courting, birth and care. Children get the genes of both parents.

use super::genes::{same_species, Genes};
use crate::constants::*;
use crate::simulation::World;

impl World {
    fn fertile(&self, i: usize) -> bool {
        let a = &self.agents;
        a.energy[i] > self.birth_full * a.cap[i]
            && a.age[i] >= ADULT
            && !(a.female[i] && a.age[i] > FERTILE_END)
            && a.rest[i] == 0
            && a.pregnant[i] == 0
    }

    fn close_kin(&self, i: usize, j: usize) -> bool {
        let a = &self.agents;
        let siblings = a.mother[i] >= 0 && a.mother[i] == a.mother[j];
        let child = |c: usize, p: usize| a.mother[c] == a.uid[p] || a.father[c] == a.uid[p];
        siblings || child(i, j) || child(j, i)
    }

    fn suited(&self, i: usize, j: usize) -> bool {
        self.agents.female[i] != self.agents.female[j]
            && !self.close_kin(i, j)
            && same_species(&self.agents.genes[i], &self.agents.genes[j])
    }

    /// Finds a partner for everyone who could have a child now: whoever it last walked up to, or
    /// else the nearest.
    pub fn court(&mut self) {
        for i in 0..self.agents.len() {
            self.agents.mate[i] = -1;
            self.agents.ready[i] = self.agents.energy[i] > 0.0 && self.fertile(i);
        }
        for i in 0..self.agents.len() {
            if !self.agents.ready[i] {
                continue;
            }
            let mut best = (true, COURTING * COURTING, usize::MAX);
            self.crowd.each(self.agents.x[i], self.agents.y[i], COURTING, |j| {
                if !self.agents.ready[j] {
                    return;
                }
                let met = self.agents.uid[j] == self.agents.meets[i];
                let mut far = self.apart2(i, j);
                if self.standing {
                    // Whoever is liked draws from further away.
                    let likes = self.likes(i, j);
                    if likes.min(self.likes(j, i)) < DISLIKES {
                        return;
                    }
                    far *= (1.0 - 0.5 * likes.max(0.0) - likes.min(0.0)).powi(2) as f64;
                }
                let near = (!met, far, j);
                if near < best && near.1 < COURTING * COURTING && self.suited(i, j) {
                    best = near;
                }
            });
            if best.2 != usize::MAX {
                self.agents.mate[i] = best.2 as i32;
            }
        }
    }

    /// i would like a child now. It takes two who want one, beside each other.
    pub fn woo(&mut self, i: usize) {
        self.agents.wants[i] = WOOING;
        self.agents.worked[i] = true;
    }

    /// Is there a partner beside i who could have a child now?
    pub fn could_conceive(&self, i: usize) -> bool {
        let mate = usize::try_from(self.agents.mate[i]).ok();
        mate.is_some_and(|j| self.apart2(i, j) <= MATE_REACH * MATE_REACH)
    }

    /// Every woman who is ready, and wants a child with a partner beside her who wants one too,
    /// conceives.
    pub fn conceive(&mut self) {
        for a in 0..self.agents.len() {
            let b = self.agents.mate[a];
            if b < 0 || !self.agents.female[a] || !self.agents.ready[a] {
                continue;
            }
            let b = b as usize;
            let there = self.agents.energy[a] > 0.0 && self.agents.energy[b] > 0.0;
            let near = self.apart2(a, b) <= MATE_REACH * MATE_REACH;
            let both = self.agents.wants[a] > 0 && self.agents.wants[b] > 0;
            if !there || !near || !both || !self.agents.ready[b] {
                continue;
            }
            let (mother, father) = (self.agents.genes[a], self.agents.genes[b]);
            self.agents.unborn[a] = self.mix(&mother, &father);
            self.agents.sire[a] = self.agents.uid[b];
            self.agents.sire_row[a] = b as i32;
            self.thank(a, b, LOVES_ITS_PARTNER);
            self.thank(b, a, LOVES_ITS_PARTNER);
            if !self.set.has(GROUPS) {
                self.move_in(a, b);
            }
            self.agents.pregnant[a] = PREGNANCY;
            self.agents.conceived[a] = b as i32 + 1;
            self.agents.energy[b] -= FATHER_COST;
            self.agents.rest[b] = FATHER_REST;
            self.agents.children[b] += 1;
            (self.agents.ready[a], self.agents.ready[b]) = (false, false);
        }
    }

    /// Partners share a home: the stronger of the two they have.
    fn move_in(&mut self, a: usize, b: usize) {
        let roof =
            |w: &World, i: usize| usize::try_from(w.agents.home[i]).map_or(0.0, |t| w.roof(t));
        let better = if roof(self, a) >= roof(self, b) { a } else { b };
        let home = self.agents.home[better];
        (self.agents.home[a], self.agents.home[b]) = (home, home);
    }

    pub fn deliver(&mut self) {
        for a in 0..self.agents.len() {
            if self.agents.pregnant[a] != 1 || self.agents.energy[a] <= 0.0 {
                continue;
            }
            self.agents.pregnant[a] = 0;
            self.agents.rest[a] = BIRTH_REST;
            self.agents.children[a] += 1;
            let c = self.blank_forager();
            let here = (self.agents.x[a], self.agents.y[a]);
            self.embody(c, here, 0, self.agents.unborn[a]);
            self.give_nature(c, Some((a, usize::try_from(self.agents.sire_row[a]).unwrap_or(a))));
            self.agents.mother[c] = self.agents.uid[a];
            self.agents.mother_row[c] = a as i32;
            self.agents.father_row[c] = self.agents.sire_row[a];
            self.agents.home[c] = self.agents.home[a];
            self.agents.father[c] = self.agents.sire[a];
            self.agents.line[c] = self.agents.line[a];
            self.agents.house[c] = self.agents.house[a];
            self.agents.village[c] = self.agents.village[a];
            self.agents.generation[c] = 1 + self.agents.generation[a];
            self.agents.born[c] = a as i32 + 1;
            self.introduce(c);
            self.cherish(c);
        }
    }

    /// A row left empty by someone who died before this tick, or a new row.
    fn blank_forager(&mut self) -> usize {
        let empty = |i: &usize| self.agents.energy[*i] <= 0.0 && self.agents.died[*i] == LIVING;
        match (0..self.agents.len()).find(empty) {
            Some(i) => {
                self.agents.clear(i);
                i
            }
            None => self.agents.push(),
        }
    }

    /// Gives row c a body with these genes, at this age and place.
    pub fn embody(&mut self, c: usize, (x, y): (f64, f64), age: i32, genes: Genes) {
        (self.agents.x[c], self.agents.y[c]) = (x, y);
        self.agents.genes[c] = genes;
        self.agents.age[c] = age;
        self.agents.female[c] = self.rng.unit() < 0.5;
        self.agents.uid[c] = self.next_uid;
        self.next_uid += 1;
        self.agents.frailty[c] = (0..age).fold(GOMPERTZ_START, |odds, _| odds * GOMPERTZ_GROWTH);
        self.resize(c);
        self.give_nature(c, None);
        self.agents.energy[c] = 0.8 * self.agents.cap[c];
        self.agents.water[c] = WATER_FULL;
        self.agents.core[c] = BODY_TEMPERATURE;
    }

    /// Gives a body that has just landed other genes than the ones it came with.
    pub fn reshape(&mut self, i: usize, genes: Genes) {
        self.agents.genes[i] = genes;
        self.resize(i);
        self.agents.energy[i] = 0.8 * self.agents.cap[i];
    }

    pub fn mother_near(&self, i: usize) -> Option<usize> {
        let m = self.agents.mother_row[i];
        let row = m as usize;
        let alive = m >= 0 && self.agents.energy[row] > 0.0;
        (alive && self.agents.uid[row] == self.agents.mother[i]).then_some(row)
    }

    /// Milk: energy and water from the mother, who pays a little more than her child gets.
    pub fn nurse(&mut self, i: usize) {
        let hungry = self.agents.energy[i] < self.agents.cap[i];
        let Some(m) = self.mother_near(i).filter(|_| self.agents.age[i] < NURSING) else { return };
        let weak = self.agents.energy[m] < 0.2 * self.agents.cap[m];
        if weak || self.apart2(i, m) > MOTHER_REACH * MOTHER_REACH {
            return;
        }
        if hungry {
            self.agents.energy[i] = (self.agents.energy[i] + MILK).min(self.agents.cap[i]);
            self.agents.energy[m] -= 1.2 * MILK;
        }
        if self.agents.water[i] < WATER_FULL && self.agents.water[m] > 0.3 {
            self.agents.water[i] = (self.agents.water[i] + 0.3).min(WATER_FULL);
            // A child drinks by its weight.
            self.agents.water[m] -= if self.dries < 1.0 { 0.3 * (self.agents.mass[i] / self.agents.mass[m]).min(1.0) } else { 0.3 };
        }
    }
}
