//! Buckets that stand about: somebody set them down, empty or full, and there they are for whoever comes by. Water
//! in one can be drunk, poured out over whatever one wants to, or into another bucket; and a bucket can go from hand
//! to hand. See constants/buckets.rs for the numbers, agent/pails.rs for making and filling one, and goals/water.rs for
//! what people set out to do with them.

use super::owners::{Right, Whose};
use super::Kind;
use crate::constants::*;
use crate::simulation::World;

impl World {
    /// Tiles between i and the middle of tile t.
    pub fn gap_to(&self, i: usize, t: usize) -> f64 {
        let (x, y) = self.map.grid.centre(t);
        (x - self.agents.x[i]).hypot(y - self.agents.y[i])
    }

    /// The buckets that stand on tile t.
    pub fn buckets_on(&self, t: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.buckets.len()).filter(move |&k| self.buckets.sound[k] > 0.0 && self.buckets.tile[k] as usize == t)
    }

    /// Water in the buckets by a home or on a tile, in full ones, and how many buckets there are.
    pub fn water_kept(&self, t: usize) -> (f64, usize) {
        self.buckets_on(t).fold((0.0, 0), |(water, n), k| (water + self.buckets.water[k], n + 1))
    }

    /// Is this i's to use without asking? For a fire that both are at, everybody's bucket is.
    pub fn may_use_bucket(&self, i: usize, k: usize) -> bool {
        self.agents.goal[i] == ANSWER_FIRE || self.right(i, Whose::from(self.buckets.whose[k])) != Right::Theirs
    }

    /// Within its reach: what stands by the wall of a home can be got at from outside too.
    fn reaches_bucket(&self, i: usize, k: usize) -> bool {
        let t = self.buckets.tile[k] as usize;
        self.gap_to(i, t) <= BUCKET_REACH && !self.out_of_arm(self.ground(i), t)
    }

    /// The bucket within reach of i that has the most water, or if it has none itself the soundest.
    pub fn bucket_at_hand(&self, i: usize) -> Option<usize> {
        if self.buckets.sound.is_empty() {
            return None;
        }
        let rank = |k: usize| self.buckets.water[k] + 0.1 * self.buckets.sound[k];
        let there = (0..self.buckets.len()).filter(|&k| self.buckets.sound[k] > 0.0 && self.reaches_bucket(i, k));
        there.max_by(|&p, &q| rank(p).total_cmp(&rank(q)).then(q.cmp(&p)))
    }

    /// A bucket within reach out of which i may drink.
    pub fn stands_water(&self, i: usize) -> Option<usize> {
        self.bucket_at_hand(i).filter(|&k| self.has_buckets && self.buckets.water[k] > 0.05 && self.may_use_bucket(i, k))
    }

    /// Room on a tile for one more bucket.
    fn takes_bucket(&self, t: usize) -> bool {
        self.map.kind[t] > FRESH && !self.tiles.wet[t] && self.buckets_on(t).count() < ON_A_TILE
    }

    /// Whose the bucket is that i carries.
    fn whose_bucket(&self, i: usize) -> Whose {
        match Whose::from(self.agents.bucket_whose[i]) {
            Whose::Nobody => Whose::House(self.agents.house[i]),
            other => other,
        }
    }

    /// Sets the bucket of i down on tile t, with what is in it. By the store of a village it is the village's.
    fn stand_bucket(&mut self, i: usize, t: usize) {
        let whose = match self.home_on(t).and_then(|h| self.store_of(h)) {
            Some(v) if self.agents.bucket_whose[i] == 0 => self.whose_store(v),
            _ => self.whose_bucket(i),
        };
        let empty = (0..self.buckets.len()).find(|&k| self.buckets.sound[k] <= 0.0);
        let k = empty.unwrap_or_else(|| self.buckets.push());
        let a = &mut self.agents;
        let (sound, water) = (std::mem::take(&mut a.bucket[i]), std::mem::take(&mut a.pail[i]));
        (a.bucket_whose[i], a.borrowed[i]) = (0, false);
        let b = &mut self.buckets;
        (b.tile[k], b.sound[k], b.water[k], b.whose[k], b.since[k]) = (t as u32, sound, water, whose.code(), self.tick);
        self.note(Kind::SetDown, self.agents.uid[i], -1, t);
    }

    /// Whoever can't go on carrying it lets it stand where it is; in the water it is lost.
    pub(crate) fn leave_bucket(&mut self, i: usize) {
        if !self.has_buckets || self.agents.bucket[i] <= 0.0 {
            return;
        }
        let t = self.tile(i);
        if self.takes_bucket(t) {
            self.stand_bucket(i, t);
        } else {
            let a = &mut self.agents;
            (a.bucket[i], a.pail[i], a.bucket_whose[i], a.borrowed[i]) = (0.0, 0.0, 0, false);
        }
    }

    /// Whoever is done with a fire leaves there what it had borrowed for it.
    pub(crate) fn return_borrowed(&mut self, i: usize) {
        if self.agents.borrowed[i] {
            self.leave_bucket(i);
        }
    }

    /// Takes up a bucket that stands within reach, and sets down its own in its place if it has one. With none there it
    /// sets its own down: by the home that it is about, if it stands beside that, or else at its feet.
    pub(crate) fn swap_with_ground(&mut self, i: usize) -> f64 {
        if !self.has_buckets {
            return 0.0;
        }
        let has = self.agents.bucket[i] > 0.0;
        let water = self.agents.pail[i];
        // One takes up a bucket in place of one's own only for the water in it.
        let there = self.bucket_at_hand(i).filter(|&k| !has || self.buckets.water[k] > water + 0.1 && self.agents.pail_to[i] == TO_FILL);
        let Some(k) = there else {
            if has {
                let here = self.tile(i);
                let about = usize::try_from(self.agents.goal_at[i]).ok().filter(|&t| self.gap_to(i, t) <= BUCKET_REACH);
                let t = about.filter(|&t| self.takes_bucket(t)).unwrap_or(here);
                if self.takes_bucket(t) {
                    self.stand_bucket(i, t);
                    self.agents.worked[i] = true;
                }
            }
            return 0.0;
        };
        let (t, sound, water, whose) = (self.buckets.tile[k] as usize, self.buckets.sound[k], self.buckets.water[k], self.buckets.whose[k]);
        self.buckets.sound[k] = 0.0;
        if has {
            self.stand_bucket(i, t);
        }
        let theirs = self.right(i, Whose::from(whose)) == Right::Theirs;
        let borrows = theirs && self.agents.goal[i] == ANSWER_FIRE;
        if theirs && !borrows {
            self.watch_goods(i, t, Whose::from(whose));
        }
        self.put_down(i); // a load and a bucket don't go together
        let a = &mut self.agents;
        (a.bucket[i], a.pail[i], a.bucket_whose[i], a.borrowed[i], a.worked[i]) = (sound, water, if theirs { whose } else { 0 }, borrows, true);
        0.0
    }

    /// Whom i would hand its bucket to: somebody at the same fire whose way with it is shorter. A full one goes
    /// towards the fire, to whoever has none or an empty one, and an empty one back towards the water to whoever has
    /// none.
    pub fn hands_on_to(&self, i: usize) -> Option<usize> {
        let a = &self.agents;
        if !self.has_buckets || a.goal[i] != ANSWER_FIRE || a.bucket[i] <= 0.0 {
            return None;
        }
        let full = a.pail[i] >= A_SPLASH;
        let (fire, water) = (a.goal_at[i].max(0) as usize, usize::try_from(a.fills_at[i]).ok()?);
        let to = if full { fire } else { water };
        let own = self.gap_to(i, to);
        let mut best: Option<(f64, usize)> = None;
        self.crowd.each(a.x[i], a.y[i], HANDS_ON, |j| {
            let there = j != i && a.energy[j] > 0.0 && a.asleep[j] <= 0 && !a.carried[j] && a.goal[j] == ANSWER_FIRE && a.load[j] <= 0.0;
            if !there || self.apart2(i, j) > HANDS_ON * HANDS_ON || !self.is_same_fire(a.goal_at[j], fire) {
                return;
            }
            let free = if full { a.pail[j] < A_SPLASH } else { a.bucket[j] <= 0.0 };
            let far = self.gap_to(j, to);
            if free && far < own - 0.5 && best.is_none_or(|b| (far, j) < b) && !self.out_of_arm(self.ground(i), self.ground(j)) {
                best = Some((far, j));
            }
        });
        best.map(|b| b.1)
    }

    pub fn is_same_fire(&self, at: i32, fire: usize) -> bool {
        let Ok(at) = usize::try_from(at) else { return false };
        let ((x, y), (u, v)) = (self.map.grid.place(at), self.map.grid.place(fire));
        (x - u).abs().max((y - v).abs()) <= ONE_FIRE
    }

    /// Two at a fire change buckets, or one gives its bucket to the other.
    pub(crate) fn hand_on(&mut self, i: usize) -> f64 {
        let Some(j) = self.hands_on_to(i) else { return 0.0 };
        let a = &mut self.agents;
        a.bucket.swap(i, j);
        a.pail.swap(i, j);
        for (from, to) in [(i, j), (j, i)] {
            // What was one's own is another's once it is in their hands, and they give it back after the fire.
            if a.bucket_whose[from] == 0 && a.bucket[to] > 0.0 {
                a.bucket_whose[from] = Whose::House(a.house[from]).code();
            }
        }
        a.bucket_whose.swap(i, j);
        for k in [i, j] {
            let (whose, own) = (a.bucket_whose[k], Whose::House(a.house[k]).code());
            if whose == own || a.bucket[k] <= 0.0 {
                a.bucket_whose[k] = 0;
            }
            a.borrowed[k] = a.bucket_whose[k] != 0;
            a.worked[k] = true;
        }
        let (who, whom, t) = (a.uid[i], a.uid[j], self.tile(i));
        self.note(Kind::HandedOn, who, whom, t);
        0.0
    }

    /// Pours its water into a bucket that stands within reach and has room for it.
    pub(crate) fn pour_into_another(&mut self, i: usize) -> f64 {
        let room = |k: usize| self.buckets.sound[k] - self.buckets.water[k];
        let there = (0..self.buckets.len()).filter(|&k| self.buckets.sound[k] > 0.0 && self.reaches_bucket(i, k) && room(k) > 0.05);
        let Some(k) = there.max_by(|&p, &q| room(p).total_cmp(&room(q)).then(q.cmp(&p))) else { return 0.0 };
        let some = room(k).min(self.agents.pail[i]);
        self.buckets.water[k] += some;
        self.agents.pail[i] -= some;
        self.agents.worked[i] = true;
        self.note(Kind::Poured, self.agents.uid[i], -1, self.buckets.tile[k] as usize);
        WORK_COST
    }

    /// Drinks out of a bucket that stands within reach.
    pub(crate) fn sip_from(&mut self, i: usize, k: usize) {
        let gulp = DRINK.min(WATER_FULL - self.agents.water[i]).min(PAILFUL * self.buckets.water[k]);
        if gulp > 0.0 {
            self.agents.water[i] += gulp;
            self.buckets.water[k] = (self.buckets.water[k] - gulp / PAILFUL).max(0.0);
            self.agents.worked[i] = true;
        }
    }

    /// For whoever watches: a hut with water not far and many people around it catches fire. So many of those next to it get
    /// a bucket, and so many are told to answer it; the others do as they like. The tile, or none if there is no such hut.
    pub fn light_by_hand(&mut self, told: usize, buckets: usize) -> Option<usize> {
        let near = |t: usize| {
            let grown = |i: &usize| self.agents.energy[*i] > 0.0 && self.agents.age[*i] >= ADULT && self.agents.asleep[*i] <= 0;
            let mut all: Vec<(f64, usize)> = (0..self.agents.len()).filter(grown).map(|i| (self.gap_to(i, t), i)).filter(|n| n.0 <= SIGHT as f64 + 4.0).collect();
            all.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)));
            all
        };
        let fits = |t: usize| (3..=6).contains(&self.water_away(t));
        let huts = (0..self.homes.len()).filter(|&h| self.homes.strength[h] >= HUT).map(|h| self.homes.tile[h] as usize).filter(|&t| fits(t));
        let t = huts.max_by_key(|&t| (near(t).len(), t))?;
        let next = near(t);
        self.weather = [0, 0];
        self.tiles.doused[t] = 0.0;
        self.set_ablaze(t);
        for (k, (_, i)) in next.into_iter().enumerate().take(told.max(buckets)) {
            self.put_down(i);
            if k < buckets && self.agents.bucket[i] < 0.8 {
                (self.agents.bucket[i], self.agents.pail[i]) = (1.0, 0.0);
            }
            if k < told {
                self.order(i, ANSWER_FIRE, t, None);
            }
        }
        Some(t)
    }

    /// Tiles from t to the nearest fresh water, 99 if there is none near.
    fn water_away(&self, t: usize) -> i32 {
        let (x, y) = self.map.grid.place(t);
        let far = |n: usize| {
            let (u, v) = self.map.grid.place(n);
            (x - u).abs().max((y - v).abs())
        };
        self.nearest_around(t, WATER_WITHIN, |n| self.tiles.wet[n] && self.map.kind[n] == FRESH).map_or(99, far)
    }

    /// Water dries up in the open and rain brings some; reeds rot, and an empty bucket burns with what stands around it.
    pub(crate) fn weather_buckets(&mut self) {
        let every = self.every(SOIL_EVERY);
        if self.buckets.sound.is_empty() || self.tick % every != 0 && self.blazes.is_empty() {
            return;
        }
        let slow = if self.tick % every == 0 { every as f64 } else { 0.0 };
        let rains = self.weather[0] > 0;
        for k in 0..self.buckets.len() {
            if self.buckets.sound[k] <= 0.0 {
                continue;
            }
            let t = self.buckets.tile[k] as usize;
            let heat = self.tiles.blaze[t];
            let b = &mut self.buckets;
            let change = if rains { RAIN_FILLS } else { -BUCKET_DRIES } * slow - BOILS_OFF / 5.0 * heat;
            b.water[k] = (b.water[k] + change).clamp(0.0, b.sound[k]);
            let burns = if b.water[k] > 0.0 { 0.0 } else { BURNS_GRASS * heat };
            b.sound[k] -= BUCKET_ROTS * slow + burns;
            if b.sound[k] < PAIL_WORK || self.tiles.wet[t] {
                (b.sound[k], b.water[k]) = (0.0, 0.0);
            }
        }
    }
}
