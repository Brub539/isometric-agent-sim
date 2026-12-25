//! Homes, stores, gardens and children.

use super::{Planner, GARDENING, HOMEMAKING, SCARCE};
use crate::constants::*;
use crate::simulation::World;
use crate::world::sunlight::brightness;

/// C below comfort that send one home for the night.
const HARSH: f64 = 8.0;
/// Tiles from which it still goes home.
const NEAR_HOME: f64 = 12.0;
/// Biomass that is enough for a winter.
const LARDER: f64 = 10.0;

impl Planner {
    /// Builds where there is wood, and water in sight but not at the door. Fills the store when
    /// full, and is home at night, in the cold and when hungry with food at home.
    pub(super) fn keep_house(&mut self, w: &World, i: usize, t: usize, full: f64) -> Option<u8> {
        let a = &w.agents;
        if !self.knows(HOMEMAKING) || a.age[i] < ADULT / 2 {
            return None;
        }
        let cold = w.air(t, w.light()) < w.critical(i) - HARSH;
        let harsh = cold && brightness(w.tick) < 0.2 || w.weather[0] > 0;
        let home = usize::try_from(a.home[i]).ok().filter(|&h| w.roof(h) > 0.0);
        let Some(home) = home else {
            let mut cave = (50.0, None);
            w.each_in_view(t, |u| {
                let (x, y) = w.map.grid.centre(u);
                let d2 = (x - a.x[i]).powi(2) + (y - a.y[i]).powi(2);
                if w.map.cave[u] && d2 < cave.0 && w.can_build(i, u) {
                    cave = (d2, Some((u, x, y)));
                }
            });
            if let Some((u, x, y)) = cave.1.filter(|_| full > 0.6 && a.age[i] >= ADULT) {
                return Some(if u == t { BUILD } else { self.go(w, i, x, y) });
            }
            let spot = w.map.wood_at(t) && !w.drinks_from(i, t).is_some() && self.sees_water(w, i);
            return (full > 0.6 && a.age[i] >= ADULT && spot && w.can_build(i, t)).then_some(BUILD);
        };
        let (x, y) = w.map.grid.centre(home);
        let far = ((x - a.x[i]).powi(2) + (y - a.y[i]).powi(2)).sqrt();
        if t == home {
            let spare = a.held[i] > 0.0 && full > 0.7 && w.may_store(i, t);
            let weak = w.roof(t) < 0.9 * HOUSE && full > 0.5 && w.can_build(i, t);
            let stay = harsh && full > 0.3;
            return if spare {
                Some(LAY_BY)
            } else if weak {
                Some(BUILD)
            } else {
                stay.then_some(REST)
            };
        }
        let laden = a.held[i] > 0.6 * HANDS * a.mass[i] && full > 0.7;
        let mend = w.roof(home) < 1.5 && full > 0.6;
        let supper = full < 0.5 && w.tiles.pile[home] > 0.2;
        let worth_it = far < NEAR_HOME && (harsh && full > 0.3 || laden || mend || supper);
        worth_it.then(|| self.go(w, i, x, y))
    }

    /// Gathers for the winter while there is plenty.
    pub(super) fn lay_by(&mut self, w: &World, i: usize, full: f64) -> Option<u8> {
        let a = &w.agents;
        let home = usize::try_from(a.home[i]).ok().filter(|&h| w.roof(h) > 0.0)?;
        let (x, y) = w.map.grid.centre(home);
        let near = (x - a.x[i]).powi(2) + (y - a.y[i]).powi(2) < 200.0;
        let of_year = (w.tick % YEAR) as f64 / YEAR as f64;
        let season = (0.25..0.6).contains(&of_year) && brightness(w.tick) > 0.2;
        if !self.knows(HOMEMAKING) || !near || !season || full < 0.6 || w.tiles.pile[home] > LARDER
        {
            return None;
        }
        let (score, goal) = self.best_plant(w, i);
        let (gx, gy) = w.map.grid.centre(goal.filter(|_| score > SCARCE)?);
        Some(self.go(w, i, gx, gy))
    }

    pub(super) fn hungry_child(&self, w: &World, i: usize, limit: f64) -> Option<usize> {
        let a = &w.agents;
        let mut best = (25.0, None);
        w.each_near(i, 5.0, |j| {
            let mine = a.mother[j] == a.uid[i] || a.father[j] == a.uid[i];
            let needy = a.age[j] < ADULT && a.energy[j] + a.broth[j] < limit.min(0.7) * a.cap[j];
            if mine && needy && w.apart2(i, j) < best.0 {
                best = (w.apart2(i, j), Some(j));
            }
        });
        best.1
    }

    pub(super) fn tends_garden(&self, w: &World, i: usize, t: usize) -> bool {
        let f = w.tiles.plant_at[t];
        let grows = f >= 0
            && w.plants.biomass[f as usize] < 0.6 * (1.0 + w.plants.care[f as usize])
            && w.tiles.rich[t] > 0.4;
        let food = w.within_reach(i, t).map(|(_, food)| food);
        let good = food.is_none_or(|food| food.look != MEAT && self.worth(i, &food) > 0.2);
        let useful =
            self.knows(GARDENING) && w.growing_warmth(t) > 0.15 && good && (f < 0 || grows);
        useful && w.possible(i)[FARM as usize]
    }
}
