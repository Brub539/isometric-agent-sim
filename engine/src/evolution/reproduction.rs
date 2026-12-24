//! Port of isosim/evolution/reproduction.py.

use crate::agent::genome::Genes;
use crate::settings::*;
use crate::simulation::World;

impl World {
    fn can_breed(&self, i: usize) -> bool {
        if !self.set.has(BIRTHS) || self.energy[i] <= 0.0 || self.age[i] < ADULT || self.rest[i] > 0 || self.pregnant[i] > 0 {
            return false;
        }
        if self.female[i] && self.set.has(SEXES) && self.age[i] >= FERTILE_END {
            return false;
        }
        self.energy[i] >= BIRTH_FULL * self.cap[i]
    }

    fn close_kin(&self, i: usize, j: usize) -> bool {
        let parent = |a: usize, b: usize| self.mother[a] == self.uid[b] || self.father[a] == self.uid[b];
        parent(i, j) || parent(j, i) || (self.mother[i] >= 0 && (self.mother[i] == self.mother[j] || self.father[i] == self.father[j]))
    }

    fn suited(&self, i: usize, j: usize) -> bool {
        j != i
            && self.team[i] == self.team[j]
            && !(self.set.has(SEXES) && self.female[i] == self.female[j])
            && !self.close_kin(i, j)
            && self.same_species(i, j, SPECIES_GAP)
    }

    pub fn court(&mut self) {
        let n = self.px.len();
        self.suitors.clear();
        for i in 0..n {
            self.ready[i] = self.can_breed(i);
            self.mate[i] = -1;
            if self.ready[i] {
                self.suitors.push(i);
            }
        }
        for a in 0..self.suitors.len() {
            let i = self.suitors[a];
            let mut best = (SIGHT * SIGHT) as f64;
            for &j in &self.suitors {
                let d2 = self.apart2(i, j);
                if d2 < best && self.suited(i, j) {
                    best = d2;
                    self.mate[i] = j as i32;
                }
            }
        }
    }

    /// Did forager i conceive or father a child in the last tick?
    pub fn mated(&self, i: usize) -> bool {
        self.set.parts & BIRTHS != 0 && (self.conceived[i] > 0 || (self.rest[i] == FATHER_REST && self.conceived.contains(&(i as i32 + 1))))
    }

    fn newborn(&mut self, c: usize, team: u8, x: f64, y: f64, age: i32) {
        (self.px[c], self.py[c]) = (x, y);
        self.team[c] = team;
        self.age[c] = age;
        self.female[c] = self.rng.unit() < 0.5;
        self.uid[c] = self.next_uid;
        self.next_uid += 1;
        self.frailty[c] = GOMPERTZ_START;
        for _ in 0..age {
            self.frailty[c] *= GOMPERTZ_GROWTH;
        }
        self.resize(c);
        self.energy[c] = 0.8 * self.cap[c];
        self.water[c] = if age > 0 { ARRIVE_THIRSTY } else { WATER_FULL };
        self.core[c] = BODY_TEMPERATURE;
        self.last_action[c] = 0;
        self.blocked[c] = false;
        self.heading[c] = 0;
        self.carried[c] = false;
        for v in [&mut self.children, &mut self.rest, &mut self.pregnant, &mut self.sick, &mut self.immune] {
            v[c] = 0;
        }
        for v in [
            &mut self.eaten, &mut self.gut, &mut self.broth, &mut self.hurt, &mut self.felt, &mut self.poison, &mut self.tired,
            &mut self.held, &mut self.held_quality, &mut self.bitter, &mut self.sweet, &mut self.moved, &mut self.effort,
            &mut self.company, &mut self.gifts, &mut self.thinking,
        ] {
            v[c] = 0.0;
        }
        for v in [&mut self.mother_slot, &mut self.sire_slot, &mut self.sire, &mut self.helped, &mut self.harmed] {
            v[c] = -1;
        }
        self.held_look[c] = -1;
        self.voice[c] = 0;
    }

    pub fn settle(&mut self, c: usize, team: u8) {
        let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
        self.genes[c] = self.founder_genes();
        self.newborn(c, team, (t % self.set.w) as f64 + 0.5, (t / self.set.w) as f64 + 0.5, ADULT);
        (self.mother[c], self.father[c]) = (-1, -1);
        self.line[c] = self.uid[c];
        self.generation[c] = 0;
    }

    /// Gives a newcomer the body that goes with these genes.
    pub fn embody(&mut self, c: usize, genes: Genes) {
        self.genes[c] = genes;
        self.resize(c);
        self.energy[c] = 0.8 * self.cap[c];
    }

    fn mix(&mut self, a: usize, b: usize) -> Genes {
        if !self.set.has(GENES) {
            return [0.5; N_GENES];
        }
        let (a, b) = (self.genes[a], self.genes[b]);
        let mut child = self.cross(&a, &b);
        self.mutate(&mut child);
        child
    }

    pub fn conceive(&mut self) {
        let n = self.px.len();
        let start = self.tick as usize % n;
        let first = self.suitors.partition_point(|&i| i < start);
        let order: Vec<usize> = self.suitors[first..].iter().chain(&self.suitors[..first]).copied().collect();
        for a in order {
            if !self.can_breed(a) || (self.set.has(SEXES) && !self.female[a]) {
                continue;
            }
            let pool: Vec<usize> = self
                .suitors
                .iter()
                .copied()
                .filter(|&j| self.can_breed(j) && self.apart2(a, j) <= MATE_REACH * MATE_REACH && self.suited(a, j))
                .collect();
            if pool.is_empty() {
                continue;
            }
            let b = self.select(&pool);
            self.unborn[a] = self.mix(a, b);
            self.pregnant[a] = PREGNANCY;
            self.rest[a] = BIRTH_REST;
            self.rest[b] = FATHER_REST;
            self.energy[b] -= FATHER_COST;
            self.sire[a] = self.uid[b];
            self.sire_slot[a] = b as i32;
            self.sire_generation[a] = self.generation[b];
            self.conceived[a] = b as i32 + 1;
        }
    }

    pub fn deliver(&mut self) {
        if !self.set.has(BIRTHS) {
            return;
        }
        let n = self.px.len();
        let mut c = 0;
        for a in 0..n {
            if self.energy[a] <= 0.0 || self.pregnant[a] != 1 {
                continue;
            }
            while c < n && self.energy[c] > 0.0 {
                c += 1;
            }
            if c == n {
                return;
            }
            self.genes[c] = self.unborn[a];
            self.newborn(c, self.team[a], self.px[a], self.py[a], 0);
            self.pregnant[a] = 0;
            (self.mother[c], self.mother_slot[c], self.father[c]) = (self.uid[a], a as i32, self.sire[a]);
            self.line[c] = self.line[a];
            self.generation[c] = 1 + self.generation[a].max(self.sire_generation[a]);
            self.children[a] += 1;
            let b = self.sire_slot[a] as usize;
            if self.uid[b] == self.sire[a] {
                self.children[b] += 1;
            }
            self.born[c] = a as i32 + 1;
        }
    }

    pub fn replace(&mut self, c: usize) {
        let pool: Vec<usize> =
            (0..self.px.len()).filter(|&j| j != c && self.energy[j] > 0.0 && self.team[j] == self.team[c]).collect();
        if pool.len() < 2 {
            self.settle(c, self.team[c]);
            self.born[c] = -1;
            return;
        }
        let (a, b) = (self.select(&pool), self.select(&pool));
        self.genes[c] = self.mix(a, b);
        let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
        self.newborn(c, self.team[c], (t % self.set.w) as f64 + 0.5, (t / self.set.w) as f64 + 0.5, ADULT);
        (self.mother[c], self.father[c]) = (self.uid[a], self.uid[b]);
        self.line[c] = self.line[a];
        self.generation[c] = 1 + self.generation[a].max(self.generation[b]);
        self.children[a] += 1;
        self.children[b] += 1;
        (self.born[c], self.conceived[c]) = (a as i32 + 1, b as i32 + 1);
    }
}
