//! Trees and reeds: how much wood stands on a tile, what cutting takes, and how it comes back. A
//! wood is a tile with enough of them, whoever planted it.

use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Every wood begins with trees of all ages.
    pub(crate) fn begin_trees(&mut self) {
        for t in 0..self.map.kind.len() {
            self.tiles.trees[t] = self.map.woody[t] as u8 as f64;
            self.tiles.old[t] = self.rng.unit();
        }
    }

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
        self.count_wood(t);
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

    pub fn set_fallen(&mut self, t: usize, fallen: f64) {
        if self.tiles.fallen[t] != fallen {
            self.tiles.fallen[t] = fallen;
            self.count_wood(t);
        }
    }

    /// Is there wood to be had on tile t? Whoever looks for some is told.
    fn count_wood(&mut self, t: usize) {
        let woody = self.tiles.trees[t] >= self.least_cut(t) || self.tiles.fallen[t] >= TWIGS;
        if woody != self.map.woody[t] {
            self.map.wood_changed(t, woody);
        }
    }

    pub fn count_all_wood(&mut self) {
        (0..self.tiles.trees.len()).for_each(|t| self.count_wood(t));
    }

    /// How much wood has to stand on tile t for anybody to cut there. Reeds are cut down to the last.
    fn least_cut(&self, t: usize) -> f64 {
        if self.spares_young && self.map.kind[t] != MARSH { SPARED } else { TWIGS }
    }

    /// A piece of firewood from the trees on tile t or beside it.
    pub fn fell_log(&mut self, t: usize) {
        self.fell(t, if self.saves_wood { 1.0 / LOGS } else { 1.0 });
    }

    /// Somebody on tile t uses so many loads of wood: what lies there or beside it already, or else from
    /// the trees there or the thickest beside it.
    pub fn fell(&mut self, t: usize, loads: f64) {
        if !self.set.has(STOCKS) {
            return;
        }
        let (x, y) = self.map.grid.place(t);
        let some = loads / LOADS_EACH;
        let around = |a: usize| self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]);
        let lying = (0..AROUND).filter_map(around).find(|&n| self.tiles.fallen[n] >= some);
        if let Some(n) = lying {
            return self.set_fallen(n, self.tiles.fallen[n] - some);
        }
        let mut at = t;
        if self.tiles.trees[t] < self.least_cut(t) + some {
            for a in 1..AROUND {
                let there = self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]);
                if let Some(n) = there.filter(|&n| self.tiles.trees[n] > self.tiles.trees[at]) {
                    at = n;
                }
            }
        }
        // Young trees are thin: it takes more of them.
        let some = some / (self.tiles.trees[at] / A_WOOD).clamp(THIN, 1.0);
        if self.tiles.trees[at] >= CLEARED {
            self.tiles.stumps[at] = self.tick + STUMPS_LIVE;
        }
        self.set_trees(at, (self.tiles.trees[at] - some).max(0.0));
    }

    /// Trees grow where there is warmth and water, and come up by themselves only where the climate makes
    /// woods and grown trees are near enough for their seeds, or where some were cut lately. Where it is too dry for as many, some die.
    pub(super) fn grow_trees(&mut self, t: usize) {
        let ticks = self.every(SOIL_EVERY) as f64;
        self.age_trees(t, ticks);
        let kind = self.map.kind[t];
        let (reeds, wild) = (kind == MARSH, self.map.woodland[t] || kind == MARSH);
        let trees = self.tiles.trees[t];
        if trees <= 0.0 && !wild || trees >= 1.0 && wild {
            return;
        }
        let taken = self.tiles.home[t] >= 0 || self.tiles.site[t] >= 0 || self.tiles.tilled[t] > WORKED || self.before_a_door(t) || self.kept_clear(t) || self.lane_in_use(t) || self.on_track(t);
        let sown = trees < SEED_TREES && wild && !taken && (reeds || self.seeds_reach(t) || self.stumps && self.tiles.stumps[t] > self.tick);
        let g = if sown { SEED_TREES } else { trees };
        let most = if wild { 1.0 } else { (self.tiles.moist[t] / TREES_WANT).min(1.0) };
        let pace = if reeds { REEDS_GROW } else { TREES_GROW };
        let more = pace * ticks * self.growing_warmth(t) * g * (1.0 - g / most);
        let after = (g + more).clamp(0.0, 1.0);
        if after > trees {
            // What has grown is young.
            self.tiles.old[t] *= trees / after;
        }
        self.set_trees(t, after);
    }

    /// Would young trees that somebody sets on tile t grow there?
    pub fn takes_trees(&self, t: usize) -> bool {
        let free = self.tiles.home[t] < 0 && self.tiles.work[t] < 0 && self.tiles.tilled[t] <= WORKED && self.tiles.fire[t] <= 0 && !self.kept_clear(t) && !self.lane_in_use(t);
        let open = matches!(self.map.kind[t], GRASS | FOREST) && self.tiles.trees[t] < YOUNG_WOOD - CUTTINGS * TREES_SET;
        let wet = self.map.woodland[t] || self.tiles.moist[t] >= 0.6 * TREES_WANT;
        self.set.has(STOCKS) && free && open && wet
    }

    /// Is it such ground, and bare?
    pub fn wants_trees(&self, t: usize) -> bool {
        self.takes_trees(t) && !self.map.woody[t] && self.tiles.trees[t] < TWIGS
    }

    /// i sets cuttings of the wood it carries into the ground. Returns the energy it took.
    pub(crate) fn set_tree(&mut self, i: usize, t: usize) -> f64 {
        if !self.takes_trees(t) || !self.has_wood(i, CUTTINGS) {
            return 0.0;
        }
        self.use_wood(i, CUTTINGS);
        self.agents.worked[i] = true;
        let trees = self.tiles.trees[t];
        self.tiles.old[t] *= trees / (trees + CUTTINGS * TREES_SET);
        self.set_trees(t, trees + CUTTINGS * TREES_SET);
        WORK_COST
    }

    /// Does a grown tree stand near enough to tile t for its seeds to get there?
    fn seeds_reach(&self, t: usize) -> bool {
        let (x, y) = self.map.grid.place(t);
        let near = -SEEDS_FLY..=SEEDS_FLY;
        near.clone().any(|b| {
            near.clone().any(|a| {
                let there = self.map.grid.tile(x + a, y + b);
                there.is_some_and(|n| self.map.kind[n] != MARSH && self.tiles.trees[n] >= A_WOOD)
            })
        })
    }

    /// The oldest trees on a tile fall in the end, mostly in a storm, and leave room for the young ones
    /// among them. What
    /// lies on the ground rots, and the soil has it.
    fn age_trees(&mut self, t: usize, ticks: f64) {
        let fallen = self.tiles.fallen[t];
        if fallen > 0.0 {
            let left = fallen * (1.0 - ticks * LOGS_ROT);
            let left = if left < 0.01 { 0.0 } else { left };
            self.set_fallen(t, left);
            self.feed_soil(t, (fallen - left) * LOG_FEEDS);
        }
        let trees = self.tiles.trees[t];
        if trees <= 0.0 || self.map.kind[t] == MARSH {
            return;
        }
        self.tiles.old[t] += ticks / TREES_LIVE;
        // Most of them stand until a storm comes.
        if self.tiles.old[t] >= if self.weather[0] > 0 { 1.0 } else { STANDS_DEAD } {
            let falls = trees * OLD_ONES;
            self.tiles.old[t] = 1.0 - OLD_ONES;
            self.set_trees(t, trees - falls);
            self.set_fallen(t, (self.tiles.fallen[t] + falls).min(1.0));
        }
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

    /// Can i take a shoot with it from here?
    pub fn finds_shoot(&self, i: usize, t: usize) -> bool {
        self.set.has(STOCKS) && !self.agents.shoot[i] && self.has_shoots(t)
    }

    pub fn pull_shoot(&mut self, i: usize, t: usize) -> f64 {
        if !self.finds_shoot(i, t) {
            return 0.0;
        }
        self.agents.shoot[i] = true;
        self.agents.worked[i] = true;
        WORK_COST
    }

    /// Can i plant the shoot it carries here, or tend a young tree?
    pub fn raises_trees(&self, i: usize, t: usize) -> bool {
        self.set.has(STOCKS) && (self.agents.shoot[i] && self.takes_tree(t) || self.is_young(t))
    }

    /// Does the first of these that it can. Returns the energy it took.
    pub fn raise_trees(&mut self, i: usize, t: usize) -> f64 {
        if !self.raises_trees(i, t) {
            return 0.0;
        }
        if self.agents.shoot[i] && self.takes_tree(t) {
            self.agents.shoot[i] = false;
            self.set_trees(t, PLANTED);
            self.tiles.old[t] = 0.0;
        } else {
            let g = self.tiles.trees[t];
            let more = TREES_GROW * TREE_TENDED * self.growing_warmth(t) * g * (1.0 - g);
            self.set_trees(t, (g + more).min(1.0));
        }
        self.agents.worked[i] = true;
        WORK_COST
    }
}
