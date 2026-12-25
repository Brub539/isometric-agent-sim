//! Spears, bows and shields: making them, taking them up and putting them down, what carrying them
//! costs, and what a shield stops.

use super::senses::direction;
use crate::constants::*;
use crate::simulation::World;
use crate::world::Kind;

impl World {
    /// Tiles within which a blow of i lands.
    pub fn blow_reach(&self, i: usize) -> f64 {
        REACH + (SPEAR_REACH - REACH) * self.agents.spear[i].min(1.0)
    }

    /// How many times harder than bare hands i strikes with a spear.
    pub fn spear_blow(&self, i: usize) -> f64 {
        let hands = if self.agents.shield[i] > 0.0 { ONE_HANDED } else { 1.0 };
        1.0 + SPEAR_BLOW * hands * self.agents.spear[i]
    }

    fn carries(&self, i: usize, shares: [f64; 3]) -> f64 {
        let a = &self.agents;
        let there = [a.spear[i], a.bow[i], a.shield[i]].map(|sound| (sound > 0.0) as u8 as f64);
        1.0 - there.iter().zip(shares).map(|(there, share)| there * share).sum::<f64>()
    }

    /// The share of its pace that is left to i with all it carries.
    pub fn unburdened(&self, i: usize) -> f64 {
        self.carries(i, SLOWS)
    }

    /// The most food that i can hold beside its weapons.
    pub fn arms_full(&self, i: usize) -> f64 {
        let pail = if self.agents.bucket[i] > 0.0 { PAIL_FILLS } else { 0.0 };
        HANDS * self.agents.mass[i] * (self.carries(i, FILLS) - pail).max(0.0)
    }

    pub fn turn_to(&mut self, i: usize, (x, y): (f64, f64)) {
        let (dx, dy) = (x - self.agents.x[i], y - self.agents.y[i]);
        if dx != 0.0 || dy != 0.0 {
            self.agents.facing[i] = direction(dx, dy) as u8;
        }
    }

    /// Does the shield of i stand between it and a point? Whoever is on the same spot is past it.
    pub fn covered(&self, i: usize, (x, y): (f64, f64)) -> bool {
        let a = &self.agents;
        let (dx, dy) = (x - a.x[i], y - a.y[i]);
        let way = a.facing[i] as usize;
        let ahead = dx * DX[way] + dy * DY[way];
        let ready = !a.drawn[i] && a.asleep[i] <= 0;
        a.shield[i] > 0.0 && ready && ahead > FRONT * (dx * dx + dy * dy).sqrt()
    }

    /// What is left of a wound that comes at i from a point, after its shield. Then i turns to where
    /// it came from.
    pub fn parry(&mut self, i: usize, wound: f64, from: (f64, f64), who: i32) -> f64 {
        if !self.set.has(WEAPONS) {
            return wound;
        }
        let stopped =
            self.covered(i, from) && self.rng.unit() < COVERS * self.agents.shield[i].min(1.0);
        self.turn_to(i, from);
        if !stopped {
            return wound;
        }
        self.agents.shield[i] = (self.agents.shield[i] - SPLINTERS * wound).max(0.0);
        self.note(Kind::Blocked, who, self.agents.uid[i], self.tile(i));
        0.0
    }

    /// The weapons that lie on tile t.
    pub fn arms_on(&self, t: usize) -> Option<usize> {
        usize::try_from(self.tiles.arms[t]).ok()
    }

    fn can_carve(&self, i: usize, t: usize) -> bool {
        self.map.wood_at(t) && self.agents.tool[i] >= CARVES
    }

    /// Can i work on this weapon here, or take up a better one?
    pub fn can_arm(&self, i: usize, t: usize, act: u8) -> bool {
        if !self.set.has(WEAPONS) {
            return false;
        }
        let a = &self.agents;
        let (sound, unfinished) = match act {
            SPEAR => (a.spear[i], a.spear[i] < 1.0),
            BOW => (a.bow[i], a.bow[i] < 1.0 || a.arrows[i] + FLETCHED <= QUIVER),
            _ => (a.shield[i], a.shield[i] < 1.0),
        };
        unfinished && self.can_carve(i, t) || self.lying(t, act) > sound + CARVES
    }

    fn lying(&self, t: usize, act: u8) -> f64 {
        self.arms_on(t).map_or(0.0, |k| match act {
            SPEAR => self.arms.spear[k],
            BOW => self.arms.bow[k],
            _ => self.arms.shield[k],
        })
    }

    /// Takes up what lies here if it is better, and leaves its own. Otherwise works on its own.
    /// Returns the energy it took.
    pub fn arm(&mut self, i: usize, t: usize, act: u8) -> f64 {
        if !self.can_arm(i, t, act) {
            return 0.0;
        }
        // A bow takes both hands, so nobody has one beside a spear or a shield.
        let a = &self.agents;
        if if act == BOW { a.spear[i] + a.shield[i] > 0.0 } else { a.bow[i] > 0.0 } {
            self.lay_down(i);
        }
        self.agents.worked[i] = true;
        let better = self.lying(t, act);
        let a = &mut self.agents;
        let (mine, work) = match act {
            SPEAR => (&mut a.spear[i], SPEAR_WORK),
            BOW => (&mut a.bow[i], BOW_WORK),
            _ => (&mut a.shield[i], SHIELD_WORK),
        };
        if better > *mine + CARVES {
            let k = self.tiles.arms[t] as usize;
            let g = &mut self.arms;
            match act {
                SPEAR => std::mem::swap(mine, &mut g.spear[k]),
                SHIELD => std::mem::swap(mine, &mut g.shield[k]),
                _ => {
                    std::mem::swap(mine, &mut g.bow[k]);
                    let some = g.arrows[k].min(QUIVER - a.arrows[i]);
                    a.arrows[i] += some;
                    g.arrows[k] -= some;
                }
            }
            return 0.0;
        }
        *mine = (*mine + work).min(1.0);
        if act == BOW {
            a.arrows[i] = (a.arrows[i] + FLETCHED).min(QUIVER);
        }
        a.tool[i] = (a.tool[i] - CARVING).max(0.0);
        WORK_COST
    }

    pub fn is_armed(&self, i: usize) -> bool {
        let a = &self.agents;
        a.spear[i] > 0.0 || a.bow[i] > 0.0 || a.shield[i] > 0.0
    }

    /// Everything goes to the ground. Of two of a kind only the better one is worth keeping.
    pub fn lay_down(&mut self, i: usize) {
        if !self.set.has(WEAPONS) || !self.is_armed(i) {
            return;
        }
        let t = self.tile(i);
        let k = self.arms_on(t).unwrap_or_else(|| {
            let k = self.arms_free.pop().map_or_else(|| self.arms.push(), |k| k as usize);
            self.arms.clear(k);
            self.arms.tile[k] = t as u32;
            self.tiles.arms[t] = k as i32;
            k
        });
        let (a, g) = (&mut self.agents, &mut self.arms);
        g.spear[k] = g.spear[k].max(a.spear[i]);
        g.bow[k] = g.bow[k].max(a.bow[i]);
        g.shield[k] = g.shield[k].max(a.shield[i]);
        g.arrows[k] = (g.arrows[k] + a.arrows[i]).min(2.0 * QUIVER);
        (a.spear[i], a.bow[i], a.shield[i], a.arrows[i]) = (0.0, 0.0, 0.0, 0.0);
        a.worked[i] = true;
    }

    /// Wood dries, warps and rots, in the hand and on the ground, but not under a roof.
    pub fn wear_arms(&mut self) {
        if !self.set.has(WEAPONS) {
            return;
        }
        let worn = |sound: &mut f64| *sound = (*sound - WEATHERS).max(0.0);
        for i in 0..self.agents.len() {
            let a = &mut self.agents;
            [&mut a.spear[i], &mut a.bow[i], &mut a.shield[i]].into_iter().for_each(worn);
        }
        for k in 0..self.arms.len() {
            let t = self.arms.tile[k] as usize;
            if self.tiles.arms[t] != k as i32 {
                continue;
            }
            let roofed = self.sheltered(t);
            let g = &mut self.arms;
            let mut each = [&mut g.spear[k], &mut g.bow[k], &mut g.shield[k]];
            if !roofed {
                each.iter_mut().for_each(|sound| worn(sound));
            }
            if each.iter().all(|sound| **sound <= 0.0) {
                self.tiles.arms[t] = -1;
                self.arms_free.push(k as u32);
            }
        }
    }
}
