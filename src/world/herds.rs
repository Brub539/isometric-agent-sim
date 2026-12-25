//! Grazers beside people: what they do to gardens.

use crate::constants::*;
use crate::simulation::World;

impl World {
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
