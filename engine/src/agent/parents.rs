//! Courting, birth and care. Children get the genes of both parents.

use super::genes::{same_species, Genes};
use crate::constants::*;
use crate::simulation::World;

impl World {
    fn fertile(&self, i: usize) -> bool {
        let a = &self.agents;
        a.energy[i] > BIRTH_FULL * a.cap[i]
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

    /// Finds the nearest partner for everyone who could have a child now.
    pub fn court(&mut self) {
        for i in 0..self.agents.len() {
            self.agents.mate[i] = -1;
            self.agents.ready[i] =
                self.set.has(BIRTHS) && self.agents.energy[i] > 0.0 && self.fertile(i);
        }
        for i in 0..self.agents.len() {
            if !self.agents.ready[i] {
                continue;
            }
            let mut best = (COURTING * COURTING, usize::MAX);
            self.crowd.each(self.agents.x[i], self.agents.y[i], COURTING, |j| {
                let near = (self.apart2(i, j), j);
                if self.agents.ready[j] && near < best && self.suited(i, j) {
                    best = near;
                }
            });
            if best.1 != usize::MAX {
                self.agents.mate[i] = best.1 as i32;
            }
        }
    }

    /// Every woman who is ready and has a partner beside her conceives.
    pub fn conceive(&mut self) {
        for a in 0..self.agents.len() {
            let b = self.agents.mate[a];
            if b < 0 || !self.agents.female[a] || !self.agents.ready[a] {
                continue;
            }
            let b = b as usize;
            let there = self.agents.energy[a] > 0.0 && self.agents.energy[b] > 0.0;
            let near = self.apart2(a, b) <= MATE_REACH * MATE_REACH;
            if !there || !near || !self.agents.ready[b] {
                continue;
            }
            let (mother, father) = (self.agents.genes[a], self.agents.genes[b]);
            self.agents.unborn[a] = self.mix(&mother, &father);
            self.agents.sire[a] = self.agents.uid[b];
            self.move_in(a, b);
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
        let roof = |w: &World, i: usize| usize::try_from(w.agents.home[i]).map_or(0.0, |t| w.roof(t));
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
            self.agents.genes[c] = self.agents.unborn[a];
            self.enter(c, (self.agents.x[a], self.agents.y[a]), 0);
            self.agents.mother[c] = self.agents.uid[a];
            self.agents.mother_row[c] = a as i32;
            self.agents.home[c] = self.agents.home[a];
            self.agents.father[c] = self.agents.sire[a];
            self.agents.line[c] = self.agents.line[a];
            self.agents.generation[c] = 1 + self.agents.generation[a];
            self.agents.born[c] = a as i32 + 1;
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

    /// Puts a body with these genes into the world.
    fn enter(&mut self, c: usize, (x, y): (f64, f64), age: i32) {
        (self.agents.x[c], self.agents.y[c]) = (x, y);
        self.agents.age[c] = age;
        self.agents.female[c] = self.rng.unit() < 0.5;
        self.agents.uid[c] = self.next_uid;
        self.next_uid += 1;
        self.agents.frailty[c] = (0..age).fold(GOMPERTZ_START, |odds, _| odds * GOMPERTZ_GROWTH);
        self.resize(c);
        self.agents.energy[c] = 0.8 * self.agents.cap[c];
        self.agents.water[c] = if age > 0 { ARRIVE_THIRSTY } else { WATER_FULL };
        self.agents.core[c] = BODY_TEMPERATURE;
    }

    /// A grown newcomer without parents.
    pub fn settle(&mut self) -> usize {
        let genes = self.founder_genes();
        let c = self.agents.push();
        self.appear(c, genes);
        self.agents.line[c] = self.agents.uid[c];
        c
    }

    fn appear(&mut self, c: usize, genes: Genes) {
        let t = self.random_land();
        self.agents.genes[c] = genes;
        self.enter(c, self.map.grid.centre(t), ADULT);
    }

    /// Gives a body other genes than the ones it came with.
    pub fn embody(&mut self, c: usize, genes: Genes) {
        self.agents.genes[c] = genes;
        self.resize(c);
        self.agents.energy[c] = 0.8 * self.agents.cap[c];
    }

    /// In a population of fixed size, a grown child of two of the living takes the place of whoever died.
    /// Its parents are chosen by success, or by lot.
    pub fn replace(&mut self, c: usize) {
        let alive: Vec<usize> =
            (0..self.agents.len()).filter(|&i| i != c && self.agents.energy[i] > 0.0).collect();
        let why = self.agents.died[c];
        self.agents.clear(c);
        self.agents.died[c] = why;
        if alive.is_empty() {
            let genes = self.founder_genes();
            self.appear(c, genes);
            self.agents.line[c] = self.agents.uid[c];
            self.agents.born[c] = -1;
            return;
        }
        let (a, b) = (self.choose_parent(&alive), self.choose_parent(&alive));
        let (mother, father) = (self.agents.genes[a], self.agents.genes[b]);
        let genes = self.mix(&mother, &father);
        self.appear(c, genes);
        self.agents.mother[c] = self.agents.uid[a];
        self.agents.father[c] = self.agents.uid[b];
        self.agents.line[c] = self.agents.line[a];
        self.agents.children[a] += 1;
        self.agents.children[b] += 1;
        self.agents.generation[c] = 1 + self.agents.generation[a];
        self.agents.born[c] = a as i32 + 1;
        self.agents.conceived[c] = b as i32 + 1;
    }

    /// The best of a few drawn by lot: whoever lived longest and ate most.
    fn choose_parent(&mut self, alive: &[usize]) -> usize {
        let success = |w: &World, i: usize| 0.2 * w.agents.age[i] as f64 + w.agents.eaten[i];
        let mut best = alive[self.rng.below(alive.len())];
        for _ in 1..if self.set.lottery { 1 } else { TOURNAMENT } {
            let other = alive[self.rng.below(alive.len())];
            if success(self, other) > success(self, best) {
                best = other;
            }
        }
        best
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
            self.agents.water[m] -= 0.3;
        }
    }

    /// Now and then the sea carries someone to another isle.
    pub fn travel(&mut self) {
        let isles = self.map.isles;
        if isles < 2 || !self.set.has(TRAVEL) || self.rng.unit() >= TRAVEL_ODDS {
            return;
        }
        let i = self.rng.below(self.agents.len());
        let t = self.random_land();
        let elsewhere = self.map.isle[t] != self.map.isle[self.tile(i)];
        if self.agents.energy[i] > 0.0 && self.agents.age[i] >= ADULT && elsewhere {
            (self.agents.x[i], self.agents.y[i]) = self.map.grid.centre(t);
        }
    }
}
