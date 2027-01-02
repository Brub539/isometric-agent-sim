//! Whose that is which grows: theirs who hold the land. It is something that people know, and not a force:
//! nothing holds back a hand. Where the land is shared or disputed nobody can say whose it is, so nobody is a
//! thief there, and the plainer the land is somebody else's, the worse it looks.

use super::owners::Whose;
use super::Kind;
use crate::constants::*;
use crate::simulation::World;

/// From how much more of the land somebody has than another, to how plainly it is theirs, from 0 to 1.
fn plainly(more: f32) -> f32 {
    ((more - SHARED_LAND) / (1.0 - SHARED_LAND)).clamp(0.0, 1.0)
}

impl World {
    /// How plainly that which grows on tile t is not i's to take.
    pub fn grows_for_others(&self, i: usize, t: usize) -> f32 {
        if !self.keeps_growth || !self.set.has(LAND) {
            return 0.0;
        }
        if self.is_sent_for(i, t) || self.is_cook(i) && self.owner_there(t).is_some_and(|j| self.agents.village[j] == self.agents.village[i]) {
            return 0.0;
        }
        // What grows under a cover in winter is the village's.
        if self.bears_greens(t) && self.village_of(i).is_some() && self.village_of(i) == self.places.village_at(t) {
            return 0.0;
        }
        let own = self.own_hold(i, t);
        let all: f32 = self.holds_at(t).iter().filter(|h| h.family >= 0).map(|h| h.how).sum();
        plainly(all - own - own)
    }

    /// How much it is j's loss if i takes what grows on tile t.
    pub(crate) fn loss_of(&self, j: usize, i: usize, t: usize) -> f32 {
        let ours = self.is_ours(j, self.household_of(i));
        if ours || self.grows_for_others(i, t) <= 0.0 {
            return 0.0;
        }
        plainly(self.own_hold(j, t) - self.own_hold(i, t))
    }

    /// The family with the most of this land.
    pub(super) fn first_there(&self, t: usize) -> Whose {
        let first = self.holds_at(t).iter().max_by(|a, b| a.how.total_cmp(&b.how));
        first.filter(|h| h.family >= 0).map_or(Whose::Nobody, |h| Whose::House(h.family))
    }

    /// i takes something that grows on tile t. Returns from whom, if it is not its own to take. Those of them
    /// who see it think less of i from then on, and look up unless that has been going on for a while.
    pub(crate) fn take_growth(&mut self, i: usize, t: usize) -> Whose {
        if self.grows_for_others(i, t) <= 0.0 {
            return Whose::Nobody;
        }
        let whose = self.first_there(t);
        // To go on with it for a while is one theft.
        let again = self.tick - self.agents.took_at[i] < OUTCRY;
        (self.agents.took_at[i], self.agents.took[i]) = (self.tick, t as i32);
        if again {
            return whose;
        }
        self.note(Kind::Poached, self.agents.uid[i], -1, t);
        let here = self.tile(i);
        let mut saw = vec![];
        self.each_near(i, self.sight(), |j| {
            let loss = self.loss_of(j, i, t);
            if loss > 0.0 && self.agents.asleep[j] <= 0 && self.clear_view(self.tile(j), here) {
                saw.push((j, loss));
            }
        });
        for (j, loss) in saw {
            self.resent(j, i, 1.0 - (1.0 - AFTER_THEFT) * loss, HATES_THEFT * loss);
            let a = &mut self.agents;
            (a.robbed_by[j], a.robbed_of[j]) = (a.uid[i], loss);
            a.vexed[j] = self.tick - a.robbed_at[j] > GETS_USED_TO;
            a.robbed_at[j] = self.tick;
        }
        whose
    }
}
