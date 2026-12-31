//! Posts that say whose land this is. One stands in a block of land at most. It holds what its family has there
//! while nobody is about, and weather wears it until somebody comes to renew it. Whoever wants to put up its
//! own where another stands has to take that one down first, and those who see it take it badly.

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

    /// How much of the land of tile t the family of i has.
    pub fn own_hold(&self, i: usize, t: usize) -> f32 {
        let family = self.household_of(i);
        self.holds_at(t).iter().find(|h| h.family == family).map_or(0.0, |h| h.how)
    }

    /// How much better i does something where it stands than on strange land.
    pub fn on_own_ground(&self, i: usize, much: f64) -> f64 {
        if self.set.has(LAND) {
            1.0 + much * self.own_hold(i, self.tile(i)) as f64
        } else {
            1.0
        }
    }

    /// Whose land that is over there, as far as i can tell from signs and posts.
    pub(super) fn see_land(&self, i: usize, t: usize, near: f32, place: &mut [f32; PLACE]) {
        if !self.set.has(LAND) {
            return;
        }
        let family = self.household_of(i);
        for h in self.holds_at(t).iter().filter(|h| h.family >= 0) {
            let q = if h.family == family { P_OWN_LAND } else { P_THEIR_LAND };
            place[q] = place[q].max(near * h.how);
        }
        if let Some(post) = self.post_at(t) {
            place[if post.family == family { P_OWN_POST } else { P_THEIR_POST }] =
                near * post.sound;
        }
    }

    /// Could a post of i stand on tile t, and is there none that will do for a while?
    pub fn may_post(&self, i: usize, t: usize) -> bool {
        let free = self.map.kind[t] > FRESH && self.home_on(t).is_none() && self.tiles.work[t] < 0;
        let family = self.household_of(i);
        self.set.has(LAND)
            && free
            && self.post_at(t).is_none_or(|p| p.family != family || p.sound < 0.6)
    }

    /// Can i work on a post here now?
    pub fn can_post(&self, i: usize, t: usize) -> bool {
        let family = self.household_of(i);
        let stands = self.post_at(t);
        let lacks = stands.is_none_or(|p| p.family != family || p.sound < 1.0);
        let strange = stands.is_some_and(|p| p.family != family);
        self.set.has(LAND) && lacks && (strange || self.has_wood(i, 1e-6))
    }

    /// Takes the post of others down, or puts up or renews its own. Returns the energy it took.
    pub fn work_on_post(&mut self, i: usize, t: usize) -> f64 {
        let pace = (0.5 + 0.5 * self.edge(i)) * self.pace_at(i, WOODWORK);
        self.practise(i, WOODWORK);
        let (b, family, uid) = (self.block_of(t), self.household_of(i), self.agents.uid[i]);
        let some = (pace / POST_WORK) as f32;
        self.agents.worked[i] = true;
        if self.posts[b].family >= 0 && self.posts[b].family != family {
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
        let tile = if post.family < 0 { t as i32 } else { post.tile };
        *post = Post { tile, family, sound: (was + some).min(1.0) };
        if was < POST_DONE && self.posts[b].sound >= POST_DONE {
            self.note(Kind::Posted, uid, -1, t);
        }
        WORK_COST
    }

    /// Those of a family who watch i at this think less of it.
    fn seen_at_it(&mut self, i: usize, family: i32) {
        let mut saw = vec![];
        self.each_near(i, self.sight(), |j| {
            if self.household_of(j) == family && self.agents.asleep[j] <= 0 {
                saw.push(j);
            }
        });
        saw.into_iter().for_each(|j| self.estrange(i, j));
    }

    /// What posts do and what weather does to them. `every` ticks have passed since the last time.
    pub(super) fn posts_speak(&mut self, every: i32) {
        for b in 0..self.posts.len() {
            let Post { family, sound, .. } = self.posts[b];
            if family >= 0 {
                let much = every as f64 * LIVES_THERE * POST_SPEAKS;
                self.holds.use_land(b, family, much as f32 * sound);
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
        let family = self.household_of(i);
        let mut there = false;
        self.crowd.each(self.agents.x[i], self.agents.y[i], self.sight(), |j| {
            there |= j != i
                && self.agents.age[j] >= ADULT
                && self.known.get(i, j) < KNOWN
                && self
                    .holds_at(self.tile(j))
                    .iter()
                    .any(|h| h.family == family && h.how >= OWN_LAND)
                && self.household_of(j) != family;
        });
        there
    }
}
