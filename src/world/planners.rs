//! Planners. In every village the one whom its people trust most is its head planner. It chooses what the village opens next, one
//! thing at a time, and in a larger village it has others beside it, each with an eye on one side. For what is open it calls whoever
//! suits the work best, and the village keeps them fed. Who is called can say no, and who is not followed is replaced.
//! What they see and how they judge is in judge.rs, and what there is to choose in constants/planners.rs.

use crate::constants::*;
use crate::simulation::World;
use crate::world::owners::Whose;
use crate::world::Kind;

impl World {
    /// Is way k open to village v? Without locks everything is.
    pub fn has_way(&self, v: usize, k: usize) -> bool {
        !self.has_planners || !self.locks || self.villages.ways[v] >> k & 1 == 1
    }

    /// The same for somebody, who may live in no village.
    pub fn may_go(&self, village: i32, k: usize) -> bool {
        usize::try_from(village).map_or(true, |v| self.has_way(v, k))
    }

    /// Once a tick.
    pub(crate) fn run_planners(&mut self) {
        if !self.has_planners {
            return;
        }
        self.live_and_learn();
        for i in 0..self.agents.len() {
            let k = self.agents.called_for[i];
            if k >= 0
                && self.agents.job[i] >= 0
                && calling(k as usize).goals.contains(&self.agents.goal[i])
            {
                self.agents.worked_at[i] = self.tick;
            }
        }
        if self.tick % PLANS_EVERY != 0 {
            return;
        }
        self.let_go();
        for v in
            (0..self.villages.len()).filter(|&v| self.villages.number[v] >= 0).collect::<Vec<_>>()
        {
            if self.sides && self.tick % DAY == 0 {
                self.judge_sides(v);
            }
            self.seat_planners(v);
            self.teach_heir(v);
            self.look_after_plan(v);
            self.choose(v);
            self.iron_comes_with_a_mine(v);
            if self.calls_people && self.sides {
                self.fill_crews(v);
            } else if self.calls_people {
                self.call_people(v);
            }
        }
    }

    /// Who sits where. The head is whoever is trusted most. As the village grows it asks others to look after the sides that are in
    /// most trouble.
    pub fn seat_planners(&mut self, v: usize) {
        let head = self.villages.planner[v];
        if self.villages.seats[v][HEAD_SIDE] != head {
            let first = self.villages.sits_since[v] == -1;
            let taught = first || self.villages.heir[v] == head && head >= 0;
            (self.villages.seats[v][HEAD_SIDE], self.villages.sits_since[v]) =
                (head, if taught { self.tick - FINDS_ITS_FEET } else { self.tick });
            self.villages.heir[v] = -1;
            self.note(Kind::Seated, head, HEAD_SIDE as i32, self.villages.tile[v] as usize);
        }
        let Some(i) = self.row_of(head) else { return };
        for side in 1..N_PLANNERS {
            let sits = self
                .row_of(self.villages.seats[v][side])
                .filter(|&j| self.agents.village[j] == v as i32 && self.agents.uid[j] != head);
            if sits.is_none() {
                self.villages.seats[v][side] = -1;
            }
        }
        let most = if self.splits {
            SEATS.iter().filter(|s| self.villages.grown[v] >= s.0).map(|s| s.1).max().unwrap_or(0)
        } else {
            0
        };
        let sit = (1..N_PLANNERS).filter(|&side| self.villages.seats[v][side] >= 0).count();
        if sit >= most {
            return;
        }
        let seen = self.troubles_weighed(i, v);
        let press = |side: usize| {
            PLANNERS[side]
                .sees
                .iter()
                .map(|&c| seen[c])
                .fold(if side == FAR_SIDE { 0.4 } else { 0.0 }, f64::max)
        };
        let has = |side: usize| match side {
            HEALTH_SIDE => self.sides || self.pots || self.healers,
            _ => self.sides || PLANNERS[side].on,
        };
        let free = (1..N_PLANNERS)
            .filter(|&side| {
                has(side)
                    && self.is_for_clan(v, PLANNERS[side].clans)
                    && self.villages.seats[v][side] < 0
            });
        let Some(side) = free.max_by(|&p, &q| press(p).total_cmp(&press(q)).then(q.cmp(&p))) else {
            return;
        };
        let a = &self.agents;
        let trade = PLANNERS[side].trade;
        let fits = |j: usize| {
            a.energy[j] > 0.0
                && a.village[j] == v as i32
                && a.age[j] >= ADULT
                && j != i
                && !self.villages.seats[v].contains(&a.uid[j])
        };
        let good = |j: usize| {
            a.practice[j][trade] + 0.3 * a.gift[j][trade] + self.follows_word_of(i, j) as f64
        };
        let all = (0..a.len()).filter(|&j| fits(j) && self.would_hire(i, j));
        if let Some(j) = all.max_by(|&p, &q| good(p).total_cmp(&good(q)).then(q.cmp(&p))) {
            self.villages.seats[v][side] = self.agents.uid[j];
            self.note(
                Kind::Seated,
                self.agents.uid[j],
                side as i32,
                self.villages.tile[v] as usize,
            );
        }
    }

    /// The head takes somebody along who would be good at it, and tells them what it knows. That one finds its feet at once if it comes
    /// to be the head.
    fn teach_heir(&mut self, v: usize) {
        let Some(i) = self.row_of(self.villages.planner[v]).filter(|_| self.heirs) else { return };
        let a = &self.agents;
        let fits = |j: usize| {
            a.energy[j] > 0.0
                && a.village[j] == v as i32
                && a.age[j] >= HIRED_FROM
                && j != i
                && a.age[j] < a.age[i]
        };
        let heir = self.row_of(self.villages.heir[v]).filter(|&j| fits(j));
        let heir = heir.or_else(|| {
            if self.tick - self.villages.sits_since[v] < DAY / 2 {
                return None;
            }
            let good = |j: usize| {
                self.follows_word_of(i, j) as f64
                    + 0.5 * a.gift[j][STEWARDSHIP]
                    + a.practice[j][STEWARDSHIP]
            };
            (0..a.len())
                .filter(|&j| fits(j) && self.would_hire(i, j))
                .max_by(|&p, &q| good(p).total_cmp(&good(q)).then(q.cmp(&p)))
        });
        self.villages.heir[v] = heir.map_or(-1, |j| self.agents.uid[j]);
        let Some(j) = heir.filter(|&j| self.apart2(i, j) < VILLAGE_REACH * VILLAGE_REACH) else {
            return;
        };
        for place in 0..PLACES_KNOWN {
            self.tells(i, j, place, 0, 0.0);
        }
        for trouble in 0..TROUBLES {
            self.tells(i, j, 0, trouble, 0.1);
        }
        let (mine, theirs) =
            (self.agents.practice[i][STEWARDSHIP], self.agents.practice[j][STEWARDSHIP]);
        self.agents.practice[j][STEWARDSHIP] += 0.1 * (0.8 * mine - theirs).max(0.0);
    }

    /// Does what way k opens stand or run in village v by now?
    pub fn way_works(&self, v: usize, k: usize) -> bool {
        let way = &OPENINGS[k];
        if let Some(part) = way.part {
            return self.has_part(v, part);
        }
        if k == STONE_HALL_WAY {
            return self.has_stone_hall(v);
        }
        if k == GUARDS_WAY {
            let a = &self.agents;
            let looks_out = |i: &usize| a.energy[*i] > 0.0 && a.village[*i] == v as i32 && a.called_for[*i] == TOWER_WAY as i8;
            return (0..a.len()).filter(looks_out).count() > 1;
        }
        if !way.cores.is_empty() {
            return way
                .cores
                .iter()
                .all(|&c| self.core_of(v, c).is_some_and(|h| self.homes.sound[h]));
        }
        if matches!(k, POTS_WAY | HEALER_WAY | HERBS_WAY) {
            return self.done_on_way(v, k) > 0.0;
        }
        self.done_on_way(v, k) > self.villages.plan_had[v] + 0.5
    }

    /// How much village v has done so far of what belongs to way k.
    pub(super) fn done_on_way(&self, v: usize, k: usize) -> f32 {
        match k {
            DUNG_WAY => self.villages.dunged[v],
            WATER_WAY => 0.25 * self.villages.watered[v],
            DITCH_WAY => self.ditches.iter().filter(|d| d.ends && d.village == v as i32).count() as f32,
            POTS_WAY => (0..self.homes.len()).filter(|&h| self.homes.pot[h] > 0.0 && self.lives_in(h, v)).count() as f32,
            HEALER_WAY => (0..self.agents.len()).filter(|&i| self.agents.energy[i] > 0.0 && self.agents.village[i] == v as i32 && self.trade(i) == Some(HEALCRAFT)).count() as f32,
            HERBS_WAY => (0..self.homes.len()).filter(|&h| self.homes.herbs[h] > 0.0 && self.lives_in(h, v)).count() as f32,
            COVER_WAY => self.covers.iter().filter(|c| c.sound && c.village == v as i32).count() as f32,
            _ => OPENINGS[k].goals.iter().map(|&g| self.villages.learnt[v][g as usize]).sum(),
        }
    }

    /// Is the plan of village v done, or has it come to nothing? People remember whose it was.
    fn look_after_plan(&mut self, v: usize) {
        let Ok(k) = usize::try_from(self.villages.plan[v]) else { return };
        let works = self.way_works(v, k);
        if !works && self.tick - self.villages.plan_since[v] < self.plan_lasts(v, k) {
            return;
        }
        (self.villages.plan[v], self.villages.plan_ended[v]) = (-1, self.tick);
        self.note(
            if works { Kind::PlanDone } else { Kind::PlanFailed },
            self.villages.why[v][2],
            k as i32,
            self.villages.tile[v] as usize,
        );
        if !works {
            // It is free to choose something else.
            self.villages.ways[v] &= !(1 << k);
            self.villages.in_vain[v] |= 1 << k;
            self.villages.chose[v] -= 1;
        }
        let asked = self.row_of(self.villages.seats[v][OPENINGS[k].asks]);
        for i in [self.row_of(self.villages.why[v][2]), asked].into_iter().flatten() {
            for j in 0..self.agents.len() {
                if j == i
                    || self.agents.energy[j] <= 0.0
                    || self.agents.village[j] != v as i32
                    || self.agents.age[j] < ADULT
                {
                    continue;
                }
                if works {
                    self.thank(j, i, LIKES_GOOD_PLANS);
                } else if self.knows(i, j) >= KNOWN {
                    self.resent(j, i, 1.0 - HATES_BAD_PLANS, HATES_BAD_PLANS);
                }
            }
        }
        if !works {
            self.villages.seats[v][OPENINGS[k].asks] = -1;
        }
    }

    /// The head planner opens the next way, if the village is far enough for one more.
    fn choose(&mut self, v: usize) {
        let w = &self.villages;
        let waits = w.plan[v] >= 0 || !self.pays_for_steps() && w.chose[v] >= self.level_of(v) as i32;
        let Some(i) = self.row_of(w.planner[v]).filter(|&i| !waits && self.agents.asleep[i] <= 0)
        else {
            return;
        };
        let feet = FINDS_ITS_FEET as f64 * (1.0 - self.agents.practice[i][STEWARDSHIP]);
        if ((self.tick - w.sits_since[v]) as f64) < feet {
            return;
        }
        // The last one has to pay first: whoever builds gathers no food.
        let hungry = self.hungry_seen(i, v);
        let few = if self.pays_for_steps() { FEW_HUNGRY } else { 0.0 };
        if w.chose[v] > 0
            && self.tick - w.plan_ended[v] < PAYS_IN
            && hungry > (w.hungry_then[v] as f64 + AS_WELL_FED).max(few)
        {
            return;
        }
        let told = self
            .first_way
            .filter(|_| w.chose[v] == 0)
            .map(|k| (k, 1.0, [-1, 0, self.agents.uid[i]]));
        let mut mind = None;
        if self.pays_for_steps() && told.is_none() {
            mind = self.makes_up_its_mind(i, v);
            // What is out of reach for now it saves for, and says so.
            let saves = mind.filter(|(m, _)| m.buys != Some(m.wants));
            self.villages.saves_for[v] = saves.map_or(-1, |(m, _)| m.wants as i32);
            self.villages.saves_why[v] = saves.map_or([-1; 3], |(_, why)| why);
            let Some(_) = mind.and_then(|(m, _)| m.buys) else { return };
        }
        let bought = mind.and_then(|(m, why)| m.buys.map(|k| (k, m.worth, why)));
        let weighed = || if self.pays_for_steps() { None } else { self.weighs(i, v) };
        let Some((k, _, why)) = told.or(bought).or_else(weighed).filter(|c| c.1 >= WORTH_A_PLAN)
        else {
            return;
        };
        if self.pays_for_steps() {
            self.pays_for(v, k, mind.and_then(|(m, _)| m.gives_up));
        }
        let had = self.done_on_way(v, k);
        let w = &mut self.villages;
        w.ways[v] |= 1 << k;
        (w.chose[v], w.plan[v], w.plan_since[v], w.why[v], w.plan_had[v]) =
            (w.chose[v] + 1, k as i32, self.tick, why, had);
        w.hungry_then[v] = hungry as f32;
        self.note(Kind::Chose, self.agents.uid[i], k as i32, self.villages.tile[v] as usize);
    }

    /// Whoever opens a mine for its iron opens what makes something of it too, and gives up no other choice for that.
    pub fn iron_comes_with_a_mine(&mut self, v: usize) {
        let w = &self.villages;
        let shut = (w.ways[v] | w.in_vain[v]) >> IRON_WAY & 1 == 0;
        if self.ironwork && shut && w.ways[v] >> MINE_WAY & 1 == 1 && self.has_iron_near(v) {
            self.villages.ways[v] |= 1 << IRON_WAY;
        }
    }

    /// Does anybody know of iron around the store of village v, on the ground or behind a way in?
    pub fn has_iron_near(&self, v: usize) -> bool {
        let at = self.villages.tile[v] as usize;
        let kind = (IRONSTONE - FIRST_LODE) as usize;
        let near = |t: u32| (self.apart(at, t as usize) as f64).sqrt() <= VILLAGE_REACH;
        self.map.vein[at] >= 0 || self.iron_of(v).is_some() || self.below.doors.iter().any(|d| near(d.tile) && d.finds[0][kind].cell >= 0)
    }

    /// Does as much iron wait for a smith as it can work in a while? Without a smithy nobody can use any, so a little is enough.
    pub fn has_iron_enough(&self, v: usize) -> bool {
        let at = self.villages.tile[v] as usize;
        let smithy = self.core_of(v, 2).map(|h| self.homes.tile[h] as usize);
        let lies: f64 = smithy.into_iter().chain([at]).map(|t| self.ore_at(IRONSTONE, t)).sum();
        self.smithy_only && lies >= if self.way_works(v, IRON_WAY) { IRON_WAITS } else { 0.5 * IRON_WAITS }
    }

    /// The tile with iron from below that village v can use: in its smithy, in its store, or the nearest that lies in the open.
    pub fn iron_of(&self, v: usize) -> Option<usize> {
        let at = self.villages.tile[v] as usize;
        let smithy = self.core_of(v, 2).map(|h| self.homes.tile[h] as usize);
        let there = smithy.into_iter().chain([at]).find(|&t| self.ore_at(IRONSTONE, t) >= 0.5);
        let free = |whose: Whose| matches!(whose, Whose::Nobody) || whose == Whose::Village(self.villages.number[v]);
        there.or_else(|| {
            let lies = self.ore_lying().filter(|&(t, lode, whose)| lode == IRONSTONE && free(whose) && self.home_on(t as usize).is_none());
            let near = lies.map(|(t, ..)| (self.apart(at, t as usize), t as usize));
            near.filter(|n| (n.0 as f64).sqrt() <= VILLAGE_REACH).min().map(|n| n.1)
        })
    }

    /// Is i at the work that its village has called it for and keeps it fed for? It sees that through, but for real danger or need.
    pub fn is_on_duty(&self, i: usize) -> bool {
        let goal = self.agents.goal[i];
        let Some(way) = usize::try_from(self.agents.called_for[i]).ok().filter(|&k| self.ironwork && k < N_OPENINGS) else { return false };
        goal == RAISE || OPENINGS[way].goals.contains(&goal) && !matches!(goal, GUARD | SOUND_ALARM)
    }

    /// The core building that village v should raise, finish or mend next: of its plan first, then of its other ways.
    pub(super) fn next_core(&self, v: usize) -> Option<usize> {
        let plan = usize::try_from(self.villages.plan[v]).ok();
        let open =
            (0..N_OPENINGS).filter(|&k| self.villages.ways[v] >> k & 1 == 1 && Some(k) != plan);
        let lacks = |&c: &usize| {
            self.core_of(v, c).is_none_or(|h| !self.homes.sound[h] || self.lacks_work(h))
        };
        plan.into_iter().chain(open).flat_map(|k| OPENINGS[k].cores.iter().copied()).find(lacks)
    }

    /// Where hands are wanted for that, and how many.
    pub fn core_work(&self, v: usize) -> Option<(usize, usize)> {
        if !self.has_cores {
            return None;
        }
        let c = self.next_core(v)?;
        let (t, lacks) = match self.core_of(v, c) {
            Some(h) => (self.homes.tile[h] as usize, self.lacks_loads(h).iter().sum::<f64>()),
            None => (self.core_ground(v, c)?, self.loads_of(c).iter().sum::<f64>()),
        };
        Some((t, lacks.ceil().clamp(1.0, 4.0) as usize))
    }

    /// Has the village of i called it for this work?
    pub(super) fn is_called_to(&self, i: usize, k: usize) -> bool {
        let way = self.agents.called_for[i];
        way >= 0
            && self.agents.village[i] == self.jobs.village[k]
            && !self.jobs.upkeep[k]
            && (self.jobs.way[k] == way || calling(way as usize).goals.contains(&self.jobs.goal[k]))
    }

    /// Is i kept fed by its village, since it was called for something or plans for it?
    pub fn has_board(&self, i: usize) -> bool {
        self.has_planners
            && self.calls_people
            && (self.agents.called_for[i] >= 0
                || self
                    .village_of(i)
                    .is_some_and(|v| self.villages.seats[v].contains(&self.agents.uid[i])))
    }

    /// Whoever has found nothing to do for long, has turned to something else or lives elsewhere now is called no more.
    fn let_go(&mut self) {
        for i in 0..self.agents.len() {
            let Ok(k) = usize::try_from(self.agents.called_for[i]) else { continue };
            let a = &self.agents;
            let idle = self.tick - a.worked_at[i].max(a.called_at[i]) > LET_GO_AFTER;
            let open = |v: usize| k >= N_OPENINGS || self.has_way(v, k);
            let stays = a.energy[i] > 0.0
                && if self.sides {
                    // Whoever lives a little apart for a while, or helps out with something else, still has its calling.
                    let leads =
                        self.village_of(i).is_some_and(|v| self.villages.planner[v] == a.uid[i]);
                    !leads && self.village_of(i).is_none_or(open)
                } else {
                    a.trade[i] == calling(k).trade as i8 && self.village_of(i).is_some_and(open)
                };
            if self.sides && stays && a.trade[i] != calling(k).trade as i8 {
                self.agents.trade[i] = calling(k).trade as i8;
            }
            if idle || !stays {
                self.agents.called_for[i] = -1;
            }
        }
    }

    /// The village calls whoever suits it best for each way that runs, as many as it can do without in the fields.
    fn call_people(&mut self, v: usize) {
        let a = &self.agents;
        let ours = |i: usize| a.energy[i] > 0.0 && a.village[i] == v as i32 && a.age[i] >= ADULT;
        let full = |i: usize| (a.energy[i] + a.broth[i]) / a.cap[i];
        let grown: Vec<usize> = (0..a.len()).filter(|&i| ours(i)).collect();
        if grown.is_empty()
            || grown.iter().map(|&i| full(i).min(1.0)).sum::<f64>()
                < CALLS_FROM * grown.len() as f64
        {
            return;
        }
        let Some(k) = (0..N_OPENINGS)
            .filter(|&k| OPENINGS[k].one_of > 0 && self.villages.ways[v] >> k & 1 == 1)
            .find(|&k| {
                let has = grown.iter().filter(|&&i| a.called_for[i] == k as i8).count() as i32;
                // One smithy keeps one of them busy.
                let forges = self.ironwork && k == IRON_WAY && self.way_works(v, k);
                let one_of = if forges { A_SMITH_FOR } else { OPENINGS[k].one_of };
                has < (grown.len() as i32 / one_of).max(1)
            })
        else {
            return;
        };
        self.calls_for(v, k);
    }

    /// Calls whoever suits it best for this, a way or a crew. True if somebody came.
    pub(super) fn calls_for(&mut self, v: usize, k: usize) -> bool {
        let Some(head) = self.row_of(self.villages.planner[v]) else { return false };
        let a = &self.agents;
        let ours = |i: usize| a.energy[i] > 0.0 && a.village[i] == v as i32 && a.age[i] >= ADULT;
        let full = |i: usize| (a.energy[i] + a.broth[i]) / a.cap[i];
        let grown: Vec<usize> = (0..a.len()).filter(|&i| ours(i)).collect();
        let (trade, asks) = (calling(k).trade, calling(k).asks);
        let free = |i: usize| {
            a.called_for[i] < 0
                && !self.has_service(i)
                && i != head
                && a.pregnant[i] <= 0
                && a.children[i] < 2
                && a.sick[i] <= 0
                && full(i) >= FIT_TO_WORK
        };
        // A master of something else is not called away from it, and a planner only to what it looks after.
        let plans = |i: usize| {
            (1..N_PLANNERS).any(|side| self.villages.seats[v][side] == a.uid[i] && asks != side)
        };
        let other = |i: usize| {
            plans(i)
                || self.trade(i).is_some_and(|own| own != trade && a.practice[i][own] >= SKILLED)
        };
        let good = |i: usize| {
            a.practice[i][trade]
                + 0.5 * a.gift[i][trade]
                + 0.3 * (a.trade[i] == trade as i8) as u8 as f64
                + 0.2 * self.likes(i, head) as f64
                + if self.sides {
                    // Whoever is young has long to do it, and whoever keeps a field feeds people with that.
                    let keeps_field = a.chore[i] == TEND as i32 || a.field_at[i] >= 0;
                    HAS_LONG_TO_DO_IT * (1.0 - a.age[i] as f64 / STOPS_AT as f64).max(0.0)
                        - if keeps_field { KEEPS_A_FIELD } else { 0.0 }
                } else {
                    0.0
                }
        };
        let mut all: Vec<(f64, usize)> =
            grown.iter().filter(|&&i| free(i) && !other(i)).map(|&i| (good(i), i)).collect();
        all.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)));
        // Who thinks little of the head stays at its own work.
        let Some(&(_, i)) =
            all.iter().take(3).find(|&&(_, i)| self.follows_word_of(i, head) >= COMES_WHEN_CALLED)
        else {
            return false;
        };
        self.take_up_trade(i, trade);
        (self.agents.called_for[i], self.agents.called_at[i]) = (k as i8, self.tick);
        self.note(Kind::Called, self.agents.uid[i], k as i32, self.villages.tile[v] as usize);
        true
    }

    /// A sound hut of somebody of village v, whose walls could be of stone, if the village has set out for that: first of those who have
    /// done most for it.
    pub(super) fn hut_for_a_mason(&self, v: usize, board: &[usize]) -> Option<usize> {
        if !self.has_planners || self.villages.ways[v] >> STONE_WAY & 1 == 0 {
            return None;
        }
        let at = |goal: u8, t: u32| {
            board.iter().any(|&k| self.jobs.goal[k] == goal && self.jobs.tile[k] == t)
        };
        let fits = |&h: &usize| {
            (HUT..self.at_best(h) - SLIGHT).contains(&self.homes.strength[h])
                && self.homes.what[h] == 0
                && !at(MASON, self.homes.tile[h])
        };
        let owner = |h: usize| {
            self.row_of(self.homes.owner[h]).filter(|&j| self.agents.village[j] == v as i32)
        };
        let all = (0..self.homes.len()).filter(fits).filter_map(|h| {
            owner(h).map(|j| (self.credit_of(self.agents.house[j]), self.homes.strength[h], h))
        });
        all.max_by(|p, q| p.partial_cmp(q).unwrap()).map(|b| self.homes.tile[b.2] as usize)
    }

    /// Whoever was called for something and would rather pass the time or see to a field does its duty first, if there is any to do.
    pub fn turns_to_duty(&mut self, i: usize) -> bool {
        let may_wait = matches!(
            self.agents.goal[i],
            IDLE | VISIT
                | EXPLORE
                | TEND
                | SETTLE
                | WALL
                | MARK_LAND
                | PLANT_TREES
                | MASON
                | FIREWOOD
                | GATHER
        );
        // A smith whose smithy stands has a trade of its own, and leaves other work to others.
        let others = matches!(self.agents.goal[i], RAISE | BREAK_IN | BRING_ANIMAL | MINE | GUARD | CARRY | COOPER | HAUL_STONE | HANDIWORK);
        (may_wait || others && self.has_a_smithy(i)) && self.does_its_duty(i)
    }

    /// Is i called as a smith, where a pit and a smithy stand?
    fn has_a_smithy(&self, i: usize) -> bool {
        self.ironwork && self.agents.called_for[i] == IRON_WAY as i8 && self.village_of(i).is_some_and(|v| self.way_works(v, IRON_WAY))
    }

    /// i goes to the work that its village has called it for, as long as its day's work is not done. Nobody has to offer it first: it
    /// is kept fed for that.
    pub fn does_its_duty(&mut self, i: usize) -> bool {
        let (Ok(k), Some(v)) = (usize::try_from(self.agents.called_for[i]), self.village_of(i))
        else {
            return false;
        };
        let a = &self.agents;
        let fit = (a.energy[i] + a.broth[i]) / a.cap[i] >= CALLED_WORKS_FROM
            && a.sick[i] <= 0
            && a.hurt[i] < 0.35
            && self.weary(i) < 0.7;
        if !fit
            || a.ordered[i]
            || a.job[i] >= 0
            || !self.is_time_for_work(i, a.today[i] >= CALLED_WORKS)
            || self.light() < 0.3
            || self.reaps(i)
        {
            return false;
        }
        let board = self.board_of(v);
        if self.sides {
            // What is begun comes before anything new.
            if let Some(job) = self.on_the_board(i, &board) {
                return self.makes_ready(i) || self.take_job(i, job);
            }
            if k >= N_OPENINGS {
                return false;
            }
        }
        let Some(head) = self.row_of(self.villages.planner[v]) else { return false };
        let Some((goal, t, seam, goods)) = self.duty_of(v, k, &board) else { return false };
        let a = &self.agents;
        if a.failed[i] == goal && self.tick < a.failed_until[i] {
            return false;
        }
        if self.ironwork && self.eats_at_store(i, v) || self.makes_ready(i) {
            return true;
        }
        let pay = super::council::usual(goal).1;
        let job = match goods {
            Some((good, from, loads)) => self.offer_errand(head, good, from, t, pay, loads),
            None => self.offer_work(head, goal, t, None, pay, goal == GUARD, 1),
        };
        let Some(job) = job else { return false };
        (self.jobs.way[job], self.jobs.seam[job], self.jobs.turns[job]) = (k as i8, seam, true);
        // It has the work from the head itself, so no news of it has to get around first.
        self.hears_of(i, job);
        let takes = self.take_job(i, job);
        if !takes {
            self.strike_off(job);
        }
        takes
    }

    /// What there is to do for whoever village v has called for way k: a goal, where, which ore, and for goods what, from where and
    /// how many loads. First what has to stand for it.
    #[allow(clippy::type_complexity)]
    fn duty_of(
        &self,
        v: usize,
        k: usize,
        board: &[usize],
    ) -> Option<(u8, usize, i32, Option<(Good, Option<super::goods::Spot>, i32)>)> {
        let own = self.own_duty(v, k, board);
        if self.sides {
            return own;
        }
        own.or_else(|| {
            // Whoever has nothing to do in its own trade lends a hand with what the village builds.
            let (t, hands) = self.core_work(v)?;
            let there = board
                .iter()
                .filter(|&&j| self.jobs.goal[j] == RAISE && self.jobs.taken[j] > 0)
                .count();
            (there < hands).then_some((RAISE, t, -1, None))
        })
    }

    #[allow(clippy::type_complexity)]
    fn own_duty(
        &self,
        v: usize,
        k: usize,
        board: &[usize],
    ) -> Option<(u8, usize, i32, Option<(Good, Option<super::goods::Spot>, i32)>)> {
        let on = |goal: u8, t: usize| {
            board
                .iter()
                .filter(|&&j| {
                    self.jobs.goal[j] == goal
                        && self.jobs.tile[j] as usize == t
                        && self.jobs.taken[j] > 0
                })
                .count()
        };
        let at = |c: usize| self.core_of(v, c).map(|h| (h, self.homes.tile[h] as usize));
        for &c in OPENINGS[k].cores.iter().filter(|_| self.has_cores) {
            let place = match at(c) {
                Some((h, t)) => self.lacks_work(h).then_some(t),
                None => self.core_ground(v, c),
            };
            if let Some(t) = place.filter(|&t| on(RAISE, t) < if self.ironwork { HANDS_AT_ONE } else { 2 }) {
                return Some((RAISE, t, -1, None));
            }
        }
        match k {
            IRON_WAY => {
                let ((pit, by_pit), (smithy, forge)) = at(1).zip(at(2))?;
                // Nobody forges where there is no roof yet.
                if self.ironwork && !(self.homes.sound[pit] && self.homes.sound[smithy]) {
                    return None;
                }
                let coal = self.kept_in(pit, Good::Coal) + self.kept_in(smithy, Good::Coal);
                // The next charge burns while there is still some to forge with.
                let enough = if self.ironwork { NEXT_CHARGE } else { 1.0 };
                if coal < enough && self.homes.smolders[pit] <= 0 && on(BURN_COAL, by_pit) == 0 {
                    return Some((BURN_COAL, by_pit, -1, None));
                }
                let wanted = self.kept_in(smithy, Good::Blade) < RACK / 2.0
                    || self.kept_in(smithy, Good::Point) < POINTS_ROOM / 2.0;
                let ore = self.map.vein[forge] >= 0 || self.ironwork && self.iron_of(v).is_some();
                (coal >= self.facts[FORGE_TAKES]
                    && wanted
                    && ore
                    && on(SMITH, forge) == 0)
                    .then_some((SMITH, forge, -1, None))
            }
            MINE_WAY => self.what_to_dig(v).map(|(goal, t, seam)| (goal, t, seam, None)),
            TOWER_WAY => {
                let (tower, t) = at(3)?;
                if self.wants_drum(tower) && on(MAKE_DRUM, t) == 0 {
                    return Some((MAKE_DRUM, t, -1, None));
                }
                (on(GUARD, t) == 0).then_some((GUARD, t, -1, None))
            }
            DITCH_WAY if self.ditch_work(v).iter().any(|&t| on(RAISE, t) == 0) => {
                let t = self.ditch_work(v).into_iter().find(|&t| on(RAISE, t) == 0)?;
                Some((RAISE, t, -1, None))
            }
            COVER_WAY if self.cover_work(v).iter().any(|&t| on(RAISE, t) == 0) => {
                let t = self.cover_work(v).into_iter().find(|&t| on(RAISE, t) == 0)?;
                Some((RAISE, t, -1, None))
            }
            DITCH_WAY | COVER_WAY => self.bed_in_need(v, board).map(|t| (TEND, t, -1, None)),
            STONE_WAY => self.hut_for_a_mason(v, board).map(|t| (MASON, t, -1, None)),
            A_GRANARY_WAY => self
                .to_be_brought(v, board, &super::council::BROUGHT)
                .map(|(good, from, t, loads)| (CARRY, t, -1, Some((good, from, loads)))),
            _ => None,
        }
    }
}
