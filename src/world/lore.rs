//! What people go through and come to know, each by itself: troubles that they lived through, places that they have seen, and ways of
//! the villages that they lived in. They tell each other of it. And what a village learns from the work that its people finish.
//! Nobody is told what to make of it: it only decides what a planner sees, see judge.rs.

use crate::constants::*;
use crate::simulation::World;
use crate::world::Kind;

/// Work that a village learns from, whoever does it.
fn teaches(goal: u8) -> bool {
    matches!(
        goal,
        SETTLE
            | MASON
            | TEND
            | GATHER
            | PUT_BY
            | CARRY
            | WALL
            | TOOL
            | SMITH
            | COOPER
            | FIREWOOD
            | MARK_LAND
            | BRING_WATER
            | SPEAR_MAKING
            | BOW_MAKING
            | RAISE
            | BURN_COAL
            | MAKE_DRUM
            | MINE
            | SHORE_UP
            | LAY_TRACK
            | CHASE
            | PLANT_TREES
            | ANSWER_FIRE
            | BURY
            | BURY_IN_BEAST
            | MAKE_PEN
            | BRING_ANIMAL
            | KEEP_ANIMALS
            | SLAUGHTER
            | BREAK_IN
            | DRIVE
            | BUILD_BOAT
            | FISHING
            | SAIL
    )
}

impl World {
    /// i has just finished what it was at. Its village learns from that, and less each time from the same.
    pub fn has_finished(&mut self, i: usize) {
        let goal = self.agents.goal[i];
        let Some(v) = self.village_of(i).filter(|_| self.has_planners && teaches(goal)) else {
            return;
        };
        let times = &mut self.villages.learnt[v][goal as usize];
        self.villages.lore[v] += 1.0 / (1.0 + *times as f64 / TEACHES_HALF_AFTER);
        *times += 1.0;
    }

    /// The level of village v, from 1: of the highest step that it has, or by what it knows where nothing is paid for.
    pub fn level_of(&self, v: usize) -> usize {
        if self.pays_for_steps() {
            let has = (0..N_OPENINGS).filter(|&k| self.villages.ways[v] >> k & 1 == 1);
            return has.map(|k| OPENINGS[k].level).max().unwrap_or(1);
        }
        let levels = if self.is_there(DUNG_WAY) { &KNOWS_FOR[..] } else { &KNEW_FOR[..] };
        levels.iter().filter(|&&from| self.villages.lore[v] >= from).count()
    }

    /// Once a tick: what people go through, see, and pass on.
    pub(super) fn live_and_learn(&mut self) {
        let fades = 0.5f32.powf(LIVES_EVERY as f32 / HALF_FORGOTTEN);
        for i in 0..self.agents.len() {
            if self.agents.energy[i] <= 0.0 || (self.tick + self.agents.uid[i]) % LIVES_EVERY != 0 {
                continue;
            }
            let now = self.goes_through(i);
            for (lived, now) in self.agents.lived[i].iter_mut().zip(now) {
                *lived = *lived * fades + if now { LEAVES_A_MARK * (1.0 - *lived) } else { 0.0 };
            }
            self.looks_about(i);
            if let Some(v) = self.village_of(i) {
                self.agents.ways[i] |= self.villages.ways[v];
            }
        }
        self.marks_of_events();
        self.tell_each_other();
        if self.tick % YEAR == (WINTER_ENDS * YEAR as f64) as i32 {
            for v in (0..self.villages.len()).filter(|&v| {
                self.villages.number[v] >= 0 && self.tick - self.villages.since[v] > YEAR / 2
            }) {
                self.villages.lore[v] += A_WINTER_COUNTS;
            }
        }
    }

    /// Which troubles i is in right now.
    fn goes_through(&self, i: usize) -> [bool; TROUBLES] {
        let a = &self.agents;
        let full = (a.energy[i] + a.broth[i]) / a.cap[i];
        let year = (self.tick % YEAR) as f64 / YEAR as f64;
        let home = usize::try_from(a.home[i]).ok();
        let at_work = matches!(a.goal[i], SETTLE | COOPER | MASON | RAISE | MINE | WALL | TOOL);
        let mut now = [false; TROUBLES];
        now[T_HUNGER] = full < 0.35;
        now[T_EMPTY] = (WINTER_BEGINS..WINTER_ENDS).contains(&year) && full < 0.55;
        now[T_SPOILS] = home.is_some_and(|t| self.room_left(t) < 0.0);
        now[T_TOIL] = a.goal[i] == TEND;
        now[T_BLUNT] = at_work && a.iron[i] * a.tool[i] < 0.3;
        now[T_BEASTS] = {
            let mut near = false;
            self.game_near.each(a.x[i], a.y[i], 5.0, |k| {
                near |= self.animals.kind[k] == HUNTER && self.gap2(i, k) < 25.0
            });
            near
        };
        now[T_FIRES] =
            self.blazes.iter().any(|&b| self.apart(self.tile(i), b as usize) <= NOTICES * NOTICES);
        now[T_ROOFS] = a.age[i] >= ADULT && home.is_none_or(|t| self.roof(t) < HUT);
        now[T_SICK] = a.sick[i] > 0 || (self.pots || self.healers) && a.poison[i] > 0.3;
        now
    }

    /// Whom something was done to remembers it, and so do the grown ones of its house.
    fn marks_of_events(&mut self) {
        for k in 0..self.events.len() {
            let e = self.events[k];
            if !matches!(
                e.kind,
                Kind::Struck | Kind::Robbed | Kind::Raided | Kind::Stole | Kind::Learnt
            ) {
                continue;
            }
            if e.kind == Kind::Learnt {
                if let Some(v) = self.row_of(e.who).and_then(|i| self.village_of(i)) {
                    self.villages.lore[v] += TAUGHT_COUNTS;
                }
                continue;
            }
            let Some(j) = self.row_of(e.whom) else { continue };
            let house = self.agents.house[j];
            for i in 0..self.agents.len() {
                let of = i == j
                    || house >= 0 && self.agents.house[i] == house && self.agents.age[i] >= ADULT;
                if of && self.agents.energy[i] > 0.0 {
                    let lived = &mut self.agents.lived[i][T_ROBBERS];
                    *lived += 2.0 * LEAVES_A_MARK * (1.0 - *lived);
                }
            }
        }
    }

    /// i notes what lies around it that a village could make something of.
    fn looks_about(&mut self, i: usize) {
        if self.is_below(i) {
            return;
        }
        let t = self.ground(i);
        let near =
            |n: i32| usize::try_from(n).ok().filter(|&n| self.apart(t, n) <= NOTICES * NOTICES);
        let mut seen = [None; PLACES_KNOWN];
        seen[ORE_SEEN] = near(self.map.vein[t]);
        seen[STONE_SEEN] = near(self.map.quarry[t]);
        seen[CATTLE_SEEN] = usize::try_from(self.agents.herd_at[i]).ok();
        seen[CAVE_SEEN] = self
            .below
            .doors
            .iter()
            .filter(|d| d.finds.iter().flatten().any(|f| f.cell >= 0))
            .find_map(|d| near(d.tile as i32));
        for (k, n) in seen.into_iter().enumerate() {
            if let Some(n) = n {
                self.agents.knows_of[i][k] = n as i32;
            }
        }
    }

    /// Of those who talk some tell each other of a place, or of what they went through.
    fn tell_each_other(&mut self) {
        let turn = self.tick / TALK_EVERY;
        for k in 0..self.talks.len() {
            let (i, j) = (self.talks[k].0 as usize, self.talks[k].1 as usize);
            if (turn + 31 * self.agents.uid[i] + 17 * self.agents.uid[j]) % ONE_TALK_IN == 0 {
                let (place, trouble) = (turn as usize % PLACES_KNOWN, turn as usize % TROUBLES);
                self.tells(i, j, place, trouble, COMES_ACROSS);
                self.tells(j, i, place, trouble, COMES_ACROSS);
            }
        }
    }

    /// j hears from i of a place that it does not know, and of a trouble that i has been through.
    pub(super) fn tells(&mut self, i: usize, j: usize, place: usize, trouble: usize, share: f32) {
        let a = &mut self.agents;
        if a.knows_of[j][place] < 0 {
            a.knows_of[j][place] = a.knows_of[i][place];
        }
        let more = a.lived[i][trouble] - a.lived[j][trouble];
        a.lived[j][trouble] += share * more.max(0.0);
    }

    /// Those who found village v bring the ways along that enough of them know.
    pub fn brings_ways(&mut self, v: usize) {
        if !self.has_planners {
            return;
        }
        self.villages.ways[v] |= FREE_WAYS;
        let a = &self.agents;
        let grown: Vec<usize> = (0..a.len())
            .filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT && a.village[i] == v as i32)
            .collect();
        let know = |k: usize| grown.iter().filter(|&&i| a.ways[i] >> k & 1 == 1).count();
        if self.pays_for_steps() {
            // There is room for one of them, so that a new village makes something of its own.
            let first = (0..N_OPENINGS).filter(|&k| OPENINGS[k].level == 1 && !OPENINGS[k].free && OPENINGS[k].part.is_none() && 4 * know(k) >= grown.len().max(1));
            if let Some(k) = first.max_by_key(|&k| (know(k), N_OPENINGS - k)) {
                self.villages.ways[v] |= 1 << k;
            }
            return;
        }
        for k in 0..N_OPENINGS {
            let know = know(k);
            if 4 * know >= grown.len().max(1) {
                self.villages.ways[v] |= 1 << k;
            }
        }
    }

    /// Village `into` takes over all that village `from` knows and has opened, as when two become one or the core of one is carried
    /// into the center of the other. Both rows have to be there. `from` forgets nothing by it: whoever ends that village does so
    /// afterwards. Nothing calls this yet.
    pub fn joins_ways(&mut self, into: usize, from: usize) {
        let w = &mut self.villages;
        let (more, less) = (w.lore[into].max(w.lore[from]), w.lore[into].min(w.lore[from]));
        // What the one that knew more has used up is used up.
        w.spent[into] = if w.lore[from] > w.lore[into] { w.spent[from] } else { w.spent[into] };
        w.lore[into] = more + LEARNS_FROM_OTHERS * less;
        for goal in 0..w.learnt[into].len() {
            w.learnt[into][goal] = w.learnt[into][goal].max(w.learnt[from][goal]);
        }
        w.ways[into] |= w.ways[from];
        w.stage[into] = w.stage[into].max(w.stage[from]);
        // What failed here may have worked there.
        w.in_vain[into] &= !w.ways[into];
        // All that is open now counts as chosen, so a joined village doesn't open the rest at once.
        w.chose[into] = w.chose[into].max((w.ways[into] & !FREE_WAYS).count_ones() as i32);
        if let Ok(k) = usize::try_from(w.plan[into]) {
            // learnt may have jumped, and this is not what its own people have done for the plan.
            self.villages.plan_had[into] = self.done_on_way(into, k);
        }
        for i in 0..self.agents.len() {
            if self.agents.energy[i] > 0.0 && self.agents.village[i] == into as i32 {
                self.agents.ways[i] |= self.villages.ways[into];
            }
        }
    }
}
