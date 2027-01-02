//! What happened to a people, for whoever watches: the first hut, the first store, land won and lost, what a
//! winter took. All of it is counted from the world, tick by tick, so nothing is missed however fast it goes by.
//! Nobody on the island is told any of this, and nothing there depends on it.

use std::collections::{BTreeMap, BTreeSet};

use super::advances::Advances;
use super::groups::{Seen, Watcher, HELD};
use crate::constants::*;
use crate::simulation::World;
use crate::world::Kind;

/// Ticks between two looks at who belongs together. What happens in between goes to the group as it was.
const LOOK: i32 = 40;
/// Until then a group that nobody knew before is one of those that landed.
const SETTLES: i32 = DAY / 2;
/// People from which on a group is worth following, and below which it is gone.
const BAND: usize = 8;
const GONE: usize = 3;
/// Patches of land that are more than a visit.
pub const GROUND: usize = 4;
/// By how much its land has to change from one dawn to the next to be told of: patches, and a share.
const LAND_MOVES: (i32, f64) = (4, 0.3);
/// Of those who live, how many have to starve in a day outside winter to be told of, and how many at least.
const FAMINE: (f64, usize) = (0.08, 4);
/// So many have to have had an illness for its end to be told of.
const OUTBREAK: usize = 5;
/// How many people make a milestone.
const MANY: [usize; 5] = [50, 100, 200, 400, 800];
/// Pieces of wall around a store, and tiles from it, that make it more than a fence.
const RAMPART: usize = 12;
const AROUND: f64 = 12.0;

/// What a line of the story is about. The page has the words: web/src/story.js, in the same order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(u8)]
pub enum What {
    /// So many people came ashore together.
    Landed,
    FirstHut,
    FirstHouse,
    /// Food from plants that they tended.
    FirstCrop,
    FirstBarrel,
    FirstIron,
    FirstWall,
    FirstPost,
    FirstBirth,
    /// A store, and so a village: its number.
    Store,
    /// Somebody was paid for work.
    FirstPay,
    /// Their land touches that of another group.
    Border,
    /// From so many patches to so many since the last dawn.
    LandWon,
    LandLost,
    /// Raiders of another group, or -1, for the first time that day.
    Raided,
    /// How many died in it, how many of these starved, and how many live.
    Winter,
    /// How many starved in a day, of how many.
    Famine,
    /// They are so many now.
    People,
    /// A new group, out of that one or -1.
    Split,
    /// They live on in that group, or in none: -1. And how many they once were.
    Ended,
    /// They keep no store any more: 1 if the hut still stands, else 0.
    StoreLost,
    /// Water was poured on a home that burned, and it stands and burns no more.
    FirstSaved,
    FirstBoat,
    /// Somebody caught fish from a boat: who, and of which kind of FISH_KINDS.
    FirstCatch,
    /// Somebody pulled a fish out through the ice of a lake.
    FirstIceFish,
    /// Somebody became the helper of a master, and somebody had learnt a trade from one: who, and from whom.
    FirstHelper,
    FirstLearnt,
    /// Somebody caught an illness from a body, from fouled ground or from food for the first time: who, and from which.
    FirstIll,
    /// They set ground aside for their dead, or a room in a cave: then the second number is its block, and otherwise -1.
    Ground,
    /// An illness went round and is over: how many had it, and how many died of it.
    Outbreak,
    /// The earth shook near them, and so many walls of stone cracked. The volcano near them broke out. A slope slid
    /// over so many tiles.
    Shook,
    Erupted,
    Slid,
    /// Somebody brought an animal home to keep: who, and its kind.
    FirstHerd,
    /// The last rail of a pen.
    FirstPen,
    /// A field that an animal plowed: whose animal.
    FirstPlowed,
    /// Somebody plans for the village from now on.
    PlansNow,
    /// Its head planner chose what comes next: who, what of OPENINGS, and why, as the trouble and 100 times what tipped it.
    Chose,
    /// And that works now: whose plan it was, and what.
    PlanWorks,
    /// A planner lost its seat, since little got done on its side: who, and which side.
    LostSeat,
    /// The village moved on to its next stage, or fell back by one: which it is now.
    MovedOn,
    FellBack,
}
use What::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub tick: i32,
    pub what: What,
    pub group: i32,
    pub tile: i32,
    pub about: [i32; 3],
}

/// What a watcher keeps in mind of a group.
#[derive(Clone, Default)]
struct Band {
    /// The family that most of them were of when it was first seen: it gives the group its name.
    family: i32,
    had: BTreeSet<What>,
    people: usize,
    most: usize,
    /// Its patches at the last dawn, and those that touch others.
    land: Vec<usize>,
    held: usize,
    touching: BTreeSet<i32>,
    raided: i32,
    /// Deaths and starved of this day and of this winter.
    day: [usize; 2],
    winter: [usize; 2],
    /// How many caught an illness and how many died of it since nobody was ill.
    ill: [usize; 2],
    village: i32,
    /// The tile of its store.
    store: usize,
    middle: (f64, f64),
}

/// How a group stands by now, for the page.
#[derive(Clone, Debug, PartialEq)]
pub struct Standing {
    pub group: i32,
    pub family: i32,
    pub village: i32,
    pub people: usize,
    pub grown: usize,
    pub families: usize,
    pub huts: usize,
    pub houses: usize,
    pub patches: usize,
    /// How many other groups its land touches.
    pub neighbours: usize,
    pub walls: usize,
    pub gates: usize,
    pub middle: (f64, f64),
}

impl Standing {
    /// The stage: 0 a camp, 1 held ground, 2 touching borders, 3 a village. The two
    /// after that, a stronghold and a realm, need towers and ties between villages that the world doesn't have yet.
    pub fn stage(&self) -> usize {
        match self {
            s if s.village >= 0 && s.families > 1 => 3,
            s if s.patches >= GROUND && s.neighbours > 0 => 2,
            s if s.patches >= GROUND => 1,
            _ => 0,
        }
    }
}

/// How those fare who came with one kind of brain: those with much of it by birth.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Side {
    pub landed: usize,
    pub alive: usize,
    pub born: usize,
    pub grown_up: usize,
    pub died: usize,
    pub starved: usize,
    pub huts: usize,
    pub gifts: usize,
    /// How many died of what, see LIVING and the numbers after it.
    pub causes: [usize; CAUSES],
}
/// Room for more ways to die than there are.
pub const CAUSES: usize = 16;

/// One dot of the curves of a group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dot {
    pub tick: i32,
    pub group: i32,
    pub people: u32,
    pub homes: u32,
    pub patches: u32,
}

#[derive(Default)]
pub struct Chronicle {
    pub moments: Vec<Moment>,
    pub dots: Vec<Dot>,
    /// How many animals of each kind there were at a tick, and how many of all that families kept.
    pub beasts: Vec<(i32, [usize; ANIMALS + 1])>,
    /// By how much each person's brain comes from the first of two peoples: for the living, by uid.
    from: BTreeMap<i32, f32>,
    pub sides: [Side; 2],
    watcher: Watcher,
    bands: BTreeMap<i32, Band>,
    of: BTreeMap<i32, i32>,
    /// Homes that burned when somebody poured on them: whose tile, and who poured last.
    fought: BTreeMap<usize, i32>,
    looked: i32,
    seen: Option<Seen>,
    standings: Vec<Standing>,
    /// Which buildings and trades each group has come to.
    pub advances: Advances,
}

const DOTS: i32 = DAY / 8;
/// Ticks between two counts of the animals.
const COUNTS: i32 = DAY / 4;

impl Chronicle {
    /// Begins with those who have just landed. `trained` says of each row how much of its brain is trained.
    pub fn begin(w: &World, trained: impl Fn(usize) -> f32) -> Self {
        let mut c = Chronicle { looked: w.tick, ..Default::default() };
        for i in (0..w.agents.len()).filter(|&i| w.agents.energy[i] > 0.0) {
            let much = trained(i);
            c.from.insert(w.agents.uid[i], much);
            c.sides[side(much)].landed += 1;
        }
        c.beasts.push((w.tick, w.count_animals()));
        c.look(w);
        c
    }

    /// After every tick.
    pub fn note(&mut self, w: &World) {
        let a = &w.agents;
        for i in 0..a.len() {
            if a.died[i] != LIVING {
                self.death(w, i);
            }
            if a.born[i] > 0 {
                self.birth(w, i);
            }
            if a.age[i] == ADULT && a.energy[i] > 0.0 {
                let much = self.from.get(&a.uid[i]).copied().unwrap_or(1.0);
                self.sides[side(much)].grown_up += 1;
            }
        }
        for e in &w.events {
            self.event(w, e.kind, e.who, e.whom, e.tile as usize);
        }
        self.advances.note(w, &self.of);
        self.saved(w);
        if w.tick % COUNTS == 0 {
            self.beasts.push((w.tick, w.count_animals()));
        }
        for b in (0..w.boats.len()).filter(|&b| w.boats.number[b] >= 0 && w.boats.landed_at[b] >= w.tick - 1 && w.boats.landed[b] >= 0) {
            let caught = (0..a.len()).find(|&i| a.boat[i] == b as i32 && a.last_action[i] == ANGLE);
            if let Some((i, g)) = caught.and_then(|i| Some((i, self.group(a.uid[i])?))) {
                self.first(w, FirstCatch, g, w.boat_tile(b), [a.uid[i], w.boats.landed[b], -1]);
            }
        }
        for k in (0..w.holes.len()).filter(|&k| w.holes.tile[k] >= 0 && w.holes.landed_at[k] >= w.tick - 1 && w.holes.landed[k] >= 0) {
            let caught = (0..a.len()).find(|&i| a.got_on[i] >= w.tick - 1 && a.last_action[i] == ANGLE && w.at_hole(i) == Some(k));
            if let Some((i, g)) = caught.and_then(|i| Some((i, self.group(a.uid[i])?))) {
                self.first(w, FirstIceFish, g, w.holes.tile[k] as usize, [a.uid[i], -1, -1]);
            }
        }
        let year = (w.tick % YEAR) as f64 / YEAR as f64;
        if w.tick % DAY == 0 {
            self.dawn(w, year);
        }
        if w.tick % YEAR == (WINTER_ENDS * YEAR as f64) as i32 {
            self.winter_ends(w);
        }
        if w.tick % YEAR == (WINTER_BEGINS * YEAR as f64) as i32 {
            self.bands.values_mut().for_each(|b| b.winter = [0; 2]);
        }
        if w.tick - self.looked >= LOOK {
            self.look(w);
        }
    }

    fn group(&self, uid: i32) -> Option<i32> {
        self.of.get(&uid).copied().filter(|g| self.bands.contains_key(g))
    }

    fn tell(&mut self, w: &World, what: What, group: i32, tile: usize, about: [i32; 3]) {
        self.moments.push(Moment { tick: w.tick, what, group, tile: tile as i32, about });
    }

    /// The same, but only the first time that it happens to a group.
    fn first(&mut self, w: &World, what: What, group: i32, tile: usize, about: [i32; 3]) {
        if self.bands.get_mut(&group).is_some_and(|b| b.had.insert(what)) {
            self.tell(w, what, group, tile, about);
        }
    }

    fn death(&mut self, w: &World, i: usize) {
        let (uid, why) = (w.agents.uid[i], w.agents.died[i]);
        let starved = (why == STARVED) as usize;
        let much = self.from.remove(&uid).unwrap_or(1.0);
        let s = &mut self.sides[side(much)];
        (s.died, s.starved) = (s.died + 1, s.starved + starved);
        s.causes[why as usize] += 1;
        if let Some(b) = self.of.get(&uid).and_then(|g| self.bands.get_mut(g)) {
            b.ill[1] += (why == ILLNESS) as usize;
            for sum in [&mut b.day, &mut b.winter] {
                (sum[0], sum[1]) = (sum[0] + 1, sum[1] + starved);
            }
        }
    }

    fn birth(&mut self, w: &World, i: usize) {
        let a = &w.agents;
        // Whoever has a child may have died in the same tick, and then nobody knows any more: it counts as the other.
        let of = |uid: i32| self.from.get(&uid).copied();
        let much = match (of(a.mother[i]), of(a.father[i])) {
            (Some(a), Some(b)) => (a + b) / 2.0,
            (a, b) => a.or(b).unwrap_or(1.0),
        };
        self.from.insert(a.uid[i], much);
        self.sides[side(much)].born += 1;
        if let Some(g) = self.group(a.mother[i]) {
            self.of.insert(a.uid[i], g);
            self.first(w, FirstBirth, g, w.tile(i), [a.uid[i], a.mother[i], -1]);
        }
    }

    fn event(&mut self, w: &World, kind: Kind, who: i32, whom: i32, t: usize) {
        if kind == Kind::Gave {
            if let Some(&much) = self.from.get(&who) {
                self.sides[side(much)].gifts += 1;
            }
        }
        if kind == Kind::Raided {
            return self.raid(w, who, whom, t);
        }
        if let Some((what, far)) = match kind {
            Kind::Shook => Some((Shook, 50.0)),
            Kind::Erupted => Some((Erupted, 70.0)),
            Kind::Slid => Some((Slid, 14.0)),
            _ => None,
        } {
            return self.felt(w, what, t, far, [whom, -1, -1]);
        }
        if kind == Kind::Poured && w.home_on(t).is_some() && w.tiles.blaze[w.heart(t)] > 0.0 {
            self.fought.insert(w.heart(t), who);
        }
        if matches!(kind, Kind::Chose | Kind::PlanDone | Kind::Seated | Kind::Replaced | Kind::MovedOn | Kind::FellBack) {
            return self.planned(w, kind, who, whom, t);
        }
        let strength = w.home_on(t).map_or(0.0, |h| w.homes.strength[h]);
        if kind == Kind::Built && strength.floor() == HUT {
            if let Some(&much) = self.from.get(&who) {
                self.sides[side(much)].huts += 1;
            }
        }
        let Some(g) = self.group(who) else { return };
        if kind == Kind::FellIll {
            self.bands.get_mut(&g).unwrap().ill[0] += 1;
            if whom < FROM_BODIES as i32 {
                return;
            }
            return self.first(w, FirstIll, g, t, [who, whom, -1]);
        }
        let what = match kind {
            Kind::SetAside => return self.tell(w, Ground, g, t, [who, whom, -1]),
            Kind::Built if strength >= HOUSE => FirstHouse,
            Kind::Built if strength >= HUT => FirstHut,
            Kind::Forged => FirstIron,
            Kind::Raised if w.closes_pen(t) => FirstPen,
            Kind::Raised if w.work_on(t).is_some_and(|k| w.works.rails[k]) => return,
            Kind::Raised => FirstWall,
            Kind::Posted => FirstPost,
            Kind::Earned => FirstPay,
            Kind::Launched => FirstBoat,
            Kind::Bound => FirstHelper,
            Kind::Learnt => FirstLearnt,
            Kind::Herded => {
                let kind = usize::try_from(-2 - whom).ok().map_or(-1, |a| w.animals.kind[a] as i32);
                return self.first(w, FirstHerd, g, t, [who, kind, -1]);
            }
            Kind::Dedicated => return self.store(w, g, t),
            _ => return,
        };
        let about = if matches!(what, FirstHelper | FirstLearnt) { [who, whom, -1] } else { [who, -1, -1] };
        self.first(w, what, g, t, about);
    }

    /// What the planners of the village whose store is at t came to.
    fn planned(&mut self, w: &World, kind: Kind, who: i32, whom: i32, t: usize) {
        let all = &w.villages;
        let Some(v) = (0..all.len()).find(|&v| all.number[v] >= 0 && all.tile[v] as usize == t) else {
            return;
        };
        let Some(g) = self.group(all.planner[v]) else { return };
        match kind {
            Kind::Chose => {
                let why = all.why[v][0].max(0) + 100 * all.why[v][1];
                self.tell(w, What::Chose, g, t, [who, whom, why]);
            }
            Kind::PlanDone => self.tell(w, PlanWorks, g, t, [who, whom, -1]),
            Kind::Replaced => self.tell(w, LostSeat, g, t, [who, whom, -1]),
            Kind::MovedOn => self.tell(w, What::MovedOn, g, t, [whom, -1, -1]),
            Kind::FellBack => self.tell(w, What::FellBack, g, t, [whom, -1, -1]),
            _ if whom == HEAD_SIDE as i32 => self.tell(w, PlansNow, g, t, [who, -1, -1]),
            _ => {}
        }
    }

    /// The group that lives nearest to something that nature did, and no further off than that.
    fn felt(&mut self, w: &World, what: What, t: usize, far: f64, about: [i32; 3]) {
        let (x, y) = w.map.grid.centre(t);
        let away = |s: &Standing| (s.middle.0 - x).hypot(s.middle.1 - y);
        let near = self.standings.iter().filter(|s| away(s) < far).min_by(|a, b| away(a).total_cmp(&away(b)));
        if let Some(group) = near.map(|s| s.group) {
            self.tell(w, what, group, t, about);
        }
    }

    /// Homes that somebody poured on and that burn no more.
    fn saved(&mut self, w: &World) {
        for (t, who) in std::mem::take(&mut self.fought) {
            let stands = w.home_on(t).is_some_and(|h| w.homes.strength[h] >= HUT.floor());
            if stands && w.tiles.blaze[t] > 0.0 {
                self.fought.insert(t, who);
            } else if stands {
                if let Some(g) = self.group(who) {
                    self.first(w, FirstSaved, g, t, [who, -1, -1]);
                }
            }
        }
    }

    fn store(&mut self, w: &World, g: i32, t: usize) {
        let v = &w.villages;
        let number = (0..v.len()).find(|&k| v.number[k] >= 0 && v.tile[k] as usize == t).map_or(-1, |k| v.number[k]);
        let band = self.bands.get_mut(&g).unwrap();
        (band.village, band.store) = (number, t);
        self.tell(w, Store, g, t, [number, -1, -1]);
    }

    fn raid(&mut self, w: &World, who: i32, whom: i32, t: usize) {
        let from = self.group(who).unwrap_or(-1);
        let Some(g) = self.group(whom).filter(|&g| g != from) else { return };
        let today = w.tick / DAY;
        let b = self.bands.get_mut(&g).unwrap();
        if b.raided != today + 1 {
            b.raided = today + 1;
            self.tell(w, Raided, g, t, [from, -1, -1]);
        }
    }

    /// What has changed since the last dawn.
    fn dawn(&mut self, w: &World, year: f64) {
        self.look(w);
        let winter = year > WINTER_BEGINS && year <= WINTER_ENDS + DAY as f64 / YEAR as f64;
        let land: Vec<(i32, Vec<usize>)> = self.bands.keys().map(|&g| (g, self.patches(g))).collect();
        let ill: Vec<i32> = (0..w.agents.len()).filter(|&i| w.agents.energy[i] > 0.0 && w.agents.sick[i] > 0).filter_map(|i| self.group(w.agents.uid[i])).collect();
        let well: Vec<i32> = self.bands.keys().copied().filter(|g| !ill.contains(g)).collect();
        for g in well {
            let [had, died] = std::mem::take(&mut self.bands.get_mut(&g).unwrap().ill);
            if had >= OUTBREAK {
                self.tell(w, Outbreak, g, self.centre(w, g), [had as i32, died as i32, -1]);
            }
        }
        for (g, now) in land {
            let b = self.bands.get_mut(&g).unwrap();
            let was = std::mem::replace(&mut b.land, now.clone());
            let (day, people) = (std::mem::take(&mut b.day), b.people);
            let (from, to) = (was.len() as i32, now.len() as i32);
            if (to - from).abs() >= LAND_MOVES.0 && (to - from).abs() as f64 >= LAND_MOVES.1 * from.max(1) as f64 {
                let (what, changed): (What, Vec<usize>) = if to > from {
                    (LandWon, now.iter().filter(|b| !was.contains(b)).copied().collect())
                } else {
                    (LandLost, was.iter().filter(|b| !now.contains(b)).copied().collect())
                };
                self.tell(w, what, g, self.middle_of(w, &changed), [from, to, -1]);
            }
            if !winter && day[1] >= FAMINE.1 && day[1] as f64 >= FAMINE.0 * (people + day[0]) as f64 {
                self.tell(w, Famine, g, self.centre(w, g), [day[1] as i32, (people + day[0]) as i32, -1]);
            }
        }
    }

    fn winter_ends(&mut self, w: &World) {
        let all: Vec<_> = self.bands.iter().filter(|(_, b)| b.people + b.winter[0] >= BAND).map(|(&g, b)| (g, b.winter, b.people)).collect();
        for (g, [died, starved], left) in all {
            self.tell(w, Winter, g, self.centre(w, g), [died as i32, starved as i32, left as i32]);
        }
    }

    /// The patches that a group holds.
    fn patches(&self, g: i32) -> Vec<usize> {
        let blocks = self.seen.as_ref().map_or(&[][..], |s| &s.blocks);
        (0..blocks.len()).filter(|&b| blocks[b].group == g && blocks[b].how >= HELD).collect()
    }

    /// The tile in the patch of these that is nearest to the middle of all of them.
    fn middle_of(&self, w: &World, patches: &[usize]) -> usize {
        let wide = w.set.w.div_ceil(BLOCK);
        let place = |b: usize| ((b % wide) as f64, (b / wide) as f64);
        let n = patches.len().max(1) as f64;
        let sum = patches.iter().map(|&b| place(b)).fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
        let far = |b: usize| (place(b).0 - sum.0 / n).hypot(place(b).1 - sum.1 / n);
        let best = patches.iter().copied().min_by(|&a, &b| far(a).total_cmp(&far(b))).unwrap_or(0);
        let half = BLOCK / 2;
        ((best / wide * BLOCK + half).min(w.set.h - 1)) * w.set.w + (best % wide * BLOCK + half).min(w.set.w - 1)
    }

    /// Where the middle of a group is, as a tile.
    fn centre(&self, w: &World, g: i32) -> usize {
        let (x, y) = self.bands[&g].middle;
        y as usize * w.set.w + x as usize
    }

    /// Who belongs together and who has which land, as it was found last, at most so many ticks ago.
    pub fn seen(&mut self, w: &World, old: i32) -> &Seen {
        if self.seen.is_none() || w.tick - self.looked >= old {
            self.look(w);
        }
        self.seen.as_ref().unwrap()
    }

    fn look(&mut self, w: &World) {
        if self.seen.is_some() && self.looked == w.tick {
            return;
        }
        self.looked = w.tick;
        let seen = self.watcher.look(w);
        let a = &w.agents;
        let mut people: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
        for (i, &g) in seen.people.iter().enumerate().filter(|(_, &g)| g >= 0) {
            people.entry(g).or_default().push(i);
        }
        self.seen = Some(seen);
        self.standings = people.iter().filter(|(_, rows)| rows.len() >= GONE).map(|(&g, rows)| self.stand(w, g, rows)).collect();
        // Those who are gone, and where they went.
        let gone: Vec<i32> = self.bands.keys().copied().filter(|g| people.get(g).is_none_or(|rows| rows.len() < GONE)).collect();
        for g in gone {
            let mut to: BTreeMap<i32, usize> = BTreeMap::new();
            for (other, rows) in people.iter().filter(|(_, rows)| rows.len() >= GONE) {
                let n = rows.iter().filter(|&&i| self.of.get(&a.uid[i]) == Some(&g)).count();
                to.insert(*other, n);
            }
            let to = to.into_iter().filter(|t| t.1 > 0).max_by_key(|t| t.1).map_or(-1, |t| t.0);
            let most = self.bands[&g].most as i32;
            self.tell(w, Ended, g, self.centre(w, g), [to, most, -1]);
            self.bands.remove(&g);
        }
        let standings = std::mem::take(&mut self.standings);
        for s in &standings {
            self.follow(w, s, &people[&s.group]);
        }
        let followed: Vec<Standing> = standings.iter().filter(|s| self.bands.contains_key(&s.group)).cloned().collect();
        self.advances.look(w, &followed, &people);
        self.standings = standings;
        self.of = people.iter().flat_map(|(&g, rows)| rows.iter().map(move |&i| (a.uid[i], g))).collect();
        if w.tick % DOTS < LOOK {
            let dots = self.standings.iter().filter(|s| self.bands.contains_key(&s.group));
            self.dots.extend(dots.map(|s| Dot {
                tick: w.tick,
                group: s.group,
                people: s.people as u32,
                homes: (s.huts + s.houses) as u32,
                patches: s.patches as u32,
            }));
        }
    }

    /// Whether these people are a band that is followed, and what is new about it.
    fn follow(&mut self, w: &World, s: &Standing, rows: &[usize]) {
        let (g, a) = (s.group, &w.agents);
        let at = s.middle.1 as usize * w.set.w + s.middle.0 as usize;
        if !self.bands.contains_key(&g) {
            if rows.len() < BAND {
                return;
            }
            let family = most_common(rows.iter().map(|&i| a.house[i]));
            let first = MANY.iter().filter(|&&n| n <= rows.len()).max().copied().unwrap_or(0);
            let band = Band { family, most: first, village: -1, ..Default::default() };
            self.bands.insert(g, band);
            let was = most_common(rows.iter().filter_map(|&i| self.of.get(&a.uid[i]).copied()));
            if was < 0 && w.tick < SETTLES {
                self.tell(w, Landed, g, at, [rows.len() as i32, -1, -1]);
            } else {
                self.tell(w, Split, g, at, [was, rows.len() as i32, -1]);
            }
            self.bands.get_mut(&g).unwrap().land = self.patches(g);
        }
        let b = self.bands.get_mut(&g).unwrap();
        (b.people, b.middle, b.held) = (s.people, s.middle, s.patches);
        let grew = MANY.iter().copied().filter(|&n| n <= s.people && n > b.most).max();
        b.most = b.most.max(s.people);
        let lost = b.village >= 0 && !w.villages.number.contains(&b.village);
        // One that had its store before anybody followed it, or took one over.
        let theirs = s.village;
        let took = theirs >= 0 && b.village != theirs;
        let stands = w.home_on(b.store).is_some_and(|h| w.homes.strength[h] >= HUT);
        if lost || took {
            b.village = theirs;
        }
        if let Some(v) = (0..w.villages.len()).find(|&v| theirs >= 0 && w.villages.number[v] == theirs) {
            b.store = w.villages.tile[v] as usize;
        }
        if let Some(n) = grew {
            self.tell(w, People, g, at, [n as i32, -1, -1]);
        }
        if lost {
            self.tell(w, StoreLost, g, at, [stands as i32, -1, -1]);
        }
        if rows.iter().any(|&i| a.crops[i] > 0.5) {
            let i = rows.iter().copied().max_by(|&i, &j| a.crops[i].total_cmp(&a.crops[j])).unwrap();
            self.first(w, FirstCrop, g, w.tile(i), [a.uid[i], -1, -1]);
        }
        if let Some(h) = homes_of(w, rows).find(|&h| w.homes.barrels[h] >= 1.0) {
            self.first(w, FirstBarrel, g, w.homes.tile[h] as usize, [w.homes.owner[h], -1, -1]);
        }
        let plowed = |p: &usize| w.teams.plowed[*p] >= 1.0;
        if let Some((p, i)) = (0..w.teams.len()).filter(plowed).find_map(|p| {
            rows.iter().find(|&&i| a.house[i] == w.teams.house[p]).map(|&i| (p, i))
        }) {
            self.first(w, FirstPlowed, g, w.teams.field[p].max(0) as usize, [a.uid[i], -1, -1]);
        }
        for (other, block) in self.touching(w, g) {
            if self.bands.get_mut(&g).unwrap().touching.insert(other) && self.bands.contains_key(&other) {
                self.tell(w, Border, g, self.middle_of(w, &[block]), [other, -1, -1]);
            }
        }
    }

    /// The groups whose land lies beside that of g or is in dispute with it, and a patch where that is so.
    fn touching(&self, w: &World, g: i32) -> BTreeMap<i32, usize> {
        let Some(seen) = &self.seen else { return BTreeMap::new() };
        let (wide, all) = (w.set.w.div_ceil(BLOCK), &seen.blocks);
        let held = |b: usize| if all[b].how >= HELD { all[b].group } else { -1 };
        let mut found = BTreeMap::new();
        for b in (0..all.len()).filter(|&b| held(b) == g) {
            let beside = [(b % wide > 0).then(|| b - 1), (b % wide + 1 < wide).then_some(b + 1), b.checked_sub(wide), (b + wide < all.len()).then_some(b + wide)];
            for other in beside.into_iter().flatten().map(held).chain((all[b].part >= HELD / 2.0).then_some(all[b].rival)) {
                if other >= 0 && other != g {
                    found.entry(other).or_insert(b);
                }
            }
        }
        found
    }

    fn stand(&self, w: &World, g: i32, rows: &[usize]) -> Standing {
        let a = &w.agents;
        let families: BTreeSet<i32> = rows.iter().map(|&i| a.house[i]).collect();
        let homes: Vec<usize> = homes_of(w, rows).collect();
        let village = most_common(rows.iter().map(|&i| a.village[i]).filter(|&v| v >= 0));
        let village = usize::try_from(village).ok().filter(|&v| {
            let all = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.village[i] == v as i32).count();
            2 * rows.iter().filter(|&&i| a.village[i] == v as i32).count() > all
        });
        let (mut walls, mut gates) = (0, 0);
        if let Some(v) = village {
            let (x, y) = w.map.grid.centre(w.villages.tile[v] as usize);
            for k in (0..w.works.len()).filter(|&k| w.works.wood[k] + w.works.stone[k] > 0.0) {
                let (u, v) = w.map.grid.centre(w.works.tile[k] as usize);
                if (u - x).hypot(v - y) <= AROUND {
                    walls += 1;
                    gates += w.works.gate[k] as usize;
                }
            }
        }
        let n = rows.len() as f64;
        let middle = rows.iter().fold((0.0, 0.0), |s, &i| (s.0 + a.x[i] / n, s.1 + a.y[i] / n));
        Standing {
            group: g,
            family: self.bands.get(&g).map_or_else(|| most_common(rows.iter().map(|&i| a.house[i])), |b| b.family),
            village: village.map_or(-1, |v| w.villages.number[v]),
            people: rows.len(),
            grown: rows.iter().filter(|&&i| a.age[i] >= ADULT).count(),
            families: families.len(),
            huts: homes.iter().filter(|&&h| w.homes.strength[h] < HOUSE).count(),
            houses: homes.iter().filter(|&&h| w.homes.strength[h] >= HOUSE).count(),
            patches: self.patches(g).len(),
            neighbours: self.touching(w, g).len(),
            walls,
            gates,
            middle,
        }
    }

    /// All groups that are followed, the largest first.
    pub fn standings(&self) -> Vec<Standing> {
        let mut all: Vec<Standing> = self.standings.iter().filter(|s| self.bands.contains_key(&s.group)).cloned().collect();
        all.sort_by(|a, b| b.people.cmp(&a.people).then(a.group.cmp(&b.group)));
        all
    }

    /// How much of the brain of somebody comes from trained people, from 0 to 1.
    pub fn trained(&self, uid: i32) -> Option<f32> {
        self.from.get(&uid).copied()
    }

    /// Both peoples as they are now.
    pub fn both(&self) -> [Side; 2] {
        let mut sides = self.sides;
        self.from.values().for_each(|&much| sides[side(much)].alive += 1);
        sides
    }
}

/// 0 for trained people, 1 for the others.
fn side(much: f32) -> usize {
    (much < 0.5) as usize
}

fn most_common(all: impl Iterator<Item = i32>) -> i32 {
    let mut count: BTreeMap<i32, usize> = BTreeMap::new();
    all.for_each(|v| *count.entry(v).or_default() += 1);
    count.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))).map_or(-1, |c| c.0)
}

/// The huts and houses that some of these own.
fn homes_of<'a>(w: &'a World, rows: &'a [usize]) -> impl Iterator<Item = usize> + 'a {
    let owners: BTreeSet<i32> = rows.iter().map(|&i| w.agents.uid[i]).collect();
    (0..w.homes.len()).filter(move |&h| w.homes.strength[h] >= HUT && owners.contains(&w.homes.owner[h]))
}

/// Whether so many walls and gates close a village in, as far as that can be told by counting.
pub fn walled(s: &Standing) -> bool {
    s.walls >= RAMPART && s.gates > 0
}
