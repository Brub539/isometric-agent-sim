//! An island to look at sizes on: nobody lives there, and one of everything stands on level ground beside a stream,
//! fitted in by the same rules as anywhere. Only the page asks for it.

use super::squares::Plot;
use crate::constants::*;
use crate::simulation::World;

/// The island, and the tile that columns and rows below are counted from: a clearing of about 22 by 22.
pub const BOARD: (u64, i32, i32) = (143, 23, 27);
const WIDE: i32 = 27;
const HIGH: i32 = 33;
/// The fence around the village: its first and last column and row.
const FENCE: [i32; 4] = [3, 21, 7, 25];

/// What is laid out, about where, and how far it may be moved from there. What comes first has the choice.
const LAID: [(usize, i32, i32, i32); 34] = [
    (6, 12, 16, 1),
    (17, 12, 21, 2),
    (A_HOUSE, 8, 14, 3),
    (A_HOUSE, 8, 18, 3),
    (A_HOUSE, 12, 12, 3),
    (A_HOUSE, 15, 12, 3),
    (A_HOUSE, 16, 16, 3),
    (A_HOUSE, 9, 11, 4),
    (7, 6, 10, 3),
    (8, 17, 20, 3),
    (10, 18, 23, 3),
    (9, 20, 23, 3),
    (12, 6, 23, 3),
    (14, 10, 19, 3),
    (13, 7, 21, 4),
    (11, 18, 9, 3),
    (A_HUT, 5, 14, 3),
    (A_HUT, 5, 17, 3),
    (A_HUT, 19, 14, 3),
    (A_HUT, 19, 17, 3),
    (A_WINDBREAK, 12, 10, 3),
    (15, 24, 14, 3),
    (A_FIELD, 23, 18, 4),
    (A_FIELD, 23, 21, 4),
    (A_FIELD, 6, 27, 4),
    (A_FIELD, 10, 27, 4),
    (A_FIELD, 14, 27, 4),
    (16, 13, 2, 4),
    (18, 24, 9, 4),
    (18, 24, 7, 4),
    (A_TOWER, FENCE[0], FENCE[2], 0),
    (A_TOWER, FENCE[1], FENCE[2], 0),
    (A_TOWER, FENCE[0], FENCE[3], 0),
    (A_TOWER, FENCE[1], FENCE[3], 0),
];

impl World {
    /// Makes this island a board and lays everything out with these sizes. Answers for each thing: what it is, x and y of its
    /// corner, squares along x and y, and the way of its door. Where there is no room all but the first are -1.
    pub fn lay_out(&mut self, sizes: [[u8; 2]; BUILDINGS]) -> Vec<f32> {
        self.sizes = sizes;
        self.on_plan = false; // everything side by side, as large as it is
        let (_, x0, y0) = BOARD;
        let at = |world: &World, column: i32, row: i32| world.map.grid.tile(x0 + column, y0 + row).unwrap();
        let level = self.map.level[at(self, 12, 14)];
        for row in 0..HIGH {
            for column in 0..WIDE {
                let t = at(self, column, row);
                if self.map.kind[t] <= FRESH {
                    continue;
                }
                (self.map.level[t], self.map.mines[t]) = (level, 0);
                // The trees by the stream stay, but for a gap at the village.
                if column < 23 || (5..26).contains(&row) {
                    self.set_trees(t, 0.0);
                }
                if self.tiles.plant_at[t] >= 0 {
                    self.uproot(self.tiles.plant_at[t] as usize);
                }
            }
        }
        for a in 0..self.animals.len() {
            self.animals.food[a] = 0.0; // none stands in the way of a look
        }
        let fence = |column: i32, row: i32| {
            let [left, right, top, bottom] = FENCE;
            let (across, down) = ((left..=right).contains(&column), (top..=bottom).contains(&row));
            across && down && (column == left || column == right || row == top || row == bottom)
        };
        let gates = [(12, FENCE[2]), (12, FENCE[3]), (FENCE[1], 18), (FENCE[0], 16)];
        let mut told = vec![];
        for row in 0..HIGH {
            for column in 0..WIDE {
                let corner = [FENCE[0], FENCE[1]].contains(&column) && [FENCE[2], FENCE[3]].contains(&row);
                if fence(column, row) && !corner {
                    let gate = gates.contains(&(column, row));
                    self.pile_up(at(self, column, row), if gate { 3.0 } else { 1.0 }, 0.0, gate, None);
                    told.extend([A_WALL as i32, x0 + column, y0 + row, 1, 1, 0].map(|v| v as f32));
                }
            }
        }
        for (what, column, row, within) in LAID {
            let plot = self.best_plot(what, at(self, column, row), within, None);
            let plot = plot.filter(|&plot| self.put_up(what, plot).is_ok());
            let lies = plot.map_or([-1; 5], |p| [p.x, p.y, p.wide, p.deep, p.way as i32]);
            told.push(what as f32);
            told.extend(lies.map(|v| v as f32));
        }
        self.gather_round();
        told
    }

    /// Puts whoever is there before the doors and around the fire, to show how large things are.
    fn gather_round(&mut self) {
        let grid = self.map.grid;
        let fires = (0..self.sites.len()).filter(|&s| self.sites.what[s] == 6).map(|s| self.plot_of_site(s));
        let doors = (0..self.homes.len()).filter(|&h| self.homes.strength[h] > 0.0).map(|h| self.plot_of(h));
        let around = |p: Plot| Plot { x: p.x - 1, y: p.y - 1, wide: p.wide + 2, deep: p.deep + 2, ..p };
        let fires = fires.flat_map(move |p| around(p).squares().filter(move |&s| !p.covers(s)).step_by(2));
        let places: Vec<(i32, i32)> = fires.chain(doors.flat_map(|p| p.front().take(1))).collect();
        let grown = (0..self.agents.len()).filter(|&i| self.agents.energy[i] > 0.0 && self.agents.age[i] >= ADULT);
        let mut free = places.into_iter().filter(|&(x, y)| {
            grid.tile(x, y).is_some_and(|t| self.tiles.home[t] < 0 && self.tiles.work[t] < 0)
        });
        let put: Vec<(usize, (i32, i32))> = grown.map_while(|i| Some((i, free.next()?))).collect();
        for (i, (x, y)) in put {
            (self.agents.x[i], self.agents.y[i]) = (x as f64 + 0.5, y as f64 + 0.5);
            self.agents.asleep[i] = 0;
        }
    }
}
