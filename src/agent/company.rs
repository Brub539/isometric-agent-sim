//! What being near others does: warmth, calm and infection.

use super::genes::likeness;
use crate::constants::*;
use crate::simulation::World;

impl World {
    #[inline]
    pub fn apart2(&self, i: usize, j: usize) -> f64 {
        let (ex, ey) = (self.agents.x[j] - self.agents.x[i], self.agents.y[j] - self.agents.y[i]);
        ex * ex + ey * ey
    }

    /// Calls `f` with everyone alive within reach of i, but i.
    pub fn each_near(&self, i: usize, reach: f64, mut f: impl FnMut(usize)) {
        self.crowd.each(self.agents.x[i], self.agents.y[i], reach, |j| {
            if j != i && self.agents.energy[j] > 0.0 && self.apart2(i, j) <= reach * reach {
                f(j);
            }
        });
    }

    /// Up to three neighbours count, each as much as the gene for bonding says.
    pub fn feel_company(&mut self) {
        for i in 0..self.agents.len() {
            if self.agents.energy[i] > 0.0 && self.set.has(COMPANY) {
                let others = self.friends_around(i).saturating_sub(1).min(3) as f64 / 3.0;
                self.agents.company[i] = others * (0.3 + 0.7 * self.agents.genes[i][BOND]);
            }
        }
    }

    /// An illness passes on contact, and more easily between those whose immune systems are alike.
    pub fn spread_illness(&mut self) {
        if !self.set.has(DISEASE) {
            return;
        }
        if self.decays {
            self.fall_ill();
            return self.fall_ill_among_beasts();
        }
        for i in 0..self.agents.len() {
            let open = self.agents.sick[i] == 0 && self.agents.immune[i] == 0;
            if self.agents.energy[i] <= 0.0 || !open {
                continue;
            }
            let mut spared = 1.0 - SPILLOVER * self.bad_air(self.ground(i));
            self.crowd.each(self.agents.x[i], self.agents.y[i], CONTACT_REACH, |j| {
                let near = self.apart2(i, j) <= CONTACT_REACH * CONTACT_REACH;
                if j != i && self.agents.sick[j] > 0 && self.agents.energy[j] > 0.0 && near {
                    let rare = self.set.has(RARITY);
                    let (a, b) = (&self.agents.genes[i], &self.agents.genes[j]);
                    spared *= 1.0 - INFECTION * if rare { likeness(a, b) } else { 0.5 };
                }
            });
            let resistance = 1.0 - 0.8 * self.agents.genes[i][RESISTANCE];
            if self.rng.unit() < (1.0 - spared) * resistance {
                self.agents.sick[i] = SICK_FOR;
            }
        }
    }
}
