//! Port of isosim/evolution/reproduction.py.

use crate::agent::body::capacity;
use crate::settings::*;
use crate::simulation::World;

impl World {
    fn can_breed(&self, i: usize) -> bool {
        self.set.births
            && self.energy[i] > 0.0
            && self.adult(i)
            && self.rest[i] == 0
            && self.energy[i] >= BIRTH_FULL * capacity(self.age[i])
            && self.energy[i] > BIRTH_COST
    }

    fn close_kin(&self, i: usize, j: usize) -> bool {
        self.mother[i] == self.uid[j]
            || self.father[i] == self.uid[j]
            || self.mother[j] == self.uid[i]
            || self.father[j] == self.uid[i]
            || (self.mother[i] >= 0 && (self.mother[i] == self.mother[j] || self.father[i] == self.father[j]))
    }

    pub fn court(&mut self) {
        let n = self.px.len();
        for i in 0..n {
            self.ready[i] = self.can_breed(i);
        }
        for i in 0..n {
            self.mate[i] = -1;
            if !self.ready[i] {
                continue;
            }
            let mut best = (SIGHT * SIGHT) as f64;
            for j in 0..n {
                if j != i && self.ready[j] && self.team[i] == self.team[j] {
                    let d2 = self.apart2(i, j);
                    if d2 < best && !self.close_kin(i, j) {
                        best = d2;
                        self.mate[i] = j as i32;
                    }
                }
            }
        }
    }

    fn newborn(&mut self, c: usize, team: u8, x: f64, y: f64, energy: f64) {
        self.px[c] = x;
        self.py[c] = y;
        self.tx[c] = x as i32;
        self.ty[c] = y as i32;
        self.energy[c] = energy;
        self.team[c] = team;
        self.age[c] = 0;
        self.last_action[c] = 0;
        self.blocked[c] = false;
        self.children[c] = 0;
        self.eaten[c] = 0.0;
        self.rest[c] = 0;
        self.heading[c] = 0;
        self.uid[c] = self.next_uid;
        self.next_uid += 1;
    }

    pub fn settle(&mut self, c: usize, team: u8) {
        let (x, y) = self.somewhere();
        self.newborn(c, team, x, y, capacity(0));
        self.founder(c);
        self.mother[c] = -1;
        self.father[c] = -1;
        self.line[c] = self.uid[c];
        self.generation[c] = 0;
        self.births.push((c, -1, -1));
    }

    fn somewhere(&mut self) -> (f64, f64) {
        let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
        ((t % self.set.w) as f64 + 0.5, (t / self.set.w) as f64 + 0.5)
    }

    fn inherit(&mut self, a: usize, b: usize, c: usize) {
        if self.set.genetic {
            self.cross(a, b, c);
            self.mutate(c);
        } else {
            self.genes[c] = [0.5; N_GENES];
        }
        self.mother[c] = self.uid[a];
        self.father[c] = self.uid[b];
        self.line[c] = self.line[a];
        self.generation[c] = 1 + self.generation[a].max(self.generation[b]);
        self.children[a] += 1;
        self.children[b] += 1;
        self.births.push((c, a as i32, b as i32));
    }

    pub fn breed(&mut self) {
        let n = self.px.len();
        let start = (self.tick % n as i64) as usize;
        for k in 0..n {
            let a = (k + start) % n;
            if !self.ready[a] || !self.can_breed(a) {
                continue;
            }
            let pool: Vec<usize> = (0..n)
                .filter(|&j| {
                    j != a
                        && self.ready[j]
                        && self.team[a] == self.team[j]
                        && self.can_breed(j)
                        && self.apart2(a, j) <= MATE_REACH * MATE_REACH
                        && !self.close_kin(a, j)
                })
                .collect();
            if pool.is_empty() {
                continue;
            }
            let Some(c) = (0..n).find(|&c| self.energy[c] <= 0.0) else { return };
            let b = self.select(&pool);
            self.energy[a] -= BIRTH_COST;
            self.energy[b] -= BIRTH_COST;
            self.rest[a] = BIRTH_REST;
            self.rest[b] = BIRTH_REST;
            self.newborn(c, self.team[a], self.px[a], self.py[a], 2.0 * BIRTH_COST * BIRTH_YIELD);
            self.inherit(a, b, c);
            self.born[a] += 1;
            self.born[b] += 1;
        }
    }

    pub fn replace(&mut self, c: usize) {
        let pool: Vec<usize> =
            (0..self.px.len()).filter(|&j| j != c && self.energy[j] > 0.0 && self.team[j] == self.team[c]).collect();
        let team = self.team[c];
        if pool.len() < 2 {
            return self.settle(c, team);
        }
        let a = self.select(&pool);
        let b = self.select(&pool);
        let (x, y) = self.somewhere();
        self.newborn(c, team, x, y, capacity(0));
        self.inherit(a, b, c);
    }
}
