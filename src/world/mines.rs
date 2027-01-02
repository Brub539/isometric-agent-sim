//! Boulders and veins of iron: where they lie, what is broken out of them, and what fire and a sharp
//! tool make of it.

use super::terrain::Land;
use crate::constants::*;
use crate::rng::Rng;
use crate::simulation::World;

/// What can be broken out of the rock on a tile.
pub const NONE: u8 = 0;
pub const BOULDERS: u8 = 1;
pub const IRON: u8 = 2;
pub const SALT: u8 = 3;

/// What one can win a load of.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ware {
    Wood,
    Stone,
    Ore,
    Earth,
    /// Out of a pit. It is light, and nothing is built of it.
    Coal,
    /// Coal, salt, clay, gold or gems from below: see `agents.lode`.
    Lode,
}

impl Land {
    /// Strews boulders and veins of iron over the land, iron higher up.
    pub fn strew_mines(&mut self, rng: &mut Rng) {
        self.mines = vec![NONE; self.kind.len()];
        let dry: Vec<usize> = (0..self.kind.len()).filter(|&t| self.kind[t] > FRESH).collect();
        if dry.is_empty() {
            return;
        }
        for (what, each) in [(IRON, VEIN_EACH), (BOULDERS, QUARRY_EACH)] {
            for _ in 0..dry.len().div_ceil(each) {
                let mut spots = [0; 3].map(|_| dry[rng.below(dry.len())]);
                spots.sort_by_key(|&t| self.level[t]);
                let t = spots[if what == IRON { 2 } else { rng.below(3) }];
                for _ in 0..VEIN_SPREAD {
                    let (x, y) = self.grid.place(t);
                    let (dx, dy) = (rng.below(3) as i32 - 1, rng.below(3) as i32 - 1);
                    let Some(n) = self.grid.tile(x + dx, y + dy) else { continue };
                    if self.kind[n] > FRESH && self.mines[n] == NONE {
                        self.mines[n] = what;
                    }
                }
            }
        }
        self.quarry = self.next_mine(BOULDERS, KNOWS_MINES);
        self.vein = self.next_mine(IRON, KNOWS_MINES);
    }

    /// For each tile the nearest one, on foot, where this can be won, or -1 if that is too far to know of.
    pub(super) fn next_mine(&self, what: u8, known: i32) -> Vec<i32> {
        let mut next = vec![-1; self.kind.len()];
        let mut edge: Vec<usize> = (0..next.len()).filter(|&t| self.mines[t] == what).collect();
        edge.iter().for_each(|&t| next[t] = t as i32);
        for _ in 0..known {
            let mut then = vec![];
            for &t in &edge {
                let (x, y) = self.grid.place(t);
                for a in 1..AROUND {
                    let (nx, ny) = (x + STEP_X[a], y + STEP_Y[a]);
                    let Some(n) = self.grid.tile(nx, ny) else { continue };
                    if next[n] < 0 && self.kind[n] > FRESH && self.passable(nx, ny, x, y) {
                        next[n] = next[t];
                        then.push(n);
                    }
                }
            }
            edge = then;
        }
        next
    }
}

impl World {
    /// What i would win a load of on tile t: ore, stone or wood. Ore takes a sharp tool.
    /// A heap that lies there comes first, and whoever is after one ware leaves the others.
    pub fn ware_at(&self, i: usize, t: usize) -> Option<Ware> {
        let seeks = match self.agents.seeks[i] {
            1 => Some(Ware::Wood),
            2 => Some(Ware::Stone),
            3 => Some(Ware::Ore),
            5 => Some(Ware::Earth),
            7 => Some(Ware::Coal),
            _ => None,
        };
        let wants = |ware: Ware| seeks.is_none_or(|s| s == ware) && self.ware_of(i).is_none_or(|w| w == ware);
        if self.lies_a_heap(t) && self.may_use_heap(i, t) {
            let all = [Ware::Ore, Ware::Stone, Ware::Wood, Ware::Earth, Ware::Coal];
            if let Some(&ware) = all.iter().find(|&&w| wants(w) && self.heap_of(w, t) > 0.0) {
                return Some(ware);
            }
        }
        let grows = |ware: Ware| match ware {
            Ware::Wood => self.map.wood_at(t) || self.loose_wood(t).is_some(),
            Ware::Stone => self.map.mines[t] == BOULDERS || self.map.kind[t] == ROCK,
            Ware::Ore => self.map.mines[t] == IRON && self.agents.tool[i] >= PICK,
            Ware::Earth | Ware::Lode => false,
            Ware::Coal => self.coal_in(i, t) > 0.0,
        };
        if let Some(ware) = seeks {
            return grows(ware).then_some(ware);
        }
        match self.map.mines[t] {
            IRON if self.agents.tool[i] >= PICK => Some(Ware::Ore),
            BOULDERS => Some(Ware::Stone),
            _ if self.map.wood_at(t) => Some(Ware::Wood),
            _ if self.map.kind[t] == ROCK => Some(Ware::Stone),
            _ => None,
        }
    }

    /// What i carries, if anything.
    pub fn ware_of(&self, i: usize) -> Option<Ware> {
        let a = &self.agents;
        (a.load[i] > 0.0).then_some(match (a.rock[i], a.ore[i]) {
            (false, _) if a.coal[i] => Ware::Coal,
            (false, _) => Ware::Wood,
            _ if a.earth[i] => Ware::Earth,
            _ if a.lode[i] > 0 && !World::is_metal(a.lode[i]) => Ware::Lode,
            (_, false) => Ware::Stone,
            _ => Ware::Ore,
        })
    }

    /// How much sharper than bare hands the tool of i is: iron does more than stone.
    pub fn edge(&self, i: usize) -> f64 {
        self.agents.tool[i] * (1.0 + IRON_EDGE * self.agents.iron[i])
    }

    /// Work blunts a tool, and iron much less than stone.
    pub fn blunt(&mut self, i: usize, by: f64) {
        let by = if self.set.has(NATURE) { by * between(WEARS, self.agents.careful[i]) } else { by };
        let a = &mut self.agents;
        a.tool[i] = (a.tool[i] - by * (1.0 - (IRON_LASTS * a.iron[i]).min(0.95))).max(0.0);
        if a.tool[i] <= 0.0 {
            a.iron[i] = 0.0;
        }
    }

    /// The burning fire within arm's reach of tile t, if there is one.
    pub fn forge(&self, t: usize) -> Option<usize> {
        let mut best = Some(t).filter(|&t| self.tiles.fire[t] > 0);
        self.map.grid.sides(t, |n| {
            if best.is_none() && self.tiles.fire[n] > 0 && !self.walled(t, n) {
                best = Some(n);
            }
        });
        best
    }

    /// Has i a rough stone and something to cut it with?
    pub fn can_dress(&self, i: usize) -> bool {
        let a = &self.agents;
        self.ware_of(i) == Some(Ware::Stone)
            && a.load[i] >= 1.0
            && a.cut[i] < 1.0
            && a.tool[i] >= CARVES
    }

    /// Cuts a rough stone into blocks that fit.
    pub fn dress(&mut self, i: usize) -> f64 {
        let pace = (0.5 + 0.5 * self.edge(i)) * self.pace_at(i, STONEWORK);
        self.practise(i, STONEWORK);
        self.agents.cut[i] = (self.agents.cut[i] + pace / DRESSING + 1e-9).min(1.0);
        self.blunt(i, CARVING / 2.0);
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// Has i a load of ore, and a fire to smelt it in?
    pub fn can_smelt(&self, i: usize, t: usize) -> bool {
        let hot = || self.hot_smithy(i, t).is_some() || !self.is_smithy(t) && !self.needs_smithy(i) && self.forge(t).is_some();
        self.ware_of(i) == Some(Ware::Ore) && self.agents.load[i] >= 1.0 && hot()
    }

    /// Does i carry iron from a mine? No open fire is hot enough for that.
    pub fn needs_smithy(&self, i: usize) -> bool {
        self.smithy_only && self.agents.lode[i] == IRONSTONE && self.agents.load[i] > 0.0
    }

    /// Smelts the ore. What comes out becomes the edge of its tool, or points for arrows if it has that.
    pub fn smelt(&mut self, i: usize, t: usize) -> f64 {
        if let Some(h) = self.hot_smithy(i, t) {
            return self.smelt_hot(i, h);
        }
        let Some(fire) = self.forge(t).filter(|_| !self.needs_smithy(i)) else { return 0.0 };
        self.tiles.fire[fire] = (self.tiles.fire[fire] - SMELT_BURNS).max(1);
        let pace = self.pace_at(i, IRONWORK);
        self.practise(i, IRONWORK);
        // Who has done it often gets more iron out of a load.
        let good = POOR_IRON + (1.0 - POOR_IRON) * self.knack(i, IRONWORK);
        // An open fire is not hot enough to do it well.
        let good = if self.has_cores { good * self.facts[OPEN_FIRE_IRON] } else { good };
        let a = &mut self.agents;
        a.cut[i] += pace / SMELTING + 1e-9;
        a.worked[i] = true;
        if a.cut[i] >= 1.0 {
            // Ore from deep down makes a better edge than what lies in the grass, and copper a softer one.
            let deep = self.agents.lode[i] > 0;
            let copper = self.kettles && self.agents.lode[i] == COPPER && self.make_kettles(i);
            let best = if copper { 0.0 } else { self.best_edge(i, fire) };
            let a = &mut self.agents;
            (a.load[i], a.cut[i], a.ore[i], a.lode[i], a.load_whose[i]) = (0.0, 0.0, false, 0, 0);
            if copper {
                // All of it went into the kettles.
            } else if a.iron[i] < best || a.tool[i] < 0.5 {
                (a.tool[i], a.iron[i]) = (1.0, a.iron[i].max((a.iron[i].max(0.0) + best * if deep { good.max(PURE) } else { good }).min(best)));
            } else {
                self.add_points(i, FORGED * good, true);
            }
            if deep && !copper {
                self.share_blades(i, best);
            }
            self.agents.forged_at[i] = self.tick;
            self.note(super::Kind::Forged, self.agents.uid[i], -1, t);
        }
        WORK_COST
    }

    /// A load from deep down is more metal than one tool takes. The rest goes round the home, then the village.
    pub(super) fn share_blades(&mut self, i: usize, edge: f64) {
        let village = self.village_of(i);
        let a = &self.agents;
        let mut near: Vec<(bool, i64, usize)> = (0..a.len())
            .filter(|&j| j != i && a.energy[j] > 0.0 && a.age[j] >= ADULT && a.below[j] < 0)
            .filter(|&j| a.iron[j] + 0.1 < edge && self.apart2(i, j) < BLADES_REACH * BLADES_REACH)
            .filter_map(|j| {
                let home = a.home[i] >= 0 && a.home[j] == a.home[i];
                let ours = home || village.is_some() && self.village_of(j) == village;
                ours.then_some((!home, (self.apart2(i, j) * 100.0) as i64, j))
            })
            .collect();
        near.sort_unstable();
        for (_, _, j) in near.into_iter().take(BLADES) {
            (self.agents.tool[j], self.agents.iron[j]) = (1.0, edge);
        }
    }

    /// Points for arrows, of iron or of stone.
    pub fn add_points(&mut self, i: usize, some: f64, iron: bool) {
        let a = &mut self.agents;
        let had = a.points[i] + a.arrows[i];
        a.points[i] = (a.points[i] + some).min(QUIVER);
        a.tips[i] = (a.tips[i] * had + if iron { some } else { 0.0 }) / (had + some);
    }

    /// Can i make a barrel here: at home, out of the wood on its shoulder?
    pub fn can_cooper(&self, i: usize, t: usize) -> bool {
        let home = self.home_on(t).filter(|&h| self.belongs(i, h));
        // A hall takes none but those that a room of it is waiting for.
        let takes = |h: usize| self.homes.what[h] == 0 || self.pays_for_steps() && self.lacks_barrels(h) > 0.0;
        self.agents.tool[i] >= CARVES
            && self.ware_of(i) == Some(Ware::Wood)
            && home
                .is_some_and(|h| takes(h) && self.homes.barrels[h] < BARRELS && self.homes.strength[h] >= HUT)
    }

    pub fn cooper(&mut self, i: usize, t: usize) -> f64 {
        let Some(h) = self.home_on(t) else { return 0.0 };
        let some = (0.5 + 0.5 * self.edge(i)) * self.pace_at(i, WOODWORK) / COOPERING;
        // A beginner spoils some of the staves.
        let good = 1.0 - WASTES * (1.0 - self.knack(i, WOODWORK));
        if self.use_wood(i, some.min(self.agents.load[i])) {
            self.practise(i, WOODWORK);
            self.homes.barrels[h] = (self.homes.barrels[h] + good * some).min(BARRELS);
            self.blunt(i, CARVING / 2.0);
            self.agents.worked[i] = true;
        }
        WORK_COST
    }

    /// The share of the food on tile t that lies in barrels.
    pub fn in_barrels(&self, t: usize) -> f64 {
        let whole = self.home_on(t).map_or(0.0, |h| self.homes.barrels[h].floor());
        if whole <= 0.0 || self.tiles.pile[t] <= 0.0 {
            return 0.0;
        }
        (whole * BARREL / self.tiles.pile[t]).min(1.0)
    }

    /// Feet tread the ground bare. What was sown and tended they go around.
    pub(crate) fn tread(&mut self, i: usize, t: usize) {
        let f = self.tiles.plant_at[t];
        if f >= 0 && self.plants.care[f as usize] > CARE {
            return;
        }
        let by = STEP_WEARS * self.agents.mass[i];
        self.tiles.worn[t] += by * (1.0 - self.tiles.worn[t]);
        if f >= 0 && self.tiles.worn[t] > TROD && self.rng.unit() < by {
            self.uproot(f as usize);
        }
    }

    pub(super) fn grow_over(&mut self, t: usize, ticks: f64) {
        self.tiles.worn[t] *= 1.0 - ticks / GROWS_OVER;
    }
}
