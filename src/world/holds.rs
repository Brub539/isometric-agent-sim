//! Whose land it is. A block of land is nobody's until somebody lives and works there, and then it
//! becomes theirs slowly: a visit counts for almost nothing, a few days of living there for nearly all
//! of it. What is not used is lost again as slowly. Families hold land, and the land of a village is
//! that of its families together. Where two of them use the same block both have a part of it, and it
//! is in dispute until one lets go.

use super::posts::Post;
use crate::constants::*;
use crate::simulation::World;

/// What one family has of a block. Family is a line, see `Agents::line`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hold {
    pub family: i32,
    /// From 0 to 1. All families together never have more than 1.
    pub how: f32,
}

const NONE: Hold = Hold { family: -1, how: 0.0 };

#[derive(Clone)]
pub struct Holds(pub Vec<[Hold; HOLDERS]>);

impl Holds {
    pub fn new(w: usize, h: usize) -> Self {
        Holds(vec![[NONE; HOLDERS]; w.div_ceil(BLOCK) * h.div_ceil(BLOCK)])
    }

    /// Somebody of a family does so much for its hold on block b: what is free goes to it, and more
    /// slowly what others have.
    pub fn use_land(&mut self, b: usize, family: i32, much: f32) {
        let all = &mut self.0[b];
        let k = all.iter().position(|h| h.family == family).unwrap_or_else(|| {
            let least = (1..HOLDERS).fold(0, |k, n| if all[n].how < all[k].how { n } else { k });
            // Whoever has the least there makes room for a new one.
            all[least] = Hold { family, how: 0.0 };
            least
        });
        let free = 1.0 - all.iter().map(|h| h.how).sum::<f32>();
        let mut won = much * free.max(0.0);
        for (_, h) in all.iter_mut().enumerate().filter(|(n, _)| *n != k) {
            let lost = much * WRESTS * h.how;
            h.how -= lost;
            won += lost;
        }
        all[k].how += won;
    }

    /// Time takes so much from every hold, and less where a post of that family stands.
    fn fade(&mut self, some: f32, posts: &[Post]) {
        for (all, post) in self.0.iter_mut().zip(posts) {
            for h in all {
                let kept = if h.family == post.family { POST_KEEPS * post.sound } else { 0.0 };
                h.how *= 1.0 - some * (1.0 - kept);
                if h.how < 0.005 {
                    *h = NONE;
                }
            }
        }
    }
}

impl World {
    /// The family for whose land i lives and works: that of the home it lives in, or else its own.
    pub fn household_of(&self, i: usize) -> i32 {
        let home = usize::try_from(self.agents.home[i]).ok().and_then(|t| self.home_on(t));
        home.map_or(self.agents.line[i], |h| self.homes.family[h])
    }

    /// Living somewhere counts, working there counts for more, and either for less the farther it is
    /// from home.
    pub(crate) fn settle_land(&mut self) {
        let every = self.every(MEET_EVERY);
        if self.tick % every == 0 {
            for i in 0..self.agents.len() {
                if self.agents.energy[i] <= 0.0 || self.agents.carried[i] {
                    continue;
                }
                let t = self.tile(i);
                let from_home = usize::try_from(self.agents.home[i]).map_or(LONG_ARM, |home| {
                    let (x, y) = self.map.grid.centre(home);
                    (x - self.agents.x[i]).hypot(y - self.agents.y[i])
                });
                let arm = 1.0 / (1.0 + (from_home / LONG_ARM).powi(2));
                let does = if self.agents.worked[i] { WORKS_LAND } else { 1.0 };
                let much = every as f64 * LIVES_THERE * does * arm;
                let (b, family) = (self.block_of(t), self.household_of(i));
                self.holds.use_land(b, family, much as f32);
                let turn = (self.tick / every + self.agents.uid[i]) % (ALLIES_EVERY / MEET_EVERY);
                if turn == 0 && self.set.has(LAND) {
                    self.find_allies(i);
                }
            }
            self.posts_speak(every);
        }
        let wear = self.every(WEAR_EVERY);
        if self.tick % wear == 0 {
            self.holds.fade(wear as f32 * LETS_GO, &self.posts);
            self.wear_posts(wear);
        }
    }

    /// What families have of the block of tile t.
    pub fn holds_at(&self, t: usize) -> &[Hold; HOLDERS] {
        &self.holds.0[self.block_of(t)]
    }
}
