//! Food, tools, fire, hunting, gifts and robbery.

use super::*;
use crate::agent::hands::Source;

impl Planner {
    pub(super) fn use_food(&self, w: &World, i: usize, full: f64) -> Option<u8> {
        let (from, food) = w.within_reach(i, w.tile(i))?;
        // From the store of the village one takes what is one's due and no more.
        let village = w.at_store(i).filter(|&v| w.village_of(i) == Some(v) && from == Source::Pile);
        if village.is_some_and(|v| w.allowance(i, v) < 0.05) {
            return None;
        }
        let good = self.worth(i, &food) > 0.2;
        let room = w.agents.gut[i] < 0.8 * GUT * w.agents.mass[i];
        let night = brightness(w.tick) < 0.2;
        let stored = from == Source::Pile && w.home_on(w.tile(i)).is_some_and(|h| w.belongs(i, h));
        let saves = self.knows(GIVING) || (self.knows(FIREMAKING) && !night);
        let keeps = from == Source::Hands && saves && full > 0.4 || stored && full > 0.6;
        if good && room && full < 1.0 && !keeps {
            return Some(if from == Source::Hands { EAT_HELD } else { EAT });
        }
        let holds = w.agents.held_look[i];
        let fits = holds < 0 || holds == food.look as i8;
        let light = w.agents.held[i] < 0.9 * HANDS * w.agents.mass[i];
        (good && from != Source::Hands && !stored && fits && light).then_some(TAKE)
    }

    pub(super) fn use_skills(&mut self, w: &World, i: usize, t: usize, full: f64) -> Option<u8> {
        let a = &w.agents;
        let can = w.possible(i);
        let may = |act: u8| can[act as usize];
        let busy = a.last_action[i] == MAKE && a.tool[i] < 0.95;
        if self.knows(TOOLMAKING) && may(MAKE) && (a.tool[i] < 0.4 || busy) {
            return Some(MAKE);
        }
        let night = brightness(w.tick) < 0.2;
        let cold = w.air(t, w.light()) < w.critical(i) - 2.0;
        if self.knows(FIREMAKING) && full > 0.5 && (night || cold) {
            let low = w.tiles.fire[t] > 0 && w.tiles.fire[t] < FUEL / 2;
            if may(KINDLE) && (low || !w.fire_near(a.x[i], a.y[i])) {
                return Some(KINDLE);
            }
        }
        if self.knows(HUNTING) && full < 0.9 {
            if let Some(act) = self.stalk(w, i) {
                return Some(act);
            }
        }
        if self.knows(GIVING) && a.held[i] > 0.0 && full > 0.3 {
            if let Some(j) = self.hungry_child(w, i, full - 0.15) {
                let there = w.takes_from(i) == Some(j);
                return Some(if there && may(GIVE) { GIVE } else { self.go(w, i, a.x[j], a.y[j]) });
            }
        }
        self.rob(w, i, full)
    }

    /// Takes from strangers, but only when hungry, unhurt and the stronger one.
    pub(super) fn rob(&self, w: &World, i: usize, full: f64) -> Option<u8> {
        let a = &w.agents;
        if !self.knows(ROBBING) || full >= 0.6 || a.hurt[i] >= 0.4 {
            return None;
        }
        if full < 0.4 && w.neighbour(i).is_none() {
            let rich = |h: &usize| w.tiles.pile[w.homes.tile[*h] as usize] > 0.3;
            if w.strange_home(i).filter(rich).is_some() {
                return Some(BREAK);
            }
        }
        if let Some(j) = w.neighbour(i) {
            let stronger = a.mass[i] * (1.0 + a.tool[i]) > a.mass[j] * (1.0 + a.tool[j]);
            let kin = a.line[i] == a.line[j];
            let store = w.tiles.home[w.tile(j)] >= 0 && w.tiles.pile[w.tile(j)] > 0.3;
            let rich = a.held[j] > 0.2 || store;
            if !kin && rich && stronger {
                return Some(HIT);
            }
        }
        None
    }

    /// Runs a grazer down: it is faster, but tires sooner.
    pub(super) fn stalk(&mut self, w: &World, i: usize) -> Option<u8> {
        let (x, y) = (w.agents.x[i], w.agents.y[i]);
        let mut best = (if w.agents.tool[i] > 0.3 { 36.0 } else { 4.0 }, None);
        for b in 0..w.animals.len() {
            let (ex, ey) = (w.animals.x[b] - x, w.animals.y[b] - y);
            let d2 = ex * ex + ey * ey;
            if w.animals.food[b] > 0.0 && w.animals.kind[b] == GRAZER && d2 < best.0 {
                best = (d2, Some(b));
            }
        }
        let b = best.1?;
        if best.0 < REACH * REACH {
            return Some(HUNT);
        }
        Some(self.go(w, i, w.animals.x[b], w.animals.y[b]))
    }
}
