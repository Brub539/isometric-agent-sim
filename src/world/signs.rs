//! What people leave behind on the ground just by being there. Signs show who used a place and how
//! lately, to anybody who looks. They wear off, so land that nobody walks on belongs to nobody.

use super::Kind;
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
    pub marks: Vec<Mark>,
}

impl Signs {
    pub fn new(w: usize, h: usize) -> Self {
        let (cols, rows) = (w.div_ceil(BLOCK), h.div_ceil(BLOCK));
        Signs {
            cols,
            rows,
            trails: vec![[NONE; TRAILS]; cols * rows],
            marks: vec![NO_MARK; cols * rows],
        }
    }

    fn tread(&mut self, b: usize, uid: i32, row: u32) {
        let trails = &mut self.trails[b];
        let known = trails.iter().position(|t| t.uid == uid);
        let k = known.unwrap_or_else(|| {
            let least =
                (1..TRAILS).fold(0, |k, n| if trails[n].fresh < trails[k].fresh { n } else { k });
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
            let rains = self.weather[0] > 0;
            let left = if rains { TRACKS_IN_RAIN } else { TRACKS_LAST };
            self.signs.trails.iter_mut().flatten().for_each(|t| t.fresh *= left);
            let left = if rains { MARKS_IN_RAIN } else { MARKS_LAST };
            self.signs.marks.iter_mut().for_each(|m| m.much *= left);
        }
    }

    /// The signs in the block of tile t of those who still live: whose, by row, and how fresh.
    pub fn trails_at(&self, t: usize) -> impl Iterator<Item = (usize, f32)> + '_ {
        let of = |t: &Trail| (t.row as usize, t.fresh, t.uid);
        self.signs.trails[self.block_of(t)].iter().map(of).filter_map(|(row, fresh, uid)| {
            let lives =
                fresh > 0.02 && self.agents.uid[row] == uid && self.agents.energy[row] > 0.0;
            lives.then_some((row, fresh))
        })
    }
}

/// Something put up on purpose, to be seen.
#[derive(Clone, Copy)]
pub struct Mark {
    pub uid: i32,
    pub row: u32,
    pub tile: u32,
    pub much: f32,
}

pub const NO_MARK: Mark = Mark { uid: -1, row: 0, tile: 0, much: 0.0 };

impl World {
    /// The mark in the block of tile t, if whoever made it still lives: its row, and how plain it is.
    pub fn mark_at(&self, t: usize) -> Option<(usize, f32)> {
        let m = self.signs.marks[self.block_of(t)];
        let row = m.row as usize;
        let lives = m.much > 0.02 && self.agents.uid[row] == m.uid && self.agents.energy[row] > 0.0;
        lives.then_some((row, m.much))
    }

    pub fn can_mark(&self, i: usize, t: usize) -> bool {
        let dry = self.map.kind[t] > FRESH;
        let done = self
            .mark_at(t)
            .is_some_and(|(j, much)| much > 0.95 && (i == j || self.knows(i, j) >= KNOWN));
        self.set.has(GROUPS) && dry && !done
    }

    /// Works on the mark of this block, or tears down that of somebody i doesn't know.
    pub fn put_up_mark(&mut self, i: usize, t: usize) -> f64 {
        if !self.can_mark(i, t) {
            return 0.0;
        }
        let b = self.block_of(t);
        let strange =
            self.mark_at(t).filter(|&(j, _)| i != j && self.knows(i, j) < KNOWN).is_some();
        let (uid, mark) = (self.agents.uid[i], &mut self.signs.marks[b]);
        let before = mark.much;
        if strange {
            mark.much -= MARKS_DOWN;
            if mark.much <= 0.0 {
                let whose = mark.uid;
                *mark = NO_MARK;
                self.note(Kind::Unmarked, uid, whose, t);
            }
        } else {
            let base = if self.mark_at(t).is_some() { before } else { 0.0 };
            let much = (base + MARKS_UP).min(1.0);
            self.signs.marks[b] = Mark { uid, row: i as u32, tile: t as u32, much };
            if base < 0.5 && much >= 0.5 {
                self.note(Kind::Marked, uid, -1, t);
            }
        }
        self.agents.worked[i] = true;
        WORK_COST
    }
}
