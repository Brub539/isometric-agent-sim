//! TODO

use crate::agent::genome::Genes;
use crate::settings::*;
use crate::simulation::World;

impl World {
    fn can_breed(&self, i: usize) -> bool {
        if !self.set.has(BIRTHS) || self.agents.energy[i] <= 0.0 || self.agents.age[i] < ADULT || self.agents.rest[i] > 0 || self.agents.pregnant[i] > 0 {
            return false;
        }
        if self.agents.female[i] && self.set.has(SEXES) && self.agents.age[i] >= FERTILE_END {
            return false;
        }
        self.agents.energy[i] >= BIRTH_FULL * self.agents.cap[i]
    }

    fn close_kin(&self, i: usize, j: usize) -> bool {
        let parent = |a: usize, b: usize| self.agents.mother[a] == self.agents.uid[b] || self.agents.father[a] == self.agents.uid[b];
        parent(i, j) || parent(j, i) || (self.agents.mother[i] >= 0 && (self.agents.mother[i] == self.agents.mother[j] || self.agents.father[i] == self.agents.father[j]))
    }

    fn suited(&self, i: usize, j: usize) -> bool {
        j != i
            && self.agents.team[i] == self.agents.team[j]
            && !(self.set.has(SEXES) && self.agents.female[i] == self.agents.female[j])
            && !self.close_kin(i, j)
            && self.same_species(i, j, SPECIES_GAP)
    }

    pub fn court(&mut self) {
        let n = self.agents.x.len();
        self.suitors.clear();
        for i in 0..n {
            self.agents.ready[i] = self.can_breed(i);
            self.agents.mate[i] = -1;
            if self.agents.ready[i] {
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
                    self.agents.mate[i] = j as i32;
                }
            }
        }
    }

    /// Did forager i conceive or father a child in the last tick?
    pub fn mated(&self, i: usize) -> bool {
        self.set.parts & BIRTHS != 0 && (self.agents.conceived[i] > 0 || (self.agents.rest[i] == FATHER_REST && self.agents.conceived.contains(&(i as i32 + 1))))
    }

    fn newborn(&mut self, c: usize, team: u8, x: f64, y: f64, age: i32) {
        (self.agents.x[c], self.agents.y[c]) = (x, y);
        self.agents.team[c] = team;
        self.agents.age[c] = age;
        self.agents.female[c] = self.rng.unit() < 0.5;
        self.agents.uid[c] = self.next_uid;
        self.next_uid += 1;
        self.agents.frailty[c] = GOMPERTZ_START;
        for _ in 0..age {
            self.agents.frailty[c] *= GOMPERTZ_GROWTH;
        }
        self.resize(c);
        self.agents.energy[c] = 0.8 * self.agents.cap[c];
        self.agents.water[c] = if age > 0 { ARRIVE_THIRSTY } else { WATER_FULL };
        self.agents.core[c] = BODY_TEMPERATURE;
        self.agents.last_action[c] = 0;
        self.agents.blocked[c] = false;
        self.agents.heading[c] = 0;
        self.agents.carried[c] = false;
        for v in [&mut self.agents.children, &mut self.agents.rest, &mut self.agents.pregnant, &mut self.agents.sick, &mut self.agents.immune] {
            v[c] = 0;
        }
        for v in [
            &mut self.agents.eaten, &mut self.agents.gut, &mut self.agents.broth, &mut self.agents.hurt, &mut self.agents.felt, &mut self.agents.poison, &mut self.agents.tired,
            &mut self.agents.held, &mut self.agents.held_quality, &mut self.agents.bitter, &mut self.agents.sweet, &mut self.agents.moved, &mut self.agents.effort,
            &mut self.agents.company, &mut self.agents.gifts, &mut self.agents.thinking,
        ] {
            v[c] = 0.0;
        }
        for v in [&mut self.agents.mother_slot, &mut self.agents.sire_slot, &mut self.agents.sire, &mut self.agents.helped, &mut self.agents.harmed] {
            v[c] = -1;
        }
        self.agents.held_look[c] = -1;
        self.agents.voice[c] = 0;
    }

    pub fn settle(&mut self, c: usize, team: u8) {
        let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
        self.agents.genes[c] = self.founder_genes();
        self.newborn(c, team, (t % self.set.w) as f64 + 0.5, (t / self.set.w) as f64 + 0.5, ADULT);
        (self.agents.mother[c], self.agents.father[c]) = (-1, -1);
        self.agents.line[c] = self.agents.uid[c];
        self.agents.generation[c] = 0;
    }

    /// Gives a newcomer the body that goes with these genes.
    pub fn embody(&mut self, c: usize, genes: Genes) {
        self.agents.genes[c] = genes;
        self.resize(c);
        self.agents.energy[c] = 0.8 * self.agents.cap[c];
    }

    fn mix(&mut self, a: usize, b: usize) -> Genes {
        if !self.set.has(GENES) {
            return [0.5; N_GENES];
        }
        let (a, b) = (self.agents.genes[a], self.agents.genes[b]);
        let mut child = self.cross(&a, &b);
        self.mutate(&mut child);
        child
    }

    pub fn conceive(&mut self) {
        let n = self.agents.x.len();
        let start = self.tick as usize % n;
        let first = self.suitors.partition_point(|&i| i < start);
        let order: Vec<usize> = self.suitors[first..].iter().chain(&self.suitors[..first]).copied().collect();
        for a in order {
            if !self.can_breed(a) || (self.set.has(SEXES) && !self.agents.female[a]) {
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
            self.agents.unborn[a] = self.mix(a, b);
            self.agents.pregnant[a] = PREGNANCY;
            self.agents.rest[a] = BIRTH_REST;
            self.agents.rest[b] = FATHER_REST;
            self.agents.energy[b] -= FATHER_COST;
            self.agents.sire[a] = self.agents.uid[b];
            self.agents.sire_slot[a] = b as i32;
            self.agents.sire_generation[a] = self.agents.generation[b];
            self.agents.conceived[a] = b as i32 + 1;
        }
    }

    pub fn deliver(&mut self) {
        if !self.set.has(BIRTHS) {
            return;
        }
        let n = self.agents.x.len();
        let mut c = 0;
        for a in 0..n {
            if self.agents.energy[a] <= 0.0 || self.agents.pregnant[a] != 1 {
                continue;
            }
            while c < n && self.agents.energy[c] > 0.0 {
                c += 1;
            }
            if c == n {
                return;
            }
            self.agents.genes[c] = self.agents.unborn[a];
            self.newborn(c, self.agents.team[a], self.agents.x[a], self.agents.y[a], 0);
            self.agents.pregnant[a] = 0;
            (self.agents.mother[c], self.agents.mother_slot[c], self.agents.father[c]) = (self.agents.uid[a], a as i32, self.agents.sire[a]);
            self.agents.line[c] = self.agents.line[a];
            self.agents.generation[c] = 1 + self.agents.generation[a].max(self.agents.sire_generation[a]);
            self.agents.children[a] += 1;
            let b = self.agents.sire_slot[a] as usize;
            if self.agents.uid[b] == self.agents.sire[a] {
                self.agents.children[b] += 1;
            }
            self.agents.born[c] = a as i32 + 1;
        }
    }

    pub fn replace(&mut self, c: usize) {
        let pool: Vec<usize> =
            (0..self.agents.x.len()).filter(|&j| j != c && self.agents.energy[j] > 0.0 && self.agents.team[j] == self.agents.team[c]).collect();
        if pool.len() < 2 {
            self.settle(c, self.agents.team[c]);
            self.agents.born[c] = -1;
            return;
        }
        let (a, b) = (self.select(&pool), self.select(&pool));
        self.agents.genes[c] = self.mix(a, b);
        let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
        self.newborn(c, self.agents.team[c], (t % self.set.w) as f64 + 0.5, (t / self.set.w) as f64 + 0.5, ADULT);
        (self.agents.mother[c], self.agents.father[c]) = (self.agents.uid[a], self.agents.uid[b]);
        self.agents.line[c] = self.agents.line[a];
        self.agents.generation[c] = 1 + self.agents.generation[a].max(self.agents.generation[b]);
        self.agents.children[a] += 1;
        self.agents.children[b] += 1;
        (self.agents.born[c], self.agents.conceived[c]) = (a as i32 + 1, b as i32 + 1);
    }
}
