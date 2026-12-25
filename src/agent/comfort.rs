//! What a body is after. One measure, used wherever something learns: in a life and in training.

use crate::constants::*;
use crate::simulation::World;

/// What conceiving a child is worth, next to 1 for going from starved to full.
const LOVE: f64 = 0.5;
/// What happens to a child counts this much for each of its parents until it is grown: half its
/// genes are theirs.
pub const KINSHIP: f64 = 0.5;

/// What food in the hands and food at home is worth next to food in the body, and what a sharp tool
/// and a whole house are worth.
const IN_HAND: f64 = 0.3;
const AT_HOME: f64 = 0.5;
const SHARP_TOOL: f64 = 0.15;
const HOUSED: f64 = 0.15;

/// What stores of energy are worth, from 0 to 1. The first bite counts most: a starving forager is
/// six times as likely to die within half a day as one that is half full.
fn nourished(full: f64) -> f64 {
    let full = full.clamp(0.0, 1.0);
    full * (2.0 - full)
}

impl World {
    /// What i owns that will help it later. Only changes of it are ever rewarded, so whatever is
    /// gained by getting something is lost again with it: this shows a learner the way and hardly
    /// changes what is best to do (after potential-based shaping, Ng, Harada and Russell 1999).
    pub fn wealth(&self, i: usize) -> f64 {
        if !self.set.has(HINTS) {
            return 0.0;
        }
        let a = &self.agents;
        let home = usize::try_from(a.home[i]).ok().filter(|&t| self.roof(t) > 0.0);
        let stored = home.map_or(0.0, |t| self.tiles.pile[t]);
        let bodies = |food: f64| (food * PLANT_ENERGY / a.cap[i]).min(3.0);
        IN_HAND * bodies(a.held[i])
            + AT_HOME * bodies(stored)
            + SHARP_TOOL * a.tool[i]
            + HOUSED * home.map_or(0.0, |t| self.roof(t)) / HOUSE
    }

    /// How well i is, from about 1 down to -3. What is still in the gut counts as eaten.
    pub fn comfort(&self, i: usize) -> f64 {
        let a = &self.agents;
        let full = nourished((a.energy[i] + a.broth[i]) / a.cap[i]);
        let cold = (BODY_TEMPERATURE - a.core[i]) / (BODY_TEMPERATURE - COLD_CORE);
        let water = a.water[i] / WATER_FULL;
        full + 0.5 * water - 0.5 * cold - a.hurt[i] - 0.3 * a.poison[i].min(1.0) - 0.1 * a.tired[i]
            + self.wealth(i)
    }

    /// The reward for the last tick: how much better i is than it was.
    /// Dying costs 1, or, with WHOLE_LOSS, that and all the comfort there was. The second is the
    /// same as being paid for every tick by how well one is, plus 1 for being alive at all, and
    /// nothing once dead: paying for changes only pays sooner (Ng, Harada and Russell 1999).
    pub fn reward(&self, i: usize, before: f64) -> f64 {
        if self.agents.died[i] != LIVING {
            return if self.set.has(WHOLE_LOSS) { -1.0 - before } else { -1.0 };
        }
        self.comfort(i) - before - self.agents.windfall[i] + self.love(i)
    }

    /// The part of the reward that is for having conceived.
    pub fn love(&self, i: usize) -> f64 {
        if self.agents.conceived[i] > 0 && self.agents.died[i] == LIVING {
            LOVE
        } else {
            0.0
        }
    }
}
