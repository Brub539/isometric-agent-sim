//! What a body is after. One measure, used wherever something learns: in a life and in training.
//!
//! In a line: The only reward is to be alive and well and, counting half, to have children who are. Nothing is ever paid for tools, homes, farming, fire, giving or fighting.

use crate::constants::*;
use crate::simulation::World;

/// What conceiving a child is worth, next to 1 for going from starved to full. It is
/// no gift, but each parent's half of the 1 for being alive at all, paid ahead, and a child's
/// death takes it back.
const LOVE: f64 = KINSHIP;
/// What happens to a child counts this much for each of its parents until it is grown: half its
/// genes are theirs.
pub const KINSHIP: f64 = 0.5;

/// What stores of energy are worth, from 0 to 1. The first bite counts most: a starving forager is
/// six times as likely to die within half a day as one that is half full.
fn nourished(full: f64) -> f64 {
    let full = full.clamp(0.0, 1.0);
    full * (2.0 - full)
}

impl World {
    /// How well i is, from about 1 down to -3. What is still in the gut counts as eaten.
    pub fn comfort(&self, i: usize) -> f64 {
        let a = &self.agents;
        let full = nourished((a.energy[i] + a.broth[i]) / a.cap[i]);
        let cold = (BODY_TEMPERATURE - a.core[i]) / (BODY_TEMPERATURE - COLD_CORE);
        let water = a.water[i] / WATER_FULL;
        full + 0.5 * water - 0.5 * cold - a.hurt[i] - 0.3 * a.poison[i].min(1.0) - 0.1 * a.tired[i]
    }

    /// The reward for the last tick: how much better i is than it was.
    /// Dying costs 1 and all the comfort there was. This is the same as being paid for every tick by
    /// how well one is, plus 1 for being alive at all, and nothing once dead: paying for changes only
    /// pays sooner (Ng, Harada and Russell 1999).
    pub fn reward(&self, i: usize, before: f64) -> f64 {
        if self.agents.died[i] != LIVING {
            return -1.0 - before;
        }
        let mut r = self.comfort(i) - before;
        if self.agents.conceived[i] > 0 {
            r += LOVE;
        }
        r
    }
}
