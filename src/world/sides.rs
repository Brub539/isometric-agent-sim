//! Every planner runs its own side. It looks for what is wanted there and offers that, calls people for it as long as the village can
//! feed them, and has whoever is free go on with what somebody else had to leave. At dawn it is judged by what came of it. The head
//! weighs the sides against each other: those in most trouble in its eyes come first, and it sees to the worst of those that nobody
//! looks after. How word of a job gets around and who takes it is in jobs.rs.

use super::council::{usual, BROUGHT};
use crate::constants::*;
use crate::simulation::World;
use crate::world::Kind;

impl World {
    /// Does i have a seat beside the head planner of village v?
    pub(super) fn runs_a_side(&self, i: usize, v: usize) -> bool {
        self.has_planners && self.sides && self.villages.seats[v].contains(&self.agents.uid[i])
    }

    /// Who sees to this side of village v: its own planner, or the head.
    pub fn planner_of(&self, v: usize, side: usize) -> Option<usize> {
        self.row_of(self.villages.seats[v][side]).or_else(|| self.row_of(self.villages.planner[v]))
    }

    /// The sides of village v in the order in which its head planner weighs them, with how much trouble it sees there, from 0 to 1.
    pub fn weighs_sides(&self, head: usize, v: usize) -> Vec<(f64, usize)> {
        let seen = self.troubles_weighed(head, v);
        let plan = usize::try_from(self.villages.plan[v]).ok().map(|k| OPENINGS[k].asks);
        // What it has chosen to put up is work for builders, whoever asked for it.
        let raises = self.pays_for_steps() && usize::try_from(self.villages.plan[v]).is_ok_and(|k| self.is_built(k));
        let press = |side: usize| {
            let worst = PLANNERS[side].sees.iter().map(|&c| seen[c]).fold(0.0, f64::max);
            // What the village has set out for counts as much as a great trouble.
            if plan == Some(side) || side == BUILDING_SIDE && raises {
                worst.max(0.5) + 0.3
            } else {
                worst
            }
        };
        let mut all: Vec<(f64, usize)> = (1..N_PLANNERS).map(|side| (press(side), side)).collect();
        all.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)));
        all
    }

    /// The planners of village v look for what is wanted, each on its side.
    pub(super) fn sides_offer(&mut self, v: usize, pay: f64) {
        let Some(head) = self.row_of(self.villages.planner[v]) else { return };
        if self.storehouse(v).is_none() {
            return;
        }
        let turns = self.to_spare(v) < 1.0;
        // To keep the store and see to the work is work too, and has its own reward.
        let at_work = self.stewards_at_work(v).len();
        if at_work > 0 || self.looks_around(v, head) {
            let board = self.board_of(v);
            self.offer_seats(v, head, &board, pay, turns);
        }
        let mut alone = 0;
        // With a hall there is room for more on offer, and the side in most trouble has it.
        let mut more = self.board_of_hall(v, at_work);
        for (press, side) in self.weighs_sides(head, v) {
            let own = self.row_of(self.villages.seats[v][side]);
            if own.is_none() {
                alone += 1;
                if alone > HEAD_SEES_TO {
                    continue;
                }
            }
            let i = own.unwrap_or(head);
            if !self.looks_around(v, i) && !(i == head && at_work > 0) {
                continue;
            }
            let most = self.most_offers(i, v) + std::mem::take(&mut more);
            for _ in 0..LOOKS_AT_ONCE {
                let board = self.board_of(v);
                let theirs = board.iter().filter(|&&k| side_of(self.jobs.goal[k]) == side && !self.jobs.upkeep[k]).count();
                // For everyday work no more than its people can do: whoever else took it would leave their field for it.
                let crew = (0..N_CREWS).find(|&c| CREWS[c].asks == side).map(|c| {
                    let k = (N_OPENINGS + c) as i8;
                    2 + 2
                        * (0..self.agents.len())
                            .filter(|&j| {
                                self.agents.energy[j] > 0.0
                                    && self.agents.village[j] == v as i32
                                    && self.agents.called_for[j] == k
                            })
                            .count()
                });
                if theirs >= most.min(crew.unwrap_or(usize::MAX)) {
                    break;
                }
                let Some(k) = self.offer_of(side, i, v, &board, pay) else { break };
                // Who takes what goes by how much the village needs it, see calls.rs.
                self.jobs.press[k] = press.min(1.0) as f32;
                if turns || self.jobs.goal[k] == CARRY && self.jobs.good[k] == Good::Food as u8 {
                    self.in_turns(k);
                }
            }
        }
    }

    /// How many offers of one side i keeps an eye on.
    fn most_offers(&self, i: usize, v: usize) -> usize {
        let most = ((self.villages.grown[v] / HANDS_AN_OFFER) as usize)
            .clamp(SMALL_BOARD, GREAT_BOARD) as f64;
        ((BEGINNERS_BOARD + (1.0 - BEGINNERS_BOARD) * self.agents.practice[i][STEWARDSHIP]) * most)
            .ceil() as usize
    }

    /// i offers one more piece of work of this side, if anything is wanted there.
    fn offer_of(
        &mut self,
        side: usize,
        i: usize,
        v: usize,
        board: &[usize],
        pay: f64,
    ) -> Option<usize> {
        let (at, h) = (self.villages.tile[v] as usize, self.storehouse(v)?);
        let hut = self.homes.what[h] == 0;
        let on = |w: &World, goal: u8, t: usize| {
            board.iter().any(|&k| w.jobs.goal[k] == goal && w.jobs.tile[k] as usize == t)
        };
        let worth = |goal: u8| pay * usual(goal).1;
        match side {
            FOOD_SIDE => {
                if self.pays_farmers && self.offer_field_work(v, i, pay, board) {
                    return None;
                }
                if self.sends_carriers && !self.pays_farmers {
                    self.offer_carrying(v, i, pay, board);
                }
                if let Some((good, from, to, loads)) = self.to_be_brought(v, board, &[Good::Food]) {
                    return self.offer_errand(i, good, from, to, pay * AN_ARMFUL, loads);
                }
                let trees = self
                    .lacks_trees(at)
                    .filter(|_| !board.iter().any(|&k| self.jobs.goal[k] == PLANT_TREES))?;
                self.offer_work(i, PLANT_TREES, trees, None, worth(PLANT_TREES), false, 1)
            }
            STORE_SIDE => {
                let short = self
                    .hall_of(v)
                    .filter(|&c| self.lacks_barrels(c) > 0.0)
                    .map(|c| self.homes.tile[c] as usize);
                if let Some(t) = short.filter(|&t| !on(self, COOPER, t)) {
                    return self.offer_work(i, COOPER, t, None, worth(COOPER), false, 1);
                }
                if hut
                    && self.homes.barrels[h] < 4.0
                    && self.stored(v) > BARREL * (1.0 + self.homes.barrels[h].floor())
                    && !on(self, COOPER, at)
                {
                    return self.offer_work(i, COOPER, at, None, worth(COOPER), false, 1);
                }
                let goods: Vec<Good> =
                    BROUGHT.into_iter().filter(|&good| good != Good::Food).collect();
                let (good, from, to, loads) = self.to_be_brought(v, board, &goods)?;
                self.offer_errand(i, good, from, to, worth(CARRY), loads)
            }
            BUILDING_SIDE => {
                // Without its store there is no village.
                // What is worn is mended by the maintainers, and builders make it better.
                let kept_up = self.maintains && self.homes.strength[h] < MENDED_FROM;
                if hut
                    && self.homes.strength[h] < SOUND_HUT - 0.2
                    && !on(self, SETTLE, at)
                    && !kept_up
                {
                    return self.offer_work(i, SETTLE, at, None, worth(SETTLE), false, 1);
                }
                // A room that waits for its barrels is theirs to finish, too.
                let waits = self.hall_of(v).filter(|&c| self.pays_for_steps() && self.lacks_barrels(c) > 0.0);
                if let Some(t) = waits.map(|c| self.homes.tile[c] as usize).filter(|&t| !on(self, COOPER, t)) {
                    return self.offer_work(i, COOPER, t, None, worth(COOPER), false, 1);
                }
                if let Some(k) = self.see_to_cores_of(Some(side), i, v, board, pay) {
                    return Some(k);
                }
                if let Some(k) = self.offers_house(v, i, board, pay) {
                    return Some(k);
                }
                if let Some((j, t)) =
                    self.homeless(v, board).zip(super::council::plot(self, v, board))
                {
                    return self.offer_work(i, SETTLE, t, Some(j), worth(SETTLE), false, 1);
                }
                if let Some(k) = self.offers_house(v, i, board, pay) {
                    return Some(k);
                }
                if hut
                    && (SOUND_HUT - 0.2..HOUSE - SLIGHT).contains(&self.homes.strength[h])
                    && !on(self, MASON, at)
                {
                    return self.offer_work(i, MASON, at, None, worth(MASON), false, 1);
                }
                let t = self.hut_for_a_mason(v, board)?;
                self.offer_work(i, MASON, t, None, worth(MASON), false, 2)
            }
            CRAFT_SIDE => self.see_to_cores_of(Some(side), i, v, board, pay),
            SAFETY_SIDE => {
                if let Some(k) = self.see_to_cores_of(Some(side), i, v, board, pay) {
                    return Some(k);
                }
                let t = self.dry_home(v, board)?;
                self.offer_work(i, BRING_WATER, t, None, worth(BRING_WATER), false, 2)
            }
            HEALTH_SIDE => self.offers_burial(v, i, board, pay),
            FAR_SIDE => {
                if self.below.on && (self.to_spare(v) >= self.mines_from || self.can_spare(v) > 0) {
                    self.see_to_mines(v, i, pay, board);
                }
                None
            }
            _ => None,
        }
    }

    /// How many more of village v can do work that feeds nobody today, in the eyes of whoever looks after its food: a careful one
    /// keeps more people back. Less than nothing if there are too many already.
    pub fn can_spare(&self, v: usize) -> i32 {
        let Some(i) = self.planner_of(v, FOOD_SIDE) else { return 0 };
        let a = &self.agents;
        let grown: Vec<usize> = (0..a.len())
            .filter(|&j| a.energy[j] > 0.0 && a.village[j] == v as i32 && a.age[j] >= ADULT)
            .collect();
        let (n, well) = (grown.len() as f64, self.can_spare_any(v));
        let bold = if self.by_person { 1.25 - 0.5 * a.careful[i] } else { 1.0 };
        let most = (SPARES_AT_MOST * bold * well * n).round() as i32;
        most - grown.iter().filter(|&&j| a.called_for[j] >= 0).count() as i32
    }

    /// How well fed the grown people of village v are, as far as that says whom it can spare: 0 for nobody, 1 for as many as ever.
    fn can_spare_any(&self, v: usize) -> f64 {
        let a = &self.agents;
        let grown = (0..a.len())
            .filter(|&j| a.energy[j] > 0.0 && a.village[j] == v as i32 && a.age[j] >= ADULT);
        let (n, full) = grown.fold((0.0, 0.0), |(n, sum), j| {
            (n + 1.0, sum + ((a.energy[j] + a.broth[j]) / a.cap[j]).min(1.0))
        });
        ((full / f64::max(n, 1.0) - SPARES_FROM) / SPARES_ALL_AT).clamp(0.0, 1.0)
    }

    /// Calls somebody for the side that wants it most, or lets somebody go whom the village can't feed for it any more.
    pub(super) fn fill_crews(&mut self, v: usize) {
        let Some(head) = self.row_of(self.villages.planner[v]) else { return };
        let spare = self.can_spare(v);
        let a = &self.agents;
        if spare < -2 && self.can_spare_any(v) == 0.0 {
            // Whoever knows its trade the least goes back to its own work.
            let all = (0..a.len())
                .filter(|&i| a.energy[i] > 0.0 && a.village[i] == v as i32 && a.called_for[i] >= 0);
            let skill = |i: usize| a.practice[i][calling(a.called_for[i] as usize).trade];
            if let Some(i) = all.min_by(|&p, &q| skill(p).total_cmp(&skill(q)).then(p.cmp(&q))) {
                self.agents.called_for[i] = -1;
            }
            return;
        }
        if spare <= 0 {
            return;
        }
        let grown = self.villages.grown[v];
        let board = self.board_of(v);
        let has = |k: usize| {
            (0..a.len())
                .filter(|&i| {
                    a.energy[i] > 0.0 && a.village[i] == v as i32 && a.called_for[i] == k as i8
                })
                .count() as i32
        };
        let wants = |k: usize| {
            if k < N_OPENINGS {
                let open = OPENINGS[k].one_of > 0 && self.villages.ways[v] >> k & 1 == 1;
                let most = match k {
                    // One forge and one tower are work for one each, and a granary is filled by the carriers.
                    A_GRANARY_WAY => 0,
                    TOWER_WAY if self.pays_for_steps() && self.villages.ways[v] >> GUARDS_WAY & 1 == 1 => GUARDS,
                    // To raise pit and smithy takes more hands.
                    IRON_WAY if self.ironwork && !self.way_works(v, k) => HANDS_AT_ONE as i32,
                    IRON_WAY | TOWER_WAY => 1,
                    _ => i32::MAX,
                };
                return if open { (grown / OPENINGS[k].one_of).max(1).min(most) } else { 0 };
            }
            let of = |&&j: &&usize| {
                calling(k).goals.contains(&self.jobs.goal[j])
                    && self.jobs.way[j] < 0
                    && !self.jobs.upkeep[j]
            };
            let waits = board.iter().filter(of).count() as i32;
            ((waits + ONE_FOR - 1) / ONE_FOR).min((MOST_IN_A_CREW * grown as f64).ceil() as i32)
        };
        let order = self.weighs_sides(head, v);
        let press = |k: usize| order.iter().find(|o| o.1 == calling(k).asks).map_or(0.0, |o| o.0);
        let mut all: Vec<(f64, usize)> = (0..N_CALLINGS)
            .filter_map(|k| {
                let (has, wants) = (has(k), wants(k));
                // Whoever is missing altogether is missed most.
                (has < wants).then(|| (press(k) + 1.0 - has as f64 / wants as f64, k))
            })
            .collect();
        all.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)));
        for (_, k) in all {
            if self.calls_for(v, k) {
                return;
            }
        }
    }

    /// Work of what i was called for that waits for somebody on the board of its village: first what was begun, then the nearest.
    pub fn on_the_board(&self, i: usize, board: &[usize]) -> Option<usize> {
        let (x, y) = (self.agents.x[i], self.agents.y[i]);
        let begun = |j: usize| self.jobs.failed[j] > 0 || self.jobs.done[j] > 0.0;
        let far = |j: usize| {
            let (a, b) = self.map.grid.centre(self.jobs.tile[j] as usize);
            (a - x).hypot(b - y)
        };
        let tried = |j: usize| {
            self.agents.failed[i] == self.jobs.goal[j] && self.tick < self.agents.failed_until[i]
        };
        let was = self.agents.had_job[i];
        let all = board.iter().copied().filter(|&j| {
            self.is_called_to(i, j)
                && self.jobs.person[j] != self.agents.uid[i]
                && !tried(j)
                && self.can_be_hired(i, j)
        });
        all.map(|j| (self.jobs.number[j] != was, !begun(j), far(j), j))
            .min_by(|p, q| p.partial_cmp(q).unwrap())
            .map(|b| b.3)
    }

    /// At dawn: whose side got little done makes room for somebody else, and whose got much done is trusted more.
    pub fn judge_sides(&mut self, v: usize) {
        for side in 1..N_PLANNERS {
            let (ended, done) =
                (self.villages.side_ended[v][side], self.villages.side_done[v][side]);
            (self.villages.side_ended[v][side], self.villages.side_done[v][side]) =
                (0.5 * ended, 0.5 * done);
            let Some(i) =
                self.row_of(self.villages.seats[v][side]).filter(|_| ended >= JUDGED_FROM)
            else {
                continue;
            };
            let head = self.row_of(self.villages.planner[v]);
            if done < TOO_LITTLE_DONE * ended {
                self.villages.seats[v][side] = -1;
                if let Some(head) = head {
                    self.resent(head, i, 1.0 - HATES_BAD_PLANS, HATES_BAD_PLANS);
                }
                self.note(
                    Kind::Replaced,
                    self.agents.uid[i],
                    side as i32,
                    self.villages.tile[v] as usize,
                );
            } else if done >= WELL_DONE * ended {
                for j in 0..self.agents.len() {
                    if j != i
                        && self.agents.energy[j] > 0.0
                        && self.agents.village[j] == v as i32
                        && self.agents.age[j] >= ADULT
                    {
                        self.thank(j, i, LIKES_A_GOOD_DAY);
                    }
                }
            }
        }
    }
}
