//! Who knows whom. People come to know those they live beside, whoever these descend from, and forget
//! those they no longer meet. So a family that parts becomes two peoples who are strangers, and
//! somebody who marries into a village belongs to it after a while. Nothing here says what anybody
//! should do about it.

use crate::constants::*;
use crate::simulation::World;

/// How well everyone knows everyone, from 0 to 1, by rows of people. It is the same both ways.
#[derive(Clone, Default)]
pub struct Known {
    span: usize,
    how: Vec<f32>,
}

impl Known {
    fn make_room(&mut self, n: usize) {
        if n <= self.span {
            return;
        }
        let span = n.next_power_of_two().max(64);
        let mut how = vec![0.0; span * span];
        for i in 0..self.span {
            how[i * span..i * span + self.span]
                .copy_from_slice(&self.how[i * self.span..(i + 1) * self.span]);
        }
        (self.span, self.how) = (span, how);
    }

    #[inline(always)]
    pub fn get(&self, i: usize, j: usize) -> f32 {
        if i.max(j) >= self.span {
            return 0.0;
        }
        self.how[i * self.span + j]
    }

    pub fn set(&mut self, i: usize, j: usize, how: f32) {
        self.make_room(i.max(j) + 1);
        self.how[i * self.span + j] = how;
        self.how[j * self.span + i] = how;
    }

    fn fade(&mut self, ticks: i32) {
        let left = 1.0 - ticks as f32 * FADES;
        self.how.iter_mut().for_each(|k| *k = if *k < 0.01 { 0.0 } else { *k * left });
    }
}

impl World {
    /// How well i knows j, from 0 for a stranger to 1.
    #[inline(always)]
    pub fn knows(&self, i: usize, j: usize) -> f32 {
        self.known.get(i, j)
    }

    /// Whoever strikes another is less of a friend to them, so quarrels can break up a group.
    pub(crate) fn estrange(&mut self, i: usize, j: usize) {
        let how = self.known.get(i, j);
        self.known.set(i, j, how * AFTER_BLOWS);
    }

    /// Those who land together know each other already.
    pub(crate) fn introduce_from(&mut self, first: usize) {
        let n = self.agents.len();
        self.known.make_room(n);
        for i in first..n {
            for j in first..i {
                if self.apart2(i, j) < BAND_ACROSS * BAND_ACROSS {
                    self.known.set(i, j, CAME_TOGETHER);
                }
            }
        }
        self.befriend_from(first);
    }

    /// Nobody knows newborn c yet but its parents.
    pub(crate) fn introduce(&mut self, c: usize) {
        self.known.make_room(self.agents.len());
        (0..self.agents.len()).for_each(|j| self.known.set(c, j, 0.0));
        for parent in [self.agents.mother_row[c], self.agents.father_row[c]] {
            if let Ok(p) = usize::try_from(parent) {
                self.known.set(c, p, CAME_TOGETHER);
            }
        }
    }

    pub(crate) fn get_acquainted(&mut self) {
        let (meet, forget) = (self.every(MEET_EVERY), self.every(FORGET_EVERY));
        if self.tick % meet != 0 {
            return;
        }
        if self.tick % forget == 0 {
            self.known.fade(forget);
        }
        for i in 0..self.agents.len() {
            if self.agents.energy[i] <= 0.0 {
                continue;
            }
            let (x, y) = (self.agents.x[i], self.agents.y[i]);
            let World { crowd, agents, known, .. } = self;
            crowd.each(x, y, TALKING, |j| {
                let (ex, ey) = (agents.x[j] - x, agents.y[j] - y);
                if j < i && agents.energy[j] > 0.0 && ex * ex + ey * ey <= TALKING * TALKING {
                    let how = known.get(i, j);
                    let along = agents.helps[i] == agents.uid[j] || agents.helps[j] == agents.uid[i];
                    let same = agents.goal_at[i] >= 0 && agents.goal_at[i] == agents.goal_at[j] && agents.goal[i] == agents.goal[j];
                    let more = if along || same { ALONGSIDE } else { 1.0 };
                    known.set(i, j, how + meet as f32 * more * GETS_TO_KNOW * (1.0 - how));
                }
            });
        }
    }
}
