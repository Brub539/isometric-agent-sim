//! Ground that people work: what it gains by that, how it wears out, and how it goes wild again.
//! Nothing says how large a field may be. Its soil, the slope and the days of whoever works it do.

use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Someone breaks up the ground of tile t and pulls what else grows there.
    pub fn till(&mut self, t: usize, tool: f64) {
        if self.set.has(STOCKS) && self.may_till(t) {
            let (some, was) = (TILLS * (1.0 + tool), self.is_field(t));
            self.tiles.tilled[t] = (self.tiles.tilled[t] + some).min(1.0);
            self.tiles.grass[t] = (self.tiles.grass[t] - some).max(0.0);
            if self.is_field(t) {
                self.takes_quarter(t, FIELDS_HERE);
                if !was {
                    self.one_more(OF_FIELDS, t);
                }
            }
        }
    }

    /// Loose ground that nobody comes back to sets and grows over. On a slope rain washes it down,
    /// unless a wall holds it.
    pub(super) fn wear_plot(&mut self, t: usize) {
        let tilled = self.tiles.tilled[t];
        if tilled <= 0.0 {
            return;
        }
        let left = tilled * (1.0 - self.weeds_come(t) * self.every(SOIL_EVERY) as f64 / TILLED_LASTS);
        if self.tiles.turned[t] > 0.0 {
            self.tiles.turned[t] = (self.tiles.turned[t] - self.every(SOIL_EVERY) as f64 / TURNED_LASTS).max(0.0);
        }
        self.tiles.tilled[t] = if left < 0.01 { 0.0 } else { left };
        if self.weather[0] <= 0 {
            return;
        }
        let mut down = None;
        self.map.grid.sides(t, |n| {
            if self.map.level[n] < self.map.level[t] && self.tiles.work[n] < 0 {
                down = Some(n);
            }
        });
        if let Some(n) = down.filter(|_| self.tiles.work[t] < 0) {
            let some = self.every(SOIL_EVERY) as f64 * WASHES * tilled * self.tiles.rich[t];
            self.tiles.rich[t] -= some;
            if self.map.kind[n] > FRESH {
                self.tiles.rich[n] = (self.tiles.rich[n] + some).min(1.0);
            }
        }
    }

    /// Takes the nutrients for new growth on tile t: most from under it, and some from each side, as
    /// far as roots go. So plants close together share what there is.
    pub(super) fn draw_nutrients(&mut self, t: usize, need: f64) {
        let mut own = need;
        if need > 0.0 && self.set.has(STOCKS) {
            let (map, rich) = (&self.map, &mut self.tiles.rich);
            map.grid.sides(t, |n| {
                let some = (ROOTS_REACH * need).min(rich[n]);
                rich[n] -= some;
                own -= some;
            });
        }
        self.tiles.rich[t] = (self.tiles.rich[t] - own).max(0.0);
    }
}
