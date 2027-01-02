//! How far each group of people has come: which buildings stand and which trades somebody lives by (see
//! constants/advances.rs), since when, and how every try at them ended. It only looks. Nobody on the island is told any of
//! it, and nothing there depends on it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::chronicle::Standing;
use crate::constants::*;
use crate::goals::{FETCHES_FOOD, FETCHES_SALT, FETCHES_WOOD};
use crate::simulation::World;
use crate::world::owners::Whose;
use crate::world::Kind;

/// How a try ended: what somebody had set out for, until they set out for something else.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum End {
    Finished,
    /// They went for wood, stone or ore and there was none to be had.
    NoGoods,
    /// It could not be gone on with for another reason: the place was taken, the way was blocked, somebody was quicker.
    Stuck,
    Hungry,
    /// Thirst, cold, tiredness, a wound.
    Need,
    /// A blow, a hunter, strangers, a fire.
    Startled,
    /// A child cried, somebody courted or gave something, an alarm.
    Called,
    /// Night fell or day broke, or a storm.
    Hour,
    /// They thought again after a while, and something else seemed better.
    Changed,
    Died,
}
pub const ENDS: usize = 10;
pub const END_NAMES: [&str; ENDS] = [
    "finished", "no_goods", "stuck", "hungry", "need", "startled", "called", "hour", "changed",
    "died",
];

/// A bed of so many squares is a field, and so many pieces a wall.
const A_FIELD: usize = BEDS_OF_A_FIELD;
const A_WALL: usize = 6;
/// The share of its daylight that somebody gives to trades, and the share of that which goes to one of them, from which on that
/// one is what it lives by, counted over two days [chosen].
const AT_TRADES: f64 = 0.2;
const MOSTLY_ONE: f64 = 0.667;
/// Dawns in a row at which that was found, from which on somebody lives by it. Fewer, and it has only tried it.
const KEEPS_AT_IT: u16 = 3;
/// Ticks of daylight that have to be known of somebody for that.
const KNOWN_FOR: f64 = 200.0;
/// Ticks for which a mine counts as worked after ore was broken there.
const STILL_WORKED: i32 = 2 * DAY;
const N_TRADES: usize = N_ADVANCES - FIRST_TRADE;

/// How one group stands with one advance.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    /// The ticks in which all that it needs was there, in which somebody first set out for it, and in which it was first there. -1 for never.
    pub open: i32,
    pub begun: i32,
    pub first: i32,
    /// How many there are now, and were at most.
    pub now: u16,
    pub most: u16,
    /// How many looks found it there.
    pub held: u32,
    pub ends: [u32; ENDS],
    /// Ticks that people were at it.
    pub worked: u32,
    /// For a trade: the tick in which somebody first gave two days to it, without having to stay at it, that in which the world
    /// first counted somebody as of this trade (`Agents::trade`), and how many it does now. -1 for never, and for what is no trade of the world.
    pub tried: i32,
    pub known: i32,
    pub know: u16,
    /// Pieces of work on it that the village offered, and how many of them somebody took.
    pub offered: u32,
    pub taken: u32,
}

impl Default for Mark {
    fn default() -> Self {
        Mark {
            open: -1,
            begun: -1,
            first: -1,
            now: 0,
            most: 0,
            held: 0,
            ends: [0; ENDS],
            worked: 0,
            tried: -1,
            known: -1,
            know: 0,
            offered: 0,
            taken: 0,
        }
    }
}

/// What is known of one group.
#[derive(Clone, Debug)]
pub struct Come {
    pub since: i32,
    pub until: i32,
    pub marks: [Mark; N_ADVANCES],
    /// The most grown people that it had, and how many it has.
    pub most_grown: usize,
    pub grown: usize,
    /// Looks in all, and those at which it had a store, its grown people were well fed enough for a village to offer work on its
    /// buildings, its store had food to spare for miners, and there was ore below within reach.
    pub looks: u32,
    pub stored: u32,
    pub fed: u32,
    pub spare: u32,
    pub ore: u32,
    /// Grown people by daylight, in ticks.
    pub daylight: f64,
    /// Loads of ore that they broke below ground, and brought home from there, and pieces of iron that they made.
    pub won: u32,
    pub hauled: u32,
    pub forged: u32,
}

impl Come {
    fn new(tick: i32) -> Self {
        Come {
            since: tick,
            until: tick,
            marks: [Mark::default(); N_ADVANCES],
            most_grown: 0,
            grown: 0,
            looks: 0,
            stored: 0,
            fed: 0,
            spare: 0,
            ore: 0,
            daylight: 0.0,
            won: 0,
            hauled: 0,
            forged: 0,
        }
    }

    /// Is all there that it needs first?
    pub fn is_open(&self, k: usize) -> bool {
        ADVANCES[k].needs.iter().all(|&n| self.marks[n].now > 0) && self.grown >= ADVANCES[k].grown
    }
}

/// What somebody is at, to see when it ends.
#[derive(Clone, Copy, Default)]
struct Try {
    uid: i32,
    goal: u8,
    since: i32,
    step: u8,
    building: Option<usize>,
    trade: Option<usize>,
}

/// Ticks by day that somebody gave to each trade, and all of them: yesterday and today.
#[derive(Clone, Copy, Default)]
struct Days([[u16; N_TRADES + 1]; 2]);

#[derive(Default)]
pub struct Advances {
    pub groups: BTreeMap<i32, Come>,
    tries: Vec<Try>,
    days: HashMap<i32, Days>,
    /// What somebody gave most of its work to, by uid, as it was found at the last dawn, and at how many dawns in a row.
    lives_by: HashMap<i32, (usize, u16)>,
    /// The group and the advances of each offer, by its number, and whether somebody took it.
    offers: HashMap<i32, (i32, [Option<usize>; 2], bool)>,
    /// When each group last broke ore below ground.
    mined: BTreeMap<i32, i32>,
}

/// The rows of the parts of a village center, by their numbers in PARTS_OF_CENTER: those that have one.
const OF_HALL: [(u8, usize); 5] = [
    (HALL, TO_HALL),
    (STOREROOM, TO_HALL_STORE),
    (WORKSHOP, TO_HALL_WORKSHOP),
    (CELLAR, TO_CELLAR),
    (WATCH, TO_HALL_TOWER),
];

/// The part of the center on tile t that is being built, or the hall.
fn part_of_hall(w: &World, t: usize) -> usize {
    let begun = w.home_on(t).and_then(|h| w.begun_part(h)).map_or(HALL, |p| p.kind);
    OF_HALL.iter().find(|of| of.0 == begun).map_or(TO_HALL, |of| of.1)
}

/// The building that i works on when it is at this goal there.
fn building_of(w: &World, goal: u8, at: i32) -> Option<usize> {
    Some(match goal {
        SETTLE => TO_HUT,
        MASON => TO_HOUSE,
        TEND => TO_FIELD,
        COOPER => TO_BARREL,
        MAKE_PEN => TO_PEN,
        BRING_ANIMAL | DRIVE | BREAK_IN => TO_PLOW,
        BUILD_BOAT => TO_BOAT,
        MINE | SHORE_UP | LAY_TRACK => TO_MINE,
        WALL => TO_WALL,
        BURY | BURY_IN_BEAST => TO_GRAVES,
        MAKE_DRUM => TO_DRUM,
        RAISE => match usize::try_from(at).ok()? {
            t if w.raises_at(t) == THE_CENTER => part_of_hall(w, t),
            t => TO_GRANARY + w.raises_at(t),
        },
        _ => return None,
    })
}

/// The trade that this is work of, by the table.
fn trade_of(goal: u8, keeps_store: bool) -> Option<usize> {
    if goal == GUARD {
        // To keep the store and see to the work is the steward's. To stand watch is not.
        return Some(if keeps_store { TO_STEWARD } else { TO_GUARD });
    }
    // Whoever mines practises as a mason so far: see council.rs.
    [
        TO_MINER, TO_BUILDER, TO_MASON, TO_SMITH, TO_FARMER, TO_HUNTER, TO_CARRIER, TO_HERDER,
        TO_FISHER, TO_GUARD,
    ]
    .into_iter()
    .find(|&k| ADVANCES[k].goals.contains(&goal))
}

impl Advances {
    /// After every tick. `of`: the group of each person, by uid.
    pub fn note(&mut self, w: &World, of: &BTreeMap<i32, i32>) {
        let a = &w.agents;
        let light = w.light() > 0.3;
        self.tries.resize(a.len(), Try { uid: -1, ..Try::default() });
        for i in 0..a.len() {
            let was = self.tries[i];
            let alive = a.energy[i] > 0.0;
            let same = alive && a.uid[i] == was.uid;
            if was.uid >= 0 && !(same && a.goal[i] == was.goal && a.goal_since[i] == was.since) {
                self.ended(w, i, was, same, of);
                self.tries[i].uid = -1;
            }
            if !alive || a.age[i] < ADULT {
                continue;
            }
            let keeps =
                w.job_of(i).is_some_and(|k| w.jobs.goal[k] == GUARD && w.jobs.person[k] >= 0);
            if self.tries[i].uid < 0 {
                let (goal, at) = (a.goal[i], a.goal_at[i]);
                self.tries[i] = Try {
                    uid: a.uid[i],
                    goal,
                    since: a.goal_since[i],
                    step: 0,
                    building: building_of(w, goal, at),
                    trade: if w.is_healing(i) {
                        Some(TO_HEALER)
                    } else if a.serves[i] {
                        w.trade(i).map(|t| OF_TRADE[t])
                    } else if w.keeps_up(i) {
                        Some(TO_MAINTAINER)
                    } else {
                        trade_of(goal, keeps)
                    },
                };
                let now = self.tries[i];
                if let Some(c) = of.get(&a.uid[i]).and_then(|g| self.groups.get_mut(g)) {
                    for k in [now.building, now.trade].into_iter().flatten() {
                        let begun = &mut c.marks[k].begun;
                        *begun = if *begun < 0 { w.tick } else { *begun };
                    }
                }
            }
            self.tries[i].step = a.goal_step[i];
            if a.asleep[i] > 0 {
                continue;
            }
            let now = self.tries[i];
            if let Some(c) = of.get(&a.uid[i]).and_then(|g| self.groups.get_mut(g)) {
                for k in [now.building, now.trade].into_iter().flatten() {
                    c.marks[k].worked += 1;
                }
                c.daylight += light as u8 as f64;
            }
            if light {
                let today = &mut self.days.entry(a.uid[i]).or_default().0[1];
                today[N_TRADES] += 1;
                if let Some(k) = now.trade {
                    today[k - FIRST_TRADE] += 1;
                }
            }
        }
        self.read_offers(w, of);
        for e in &w.events {
            let Some(&g) = of.get(&e.who) else { continue };
            let Some(c) = self.groups.get_mut(&g) else { continue };
            match e.kind {
                Kind::Delved if e.whom >= FIRST_LODE as i32 => {
                    c.won += 1;
                    self.mined.insert(g, w.tick);
                }
                Kind::Hauled => c.hauled += 1,
                Kind::Forged => c.forged += 1,
                _ => {}
            }
        }
        if w.tick % DAY == 0 {
            self.dawn(w);
        }
    }

    fn ended(&mut self, w: &World, i: usize, was: Try, same: bool, of: &BTreeMap<i32, i32>) {
        let Some(c) = of.get(&was.uid).and_then(|g| self.groups.get_mut(g)) else { return };
        let a = &w.agents;
        let how = if !same {
            End::Died
        } else {
            match a.goal_why[i] {
                DONE => End::Finished,
                STUCK
                    if (FETCHES_WOOD..FETCHES_FOOD).contains(&was.step)
                        || was.step == FETCHES_SALT =>
                {
                    End::NoGoods
                }
                STUCK => End::Stuck,
                IN_NEED => {
                    let food = (a.energy[i] + a.broth[i]) / a.cap[i];
                    let water = a.water[i] / WATER_FULL;
                    if food < 0.6 && food <= water + 0.1 {
                        End::Hungry
                    } else {
                        End::Need
                    }
                }
                STARTLED => End::Startled,
                CALLED => End::Called,
                NEW_HOUR => End::Hour,
                _ => End::Changed,
            }
        };
        for k in [was.building, was.trade].into_iter().flatten() {
            c.marks[k].ends[how as usize] += 1;
        }
    }

    /// The board: an offer has a number for as long as it stands.
    fn read_offers(&mut self, w: &World, of: &BTreeMap<i32, i32>) {
        let j = &w.jobs;
        for k in (0..j.len()).filter(|&k| j.number[k] >= 0) {
            let offer = match self.offers.get_mut(&j.number[k]) {
                Some(offer) => offer,
                None => {
                    let Some(&g) = of.get(&j.by[k]) else { continue };
                    let what = [
                        building_of(w, j.goal[k], j.tile[k] as i32),
                        if j.upkeep[k] { Some(TO_MAINTAINER) } else { trade_of(j.goal[k], j.person[k] >= 0) },
                    ];
                    if let Some(c) = self.groups.get_mut(&g) {
                        what.into_iter().flatten().for_each(|k| c.marks[k].offered += 1);
                    }
                    self.offers.entry(j.number[k]).or_insert((g, what, false))
                }
            };
            if !offer.2 && (j.taken[k] > 0 || j.done[k] > 0.0) {
                offer.2 = true;
                if let Some(c) = self.groups.get_mut(&offer.0) {
                    offer.1.into_iter().flatten().for_each(|k| c.marks[k].taken += 1);
                }
            }
        }
        if w.tick % DAY == 0 {
            let still: BTreeSet<i32> =
                (0..j.len()).filter(|&k| j.number[k] >= 0).map(|k| j.number[k]).collect();
            self.offers.retain(|number, _| still.contains(number));
        }
    }

    /// Who lived by what in the last two days.
    fn dawn(&mut self, w: &World) {
        let living: BTreeSet<i32> = (0..w.agents.len())
            .filter(|&i| w.agents.energy[i] > 0.0)
            .map(|i| w.agents.uid[i])
            .collect();
        self.days.retain(|uid, _| living.contains(uid));
        let before = std::mem::take(&mut self.lives_by);
        for (&uid, days) in &mut self.days {
            let sum = |k: usize| (days.0[0][k] + days.0[1][k]) as f64;
            let all: f64 = (0..N_TRADES).map(sum).sum();
            let best =
                (0..N_TRADES).max_by(|&p, &q| sum(p).total_cmp(&sum(q)).then(q.cmp(&p))).unwrap();
            if sum(N_TRADES) > KNOWN_FOR
                && all > AT_TRADES * sum(N_TRADES)
                && sum(best) > MOSTLY_ONE * all
            {
                let k = FIRST_TRADE + best;
                let dawns = before
                    .get(&uid)
                    .filter(|was| was.0 == k)
                    .map_or(1, |was| was.1.saturating_add(1));
                self.lives_by.insert(uid, (k, dawns));
            }
            days.0 = [days.0[1], [0; N_TRADES + 1]];
        }
    }

    /// What somebody lives by.
    pub fn trade_of(&self, uid: i32) -> Option<usize> {
        self.lives_by.get(&uid).filter(|by| by.1 >= KEEPS_AT_IT).map(|by| by.0)
    }

    /// Counts what each of these groups has. `rows`: its people.
    pub fn look(&mut self, w: &World, standings: &[Standing], rows: &BTreeMap<i32, Vec<usize>>) {
        for s in standings {
            let has = self.count(w, s, &rows[&s.group]);
            let c = self.groups.entry(s.group).or_insert_with(|| Come::new(w.tick));
            (c.until, c.grown, c.most_grown) = (w.tick, s.grown, c.most_grown.max(s.grown));
            c.looks += 1;
            for (m, &now) in c.marks.iter_mut().zip(&has) {
                m.now = now as u16;
                m.most = m.most.max(m.now);
                m.held += (now > 0) as u32;
                if now > 0 && m.first < 0 {
                    m.first = w.tick;
                }
            }
            let first = |since: &mut i32| *since = if *since < 0 { w.tick } else { *since };
            c.marks.iter_mut().for_each(|m| m.know = 0);
            for &i in &rows[&s.group] {
                if let Some(&(k, _)) = self.lives_by.get(&w.agents.uid[i]) {
                    first(&mut c.marks[k].tried);
                }
                if let Some(t) = w.trade(i) {
                    let m = &mut c.marks[OF_TRADE[t]];
                    m.know += 1;
                    first(&mut m.known);
                }
            }
            for k in 0..N_ADVANCES {
                if c.marks[k].open < 0 && c.is_open(k) {
                    c.marks[k].open = w.tick;
                }
            }
            let a = &w.agents;
            let grown = || rows[&s.group].iter().filter(|&&i| a.age[i] >= ADULT);
            let full: f64 = grown().map(|&i| (a.energy[i] / a.cap[i]).min(1.0)).sum::<f64>()
                / s.grown.max(1) as f64;
            c.fed += (full >= w.facts[CORES_FROM]) as u32;
            if let Some(v) = village_row(w, s.village) {
                let (x, y) = w.map.grid.centre(w.villages.tile[v] as usize);
                let near = |t: u32| {
                    let (u, v) = w.map.grid.centre(t as usize);
                    (u - x).hypot(v - y) <= VILLAGE_REACH - 1.0
                };
                c.stored += 1;
                c.spare += (w.to_spare(v) >= w.mines_from) as u32;
                c.ore += w
                    .below
                    .doors
                    .iter()
                    .any(|d| near(d.tile) && d.finds[0].iter().any(|f| f.cell >= 0))
                    as u32;
            }
        }
    }

    fn count(&self, w: &World, s: &Standing, rows: &[usize]) -> [usize; N_ADVANCES] {
        let (a, h) = (&w.agents, &w.homes);
        let mut n = [0; N_ADVANCES];
        let owners: BTreeSet<i32> = rows.iter().map(|&i| a.uid[i]).collect();
        let houses: BTreeSet<i32> = rows.iter().map(|&i| a.house[i]).collect();
        let village = village_row(w, s.village);
        let mut places = BTreeSet::new();
        let (sx, sy) = s.middle;
        for k in (0..h.len()).filter(|&k| h.strength[k] > 0.0) {
            let common = village.is_some_and(|v| h.village[k] == v as i32);
            if !common && !owners.contains(&h.owner[k]) {
                continue;
            }
            n[TO_BARREL] += h.barrels[k] as usize;
            n[TO_DRUM] += (h.drum[k] > 0.0) as usize;
            if h.what[k] == 0 && !common {
                n[TO_HUT] += (h.strength[k] >= HUT) as usize;
                n[TO_HOUSE] += (h.strength[k] >= HOUSE - SLIGHT) as usize;
                places.extend(w.places.at(h.tile[k] as usize));
            }
        }
        n[TO_FIELD] = places
            .iter()
            .filter(|&&p| p < w.places.has.len())
            .map(|&p| w.places.has[p][OF_FIELDS])
            .sum::<usize>()
            / A_FIELD;
        for k in (0..w.works.len())
            .filter(|&k| w.works.wood[k] + w.works.stone[k] > 0.0 && !w.works.rails[k])
        {
            if w.places.at(w.works.tile[k] as usize).is_some_and(|p| places.contains(&p)) {
                n[TO_WALL] += 1;
                n[TO_GATE] += w.works.gate[k] as usize;
            }
        }
        n[TO_WALL] /= A_WALL;
        n[TO_PEN] = (0..w.pens.len())
            .filter(|&p| houses.contains(&w.pens[p].house) && w.pen_stands(p) >= 1.0)
            .count();
        n[TO_PLOW] = (0..w.teams.len())
            .filter(|&t| {
                houses.contains(&w.teams.house[t])
                    && w.teams.plow[t] > 0.0
                    && w.teams.plowed[t] >= 1.0
            })
            .count();
        n[TO_BOAT] = (0..w.boats.len())
            .filter(|&b| w.boats.number[b] >= 0 && w.boats.parts[b][HULL] >= 1.0)
            .filter(|&b| match Whose::from(w.boats.whose[b]) {
                Whose::Person(uid) => owners.contains(&uid),
                Whose::House(house) => houses.contains(&house),
                Whose::Village(number) => number == s.village,
                _ => false,
            })
            .count();
        n[TO_MINE] = self.mined.get(&s.group).is_some_and(|&t| w.tick - t <= STILL_WORKED) as usize;
        n[TO_GRAVES] = w
            .resting
            .iter()
            .filter(|r| {
                !r.tiles.is_empty() && (r.middle.0 - sx).hypot(r.middle.1 - sy) <= VILLAGE_REACH
            })
            .count();
        n[TO_STORE] = village.is_some() as usize;
        if let Some(v) = village {
            for k in 0..ALONE {
                n[TO_GRANARY + k] = w.core_of(v, k).is_some_and(|h| w.is_sound(h, k)) as usize;
            }
            for (part, row) in OF_HALL {
                n[row] = w.has_part(v, part) as usize;
            }
        }
        for &i in rows {
            n[TO_DRUM] += (a.horn[i] > 0.0) as usize;
            n[TO_MASTER] += w.is_master(i) as usize;
            n[TO_HELPER] += (a.master[i] >= 0) as usize;
            if let Some(k) = self.trade_of(a.uid[i]) {
                n[k] += 1;
            }
        }
        n
    }
}

/// The row of the village with this number.
fn village_row(w: &World, number: i32) -> Option<usize> {
    (0..w.villages.len()).find(|&v| number >= 0 && w.villages.number[v] == number)
}
