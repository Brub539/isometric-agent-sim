//! What people do with buckets: bringing water to a place, and answering a fire. That somebody goes, and where to, is
//! their choice. Here a body finds out what comes next: a bucket, water in it, the way, pouring, and again.
//!
//! Nobody is told to stand in a line. Whoever meets somebody at the same fire who is nearer to where its bucket has
//! to go hands it over and takes theirs, and whoever has no bucket waits halfway between the next ones on either side
//! of it. With enough people that is a line from the water to the fire.

use super::*;
use crate::agent::weapons::Craft;

/// Tiles around home in which it is still beside it to set a bucket down there.
const BY_THE_WALL: f64 = BUCKET_REACH - 0.1;
/// A place in the line is near enough within so many tiles.
const IN_PLACE: f64 = 0.7;

impl World {
    /// Does anything burn on tile t, or so near that it is the same fire?
    pub fn burns_by(&self, t: usize) -> bool {
        self.blazes.iter().any(|&b| self.tiles.blaze[b as usize] > 0.0 && self.is_same_fire(b as i32, t))
    }

    /// The tile that water does most for at the fire around `at`, as i sees it: a building that burns, one with fire
    /// beside it, what burns beside one, and then anything that burns. Of those what is near to it.
    pub fn where_to_pour(&self, i: usize, at: usize) -> Option<usize> {
        let mut best: Option<(f64, usize)> = None;
        let mut weigh = |t: usize, worth: f64| {
            let worth = worth - 0.06 * self.gap_to(i, t);
            if best.is_none_or(|b| worth > b.0) {
                best = Some((worth, t));
            }
        };
        let built = |t: usize| self.tiles.home[t] >= 0 && self.roof(t) > 0.05 || self.tiles.work[t] >= 0;
        for &b in &self.blazes {
            let t = b as usize;
            if self.tiles.blaze[t] <= 0.0 || !self.is_same_fire(b as i32, at) {
                continue;
            }
            if built(t) {
                weigh(t, 3.0 + self.tiles.blaze[t]);
                continue;
            }
            let mut beside = false;
            self.map.grid.sides(t, |n| {
                if built(n) && self.tiles.blaze[n] <= 0.0 {
                    beside = true;
                    if self.tiles.doused[n] < 0.3 && self.fuel(n) > GOES_OUT {
                        weigh(n, 2.0);
                    }
                }
            });
            weigh(t, if beside { 1.5 } else { 1.0 });
        }
        best.map(|b| b.1)
    }

    /// Dry ground from which one can fill a bucket, the nearest to a place that one can walk to.
    pub(crate) fn water_near(&self, i: usize, at: usize) -> Option<usize> {
        let fits = |n: usize| self.is_shore(n) && self.drinks_from(i, n).is_some() && self.way(i, self.ground(i), n).is_some();
        // Near water it is found in a few steps.
        [3, WATER_WITHIN].into_iter().find_map(|reach| self.nearest_around(at, reach, fits)).or(Some(at).filter(|&t| fits(t)))
    }

    /// A bucket that i sees and may use, for water in it or empty: the best for its way.
    fn bucket_near(&self, i: usize, wants_water: bool) -> Option<usize> {
        let b = &self.buckets;
        let rank = |k: usize| self.gap_to(i, b.tile[k] as usize) - 6.0 * b.water[k];
        let seen = |&k: &usize| {
            let t = b.tile[k] as usize;
            b.sound[k] > 0.0 && (!wants_water || b.water[k] >= A_SPLASH) && self.gap_to(i, t) <= BUCKETS_SEEN && self.tiles.blaze[t] < 0.3 && self.may_use_bucket(i, k)
        };
        (0..b.len()).filter(seen).min_by(|&p, &q| rank(p).total_cmp(&rank(q)).then(p.cmp(&q)))
    }

    /// Where i could make itself a bucket: at reeds, or at trees.
    fn bucket_wood(&self, i: usize) -> Option<usize> {
        let t = self.tile(i);
        let grows = |n: usize| self.home_on(n).is_none() && self.tiles.blaze[n] <= 0.0 && self.map.kind[n] > FRESH;
        let reeds = |n: usize| grows(n) && self.map.reeds_at(n);
        if reeds(t) {
            return Some(t);
        }
        let trees = usize::try_from(self.map.wood[t]).ok().filter(|&n| grows(n) && self.map.trees_at(n));
        self.nearest_around(t, REEDS_WITHIN, reeds).or(trees)
    }

    /// Could i get hold of a bucket somewhere near? For what is offered: it goes by what one sees at a glance.
    pub(super) fn could_have_bucket(&self, i: usize) -> bool {
        let a = &self.agents;
        let sharp = a.tool[i] >= CARVES || self.map.stones[self.tile(i)] >= 0;
        a.bucket[i] > PAIL_WORK || self.bucket_near(i, false).is_some() || sharp && self.map.wood[self.tile(i)] >= 0
    }

    /// Gets a sound bucket into its hands, or does the next thing for that.
    pub(super) fn fetch_bucket(&mut self, i: usize) -> Option<Do> {
        let making = self.agents.makes[i] == 1 + Craft::Bucket as u8;
        let have = self.agents.bucket[i];
        if have >= if making { 1.0 } else { 2.0 * PAIL_WORK } {
            self.agents.makes[i] = 0;
            return None;
        }
        if !making || have <= 0.0 {
            if let Some(k) = self.bucket_near(i, false) {
                let t = self.buckets.tile[k] as usize;
                self.agents.pail_to[i] = AS_IT_IS;
                if self.gap_to(i, t) <= BY_THE_WALL && self.bucket_at_hand(i).is_some() && have <= 0.0 {
                    self.now_does(i, WORKS);
                    return Some(Do::Act(SET_BUCKET));
                }
                if let Some(next) = self.go(i, t) {
                    return Some(next);
                }
            }
        }
        if let Some(next) = self.sharpen(i, CARVES) {
            return Some(next);
        }
        let Some(t) = self.bucket_wood(i) else { return Some(Do::Stuck) };
        if let Some(next) = self.go(i, t) {
            return Some(next);
        }
        if self.ware_of(i).is_some() {
            return Some(Do::Act(PUT_DOWN));
        }
        Some(if self.wants_to_make(i, Craft::Bucket) { self.work(i, MAKE) } else { Do::Stuck })
    }

    /// Has water in its bucket, or does the next thing for that: out of a bucket that stands about if that is nearer than
    /// the shore, else from the shore near `at`.
    pub(super) fn fill_bucket(&mut self, i: usize, at: usize, from_others: bool) -> Option<Do> {
        if self.agents.pail[i] >= A_SPLASH.min(0.8 * self.agents.bucket[i]) {
            return None;
        }
        // Except for wood to make a ladder of on the way.
        if self.ware_of(i).is_some() && self.agents.rungs_at[i] < 0 {
            return Some(Do::Act(PUT_DOWN));
        }
        let t = self.tile(i);
        if self.can_dip(i, t) {
            self.agents.pail_to[i] = TO_FILL;
            self.now_does(i, WORKS);
            return Some(Do::Act(TAKE));
        }
        let shore = usize::try_from(self.agents.fills_at[i]).ok().filter(|&n| self.drinks_from(i, n).is_some());
        let shore = shore.or_else(|| self.water_near(i, at));
        self.agents.fills_at[i] = shore.map_or(-1, |n| n as i32);
        if from_others {
            let far = shore.map_or(f64::MAX, |n| self.gap_to(i, n));
            let stands = self.bucket_near(i, true).filter(|&k| self.gap_to(i, self.buckets.tile[k] as usize) < far);
            if let Some(k) = stands {
                let n = self.buckets.tile[k] as usize;
                if self.gap_to(i, n) <= BY_THE_WALL {
                    self.agents.pail_to[i] = TO_FILL;
                    return Some(Do::Act(SET_BUCKET));
                }
                if let Some(next) = self.go(i, n) {
                    return Some(next);
                }
            }
        }
        match shore {
            Some(n) => self.go(i, n).or(Some(Do::Stuck)),
            None => Some(Do::Stuck),
        }
    }

    /// Water for a place. At a home of its own it is kept in buckets: into those that stand there, or its own is set
    /// down beside them. Elsewhere it goes over the ground.
    pub(super) fn bring_water(&mut self, i: usize, at: usize) -> Do {
        if !self.has_buckets {
            return self.by_hand(i, POUR, 1);
        }
        let did = self.agents.gave_at[i] >= self.agents.goal_since[i];
        if did {
            return Do::Done;
        }
        if let Some(next) = self.fetch_bucket(i) {
            return next;
        }
        if let Some(next) = self.fill_bucket(i, at, false) {
            return next;
        }
        self.now_does(i, CARRIES);
        let home = self.home_on(at).is_some();
        let near = if home { self.gap_to(i, at) <= BY_THE_WALL } else { self.can_throw_to(i, at) };
        if !near {
            if let Some(next) = self.go(i, at) {
                return next;
            }
        }
        self.now_does(i, WORKS);
        self.agents.gave_at[i] = self.tick;
        if home {
            let room = self.buckets_on(at).any(|k| self.buckets.sound[k] - self.buckets.water[k] > 0.3);
            if room {
                self.agents.pail_to[i] = INTO_ANOTHER;
                return self.work(i, POUR);
            }
            self.agents.pail_to[i] = AS_IT_IS;
            return Do::Act(SET_BUCKET);
        }
        self.agents.pail_to[i] = at as i32;
        self.work(i, POUR)
    }

    /// Is there anything left to save or to put out at this fire?
    pub(super) fn answer_fire(&mut self, i: usize, at: usize) -> Do {
        let Some(t) = self.where_to_pour(i, at) else {
            return if self.agents.goal_did[i] > 0 || !self.burns_by(at) { Do::Done } else { Do::Stuck };
        };
        if self.agents.held[i] > 0.0 && self.agents.load[i] > 0.0 || self.ware_of(i).is_some() {
            return Do::Act(PUT_DOWN);
        }
        let has = self.agents.bucket[i] >= 2.0 * PAIL_WORK && self.agents.makes[i] == 0;
        let full = has && self.agents.pail[i] >= A_SPLASH.min(0.8 * self.agents.bucket[i]);
        if self.agents.fills_at[i] < 0 {
            self.agents.fills_at[i] = self.water_near(i, at).map_or(-1, |n| n as i32);
        }
        if full && self.can_throw_to(i, t) {
            self.agents.pail_to[i] = t as i32;
            self.now_does(i, WORKS);
            return self.work(i, POUR);
        }
        if has && self.hands_on_to(i).is_some() {
            self.now_does(i, WORKS);
            return Do::Act(PASS_BUCKET);
        }
        if full {
            self.now_does(i, CARRIES);
            return self.go_round_fire(i, t);
        }
        if !has {
            if self.agents.makes[i] == 0 && self.bucket_near(i, false).is_none() {
                if let Some(next) = self.stand_in_line(i, at) {
                    return next;
                }
            }
            if let Some(next) = self.fetch_bucket(i) {
                return next;
            }
        }
        self.now_does(i, WALKS);
        self.fill_bucket(i, at, true).unwrap_or(Do::Stuck)
    }

    /// The next step to a tile, but not into flames.
    fn go_round_fire(&mut self, i: usize, there: usize) -> Do {
        let Some(next) = self.go(i, there) else { return Do::Stuck };
        let Do::Act(a @ 1..=8) = next else { return next };
        let (x, y) = self.map.grid.place(self.ground(i));
        let hot = |a: usize| self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]).is_none_or(|n| self.tiles.blaze[n] > GOES_OUT && self.fuel(n) > GOES_OUT);
        if !hot(a as usize) || self.tiles.blaze[self.ground(i)] > 0.0 {
            return next;
        }
        // To either side of it, or else it waits.
        let turn = |by: u8| (a - 1 + by) % 8 + 1;
        let free = [turn(1), turn(7), turn(2), turn(6)].into_iter().find(|&a| !hot(a as usize) && self.can(i, a));
        Do::Act(free.unwrap_or(REST))
    }

    /// Whoever has no bucket, while others at this fire have some: halfway between the next one towards the fire and the
    /// next one towards the water, or either end. None if nobody there has one.
    fn stand_in_line(&mut self, i: usize, at: usize) -> Option<Do> {
        let water = usize::try_from(self.agents.fills_at[i]).ok()?;
        let a = &self.agents;
        let ((fx, fy), (wx, wy)) = (self.map.grid.centre(at), self.map.grid.centre(water));
        let long = ((wx - fx).powi(2) + (wy - fy).powi(2)).max(1.0);
        // How far along the way from the fire to the water somebody is.
        let along = |j: usize| ((a.x[j] - fx) * (wx - fx) + (a.y[j] - fy) * (wy - fy)) / long;
        let own = (along(i), i);
        let (mut below, mut above, mut buckets) = (0.0f64, 1.0f64, false);
        for j in 0..a.len() {
            if j == i || a.energy[j] <= 0.0 || a.goal[j] != ANSWER_FIRE || !self.is_same_fire(a.goal_at[j], at) {
                continue;
            }
            if a.bucket[j] > 0.0 {
                buckets = true;
                continue; // they come and go
            }
            let there = (along(j), j);
            if there < own {
                below = below.max(there.0);
            } else {
                above = above.min(there.0);
            }
        }
        if !buckets {
            return None;
        }
        let place = ((below + above) / 2.0).clamp(0.0, 1.0);
        let (x, y) = (fx + place * (wx - fx), fy + place * (wy - fy));
        if (x - a.x[i]).hypot(y - a.y[i]) > IN_PLACE {
            if let Some(t) = self.map.grid.tile(x as i32, y as i32).filter(|&t| self.is_shore(t) && t != self.tile(i)) {
                self.now_does(i, WALKS);
                return Some(self.go_round_fire(i, t));
            }
        }
        self.now_does(i, WAITS);
        Some(Do::Act(REST))
    }
}
