//! Three kinds that eat each other in a circle: wolves eat boars, boars eat snakes, and snakes take the cubs of
//! wolves. So none of them grows without end: whoever becomes many feeds the one that eats it. Cattle stand
//! beside the circle. They turn grass into meat and milk, and wolves eat them as well. Wolves that live off herds of people would
//! still become too many, so packs keep others off their ground: see world/packs.rs.

/// Runs through the woods, digs for roots and acorns, and eats snakes [real: boars do, and their hide and fat
/// protect them from most bites].
pub const BOAR: u8 = 2;
/// Lies in wait for mice, and for cubs whose mother is not over them.
pub const SNAKE: u8 = 3;
pub const ANIMALS: usize = 4;
pub const KIND_NAMES: [&str; ANIMALS] = ["wolf", "cattle", "boar", "snake"];

/// Which kinds the first groups are, repeating, and how many live together, by kind.
pub const FIRST_OF_CIRCLE: [u8; 10] = [
    super::GRAZER, super::HUNTER, BOAR, SNAKE, super::GRAZER, BOAR, SNAKE, super::GRAZER, BOAR, SNAKE,
];
pub const LIVE_TOGETHER: [usize; ANIMALS] = [2, 4, 3, 3];

/// What decides who lasts. It is a part of the world and no constant, so that a trial can change it.
/// Lists go by kind. All of them are chosen, so that each kind lasts.
#[derive(Clone, Copy, Debug)]
pub struct Circle {
    /// Without it there are only wolves and cattle, and packs keep others from breeding near them.
    pub on: bool,
    /// Units that one of average build needs in a tick.
    pub cost: [f64; ANIMALS],
    /// Units that whoever kills a grown one gets out of it. A small one gives less.
    pub feeds: [f64; ANIMALS],
    /// Ticks that one lives, give or take a fifth.
    pub lives: [f64; ANIMALS],
    /// Units a tick on ground full of roots, or of mice, the share of them that this takes, and how fast they come back.
    pub rooting: f64,
    pub roots_eaten: f64,
    pub roots_grow: f64,
    pub mousing: f64,
    pub mice_eaten: f64,
    pub mice_grow: f64,
    /// Share of full ground that open grass bears of roots.
    pub open_roots: f64,
    /// Odds that a snake which has a cub within reach strikes it in a tick.
    pub strikes: f64,
    /// Tiles from which one of each kind is seen by whoever would eat it, where it can hide: cattle and boars among
    /// trees, snakes and cubs everywhere.
    pub shows: [f64; ANIMALS],
    /// Share of the time that a snake is out of its hole, where a boar can get it.
    pub out: f64,
    /// Stores below which each kind goes after others, and ticks that it rests after a kill.
    pub hunts_at: [f64; ANIMALS],
    pub digests: [f64; ANIMALS],
    /// Stores from which each kind bears young, and ticks until the same mother bears again.
    pub bears_at: [f64; ANIMALS],
    pub rears: [f64; ANIMALS],
    /// How strongly each kind keeps to the ground that feeds it: odds of turning back from worse ground.
    pub keeps_to: [f64; ANIMALS],
    /// Tiles from which people make out a wild animal that lies low among trees or reeds.
    pub found_from: f64,
    /// Fear that one takes from seeing its like struck by people.
    pub frightens: f64,
    /// Odds that one of each kind turns on whoever struck it or one of its own; for a snake, that it bites in a tick whoever walks
    /// past within reach.
    pub brave: [f64; ANIMALS],
    /// How much of that is left against a wolf, or another animal.
    pub braves_wolves: f64,
}

pub const USUAL_CIRCLE: Circle = Circle {
    on: true,
    cost: [0.08, 0.06, 0.07, 0.028],
    feeds: [90.0, 130.0, 110.0, 27.0],
    lives: [9600.0, 12_000.0, 17_000.0, 6000.0],
    rooting: 0.34,
    roots_eaten: 0.01,
    roots_grow: 0.0032,
    mousing: 0.15,
    mice_eaten: 0.0065,
    mice_grow: 0.0027,
    open_roots: 0.33,
    strikes: 0.015,
    shows: [3.0, 1.0, 0.8, 1.0],
    out: 0.15,
    hunts_at: [110.0, 0.0, 90.0, 140.0],
    digests: [250.0, 0.0, 25.0, 600.0],
    bears_at: [155.0, 90.0, 155.0, 150.0],
    rears: [3000.0, 600.0, 1700.0, 1100.0],
    keeps_to: [0.0, 0.0, 3.0, 3.0],
    found_from: 1.0,
    frightens: 0.5,
    brave: [0.7, 0.6, 0.6, 0.01],
    braves_wolves: 0.25,
};
/// How many other grown wolves live within TERRITORY of one at most before no more are born there [real: a pack keeps others off its
/// ground, and its grown young leave it].
pub const HOLDS_AREA: usize = 3;
/// And how few there are where one bears two cubs at a time.
pub const TWINS_BELOW: usize = 2;
/// Tiles from which a grown wolf keeps snakes from a cub.
pub const WATCHES_CUBS: f64 = 4.0;
/// Tiles from which wolves smell cattle and boars, and the stores below which they go there.
pub const SMELLS_PREY: f64 = 25.0;
pub const FOLLOWS_SCENT_AT: f64 = 80.0;
/// What a charge does to a grown person, where a wound of 1 kills, and a snake's bite.
pub const GORES: [f64; ANIMALS] = [0.25, 0.14, 0.18, 0.2];
/// Tiles from which others of its kind come to the help of one, how many have to be there before they do, and how many come at once.
pub const COMES_FROM: [f64; ANIMALS] = [8.0, 4.0, 4.0, 0.0];
pub const STANDS_FROM: [usize; ANIMALS] = [2, 4, 3, 99];
pub const COME_AT_ONCE: usize = 2;
/// Ticks that one keeps at it, tiles from which it strikes and from which it lets go, ticks between two charges, and the share of what
/// kills it after which it has had enough.
pub const TURNS_FOR: i32 = 24;
pub const STRIKES_FROM: f64 = 0.9;
pub const GIVES_UP_AT: f64 = 7.0;
pub const GATHERS_ITSELF: i32 = 10;
pub const GIVES_IN: f64 = 0.5;
/// Tiles within which a boar that can't get away turns round.
pub const CORNERED: f64 = 2.0;
/// Tiles within which one treads on a snake, and ticks until it has venom again.
pub const TREADS_ON: f64 = 0.5;
pub const EMPTY_FANGS: i32 = 800;
/// Share of what a grown one gives that is on the smallest.
pub const SMALL_MEAL: f64 = 0.3;
/// Ticks that a snake stays out of its hole, or in it, at least.
pub const STAYS_OUT: i32 = 50;
/// How much closer one has to come to find a wary one: this share of the way.
pub const WARY_HIDE: f64 = 0.5;
/// How many times further off one is found that runs, charges or bleeds.
pub const RUNS_SEEN: f64 = 2.0;
/// Share of its stores, with what it digests, below which somebody hunts wild animals.
pub const HUNTS_BELOW_FULL: f64 = 0.5;
/// Tiles from which its like sees what people do to an animal, and fear that wears off in a tick: about two years for all.
pub const SAW_IT: f64 = 12.0;
pub const FEAR_WEARS_OFF: f64 = 1.0 / 9600.0;
/// Trees on a tile, next to a full wood, from which animals hide among them and find roots there, though it is no wood yet or no more.
pub const THICKET: f64 = 0.08;
/// Share of its rest after running that the most wary do without.
pub const GETS_UP: f64 = 0.9;

/// How hurt somebody is who leaves wild animals be, where those fight back.
pub const LEAVES_BE: f64 = 0.4;
