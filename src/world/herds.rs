//! Grazers beside people: what they do to gardens.

use crate::constants::*;
use crate::simulation::World;

impl World {
    /// The nearest tile with a garden plant that a hungry grazer can smell, or -1.
    fn what_draws(&self, a: usize) -> i32 {
        if self.animals.food[a] >= ANIMAL_BIRTH {
            return -1;
        }
        let (x, y) = (self.animals.x[a], self.animals.y[a]);
        let (gx, gy, reach) = (x as i32, y as i32, SMELLS as i32);
        let mut best = (SMELLS * SMELLS, -1);
        for ty in gy - reach..=gy + reach {
            for tx in gx - reach..=gx + reach {
                let Some(t) = self.map.grid.tile(tx, ty) else { continue };
                let Ok(f) = usize::try_from(self.tiles.plant_at[t]) else { continue };
                let d2 = (tx as f64 + 0.5 - x).powi(2) + (ty as f64 + 0.5 - y).powi(2);
                if d2 < best.0 && self.plants.care[f] * self.leaves(f) > TENDER {
                    best = (d2, t as i32);
                }
            }
        }
        best.1
    }

    /// Goes where something to eat draws it. Says whether it did.
    pub(super) fn is_drawn(&mut self, a: usize) -> bool {
        if !self.set.has(HERDS) || self.animals.kind[a] != GRAZER {
            return false;
        }
        if (self.tick + a as i32) % LOOKS_EVERY == 0 {
            self.animals.lure[a] = self.what_draws(a);
        }
        let Ok(t) = usize::try_from(self.animals.lure[a]) else { return false };
        let (x, y) = self.map.grid.centre(t);
        let (dx, dy) = (x - self.animals.x[a], y - self.animals.y[a]);
        let far = dx.hypot(dy);
        far < 0.4 || self.advance(a, dx / far * 2.0 * ROAM, dy / far * 2.0 * ROAM)
    }

    /// Animal a eats from the plant where it stands. Wild plants are tough, and the better one has
    /// been tended the more tender it is.
    pub(super) fn browse(&mut self, a: usize) {
        let t = self.animal_tile(a);
        let Ok(f) = usize::try_from(self.tiles.plant_at[t]) else { return };
        let bite = (BROWSING * self.plants.care[f] * self.grown(a)).min(self.leaves(f));
        if !self.set.has(HERDS) || bite <= 0.0 || self.animals.food[a] >= ANIMAL_FULL {
            return;
        }
        self.plants.biomass[f] -= bite;
        self.animals.food[a] += bite * PLANT_ENERGY;
        self.mark(t);
    }
}
