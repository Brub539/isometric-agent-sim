//! What people can set out to do. A mind picks a goal and what it is about; `goals::doing` carries it
//! out, one act a tick, by the rules that hold for every act.
//!
//! To add a goal: its number and its row in GOAL_KINDS here, the places it can be about in `OPTIONS`, when it is
//! possible in `goals::offers`, and what to do next in `goals::doing`.

use super::mind::{PLACES, WAYS};

pub const IDLE: u8 = 0;
pub const NAP: u8 = 1;
pub const WATER: u8 = 2;
pub const MEAL: u8 = 3;
pub const GATHER: u8 = 4;
pub const PUT_BY: u8 = 5;
pub const FEED: u8 = 6;
pub const VISIT: u8 = 7;
pub const COURT: u8 = 8;
pub const EXPLORE: u8 = 9;
pub const ATTACK: u8 = 10;
pub const RAID: u8 = 11;
pub const CHASE: u8 = 12;
pub const LIGHT_FIRE: u8 = 13;
pub const FIREWOOD: u8 = 14;
pub const TEND: u8 = 15;
pub const SETTLE: u8 = 16;
pub const MASON: u8 = 17;
pub const WALL: u8 = 18;
pub const TOOL: u8 = 19;
pub const SMITH: u8 = 20;
pub const COOPER: u8 = 21;
pub const SPEAR_MAKING: u8 = 22;
pub const BOW_MAKING: u8 = 23;
pub const PICK_UP: u8 = 24;
/// Pours out what is in its bucket, or fetches water for a place: a bed gets it over the ground, and at a home it is
/// kept in the buckets that stand there.
pub const BRING_WATER: u8 = 25;
pub const HANDIWORK: u8 = 26;
pub const UNDO: u8 = 27;
/// Those that one does for others or for pay: see world/jobs.rs. No option has them, only offers do.
pub const GUARD: u8 = 28;
/// Brings goods from where they lie, or grow, to where they are of use: see world/goods.rs.
pub const CARRY: u8 = 29;
pub const HAUL_STONE: u8 = 30;
pub const HAUL_ORE: u8 = 31;
/// Takes what is one's due out of the store of a village: pay, or a ration.
pub const COLLECT: u8 = 32;
/// Sets young trees where there are none. Everybody near will have the wood one day.
pub const PLANT_TREES: u8 = 33;
/// Goes along with somebody and does what they do, for them and at the same place. It is never what somebody
/// is at: from then on that is the goal of the other.
pub const JOIN: u8 = 34;
/// Puts up a post that says whose land it is, or renews it.
pub const MARK_LAND: u8 = 35;
/// Works on a boat until its next part is in, or it is mended: on that of its family, or on a new one.
pub const BUILD_BOAT: u8 = 36;
/// Puts things into the boat, what lies or grows at the place that it picks, and takes them out and home.
pub const LOAD_BOAT: u8 = 37;
pub const UNLOAD_BOAT: u8 = 38;
/// Goes by boat to a shore.
pub const SAIL: u8 = 39;
/// Brings water to a fire that got away, over and over, until it is out or nothing is left to save.
pub const ANSWER_FIRE: u8 = 40;
/// Out for fish in a boat, or through the ice of a lake, and home with them.
pub const FISHING: u8 = 41;
/// Puts a body into the ground: as it is, or after laying it into the body of an animal.
pub const BURY: u8 = 45;
pub const BURY_IN_BEAST: u8 = 46;
/// Carries a body away from where people live, and leaves it there.
pub const CARRY_OFF: u8 = 47;
/// Is this about a boat that one has in mind?
#[inline(always)]
pub fn needs_boat(goal: u8) -> bool {
    matches!(goal, BUILD_BOAT..=SAIL | FISHING)
}
/// Goes below ground for a load of ore and brings it to where it is of use; props up what others dug; lays rails where
/// ore is carried often.
pub const MINE: u8 = 42;
pub const SHORE_UP: u8 = 43;
pub const LAY_TRACK: u8 = 44;
/// Raises one of the core buildings of a village, goes on with it or mends it. The place says which one it is.
pub const RAISE: u8 = 48;
/// Fills a charcoal pit with wood and lights it.
pub const BURN_COAL: u8 = 49;
/// Blows a horn or beats a drum, so that everybody near by hears it.
pub const SOUND_ALARM: u8 = 50;
/// Hollows out a log and hangs it up at a tower, the store or its own home, to beat it.
pub const MAKE_DRUM: u8 = 51;
/// Makes a pen near home, or mends it, piece by piece.
pub const MAKE_PEN: u8 = 52;
/// Brings an animal home on a rope: into the pen, if there is one.
pub const BRING_ANIMAL: u8 = 53;
/// Stays with the animals at home, so that they get used to people, and milks them.
pub const KEEP_ANIMALS: u8 = 54;
/// Slaughters one of them, if there are more than the family breeds from.
pub const SLAUGHTER: u8 = 55;
/// Teaches one of the cattle at home to pull, or makes the plow or the sledge that it goes before.
pub const BREAK_IN: u8 = 56;
/// Calls others to drive a herd into a pen together, or goes along with them: see world/drives.rs.
pub const DRIVE: u8 = 57;
/// What one can lend a hand with, or go along to.
pub const SHARED: [u8; 25] = [GATHER, CHASE, FIREWOOD, TEND, SETTLE, MASON, WALL, EXPLORE, RAID, PLANT_TREES, MARK_LAND, BUILD_BOAT, LOAD_BOAT, UNLOAD_BOAT, SAIL, ANSWER_FIRE, FISHING, MINE, SHORE_UP, LAY_TRACK, BURY, BURY_IN_BEAST, RAISE, BURN_COAL, MAKE_PEN];
/// What each is called, and what sort of thing it is, for whoever watches.
pub const GOAL_KINDS: [(&str, u8); 58] = [
    ("rest", CALM),
    ("sleep", CALM),
    ("drink", CALM),
    ("eat", FOOD),
    ("gather food", FOOD),
    ("put things by", FOOD),
    ("feed someone", FOOD),
    ("keep company", CALM),
    ("court", CALM),
    ("explore", CALM),
    ("attack", FIGHT),
    ("raid a home", FIGHT),
    ("hunt", HUNTS),
    ("light a fire", BUILDS),
    ("fetch firewood", BUILDS),
    ("tend plants", FOOD),
    ("build a home", BUILDS),
    ("set stone", BUILDS),
    ("raise a wall", BUILDS),
    ("make a stone tool", CRAFTS),
    ("make an iron edge", CRAFTS),
    ("make a barrel", CRAFTS),
    ("make a spear", CRAFTS),
    ("make a bow", CRAFTS),
    ("pick things up", FOOD),
    ("bring water", BUILDS),
    ("work by hand", CRAFTS),
    ("take a wall apart", FIGHT),
    ("stand guard", FIGHT),
    ("carry goods", BUILDS),
    ("bring stone", BUILDS),
    ("bring ore", BUILDS),
    ("fetch its due", FOOD),
    ("plant trees", BUILDS),
    ("go along with someone", CALM),
    ("mark the land", BUILDS),
    ("build a boat", BUILDS),
    ("load a boat", BUILDS),
    ("unload a boat", BUILDS),
    ("go by boat", CALM),
    ("put out a fire", BUILDS),
    ("go fishing", FOOD),
    ("mine", BUILDS),
    ("prop up a tunnel", BUILDS),
    ("lay rails", BUILDS),
    ("bury the dead", BUILDS),
    ("bury the dead in a beast", BUILDS),
    ("carry a body away", BUILDS),
    ("raise a building for the village", BUILDS),
    ("burn charcoal", CRAFTS),
    ("sound the alarm", FIGHT),
    ("make a log drum", CRAFTS),
    ("make a pen", BUILDS),
    ("bring an animal home", FOOD),
    ("look after animals", FOOD),
    ("slaughter an animal", FOOD),
    ("teach an ox to work", BUILDS),
    ("drive a herd", FOOD),
];
pub const GOALS: usize = GOAL_KINDS.len();

/// The sorts, as others see from afar what somebody is at.
pub const CALM: u8 = 0;
pub const FOOD: u8 = 1;
pub const BUILDS: u8 = 2;
pub const CRAFTS: u8 = 3;
pub const HUNTS: u8 = 4;
pub const FIGHT: u8 = 5;
pub const SORTS: usize = 6;

/// The places, by their numbers in `agent::places`.
const HERE: usize = 0;
const DRINK_AT: usize = 1;
const EAT_AT: [usize; 3] = [2, 3, 4];
const LIVE_AT: usize = 5;
const FAMILY: usize = 6;
const MEET: usize = 7;
const ANIMAL: usize = 8;
const WARM_AT: usize = 9;
const WOOD_AT: usize = 10;
const ONWARD: usize = 11;
const STONES_AT: usize = 12;
const CHILD_AT: usize = 13;
const IRON_AT: usize = 14;
const THEIRS_AT: usize = 15;
/// What one is at already is the last of the places.
pub const AT_IT: usize = WAYS + 1;
/// The store of its own village.
pub const STORE_AT: usize = 16;
/// Whoever it knows best of those in view who are no family.
pub const FRIEND_AT: usize = 17;
/// The core buildings of its village, in the order of CORES: finished, begun or falling in.
pub const CORE_AT: [usize; 4] = [22, 23, 24, 25];
/// The boat of its family that is near, or any other in sight; or where there is none the nearest shore to build one.
pub const BOAT_AT: usize = 18;
/// A way below ground that it knows of, and what lies behind it.
pub const MOUTH_AT: usize = 19;
/// The other end of the tie between a master and a helper.
pub const TIE_AT: usize = 20;
/// The body that it would notice first.
pub const BODY_AT: usize = 21;
/// Where an alarm that one hears calls to.
pub const ALARM_AT: usize = 26;
const _: () = assert!(AT_IT + 1 == PLACES);

/// Goals that are about an animal: `goal_row` is its row and `goal_who` its uid.
#[inline(always)]
pub fn about_animal(goal: u8) -> bool {
    matches!(goal, CHASE | BRING_ANIMAL | SLAUGHTER | BREAK_IN)
}

/// Every goal with every place or person it can be about.
pub const OPTIONS: [(u8, usize); 123] = [
    (IDLE, HERE),
    (IDLE, WARM_AT),
    (NAP, HERE),
    (NAP, LIVE_AT),
    (NAP, WARM_AT),
    (WATER, HERE),
    (WATER, DRINK_AT),
    (MEAL, HERE),
    (MEAL, EAT_AT[0]),
    (MEAL, EAT_AT[1]),
    (MEAL, EAT_AT[2]),
    (MEAL, LIVE_AT),
    (GATHER, HERE),
    (GATHER, EAT_AT[0]),
    (GATHER, EAT_AT[1]),
    (GATHER, EAT_AT[2]),
    (PUT_BY, HERE),
    (PUT_BY, LIVE_AT),
    (FEED, HERE),
    (FEED, FAMILY),
    (FEED, MEET),
    (FEED, CHILD_AT),
    (VISIT, FAMILY),
    (VISIT, MEET),
    (VISIT, CHILD_AT),
    (COURT, FAMILY),
    (COURT, HERE),
    (EXPLORE, ONWARD),
    (ATTACK, HERE),
    (ATTACK, FAMILY),
    (ATTACK, MEET),
    (RAID, THEIRS_AT),
    (CHASE, ANIMAL),
    (CHASE, HERE),
    (LIGHT_FIRE, HERE),
    (LIGHT_FIRE, LIVE_AT),
    (FIREWOOD, HERE),
    (FIREWOOD, LIVE_AT),
    (TEND, HERE),
    (TEND, EAT_AT[0]),
    (TEND, EAT_AT[1]),
    (TEND, EAT_AT[2]),
    (SETTLE, HERE),
    (SETTLE, LIVE_AT),
    (MASON, HERE),
    (MASON, LIVE_AT),
    (TOOL, HERE),
    (TOOL, STONES_AT),
    (SMITH, HERE),
    (SMITH, IRON_AT),
    (COOPER, HERE),
    (COOPER, LIVE_AT),
    (SPEAR_MAKING, HERE),
    (SPEAR_MAKING, WOOD_AT),
    (BOW_MAKING, WOOD_AT),
    (PICK_UP, HERE),
    (BRING_WATER, HERE),
    (HANDIWORK, HERE),
    (UNDO, HERE),
    (PUT_BY, STORE_AT),
    (COLLECT, STORE_AT),
    (PLANT_TREES, HERE),
    (VISIT, FRIEND_AT),
    (FEED, FRIEND_AT),
    (JOIN, FAMILY),
    (JOIN, MEET),
    (JOIN, FRIEND_AT),
    (ANSWER_FIRE, HERE),
    (ANSWER_FIRE, WARM_AT),
    (ANSWER_FIRE, LIVE_AT),
    (ANSWER_FIRE, STORE_AT),
    (ANSWER_FIRE, THEIRS_AT),
    (BRING_WATER, LIVE_AT),
    (BRING_WATER, STORE_AT),
    (BRING_WATER, EAT_AT[0]),
    (BRING_WATER, EAT_AT[1]),
    (BRING_WATER, EAT_AT[2]),
    (WATER, LIVE_AT),
    (BUILD_BOAT, BOAT_AT),
    (LOAD_BOAT, HERE),
    (LOAD_BOAT, EAT_AT[0]),
    (LOAD_BOAT, LIVE_AT),
    (LOAD_BOAT, WOOD_AT),
    (LOAD_BOAT, STONES_AT),
    (UNLOAD_BOAT, BOAT_AT),
    (FISHING, BOAT_AT),
    (MINE, MOUTH_AT),
    (SHORE_UP, MOUTH_AT),
    (LAY_TRACK, MOUTH_AT),
    (JOIN, TIE_AT),
    (VISIT, TIE_AT),
    (FEED, TIE_AT),
    (BURY, HERE),
    (BURY, BODY_AT),
    (BURY_IN_BEAST, HERE),
    (BURY_IN_BEAST, BODY_AT),
    (CARRY_OFF, HERE),
    (CARRY_OFF, BODY_AT),
    (ANSWER_FIRE, ALARM_AT),
    (RAISE, CORE_AT[0]),
    (RAISE, CORE_AT[1]),
    (RAISE, CORE_AT[2]),
    (RAISE, CORE_AT[3]),
    (BURN_COAL, CORE_AT[1]),
    (SMITH, CORE_AT[2]),
    (COLLECT, CORE_AT[2]),
    (GUARD, CORE_AT[3]),
    (GUARD, STORE_AT),
    (GUARD, LIVE_AT),
    (SOUND_ALARM, HERE),
    (SOUND_ALARM, CORE_AT[3]),
    (SOUND_ALARM, STORE_AT),
    (MAKE_DRUM, CORE_AT[3]),
    (MAKE_DRUM, STORE_AT),
    (MAKE_DRUM, LIVE_AT),
    (EXPLORE, ALARM_AT),
    (MAKE_PEN, LIVE_AT),
    (BRING_ANIMAL, ANIMAL),
    (KEEP_ANIMALS, LIVE_AT),
    (SLAUGHTER, LIVE_AT),
    (BREAK_IN, LIVE_AT),
    (DRIVE, LIVE_AT),
    (DRIVE, ANIMAL),
];
/// The choice to go on with what one is at, after all of these.
pub const GO_ON: usize = OPTIONS.len();
/// Goals that need a piece of ground, out of some that lie near by, and how many of those one weighs.
pub const ON_GROUND: [u8; 5] = [SETTLE, WALL, MARK_LAND, SAIL, RAISE];
pub const SITES: usize = 8;
/// Tiles from which those are taken.
pub const SITE_REACH: i32 = 4;
pub const FIRST_SITE: usize = GO_ON + 1;
/// Work that others offer, some of it at a time. What it is about is in the offer, so each is weighed by the
/// row of its own goal and that of working for pay.
pub const FIRST_OFFER: usize = FIRST_SITE + ON_GROUND.len() * SITES;
pub const OFFERS: usize = 4;
pub const CHOICES: usize = FIRST_OFFER + OFFERS;

/// What a choice is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choose {
    /// A goal, and the place it is about.
    Goal(u8, usize),
    GoOn,
    /// A goal, and which of the tiles near by.
    Ground(u8, usize),
    /// To take work that somebody offers.
    Offer(usize),
}

#[inline(always)]
pub fn chosen(c: usize) -> Choose {
    if c < GO_ON {
        Choose::Goal(OPTIONS[c].0, OPTIONS[c].1)
    } else if c == GO_ON {
        Choose::GoOn
    } else if c >= FIRST_OFFER {
        Choose::Offer(c - FIRST_OFFER)
    } else {
        Choose::Ground(ON_GROUND[(c - FIRST_SITE) / SITES], (c - FIRST_SITE) % SITES)
    }
}

/// In place of a goal, where somebody chooses work that others offer.
pub const HIRED: u8 = GOALS as u8;
/// The goal of a choice, for somebody who is at this one, or HIRED.
#[inline(always)]
pub fn goal_of(c: usize, at: u8) -> u8 {
    match chosen(c) {
        Choose::Goal(goal, _) | Choose::Ground(goal, _) => goal,
        Choose::GoOn => at,
        Choose::Offer(_) => HIRED,
    }
}

#[inline(always)]
pub fn site_choice(j: usize, k: usize) -> usize {
    FIRST_SITE + j * SITES + k
}

/// Why somebody thinks again.
pub const DONE: u8 = 0;
/// It cannot be gone on with: the wood is gone, somebody left, the tile is taken.
pub const STUCK: u8 = 1;
/// Struck, in pain, a hunter near, or the own door under blows.
pub const STARTLED: u8 = 2;
/// Hunger, thirst, cold or tiredness got worse by a step.
pub const IN_NEED: u8 = 3;
/// Night fell, day broke, a storm began or ended.
pub const NEW_HOUR: u8 = 4;
/// A child cries, somebody courts or gave something.
pub const CALLED: u8 = 5;
pub const RESTLESS: u8 = 6;
pub const WHYS: usize = 7;

/// Ticks after which the least and the most patient are restless.
pub const PATIENCE: [f64; 2] = [30.0, 110.0];
/// The same for what has no end of its own, and for a fight.
pub const LINGERS: f64 = 0.4;
pub const FIGHTS_ON: f64 = 0.15;
pub const HIRED_STAYS: f64 = 3.0;
/// Ticks for which one does not try again what could not be done.
pub const GIVES_UP: i32 = 60;
/// Tiles from which the most timid and the boldest take fright at a hunter.
pub const FRIGHT: [f64; 2] = [8.0, 3.0];
/// Ticks between two looks around for danger.
pub const LOOKS_UP: i32 = 4;

/// Crafts that grow by doing.
pub const WOODWORK: usize = 0;
pub const STONEWORK: usize = 1;
pub const IRONWORK: usize = 2;
pub const FIELDWORK: usize = 3;
pub const HUNTING: usize = 4;
/// Carrying goods for others, and running the store and the work of a village.
pub const HAULING: usize = 5;
pub const STEWARDSHIP: usize = 6;
/// Digging, props and rails.
pub const MINING: usize = 7;
/// Going along with those who work where it is dangerous, and standing watch there.
pub const GUARDING: usize = 8;
/// Putting things in their place, mending what is worn and finishing what was left.
pub const UPKEEP: usize = 9;
/// Looking after the sick of a village.
pub const HEALCRAFT: usize = 10;
/// Doing for all what others do for themselves each day.
pub const COOKING: usize = 11;
pub const WATERING: usize = 12;
pub const BURYING: usize = 13;
/// Looking after the animals of all the families around.
pub const HERDING: usize = 14;
pub const TRADES: usize = 15;
/// Those that a mind is told of so far.
pub const FELT_TRADES: usize = 5;
/// What somebody is whose trade it is.
pub const TRADE_NAMES: [&str; TRADES] = ["builder", "mason", "smith", "farmer", "hunter", "carrier", "steward", "miner", "guard", "maintainer", "healer", "cook", "water carrier", "gravedigger", "herder"];
/// Everybody gets this good at anything by the way. Only who has it for a trade gets beyond, and from here on is a master.
pub const BY_THE_WAY: f64 = 0.3;
pub const MASTER: f64 = 0.7;
/// Ticks without working at a trade after which one has it no more: two days [chosen].
pub const LEAVES_TRADE: i32 = 1600;
/// Ticks for which one goes from one piece of work straight on to the next: half a day [chosen].
pub const SHIFT_LASTS: i32 = 400;
/// Ticks in a day that somebody with a trade gives to it before anything that can wait: half of the light [chosen].
pub const A_DAYS_WORK: i32 = 240;
/// The share of a load's weight that a master carrier does not feel.
pub const CARRIES_EASY: f64 = 0.5;
/// The pace of a beginner and of a master, next to 1.
pub const PRACTICE: [f64; 2] = [0.8, 1.5];
/// Ticks of doing that bring one two thirds of the way to mastery, and in which two thirds are forgotten.
/// Who does a bit of everything stays a beginner, and whoever keeps at one thing masters it in a few days.
pub const LEARNT_IN: f64 = 160.0;
pub const FORGOTTEN_IN: f64 = 3_000.0;
/// How many times faster one learns beside somebody one knows who can do it, and tiles for that.
pub const TAUGHT: f64 = 2.0;
pub const TEACHES_FROM: f64 = 3.0;
/// Pace, and wear on tools, of the most careless and the most careful.
pub const HASTE: [f64; 2] = [1.15, 0.85];
pub const WEARS: [f64; 2] = [1.4, 0.6];
/// The share of an iron edge that a beginner gets out of a load of ore, and the wood that one wastes on a barrel.
pub const POOR_IRON: f64 = 0.5;
pub const WASTES: f64 = 0.4;
/// How much tiredness takes from the pace of work.
pub const TIRED_WORKS: f64 = 0.4;

/// Something between two numbers.
#[inline(always)]
pub fn between([least, most]: [f64; 2], share: f64) -> f64 {
    least + (most - least) * share
}

/// Loads of each kind that a heap on the ground holds.
pub const HEAP: f64 = 8.0;
/// Share of the wood in a heap that rots in a tick.
pub const HEAP_ROTS: f64 = 1.0 / 20_000.0;

/// How strongly what somebody is given to by nature weighs: the odds of a sort of goal go up or down by this
/// power of e at most.
pub const BENT: f64 = 0.7;
/// How strongly the way weighs: each tile of easy ground there makes a goal less likely by this power of e, up to so many
/// tiles [chosen, by what people do with their day: see `World::minds_way`].
pub const MINDS_WAY: f64 = 0.3;
pub const FAR_ENOUGH: f32 = 30.0;
/// Goals for which wood is brought to the place, unless somebody has some on the shoulder.
pub const TAKES_WOOD: [u8; 6] = [LIGHT_FIRE, FIREWOOD, WALL, SETTLE, COOPER, PLANT_TREES];
