//! Deep water. In the shallows one wades. From the second tile off the shore on one swims, and nobody can do
//! that for long: a healthy grown person with free hands gets about as far as across ten tiles of water, and
//! less with a load, in the cold, tired or wounded. Whoever is not ashore by then goes under.

use crate::constants::*;
use crate::simulation::World;
use crate::world::passage::Who;
use crate::world::terrain::Land;

/// What a step costs more, in tiles of level grass, because it leads through deep water. None if it leads further
/// out than anybody can swim and get back; the way back is always open.
pub fn dares(land: &Land, from: usize, to: usize) -> Option<f64> {
    if !land.drowns {
        return Some(0.0);
    }
    // Ice that holds is ground like any other.
    let deep = |t: usize| if land.is_firm(t) { 0 } else { land.deep[t] };
    let (a, b) = (deep(from), deep(to));
    if b > SWUM_FROM_SHORE && b >= a {
        return None;
    }
    if a.max(b) < DEEP || land.floored(to) {
        return Some(0.0);
    }
    // Against the current it takes longer, and with it less.
    let ((x, y), (nx, ny)) = (land.grid.place(from), land.grid.place(to));
    let push = land.carries(from);
    let along = push.0 * (nx - x) as f64 + push.1 * (ny - y) as f64;
    let pace = BASE_SPEED * SPEED[FRESH as usize];
    Some(DEEP_DETOUR * pace / (pace + along))
}

impl World {
    /// Has i no ground under its feet on tile t?
    pub fn is_deep(&self, t: usize) -> bool {
        self.map.drowns && self.map.deep[t] >= DEEP && self.swims(t)
    }

    /// How many times faster than usual the strength of i goes that keeps it afloat.
    fn hard_to_swim(&self, i: usize, t: usize) -> f64 {
        let a = &self.agents;
        let cold = (self.critical(i) - self.feels(i, t, self.light())).max(0.0) / COLD_WATER;
        let load = 2.0 * a.load[i] + a.held[i] / HANDS + a.pail[i];
        let small = (1.0 - a.mass[i]).max(0.0);
        1.0 + load + cold + small + self.weary(i) + a.hurt[i]
    }

    /// Whoever has used up half of its strength in deep water makes for the nearest shore, whatever it had in
    /// mind: a body does that by itself. Past the middle that is the far one. The step towards it.
    pub(crate) fn makes_for_the_shore(&self, i: usize, t: usize) -> Option<u8> {
        if self.agents.boat[i] >= 0 || !self.is_deep(t) || self.agents.spent[i] < HALF_SPENT || self.agents.asleep[i] > 0 {
            return None;
        }
        let (x, y) = self.map.grid.place(t);
        let there = |a: &usize| {
            let n = self.map.grid.tile(x + STEP_X[*a], y + STEP_Y[*a])?;
            // Not against the current, if there is another way.
            let push = self.map.carries(n);
            let push = push.0 * DX[*a] + push.1 * DY[*a];
            let far = self.map.deep[n] as i32 + if push < 0.0 { 1 } else { 0 };
            self.passes(t, n, Who::Person(i)).then_some((far, a % 2 == 0, *a as u8))
        };
        (1..AROUND).filter_map(|a| there(&a)).min().map(|(.., a)| a)
    }

    /// One tick in or out of deep water. Returns the energy it took.
    pub(crate) fn stay_afloat(&mut self, i: usize, t: usize) -> f64 {
        if !self.map.drowns {
            return 0.0;
        }
        if !self.is_deep(t) {
            self.agents.spent[i] = (self.agents.spent[i] - 1.0 / BREATHER).max(0.0);
            return 0.0;
        }
        self.agents.spent[i] = (self.agents.spent[i] + self.hard_to_swim(i, t) / AFLOAT).min(1.0);
        if self.agents.spent[i] >= 1.0 {
            self.agents.hurt[i] += GOES_UNDER;
        }
        SWIM_COST * self.agents.mass[i]
    }
}
