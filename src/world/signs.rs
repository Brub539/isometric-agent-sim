//! What people leave behind on the ground just by being there. Signs show who used a place and how
//! lately, to anybody who looks. They wear off, so land that nobody walks on belongs to nobody.

use crate::constants::*;
use crate::simulation::World;

/// The tracks of one person in one block.
#[derive(Clone, Copy)]
pub struct Trail {
    pub uid: i32,
    /// Its row, as long as it lives.
    pub row: u32,
    /// From 0 to 1.
    pub fresh: f32,
}

const NONE: Trail = Trail { uid: -1, row: 0, fresh: 0.0 };

pub struct Signs {
    pub cols: usize,
    pub rows: usize,
    pub trails: Vec<[Trail; TRAILS]>,
}

impl Signs {
    pub fn new(w: usize, h: usize) -> Self {
        let (cols, rows) = (w.div_ceil(BLOCK), h.div_ceil(BLOCK));
        Signs { cols, rows, trails: vec![[NONE; TRAILS]; cols * rows] }
    }

    fn tread(&mut self, b: usize, uid: i32, row: u32) {
        let trails = &mut self.trails[b];
        let known = trails.iter().position(|t| t.uid == uid);
        let k = known.unwrap_or_else(|| {
            let least = (1..TRAILS).fold(0, |k, n| {
                if trails[n].fresh < trails[k].fresh { n } else { k }
            });
            // Whoever comes new treads out the faintest.
            trails[least] = Trail { uid, row, fresh: 0.0 };
            least
        });
        trails[k].fresh += TREADS * (1.0 - trails[k].fresh);
    }
}

impl World {
    #[inline]
    pub fn block_of(&self, t: usize) -> usize {
        t / self.set.w / BLOCK * self.signs.cols + t % self.set.w / BLOCK
    }

    pub(crate) fn leave_signs(&mut self) {
        if self.tick % MEET_EVERY == 0 {
            for i in 0..self.agents.len() {
                if self.agents.energy[i] > 0.0 && !self.agents.carried[i] {
                    let b = self.block_of(self.tile(i));
                    self.signs.tread(b, self.agents.uid[i], i as u32);
                }
            }
        }
        if self.tick % WEAR_EVERY == 0 {
            let left = if self.weather[0] > 0 { TRACKS_IN_RAIN } else { TRACKS_LAST };
            self.signs.trails.iter_mut().flatten().for_each(|t| t.fresh *= left);
        }
    }

    /// The signs in the block of tile t of those who still live: whose, by row, and how fresh.
    pub fn trails_at(&self, t: usize) -> impl Iterator<Item = (usize, f32)> + '_ {
        let of = |t: &Trail| (t.row as usize, t.fresh, t.uid);
        self.signs.trails[self.block_of(t)].iter().map(of).filter_map(|(row, fresh, uid)| {
            let lives = fresh > 0.02 && self.agents.uid[row] == uid && self.agents.energy[row] > 0.0;
            lives.then_some((row, fresh))
        })
    }
}
