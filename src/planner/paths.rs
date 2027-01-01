//! Finding the way: from hunters, to water, plants and people.

use super::Planner;
use crate::agent::hands::Food;
use crate::constants::*;
use crate::simulation::World;

impl Planner {
    /// Runs from a hunter that is close, unless there is safety in company.
    pub(super) fn beware(&mut self, w: &World, i: usize) -> Option<u8> {
        let (x, y) = (w.agents.x[i], w.agents.y[i]);
        let mut best = (10.0, None);
        for b in 0..w.animals.len() {
            let (ex, ey) = (w.animals.x[b] - x, w.animals.y[b] - y);
            let d2 = ex * ex + ey * ey;
            if w.animals.food[b] > 0.0 && w.animals.kind[b] == HUNTER && d2 < best.0 {
                best = (d2, Some((ex, ey)));
            }
        }
        let (ex, ey) = best.1?;
        if w.safe(i, false) {
            return None;
        }
        Some(self.go(w, i, x - ex, y - ey))
    }

    pub(super) fn sees_water(&self, w: &World, i: usize) -> bool {
        let mut found = false;
        w.each_in_view(w.tile(i), |t| found |= w.tiles.wet[t] || w.tiles.ice[t]);
        found
    }

    /// The tile in view with the most to eat for the way there.
    pub(super) fn best_plant(&self, w: &World, i: usize) -> (f64, Option<usize>) {
        let (x, y) = (w.agents.x[i], w.agents.y[i]);
        let reach = w.sight();
        let mut best = (0.0, None);
        w.each_in_view(w.tile(i), |t| {
            let food = match w.tiles.plant_at[t] {
                f if f >= 0 => {
                    let (f, seed) = (f as usize, w.seed_of(f as usize));
                    let (look, toxin, bitter) = (seed.look, seed.toxin, seed.bitter);
                    Food { look, amount: w.food_on(f), toxin, bitter, dry: 0.0, foul: 0.0 }
                }
                _ if w.tiles.pile_look[t] >= 0 => w.pile_on(t),
                _ => return,
            };
            let (tx, ty) = w.map.grid.centre(t);
            let far = ((tx - x) * (tx - x) + (ty - y) * (ty - y)).sqrt();
            let worth = self.worth(i, &food);
            let score = worth * food.amount / (2.0 + far);
            if far <= reach && worth > 0.2 && food.amount > 0.1 && score > best.0 {
                best = (score, Some(t));
            }
        });
        best
    }

    pub(super) fn seek_water(&mut self, w: &World, i: usize) -> u8 {
        let (x, y) = (w.agents.x[i], w.agents.y[i]);
        let mut best = (f64::MAX, None);
        w.each_in_view(w.tile(i), |t| {
            let (tx, ty) = w.map.grid.centre(t);
            let d2 = (tx - x) * (tx - x) + (ty - y) * (ty - y);
            if (w.tiles.wet[t] || w.tiles.ice[t]) && d2 < best.0 {
                best = (d2, Some(t));
            }
        });
        if self.notes[i].water == Some(w.tile(i)) {
            self.notes[i].water = None; // it has run dry
        }
        match best.1.or(self.notes[i].water) {
            Some(goal) => {
                let (gx, gy) = w.map.grid.centre(goal);
                self.go(w, i, gx, gy)
            }
            None => self.wander(w, i),
        }
    }

    /// Steps towards a point, and after running into something goes round it for a while.
    pub(super) fn go(&mut self, w: &World, i: usize, x: f64, y: f64) -> u8 {
        if w.agents.blocked[i] && self.notes[i].detour == 0 {
            self.notes[i].detour = 14;
        }
        if self.notes[i].detour > 0 {
            self.notes[i].detour -= 1;
            return self.wander(w, i);
        }
        crate::agent::senses::direction(x - w.agents.x[i], y - w.agents.y[i]) as u8
    }

    pub(super) fn wander(&mut self, w: &World, i: usize) -> u8 {
        let (x, y) = (w.agents.x[i] as i32, w.agents.y[i] as i32);
        let open = |way: u8| {
            let (nx, ny) = (x + STEP_X[way as usize], y + STEP_Y[way as usize]);
            w.map.passable(x, y, nx, ny) && w.map.kind[ny as usize * w.set.w + nx as usize] > FRESH
        };
        let mut way = self.notes[i].way;
        for _ in 0..8 {
            if open(way) && !w.agents.blocked[i] && self.rng.unit() > 0.02 {
                break;
            }
            way = 1 + self.rng.below(8) as u8;
            if open(way) {
                break;
            }
        }
        self.notes[i].way = way;
        way
    }
}
