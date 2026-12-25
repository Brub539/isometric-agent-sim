//! Trees and reeds: how much wood stands on a tile, what cutting takes, and how it comes back. A
//! wood is a tile with enough of them, whoever planted it.

use crate::constants::*;
use crate::simulation::World;

impl World {
    /// What covers tile t where the climate allows this ground: trees stay where they stand and
    /// don't come up in a day.
    pub(super) fn stands(&mut self, t: usize, ground: u8) -> u8 {
        self.map.woodland[t] = ground == FOREST;
        match ground {
            FOREST | GRASS if self.tiles.trees[t] >= A_WOOD => FOREST,
            FOREST | GRASS => GRASS,
            MARSH => MARSH,
            _ => {
                self.set_trees(t, 0.0);
                ground
            }
        }
    }

    /// There is so much wood on tile t from now on. Ways, and where to look for wood, follow.
    pub fn set_trees(&mut self, t: usize, trees: f64) {
        let before = std::mem::replace(&mut self.tiles.trees[t], trees);
        if !self.set.has(STOCKS) || before == trees {
            return;
        }
        let woody = trees >= TWIGS;
        if woody != self.map.woody[t] {
            self.map.wood_changed(t, woody);
        }
        let kind = match self.map.kind[t] {
            GRASS if trees >= A_WOOD => FOREST,
            FOREST if trees < CLEARED => GRASS,
            same => same,
        };
        if kind != self.map.kind[t] {
            self.map.kind[t] = kind;
            self.soften_ways(t);
            self.mark(t);
        }
    }

    /// Somebody on tile t uses so many loads of wood, from there or from the thickest beside it.
    pub fn fell(&mut self, t: usize, loads: f64) {
        if !self.set.has(STOCKS) {
            return;
        }
        let (x, y) = self.map.grid.place(t);
        let some = loads / LOADS_EACH;
        let mut at = t;
        if self.tiles.trees[t] < TWIGS + some {
            for a in 1..AROUND {
                let there = self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]);
                if let Some(n) = there.filter(|&n| self.tiles.trees[n] > self.tiles.trees[at]) {
                    at = n;
                }
            }
        }
        self.set_trees(at, (self.tiles.trees[at] - some).max(0.0));
    }

    /// Trees grow where there is warmth and water, by themselves only where the climate makes woods.
    /// Where it is too dry for as many, some die.
    pub(super) fn grow_trees(&mut self, t: usize) {
        let kind = self.map.kind[t];
        let (reeds, wild) = (kind == MARSH, self.map.woodland[t] || kind == MARSH);
        let trees = self.tiles.trees[t];
        if trees <= 0.0 && !wild || trees >= 1.0 && wild {
            return;
        }
        let taken = self.tiles.home[t] >= 0 || self.tiles.tilled[t] > WORKED;
        let least = if wild && !taken { SEED_TREES } else { 0.0 };
        let g = trees.max(least);
        let most = if wild { 1.0 } else { (self.tiles.moist[t] / TREES_WANT).min(1.0) };
        let pace = if reeds { REEDS_GROW } else { TREES_GROW };
        let more = pace * SOIL_EVERY as f64 * self.growing_warmth(t) * g * (1.0 - g / most);
        self.set_trees(t, (g + more).clamp(0.0, 1.0));
    }

    /// Could a tree be planted here?
    fn takes_tree(&self, t: usize) -> bool {
        self.vacant(t) && self.map.kind[t] != MARSH && self.tiles.trees[t] < YOUNG_FROM
    }

    fn is_young(&self, t: usize) -> bool {
        self.map.kind[t] != MARSH && (YOUNG_FROM..A_WOOD).contains(&self.tiles.trees[t])
    }

    fn has_shoots(&self, t: usize) -> bool {
        let (x, y) = self.map.grid.place(t);
        (0..AROUND).any(|a| {
            let there = self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]);
            there.is_some_and(|n| self.map.kind[n] != MARSH && self.tiles.trees[n] >= A_WOOD)
        })
    }

    /// Can i plant the shoot it carries here, or tend a young tree, or take a shoot?
    pub fn can_grove(&self, i: usize, t: usize) -> bool {
        let holds = self.agents.shoot[i];
        self.set.has(STOCKS)
            && (holds && self.takes_tree(t) || self.is_young(t) || !holds && self.has_shoots(t))
    }

    /// Does the first of these that it can. Returns the energy it took.
    pub fn grove(&mut self, i: usize, t: usize) -> f64 {
        if !self.can_grove(i, t) {
            return 0.0;
        }
        if self.agents.shoot[i] && self.takes_tree(t) {
            self.agents.shoot[i] = false;
            self.set_trees(t, PLANTED);
        } else if self.is_young(t) {
            let g = self.tiles.trees[t];
            let more = TREES_GROW * TREE_TENDED * self.growing_warmth(t) * g * (1.0 - g);
            self.set_trees(t, (g + more).min(1.0));
        } else {
            self.agents.shoot[i] = true;
        }
        self.agents.worked[i] = true;
        WORK_COST
    }
}
