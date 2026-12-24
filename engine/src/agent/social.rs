//! TODO

use crate::settings::*;
use crate::simulation::World;

impl World {
    fn affinity(&self, i: usize, j: usize) -> f64 {
        (self.agents.genes[i][BOND] + self.agents.genes[j][BOND]) * 0.5 * (0.5 + 0.5 * self.likeness(i, j))
    }

    #[inline(always)]
    pub fn apart2(&self, i: usize, j: usize) -> f64 {
        let (ex, ey) = (self.agents.x[j] - self.agents.x[i], self.agents.y[j] - self.agents.y[i]);
        ex * ex + ey * ey
    }

    /// Living foragers within reach of i, in slot order, so that sums come out the same as in Python.
    fn neighbours(&self, i: usize, reach: f64, out: &mut Vec<usize>) {
        out.clear();
        self.crowd.each(self.agents.x[i], self.agents.y[i], reach, |j| {
            if j != i && self.agents.energy[j] > 0.0 && self.apart2(i, j) <= reach * reach {
                out.push(j);
            }
        });
        out.sort_unstable();
    }

    pub fn mingle(&mut self) {
        let mut near = vec![];
        for i in 0..self.agents.x.len() {
            let mut total = 0.0;
            if self.agents.energy[i] > 0.0 && self.set.has(SOCIAL) {
                self.neighbours(i, HUDDLE_REACH, &mut near);
                for &j in &near {
                    total += self.affinity(i, j);
                }
            }
            self.agents.company[i] = if total < 1.0 { total } else { 1.0 };
        }
    }

    pub fn contagion(&mut self) {
        if !self.set.has(DISEASE) {
            return;
        }
        let mut near = vec![];
        for i in 0..self.agents.x.len() {
            if self.agents.energy[i] <= 0.0 || self.agents.sick[i] > 0 || self.agents.immune[i] > 0 {
                continue;
            }
            let mut caught = self.rng.unit() < SPILLOVER;
            let odds = INFECTION * (1.0 - 0.7 * self.agents.genes[i][RESISTANCE]);
            self.neighbours(i, CONTACT_REACH, &mut near);
            for &j in &near {
                if self.agents.sick[j] > 0 && self.rng.unit() < odds {
                    caught = true;
                }
            }
            if caught {
                self.agents.sick[i] = SICK_FOR + 1;
            }
        }
    }
}
