//! Whom people like and whom they fear. Each has its own view of each other, made by what was done to it, by what it
//! saw and by what it was told. To know somebody is another thing: see known.rs. Nothing here says what anybody should
//! do about it.
//!
//! The two end differently. Fear counts only as far as whoever is feared could make good on it now, so it is over at
//! once when they are hurt, old, disarmed or asleep, and it fades soon if nothing keeps it up. Liking has nothing to do
//! with strength, and what ends it is a wrong.

use crate::constants::*;
use crate::simulation::World;

/// How everyone feels about everyone, by rows of people: how the first likes and fears the second.
#[derive(Clone, Default)]
pub struct Regard {
    span: usize,
    likes: Vec<f32>,
    fears: Vec<f32>,
}

fn wider(old: &[f32], span: usize, new: usize) -> Vec<f32> {
    let mut wide = vec![0.0; new * new];
    for i in 0..span {
        wide[i * new..i * new + span].copy_from_slice(&old[i * span..(i + 1) * span]);
    }
    wide
}

impl Regard {
    fn make_room(&mut self, n: usize) {
        if n > self.span {
            let span = n.next_power_of_two().max(64);
            self.likes = wider(&self.likes, self.span, span);
            self.fears = wider(&self.fears, self.span, span);
            self.span = span;
        }
    }

    #[inline(always)]
    fn at(&self, i: usize, j: usize) -> Option<usize> {
        (i.max(j) < self.span).then_some(i * self.span + j)
    }

    /// Of the way that is left to liking somebody altogether, or to hating them, so much.
    fn warm(&mut self, i: usize, j: usize, some: f32) {
        self.make_room(i.max(j) + 1);
        let v = &mut self.likes[i * self.span + j];
        *v += some * (1.0 - *v);
    }

    fn cool(&mut self, i: usize, j: usize, some: f32) {
        self.make_room(i.max(j) + 1);
        let v = &mut self.likes[i * self.span + j];
        *v -= some * (1.0 + *v);
    }

    fn scare(&mut self, i: usize, j: usize, some: f32) {
        self.make_room(i.max(j) + 1);
        let v = &mut self.fears[i * self.span + j];
        *v += some * (1.0 - *v);
    }

    pub fn set(&mut self, i: usize, j: usize, likes: f32, fears: f32) {
        self.make_room(i.max(j) + 1);
        let at = i * self.span + j;
        (self.likes[at], self.fears[at]) = (likes, fears);
    }

    fn fade(&mut self, ticks: i32) {
        let (likes, fears) = (1.0 - ticks as f32 * LIKING_FADES, 1.0 - ticks as f32 * FEAR_FADES);
        self.likes.iter_mut().for_each(|v| *v *= likes);
        self.fears.iter_mut().for_each(|v| *v = if *v < 0.01 { 0.0 } else { *v * fears });
    }
}

impl World {
    /// How i likes j, from -1 to 1.
    #[inline(always)]
    pub fn likes(&self, i: usize, j: usize) -> f32 {
        self.regard.at(i, j).map_or(0.0, |at| self.regard.likes[at])
    }

    /// What i remembers of being afraid of j, from 0 to 1, whatever j could do now: see `awe`.
    pub fn fears(&self, i: usize, j: usize) -> f32 {
        self.regard.at(i, j).map_or(0.0, |at| self.regard.fears[at])
    }

    /// How much j could do to somebody, awake.
    fn might(&self, j: usize) -> f64 {
        let years = self.agents.age[j] as f64 / LIFE_YEAR as f64;
        let old = ((years - STRONG_UNTIL) / WEAK_AFTER).clamp(0.0, 0.8);
        self.power(j) * (1.0 - self.agents.hurt[j]).max(0.0) * (1.0 - old)
    }

    /// How i fears j now.
    pub fn awe(&self, i: usize, j: usize) -> f32 {
        if self.agents.asleep[j] > 0 {
            return 0.0;
        }
        self.awe_awake(i, j)
    }

    /// The same if j were awake.
    fn awe_awake(&self, i: usize, j: usize) -> f32 {
        let fear = self.fears(i, j);
        if fear <= 0.0 || self.agents.energy[j] <= 0.0 {
            return 0.0;
        }
        fear * (self.might(j) / self.might(i).max(1e-6)).min(1.0) as f32
    }

    /// How well i and j know each other, less where either dislikes the other. It is the same both ways.
    pub fn on_good_terms(&self, i: usize, j: usize) -> f32 {
        let known = self.knows(i, j);
        if !self.standing {
            return known;
        }
        known * (1.0 + self.likes(i, j).min(self.likes(j, i)).min(0.0))
    }

    /// Would i take j on for anything?
    pub fn would_hire(&self, i: usize, j: usize) -> bool {
        !self.standing || self.likes(i, j) >= DISLIKES
    }

    /// How much weight j gives to i when it is about who speaks for all: for being liked, or for being feared.
    pub fn follows_word_of(&self, j: usize, i: usize) -> f32 {
        if !self.standing {
            return self.knows(i, j);
        }
        self.knows(i, j) * ((1.0 + 2.0 * self.likes(j, i)) / 3.0).max(0.0) + self.awe_awake(j, i)
    }

    /// j saw that i wronged it. Without liking and fear it knows i less for it, by the factor `left`.
    pub(crate) fn resent(&mut self, j: usize, i: usize, left: f32, much: f32) {
        if self.standing {
            self.regard.cool(j, i, much);
        } else {
            let how = self.known.get(i, j);
            self.known.set(i, j, how * left);
        }
    }

    /// i did j a good turn.
    pub(crate) fn thank(&mut self, j: usize, i: usize, much: f32) {
        if self.standing && i != j {
            self.regard.warm(j, i, much);
        }
    }

    /// i does j good, and whoever sees it and is fond of j thinks better of i too.
    pub(crate) fn good_turn(&mut self, i: usize, j: usize, much: f32) {
        if !self.standing || i == j || much <= 0.0 {
            return;
        }
        self.regard.warm(j, i, much);
        let here = self.tile(i);
        let mut saw = vec![];
        self.each_near(i, self.sight(), |k| {
            if k != j && self.agents.asleep[k] <= 0 && self.clear_view(self.tile(k), here) {
                saw.push(k);
            }
        });
        for k in saw {
            let fond = self.knows(k, j) * (0.5 + 0.5 * self.likes(k, j));
            self.regard.warm(k, i, LIKES_TO_SEE_IT * much * fond);
        }
    }

    /// i has poured water on a fire at home h. All of the family hear of it, wherever they are.
    pub(crate) fn came_to_fire(&mut self, i: usize, h: usize) {
        let house = self.homes.house[h];
        if !self.standing || self.homes.owner[h] < 0 || self.agents.house[i] == house {
            return;
        }
        let theirs: Vec<usize> = (0..self.agents.len())
            .filter(|&j| self.agents.energy[j] > 0.0 && self.agents.house[j] == house)
            .collect();
        theirs.into_iter().for_each(|j| self.good_turn(i, j, LIKES_RESCUE));
    }

    /// i struck j, with such a wound. Those who see it take it by what j is to them.
    pub(crate) fn feel_blow(&mut self, i: usize, j: usize, wound: f64) {
        if !self.standing {
            return self.estrange(i, j);
        }
        self.regard.cool(j, i, HATES_BLOWS);
        self.regard.scare(
            j,
            i,
            (WOUND_SCARES * wound as f32).clamp(FEARS_BLOWS[0], FEARS_BLOWS[1]),
        );
        if let Some(at) = self.regard.at(i, j) {
            self.regard.fears[at] *= COURAGE;
        }
        let there = self.tile(j);
        let mut saw = vec![];
        self.each_near(i, self.sight(), |k| {
            if k != j && self.agents.asleep[k] <= 0 && self.clear_view(self.tile(k), there) {
                saw.push(k);
            }
        });
        for k in saw {
            let (known, liked) = (self.knows(k, j), self.likes(k, j));
            if liked < 0.0 {
                // They had it coming.
                self.regard.warm(k, i, -HATES_TO_SEE_BLOWS * 0.5 * known * liked);
            } else {
                self.regard.cool(k, i, HATES_TO_SEE_BLOWS * known * (0.5 + 0.5 * liked));
            }
            self.regard.scare(k, i, FEARS_TO_SEE);
        }
    }

    /// Those who land in one band get on, and parents and children do more than that.
    pub(crate) fn befriend_from(&mut self, first: usize) {
        for i in (first..self.agents.len()).filter(|_| self.standing) {
            for j in 0..i {
                let own = self.parent_of(i, j) || self.parent_of(j, i);
                let how = if own {
                    LOVES_ITS_OWN
                } else {
                    LANDED_FRIENDS * (self.knows(i, j) > 0.0) as u8 as f32
                };
                self.regard.set(i, j, how, 0.0);
                self.regard.set(j, i, how, 0.0);
            }
        }
    }

    /// Newborn c, in a row that somebody else may have had before.
    pub(crate) fn cherish(&mut self, c: usize) {
        if !self.standing {
            return;
        }
        for j in 0..self.agents.len() {
            let how = if self.parent_of(j, c) { LOVES_ITS_OWN } else { 0.0 };
            self.regard.set(c, j, how, 0.0);
            self.regard.set(j, c, how, 0.0);
        }
    }

    /// Is x at something at which one talks?
    fn at_ease(&self, x: usize) -> bool {
        matches!(self.agents.goal[x], IDLE | VISIT | MEAL)
    }

    fn may_talk(&self, i: usize, j: usize) -> bool {
        let a = &self.agents;
        let speaks = |x: usize| a.asleep[x] <= 0 && a.age[x] >= NURSING;
        let along = a.helps[i] == a.uid[j] || a.helps[j] == a.uid[i];
        let same = a.goal[i] == a.goal[j] && a.goal_at[i] == a.goal_at[j] && a.goal_at[i] >= 0;
        speaks(i) && speaks(j) && (along || same || self.at_ease(i) && self.at_ease(j))
    }

    /// Those who sit, eat or work beside each other talk: everybody with the nearest who will.
    pub(crate) fn talk(&mut self) {
        let every = self.every(TALK_EVERY);
        if !self.standing || self.tick % every != 0 {
            return;
        }
        let much = every as f32 / TALK_EVERY as f32;
        for i in 0..self.agents.len() {
            if self.agents.energy[i] <= 0.0 || self.agents.asleep[i] > 0 {
                continue;
            }
            let mut best = (f64::MAX, None);
            self.each_near(i, TALKING, |j| {
                let far = self.apart2(i, j);
                if far < best.0 && self.may_talk(i, j) {
                    best = (far, Some(j));
                }
            });
            let Some(j) = best.1 else { continue };
            let pair = (i.min(j) as u32, i.max(j) as u32);
            if !self.talks.contains(&pair) {
                self.talks.push(pair);
            }
        }
        for k in 0..self.talks.len() {
            let (i, j) = (self.talks[k].0 as usize, self.talks[k].1 as usize);
            for (teller, listener) in [(i, j), (j, i)] {
                let of = self.gossip(teller, listener, much);
                let told = of.map_or(0, |k| self.word_for(teller, k));
                let a = &mut self.agents;
                (a.talks_with[teller], a.talked_at[teller]) = (a.uid[listener], self.tick);
                (a.told_of[teller], a.told[teller]) = (of.map_or(-1, |k| a.uid[k]), told);
                let liked = self.likes(listener, teller);
                if (DISLIKES..TALK_WARMS_TO).contains(&liked) {
                    self.regard.warm(listener, teller, much * LIKES_TALK);
                }
            }
        }
        if self.tick % self.every(FORGET_EVERY) == 0 {
            self.regard.fade(self.every(FORGET_EVERY));
            self.settle_names();
        }
    }

    /// How i speaks of k: 1 well, 2 ill, 3 with fear.
    fn word_for(&self, i: usize, k: usize) -> i32 {
        let (liked, feared) = (self.likes(i, k), self.fears(i, k));
        if feared > liked.abs() {
            3
        } else if liked < 0.0 {
            2
        } else {
            1
        }
    }

    /// The teller speaks of whoever the two see most differently, and the listener comes some of the way. Returns whom
    /// it was about.
    fn gossip(&mut self, teller: usize, listener: usize, much: f32) -> Option<usize> {
        let trust =
            self.knows(listener, teller) * (0.5 + 0.5 * self.likes(listener, teller)).max(0.0);
        let mut news = (NO_NEWS, None);
        for k in 0..self.agents.len() {
            if k == teller || k == listener || self.agents.energy[k] <= 0.0 {
                continue;
            }
            let (liked, feared) = (self.likes(teller, k), self.fears(teller, k));
            if liked.abs() + feared < 0.1 {
                continue;
            }
            let gap = (liked - self.likes(listener, k)).abs() * liked.abs();
            let gap = gap + (feared - self.fears(listener, k)).max(0.0) * feared;
            if gap > news.0 {
                news = (gap, Some(k));
            }
        }
        let k = news.1?;
        let comes = much * HEARSAY * trust * (1.0 - KNOWS_BETTER * self.knows(listener, k));
        let (liked, feared) = (self.likes(teller, k), self.fears(teller, k));
        self.regard.make_room(self.agents.len());
        let at = self.regard.at(listener, k)?;
        let (own, fear) = (self.regard.likes[at], self.regard.fears[at]);
        self.regard.likes[at] = own + comes * (liked - own);
        self.regard.fears[at] = fear + comes * (feared - fear).max(0.0);
        Some(k)
    }

    /// What people think of each, all together, and what is left between parents and children.
    fn settle_names(&mut self) {
        let n = self.agents.len();
        for j in 0..n {
            let (mut sum, mut fear, mut all) = (0.0, 0.0, 0.0);
            if self.agents.energy[j] > 0.0 {
                for i in (0..n).filter(|&i| i != j && self.agents.energy[i] > 0.0) {
                    let known = self.knows(i, j);
                    (sum, fear, all) = (
                        sum + known * self.likes(i, j),
                        fear + known * self.awe(i, j),
                        all + known,
                    );
                }
                for p in [self.agents.mother_row[j], self.agents.father_row[j]] {
                    let Some(p) = usize::try_from(p).ok().filter(|&p| self.parent_of(p, j)) else {
                        continue;
                    };
                    for (a, b) in [(p, j), (j, p)] {
                        if (0.0..STAYS_FAMILY).contains(&self.likes(a, b)) {
                            let at = self.regard.at(a, b);
                            at.into_iter().for_each(|at| self.regard.likes[at] = STAYS_FAMILY);
                        }
                    }
                }
            }
            let few = f32::max(all, 0.5);
            (self.agents.named[j], self.agents.dreaded[j]) = (sum / few, fear / few);
        }
    }

    /// What i makes of j, shown with everything else about that one.
    pub(super) fn see_standing(&self, i: usize, j: usize, near: f32, place: &mut [f32; PLACE]) {
        if self.standing {
            let marks = [
                (P_LIKED_ONE, self.likes(i, j)),
                (P_AWE, self.awe(i, j)),
                (P_LIKES_ME, self.likes(j, i)),
                (P_FEARS_ME, self.awe(j, i)),
                (P_NAMED, self.agents.named[j]),
            ];
            for (k, v) in marks {
                // Of several at one place the strongest view counts.
                if v.abs() * near > place[k].abs() {
                    place[k] = v * near;
                }
            }
        }
        if self.trades {
            let a = &self.agents;
            let best = (0..TRADES).map(|t| a.practice[j][t] - a.practice[i][t]).fold(0.0, f64::max);
            place[P_BETTER] = place[P_BETTER].max(near * best as f32);
            place[P_MASTER] = place[P_MASTER].max(near * (a.master[i] == a.uid[j]) as u8 as f32);
            place[P_HELPER] = place[P_HELPER].max(near * (a.master[j] == a.uid[i]) as u8 as f32);
        }
    }
}
