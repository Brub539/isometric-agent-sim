//! Hay: grass that people cut in summer, and the straw of their fields, kept in a stack where their animals stand. It
//! feeds them when nothing grows. A stack that no fence is around feeds whatever comes by.

use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Where i's family has its stack: in the middle of its pen, or without one beside its home.
    pub(crate) fn hay_place(&self, i: usize) -> Option<usize> {
        if let Some(p) = self.pen_of(i).filter(|&p| self.pen_stands(p) >= 1.0) {
            return Some(self.in_pen(p));
        }
        let home = usize::try_from(self.agents.home[i]).ok()?;
        let most = |n: &usize| self.tiles.hay[*n];
        let (x, y) = self.map.grid.place(home);
        let near = (-3..=3).flat_map(|dy| (-3..=3).map(move |dx| (x + dx, y + dy))).filter_map(|(x, y)| self.map.grid.tile(x, y));
        near.filter(|&n| self.tiles.hay[n] > 0.0 && self.pen_around(n).is_none()).max_by(|a, b| most(a).total_cmp(&most(b)).then(b.cmp(a))).or_else(|| Some(self.beside_home(home)))
    }

    /// Is there anything to cut or to rake up on t? Not in a pen, where the animals do it themselves.
    fn is_meadow(&self, t: usize) -> bool {
        let ripe = self.tiles.grass[t] >= WORTH_MOWING && self.map.kind[t] == GRASS || self.tiles.hay[t] >= WORTH_RAKING;
        ripe && self.tiles.home[t] < 0 && self.tiles.work[t] < 0 && !self.tiles.wet[t] && self.pen_around(t).is_none()
    }

    /// The nearest such ground to where the stack is.
    pub(crate) fn meadow_near(&self, stack: usize, i: usize) -> Option<usize> {
        let here = self.tile(i);
        if here != stack && self.is_meadow(here) {
            return Some(here);
        }
        self.nearest_around(stack, MOWS_WITHIN, |n| n != stack && self.is_meadow(n))
    }

    /// Cuts some of the grass underfoot, or rakes up what lies there, and takes it into the arms. Returns the energy it took.
    pub(crate) fn mow(&mut self, i: usize) -> f64 {
        let t = self.tile(i);
        let room = HAY_LOAD * self.agents.mass[i] - self.agents.hay[i];
        if !self.circle.on || room <= 0.0 {
            return 0.0;
        }
        self.agents.worked[i] = true;
        if self.tiles.hay[t] > 0.0 {
            let some = self.tiles.hay[t].min(room).min(RAKES);
            self.tiles.hay[t] -= some;
            self.agents.hay[i] += some;
            return WORK_COST;
        }
        let cut = (self.tiles.grass[t] - STUBBLE).clamp(0.0, MOWS).min(room / HAY_ON);
        self.tiles.grass[t] -= cut;
        self.agents.hay[i] += cut * HAY_ON;
        // What was in the grass goes where the animals eat it.
        self.tiles.rich[t] = (self.tiles.rich[t] - cut * HAY_ON / GRASS_NUTRIENT).max(0.0);
        WORK_COST
    }

    /// Puts all of it down where i stands.
    pub(crate) fn stack_hay(&mut self, i: usize) -> f64 {
        let t = self.tile(i);
        self.tiles.hay[t] = (self.tiles.hay[t] + std::mem::take(&mut self.agents.hay[i])).min(STACK_HOLDS);
        WORK_COST
    }

    /// Straw stays behind where somebody cuts grain.
    pub(super) fn leave_straw(&mut self, t: usize, grain: f64) {
        if self.circle.on && grain > 0.0 {
            self.tiles.hay[t] = (self.tiles.hay[t] + STRAW * grain * PLANT_ENERGY).min(STACK_HOLDS);
        }
    }

    pub(super) fn rot_hay(&mut self, t: usize) {
        if self.tiles.hay[t] > 0.0 {
            // A thin layer on wet ground goes faster than a stack.
            self.tiles.hay[t] = (self.tiles.hay[t] * (1.0 - HAY_ROTS * self.every(SOIL_EVERY) as f64) - 0.0002 * self.every(SOIL_EVERY) as f64).max(0.0);
        }
    }

    /// An animal eats hay where the grass is short.
    pub(super) fn eat_hay(&mut self, a: usize) {
        let t = self.animal_tile(a);
        if self.tiles.hay[t] <= 0.0 || self.animals.food[a] >= ANIMAL_BIRTH || self.tiles.grass[t] >= GRAZED_DOWN {
            return;
        }
        let bite = (GRAZING * self.grown(a)).min(self.tiles.hay[t]);
        self.tiles.hay[t] -= bite;
        self.animals.food[a] += bite;
        self.animals.waste[a] += bite / GRASS_NUTRIENT;
        // Whoever brings it is no longer somebody to run from.
        if self.nearest_person_to(a, USED_TO, false).is_some() {
            self.calm_by(a, HAY_CALMS);
        }
    }
}
