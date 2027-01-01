//! Posts that say whose land this is. One stands in a block of land at most. It holds what its family has there
//! while nobody is about, and weather wears it until somebody comes to renew it. Whoever wants to put up its
//! own where another stands has to take that one down first, and those who see it take it badly.

use super::squares::Why;
use super::Kind;
use crate::constants::*;
use crate::simulation::World;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Post {
    /// Where it stands, and whose it is, or -1.
    pub tile: i32,
    pub family: i32,
    /// How plain it is, from 0 to 1.
    pub sound: f32,
}

/// From here on a post is as good as new.
pub const POST_DONE: f32 = 0.95;
pub const NO_POST: Post = Post { tile: -1, family: -1, sound: 0.0 };

impl World {
    /// The post in the block of tile t.
    pub fn post_at(&self, t: usize) -> Option<&Post> {
        Some(&self.posts[self.block_of(t)]).filter(|p| p.family >= 0)
    }

    /// Is that the own family of i, or one that it lives with?
    pub fn is_ours(&self, i: usize, family: i32) -> bool {
        let own = || family == self.household_of(i) || self.agents.allies[i].contains(&family);
        family >= 0 && own()
    }

    /// How much of the land of tile t is that of i's family and those it lives with.
    pub fn own_hold(&self, i: usize, t: usize) -> f32 {
        self.holds_at(t).iter().filter(|h| self.is_ours(i, h.family)).map(|h| h.how).sum()
    }

    /// Finds the families whose people i knows and has around it. One that it has lived with is not dropped for
    /// another that it sees as much of.
    pub(super) fn find_allies(&mut self, i: usize) {
        let own = self.household_of(i);
        let mut much: Vec<(i32, f32)> = vec![];
        self.each_near(i, SIGHT as f64, |j| {
            let (family, how) = (self.household_of(j), self.on_good_terms(i, j));
            if family == own || how < KNOWN {
                return;
            }
            match much.iter_mut().find(|m| m.0 == family) {
                Some(m) => m.1 += how,
                None => much.push((family, how)),
            }
        });
        if much.is_empty() {
            return;
        }
        for old in self.agents.allies[i].into_iter().filter(|&f| f >= 0 && f != own) {
            match much.iter_mut().find(|m| m.0 == old) {
                Some(m) => m.1 += 1.0,
                None => much.push((old, 0.5)),
            }
        }
        much.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        self.agents.allies[i] = std::array::from_fn(|k| much.get(k).map_or(-1, |m| m.0));
    }

    /// How much better i does something where it stands than on strange land.
    pub fn on_own_ground(&self, i: usize, much: f64) -> f64 {
        if self.set.has(LAND) {
            1.0 + much * self.own_hold(i, self.ground(i)) as f64
        } else {
            1.0
        }
    }

    /// Whose land that is over there, as far as i can tell from signs and posts.
    pub(super) fn see_land(&self, i: usize, t: usize, near: f32, place: &mut [f32; PLACE]) {
        if !self.set.has(LAND) {
            return;
        }
        for h in self.holds_at(t).iter().filter(|h| h.family >= 0) {
            let q = if self.is_ours(i, h.family) { P_OWN_LAND } else { P_THEIR_LAND };
            place[q] += near * h.how;
        }
        if let Some(post) = self.post_at(t) {
            let q = if self.is_ours(i, post.family) { P_OWN_POST } else { P_THEIR_POST };
            place[q] = near * post.sound;
        }
    }

    /// Could a post of i stand on tile t, and is there none that will do for a while?
    pub fn may_post(&self, i: usize, t: usize) -> bool {
        let built =
            self.home_on(t).is_some() || self.site_on(t).is_some() || self.tiles.work[t] >= 0;
        let free = self.map.kind[t] > FRESH && !built && !self.before_a_door(t) && self.off_plan(A_WALL, t) == Why::Free;
        if !self.set.has(LAND) || !free {
            return false;
        }
        match self.post_at(t) {
            Some(p) if self.is_ours(i, p.family) => p.sound < 0.6,
            Some(_) => true,
            None => {
                let mut near = false;
                self.blocks_around(self.block_of(t), POSTS_APART, |b, _| {
                    let post = &self.posts[b];
                    near |= post.sound >= 0.6 && self.is_ours(i, post.family);
                });
                !near && self.own_hold(i, t) < PLAINLY_OURS
            }
        }
    }

    /// Something is built on tile t: a post that stood there goes.
    pub(super) fn clear_post(&mut self, t: usize) {
        let b = self.block_of(t);
        if self.posts[b].tile == t as i32 {
            self.posts[b] = NO_POST;
        }
    }

    /// Can i work on a post here now?
    pub fn can_post(&self, i: usize, t: usize) -> bool {
        let stands = self.post_at(t);
        let strange = stands.is_some_and(|p| !self.is_ours(i, p.family));
        let lacks = strange || stands.is_none_or(|p| p.sound < 1.0);
        self.set.has(LAND) && lacks && (strange || self.has_wood(i, 1e-6))
    }

    /// Takes the post of others down, or puts up or renews its own. Returns the energy it took.
    pub fn work_on_post(&mut self, i: usize, t: usize) -> f64 {
        let pace = (0.5 + 0.5 * self.edge(i)) * self.pace_at(i, WOODWORK);
        self.practise(i, WOODWORK);
        let (b, family, uid) = (self.block_of(t), self.household_of(i), self.agents.uid[i]);
        let some = (pace / POST_WORK) as f32;
        self.agents.worked[i] = true;
        let stands = self.posts[b].family;
        if stands >= 0 && !self.is_ours(i, stands) {
            self.posts[b].sound -= some;
            if self.posts[b].sound <= 0.0 {
                let whose = std::mem::replace(&mut self.posts[b], NO_POST).family;
                self.seen_at_it(i, whose);
                self.note(Kind::Unposted, uid, -1, t);
            }
            return WORK_COST;
        }
        self.use_wood(i, (some as f64 * POST_WOOD).min(self.agents.load[i]));
        self.blunt(i, CARVING / 2.0);
        let post = &mut self.posts[b];
        let was = post.sound;
        let (tile, family) = if stands < 0 { (t as i32, family) } else { (post.tile, stands) };
        *post = Post { tile, family, sound: (was + some).min(1.0) };
        if was < POST_DONE && self.posts[b].sound >= POST_DONE {
            self.note(Kind::Posted, uid, -1, t);
        }
        WORK_COST
    }

    /// Block b and all within so many blocks of it, each with how far off it is.
    fn blocks_around(&self, b: usize, reach: i32, mut f: impl FnMut(usize, i32)) {
        let wide = self.signs.cols as i32;
        let high = self.posts.len() as i32 / wide;
        let (x, y) = (b as i32 % wide, b as i32 / wide);
        for v in (y - reach).max(0)..=(y + reach).min(high - 1) {
            for u in (x - reach).max(0)..=(x + reach).min(wide - 1) {
                f((v * wide + u) as usize, (u - x).abs().max((v - y).abs()));
            }
        }
    }

    /// Those of a family who watch i at this think less of it.
    fn seen_at_it(&mut self, i: usize, family: i32) {
        let mut saw = vec![];
        self.each_near(i, self.sight(), |j| {
            if self.household_of(j) == family && self.agents.asleep[j] <= 0 {
                saw.push(j);
            }
        });
        saw.into_iter().for_each(|j| self.resent(j, i, AFTER_BLOWS, HATES_THEFT));
    }

    /// What posts do and what weather does to them. `every` ticks have passed since the last time.
    pub(super) fn posts_speak(&mut self, every: i32) {
        for b in 0..self.posts.len() {
            let Post { family, sound, .. } = self.posts[b];
            if family >= 0 {
                let much = every as f64 * LIVES_THERE * POST_SPEAKS;
                let mut heard = vec![];
                self.blocks_around(b, 1, |n, far| {
                    let middle = |k: usize, end: usize| (k * BLOCK + BLOCK / 2).min(end - 1);
                    let y = middle(n / self.signs.cols, self.set.h);
                    let t = y * self.set.w + middle(n % self.signs.cols, self.set.w);
                    if far == 0 || self.map.kind[t] != SEA {
                        heard.push((n, if far == 0 { 1.0 } else { POST_AROUND }));
                    }
                });
                for (n, share) in heard {
                    self.holds.use_land(n, family, (much * share) as f32 * sound);
                }
            }
        }
    }

    pub(super) fn wear_posts(&mut self, every: i32) {
        for post in self.posts.iter_mut().filter(|p| p.family >= 0) {
            post.sound *= 1.0 - every as f32 * POST_WEARS;
            if post.sound < POST_FALLS {
                *post = NO_POST;
            }
        }
    }

    /// Is a stranger in sight who walks on land of i's family?
    pub fn trespassed(&self, i: usize) -> bool {
        if !self.set.has(LAND) || self.agents.age[i] < ADULT {
            return false;
        }
        let mut there = false;
        self.crowd.each(self.agents.x[i], self.agents.y[i], self.sight(), |j| {
            there |= j != i
                && self.agents.age[j] >= ADULT
                && self.known.get(i, j) < KNOWN
                && !self.is_ours(i, self.household_of(j))
                && self.own_hold(i, self.ground(j)) >= OWN_LAND;
        });
        there
    }
}
