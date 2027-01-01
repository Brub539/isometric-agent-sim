//! What weighed in a choice. The same brain is asked again about the same moment, with one thing in it
//! changed, and the difference is what that thing was worth. Nothing here is guessed from outside: it is
//! what this network would have done. What people feel of themselves, and what the ground there is like, is
//! changed to what others usually find; food, water, people and all else that can be missing to its not being there.
//!
//! Whoever adds an input to `constants::mind` adds it to one of the FACTORS here (tests/reasons.rs asks for it),
//! and words for a new factor to web/src/why.js.

use super::genome::MEMORY;
use super::network::{odds, think, Thought};
use super::packed::Packed;
use super::{lean, Brain};
use crate::agent::senses::Senses;
use crate::constants::*;

/// Something that can weigh in a choice: its name, the inputs about oneself and those about a place that tell
/// of it, and which of these say how much of it there is.
pub struct Factor {
    pub name: &'static str,
    pub me: &'static [usize],
    pub place: &'static [usize],
    lead: Lead,
    /// A place always has some of this, so it is compared with what such places are usually like.
    always: bool,
}

enum Lead {
    Me(&'static [usize]),
    /// At the place that was chosen.
    There(&'static [usize]),
    /// Which one of these is set.
    Which(usize, usize),
}
use Lead::*;

const fn f(name: &'static str, me: &'static [usize], place: &'static [usize], lead: Lead) -> Factor {
    Factor { name, me, place, lead, always: false }
}
const fn always(name: &'static str, place: &'static [usize], lead: Lead) -> Factor {
    Factor { name, me: &[], place, lead, always: true }
}

pub const FACTORS: [Factor; 47] = [
    f("hunger", &[S_ENERGY, S_GUT, S_ATE], &[], Me(&[S_ENERGY])),
    f("thirst", &[S_WATER], &[], Me(&[S_WATER])),
    f("cold", &[S_COLD, S_AIR, S_HOT, S_SOAKED], &[], Me(&[S_AIR])),
    f("wounds", &[S_HURT, S_PAIN, S_STRUCK, S_SHOT], &[], Me(&[S_HURT])),
    f("tiredness", &[S_TIRED], &[], Me(&[S_TIRED])),
    f("illness", &[S_SICK, S_POISON], &[], Me(&[S_SICK, S_POISON])),
    f("food in hand", &[S_HOLDS, S_BITTER, S_SWEET], &[], Me(&[S_HOLDS])),
    f("load", &[S_TIMBER, S_ROCK, S_ORE, S_CUT, S_EARTH, S_COAL], &[], Me(&[S_TIMBER, S_ROCK, S_ORE, S_EARTH, S_COAL])),
    f("tool", &[S_TOOL, S_IRON, S_POINTS], &[], Me(&[S_TOOL])),
    f("own weapons", &[S_SPEAR, S_BOW, S_SHIELD, S_ARROWS], &[], Me(&[S_SPEAR, S_BOW, S_SHIELD])),
    f("bucket", &[S_PAIL, S_CARRIES, S_DUNG, S_SHOOT], &[], Me(&[S_CARRIES])),
    f("company", &[S_COMPANY, S_FRIENDS], &[], Me(&[S_COMPANY])),
    f("strangers", &[S_STRANGERS, S_FOES, S_BOWS, S_BARE], &[], Me(&[S_STRANGERS, S_FOES])),
    f("child", &[S_CRIES], &[P_CRIES, P_CHILD], Me(&[S_CRIES])),
    f("someone in need", &[S_FEEDS, S_FEEDS_CHILD, S_FEEDS_KIN, S_FEEDS_TRUST], &[P_HUNGRY], Me(&[S_FEEDS])),
    f(
        "someone within reach",
        &[S_FACES, S_FACES_KIN, S_FACES_TRUST, S_FACES_ASLEEP, S_FACES_KNOWN, S_RAIDS, S_GUARDS],
        &[],
        Me(&[S_FACES]),
    ),
    f("hour", &[S_LIGHT, S_SUN, S_HOUR, S_UNTIL_DARK, S_UNTIL_LIGHT], &[], Me(&[S_LIGHT])),
    f("season", &[S_SEASON, S_TURNS], &[], Me(&[S_SEASON])),
    f("storm", &[S_STORM, S_WIND], &[], Me(&[S_STORM])),
    f("age", &[S_AGE, S_INFANT, S_FEMALE], &[], Me(&[S_AGE])),
    f("partner", &[S_READY, S_PREGNANT], &[P_MATE, P_WOOS], Me(&[S_READY])),
    f(
        "animals",
        &[
            S_PREY,
            S_PREY_CALM,
            S_PREY_YOUNG,
            S_PREY_MILK,
            S_PREY_FAT,
            S_PREY_HERD,
            S_PREY_BLEEDS,
            S_HERD,
            S_PEN,
        ],
        &[P_ANIMAL, P_ANIMAL + 1, P_BOAR, P_SNAKE, P_CALM, P_YOUNG, P_IN_MILK, P_HERD, P_BLEEDS],
        There(&[P_ANIMAL, P_ANIMAL + 1, P_SNAKE]),
    ),
    f("nature", &[S_BOLD, S_PATIENT, S_CAREFUL], &[], Me(&[S_BOLD])),
    f("practice", &[S_TRADES, S_TRADES + 1, S_TRADES + 2, S_TRADES + 3, S_TRADES + 4], &[], Me(&[S_TRADES, S_TRADES + 1, S_TRADES + 2, S_TRADES + 3, S_TRADES + 4])),
    f("what came up", &[S_WHY, S_WHY + 1, S_WHY + 2, S_WHY + 3, S_WHY + 4, S_WHY + 5, S_WHY + 6], &[], Which(S_WHY, WHYS)),
    f("begun", &[S_SINCE, S_BLOCKED, S_MOVED, S_WORKED, S_HELPED, S_SWIMS], &[P_AT_IT, P_DONE, P_LACKS], There(&[P_DONE])),
    f("fire", &[S_BLAZE], &[P_FIRE, P_BLAZE], There(&[P_FIRE])),
    f(
        "home",
        &[S_DOOR, S_WOOD],
        &[P_HOME, P_STORE, P_MINE, P_GUARDS, P_RAIDED, P_BARRELS],
        There(&[P_HOME]),
    ),
    f(
        "food there",
        &[],
        &[P_GRAIN, P_RIPE, P_PLANT, P_PLANT + 1, P_PLANT + 2, P_PLANT + 3, P_PLANT + 4, P_PLANT + 5, P_PLANT + 6, P_PLANT + 7, P_PLANT + 8, P_LIKED],
        There(&[P_PLANT, P_PLANT + 1, P_PLANT + 2, P_PLANT + 3, P_PLANT + 4, P_PLANT + 5, P_PLANT + 6, P_PLANT + 7, P_PLANT + 8]),
    ),
    f("water there", &[], &[P_WATER, P_RUNS], There(&[P_WATER])),
    f(
        "people there",
        &[],
        &[P_FORAGER, P_TRUST, P_MOTHER, P_KIN, P_LADEN, P_SICK, P_ASLEEP, P_KNOWN, P_WRONGED, P_WRONGS, P_OTHERS,
          P_IS_AT, P_IS_AT + 1, P_IS_AT + 2, P_IS_AT + 3, P_IS_AT + 4, P_IS_AT + 5,
          P_SPEAR, P_BOW, P_SHIELD, P_COVERED, P_SHOT, P_ARMS],
        There(&[P_FORAGER]),
    ),
    f("wood and stone", &[], &[P_STONE, P_WOOD, P_ORE, P_TREES, P_HEAP_WOOD, P_HEAP_STONE, P_HEAP_ORE], There(&[P_STONE, P_WOOD, P_ORE])),
    always(
        "ground",
        &[P_SLOW, P_COVER, P_UNDERFOOT, P_GRASS, P_DUNG, P_TILLED, P_SOIL, P_WORN, P_HEIGHT, P_FIRM, P_PROPS, P_DAMP,
          P_JOINS, P_RISE, P_MASONRY, P_GATE, P_SIDES, P_BETWEEN, P_YARD, P_LEE, P_WIND],
        There(&[P_FIRM]),
    ),
    always("whose land", &[P_OURS, P_THEIRS, P_THEIRS_WAS, P_OWN_LAND, P_THEIR_LAND, P_OWN_POST, P_THEIR_POST], There(&[P_OWN_LAND, P_THEIR_LAND])),
    always("how near", &[P_NEAR, P_ONWARD, P_RECALLED, P_AGO, P_FOOD_WAS, P_WATER_WAS, P_HARM_WAS], There(&[P_NEAR])),
    f("village", &[], &[P_FAMILYS, P_VILLAGES, P_OTHERS_OWN, P_DUE, P_SPARE], There(&[P_VILLAGES, P_DUE, P_SPARE])),
    f("the dead", &[S_REEK, S_STEEPED, S_BEARS], &[P_BODY, P_CARCASS, P_REEK, P_FOUL], There(&[P_BODY, P_CARCASS, P_REEK, P_FOUL])),
    f("pay", &[], &[P_PAY, P_TAKES, P_BY_TIME], There(&[P_PAY])),
    f("boat", &[S_ABOARD, S_HULL], &[P_BOAT, P_ACROSS, P_CARGO], There(&[P_BOAT])),
    always("wind", &[P_TAIL], There(&[P_TAIL])),
    f("fish", &[], &[P_FISH], There(&[P_FISH])),
    f("mine", &[S_PICK, S_LODE, S_BELOW], &[P_ENTRANCE, P_DEEP, P_RISK, P_FUEL, P_METAL, P_KEEPS, P_TREASURE], There(&[P_ENTRANCE])),
    f("liking", &[S_NAMED], &[P_LIKED_ONE, P_LIKES_ME, P_NAMED], There(&[P_LIKED_ONE])),
    f("fear", &[S_DREADED], &[P_AWE, P_FEARS_ME], There(&[P_AWE])),
    f("a trade to learn", &[S_LEARNS], &[P_BETTER, P_MASTER, P_HELPER], There(&[P_BETTER])),
    f("alarm", &[S_HORN, S_ALARM, S_OUR_ALARM], &[P_HORN, P_DRUM], Me(&[S_ALARM])),
    f(
        "village buildings",
        &[],
        &[P_CORES, P_CORES + 1, P_CORES + 2, P_CORES + 3, P_STANDS, P_COAL, P_BLADES],
        There(&[P_CORES, P_CORES + 1, P_CORES + 2, P_CORES + 3]),
    ),
];

/// What it remembers comes after all of these.
pub const MEMORIES: usize = FACTORS.len();
const NATURE_OF: usize = 22;

/// How a choice came about.
pub struct Weighed {
    /// The goal that was chosen, and how likely it was.
    pub goal: u8,
    pub chance: f32,
    /// What it would have done next likely, and how likely that was.
    pub other: u8,
    pub others: f32,
    /// How likely the goal is where nothing is out of the ordinary.
    pub habit: f32,
    /// For each of FACTORS and then for memory: how likely the goal would have been without it, how much of it there
    /// is, and how much of it there usually is.
    pub without: Vec<[f32; 3]>,
}

/// How likely each goal was, whatever it was about. Work for pay counts as the goal that it is.
fn by_goal(chances: &[f32; CHOICES], at: u8, hired: &[u8]) -> [f32; GOALS] {
    let mut all = [0.0; GOALS];
    for (c, chance) in chances.iter().enumerate().filter(|(_, v)| **v > 0.0) {
        let goal = match chosen(c) {
            Choose::Offer(k) => hired[k],
            _ => goal_of(c, at),
        };
        all[goal as usize] += chance;
    }
    all
}

/// What people usually find: the median of what those who are grown found when they last thought about it.
pub struct Usual {
    pub me: [f32; SELF],
    /// For each of the places that one is told of, then for the tiles near by and for offers of work.
    places: Vec<[f32; PLACE]>,
    memory: [f32; MEMORY],
}

impl Usual {
    pub fn of<'a>(brains: impl Iterator<Item = &'a Brain>) -> Self {
        let all: Vec<&Brain> = brains.filter(|b| b.choice.chance > 0.0).collect();
        let mut some = vec![];
        let mut middle = |values: &mut dyn Iterator<Item = f32>| {
            some.clear();
            some.extend(values);
            let half = some.len() / 2;
            if some.is_empty() { 0.0 } else { *some.select_nth_unstable_by(half, f32::total_cmp).1 }
        };
        let me = std::array::from_fn(|k| middle(&mut all.iter().map(|b| b.senses.me[k])));
        let memory = std::array::from_fn(|m| middle(&mut all.iter().map(|b| b.choice.memory[m])));
        let mut places = vec![[0.0; PLACE]; PLACES + 2];
        for &k in FACTORS.iter().filter(|f| f.always).flat_map(|f| f.place) {
            for (q, place) in places.iter_mut().enumerate() {
                place[k] = match q {
                    PLACES => middle(&mut all.iter().flat_map(|b| b.senses.near.iter().map(|n| n.place[k]))),
                    q if q > PLACES => middle(&mut all.iter().flat_map(|b| b.senses.work.iter().map(|w| w.place[k]))),
                    q => middle(&mut all.iter().filter(|b| q == 0 || b.senses.goals[q] >= 0).map(|b| b.senses.places[q][k])),
                };
            }
        }
        Usual { me, places, memory }
    }

    /// Makes one factor as it usually is, or not be there.
    fn change(&self, s: &mut Senses, factor: &Factor) {
        factor.me.iter().for_each(|&k| s.me[k] = self.me[k]);
        let set = |p: &mut [f32; PLACE], q: usize| {
            factor.place.iter().for_each(|&k| p[k] = if factor.always { self.places[q][k] } else { 0.0 });
        };
        s.places.iter_mut().enumerate().for_each(|(q, p)| set(p, q));
        s.near.iter_mut().for_each(|near| set(&mut near.place, PLACES));
        s.work.iter_mut().for_each(|offer| set(&mut offer.place, PLACES + 1));
    }
}

impl Brain {
    /// The chances of all goals in the moment of the last choice, had this been sensed and remembered.
    fn had(&self, senses: &Senses, memory: &[f32; MEMORY], even: bool) -> [f32; GOALS] {
        let told = Packed::new(senses);
        let mut thought = Thought::default();
        think(&self.genome, &told, memory, &mut thought);
        if !even {
            lean(&mut thought.logits, &self.choice.bent, told.at);
        }
        by_goal(&odds(&thought.logits, &self.choice.can), told.at, told.hired())
    }

    /// What weighed in the last choice. None if it has not chosen anything yet.
    pub fn weigh(&self, usual: &Usual) -> Option<Weighed> {
        if self.choice.chance <= 0.0 {
            return None;
        }
        let senses = &self.senses;
        // The goal, the place, and which sort of place that is.
        let (goal, place, sort) = match chosen(self.choice.act as usize) {
            Choose::Goal(goal, q) => (goal, &senses.places[q], q),
            Choose::Ground(goal, k) => (goal, &senses.near[k].place, PLACES),
            Choose::GoOn => (senses.at, &senses.places[AT_IT], AT_IT),
            Choose::Offer(k) => (senses.work[k].goal, &senses.work[k].place, PLACES + 1),
        };
        let was = self.had(senses, &self.choice.memory, false);
        let next = (0..GOALS).filter(|&g| g != goal as usize).max_by(|&a, &b| was[a].total_cmp(&was[b])).unwrap();
        let most = |all: &[f32], which: &[usize]| which.iter().map(|&k| all[k]).fold(f32::MIN, f32::max);
        let mut without: Vec<[f32; 3]> = FACTORS
            .iter()
            .enumerate()
            .map(|(n, factor)| {
                let mut other = senses.clone();
                usual.change(&mut other, factor);
                let chance = self.had(&other, &self.choice.memory, n == NATURE_OF)[goal as usize];
                let [is, often] = match factor.lead {
                    Me(which) => [most(&senses.me, which), most(&usual.me, which)],
                    There(which) => [most(place, which), if factor.always { most(&usual.places[sort], which) } else { 0.0 }],
                    Which(from, n) => [(0..n).find(|k| senses.me[from + k] > 0.0).map_or(-1.0, |k| k as f32), -1.0],
                };
                [chance, is, often]
            })
            .collect();
        without.push([self.had(senses, &usual.memory, false)[goal as usize], 0.0, 0.0]);
        let mut plain = senses.clone();
        FACTORS.iter().for_each(|factor| usual.change(&mut plain, factor));
        let habit = self.had(&plain, &usual.memory, true)[goal as usize];
        Some(Weighed { goal, chance: was[goal as usize], other: next as u8, others: was[next], habit, without })
    }
}
