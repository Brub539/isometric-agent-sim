//! What a body is after. One measure, used wherever something learns: in a life and in training.

use crate::constants::*;
use crate::simulation::World;

/// What conceiving a child is worth, next to 1 for going from starved to full.
const LOVE: f64 = 0.5;
/// What feeding a child is worth to its parent, next to what it is worth to the child: half its genes are the same.
const KINSHIP: f64 = 0.5;

impl World {
    /// How well i is, from about 1 down to -3. What is still in the gut counts as eaten.
    pub fn comfort(&self, i: usize) -> f64 {
        let a = &self.agents;
        let full = ((a.energy[i] + a.broth[i]) / a.cap[i]).min(1.0);
        let cold = (BODY_TEMPERATURE - a.core[i]) / (BODY_TEMPERATURE - COLD_CORE);
        let water = a.water[i] / WATER_FULL;
        full + 0.5 * water - 0.5 * cold - a.hurt[i] - 0.3 * a.poison[i].min(1.0) - 0.1 * a.tired[i]
    }

    /// The reward for the last tick: how much better i is than it was, and what it did for its children.
    /// Dying costs 1.
    pub fn reward(&self, i: usize, before: f64) -> f64 {
        if self.agents.died[i] != LIVING {
            return -1.0;
        }
        let mut r = self.comfort(i) - before;
        if self.agents.conceived[i] > 0 {
            r += LOVE;
        }
        let gave = self.agents.last_action[i] == GIVE && self.agents.worked[i];
        if let Some(j) = self.agents.fed[i].try_into().ok().filter(|_| gave) {
            let j: usize = j;
            let mine = self.agents.mother[j] == self.agents.uid[i] || self.agents.father[j] == self.agents.uid[i];
            if mine {
                r += KINSHIP * HANDFUL * PLANT_ENERGY / self.agents.cap[j];
            }
        }
        r
    }
}
