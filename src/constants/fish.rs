//! Fish, and what people catch them with. All fish of an island, in the sea, in lakes and in rivers, are of the
//! kinds in the one table FISH_KINDS.

/// One kind of fish. They keep in shoals.
pub struct FishKind {
    /// What it is called in the sea and in fresh water.
    pub names: [&'static str; 2],
    /// Biomass of food on one of them.
    pub food: f64,
    /// Tiles from the nearest shore between which its shoals keep. From three on nobody gets there without a boat.
    pub out: [u8; 2],
    /// Tiles of such water for each shoal, and how many fish there are in one that nobody has fished.
    pub water: usize,
    pub shoal: f64,
    /// The odds in a tick that one takes the hook in a full shoal, what it takes of the bait, and what it wears off a rod.
    pub bites: f64,
    pub bait: f64,
    pub wears: f64,
    /// The odds that it gets away and takes half the rod with it when nobody else in the boat lends a hand.
    pub breaks: f64,
}

/// Goods in a boat that have no column of their own: rods, bait and salt.
pub const LOT_RODS: usize = 0;
pub const LOT_BAIT: usize = 1;
pub const LOT_SALT: usize = 2;
pub const LOTS: usize = 3;

pub const SMALL: usize = 0;
pub const MIDDLING: usize = 1;
pub const LARGE: usize = 2;
/// [chosen; the order of sizes is real: herring, cod and tuna, roach, pike and sturgeon]
#[rustfmt::skip]
pub const FISH_KINDS: [FishKind; 3] = [
    FishKind { names: ["herring", "roach"],   food: 0.12, out: [3, 5],  water: 90,  shoal: 600.0, bites: 0.55,  bait: 0.12, wears: 0.002, breaks: 0.0 },
    FishKind { names: ["cod", "pike"],        food: 0.7,  out: [4, 8],  water: 130, shoal: 100.0, bites: 0.1, bait: 0.7, wears: 0.015, breaks: 0.08 },
    FishKind { names: ["tuna", "sturgeon"],   food: 3.0,  out: [6, 11], water: 180, shoal: 30.0,   bites: 0.045, bait: 1.0, wears: 0.06,  breaks: 0.45 },
];

/// How much a shoal grows in a year while it is small, and what comes in from the open sea in a year, next to a full one:
/// where nothing is left there are fish again some years later [real idea: logistic growth].
pub const FISH_GROW: f64 = 1.2;
pub const FISH_DRIFT_IN: f64 = 0.03;
/// Tiles a tick at which a shoal goes about, and how far at a time.
pub const SHOAL_PACE: f64 = 0.02;
pub const SHOAL_ROAMS: i32 = 7;

/// Tiles from a boat within which its people get their hooks into a shoal.
pub const CASTS: f64 = 1.6;
/// The share of the drift that an anchor lets a boat have.
pub const ANCHORED: f64 = 0.1;
/// Holes in the ice: ticks that it takes to cut one, and more for each person that the ice there holds; how far it has
/// to be open; how much of it freezes over in a tick, once nobody used it for so many; tiles around it from which fish
/// come to the light; how many can sit at one; and the largest fish that comes out through it, biomass of food [chosen].
pub const HOLE_WORK: f64 = 8.0;
pub const ICE_WORK: f64 = 2.0;
pub const HOLE_OPEN: f64 = 0.5;
pub const HOLE_FREEZES: f64 = 1.0 / 400.0;
pub const HOLE_KEPT: i32 = 4;
pub const HOLE_DRAWS: f64 = 2.5;
pub const HOLE_LINES: f64 = 4.0;
pub const FITS_THROUGH: f64 = 1.0;
/// Tiles that people walk out to fish through the ice, and ticks for which what is left of a fish is good for a hook.
pub const WALKS_OUT: f64 = 14.0;
pub const SCRAPS_LAST: i32 = 200;
/// Ticks without a bite after which they leave a hole.
pub const NOTHING_BITES: i32 = 60;

/// Tiles over which people know of a shoal, by the birds above it. A shoal with less than this share of its fish draws none.
pub const KNOWS_SHOALS: f64 = 24.0;
pub const FEW_LEFT: f64 = 0.12;
/// How well a bare hook does, next to a baited one, and a worm where a large fish would rather have a piece of fish.
pub const BARE_HOOK: f64 = 0.25;
pub const WORM_FOR_LARGE: f64 = 0.4;
/// Biomass of a piece of fish on the hook.
pub const PIECE: f64 = 0.08;
/// Energy a tick that it takes to hold a rod, next to other work.
pub const ANGLING: f64 = 0.4;

/// Ticks in which one makes a rod with a sharp edge, line and hook and all, and baits that one digs up at the shore in a tick.
pub const ROD_WORK: f64 = 15.0;
pub const DIGS_BAIT: f64 = 0.5;
/// Baits in a boat, lying loose and in a barrel, and the share of them that goes bad in a tick.
pub const BAIT_ROOM: [f64; 2] = [6.0, 24.0];
pub const BAIT_SPOILS: [f64; 2] = [1.0 / 500.0, 1.0 / 5000.0];
/// Pouches of salt in a boat, loose and in a barrel, and the share that melts away in a tick when it lies loose.
pub const SALT_ABOARD: [f64; 2] = [1.0, 6.0];
pub const SALT_MELTS: f64 = 1.0 / 300.0;
/// Loads that a rod and a pouch of salt take up when they lie loose, and how much more room a whole fish takes than its cuts.
pub const ROD_LOAD: f64 = 0.15;
pub const SALT_LOAD: f64 = 0.2;
pub const BULKY: f64 = 1.5;
/// Biomass that one cuts up in a tick with a sharp edge, rubs salt into, and that a pouch of salt is enough for.
pub const CUTS: f64 = 0.2;
pub const RUBS: f64 = 0.4;
pub const SALT_FOR: f64 = 8.0;

/// Fresh food that a boat brings home for each one aboard. With salt or an empty barrel they fill the boat.
pub const FRESH_ENOUGH: f64 = 7.0;
/// Tiles from the boat to home, or to salt, for it to be worth fetching a barrel or a pouch before going out.
pub const FETCH_CASK: f64 = 14.0;
/// Barrels that people take along: one for rods and bait, one for salt, one for fish.
pub const CASKS_ALONG: f64 = 3.0;
pub const SALT_ON_THE_WAY: i32 = 20;
/// Pouches of salt that one scrapes together for a barrel before going back.
pub const SALT_FETCHED: f64 = 3.0;
/// Ticks without a bite after which they go home.
pub const NO_BITES: i32 = 140;
/// The share of the water in a body at which they turn back.
pub const DRY_MOUTH: f64 = 0.25;
/// How much more fish than other food one carries: strung up on a pole over the shoulder.
pub const ON_A_POLE: f64 = 2.0;
/// The shares of the water and the energy in a body below which one drinks and eats before going out.
pub const DRINKS_FIRST: f64 = 0.85;
pub const EATS_FIRST: f64 = 0.8;
/// The share of the water in a body below which one drinks out there, if there is anything to drink.
pub const DRINKS_ABOARD: f64 = 0.6;
/// What the best shoal has to be worth for anybody to think of going out.
pub const WORTH_A_TRIP: f64 = 0.3;
/// People that a roof on a boat keeps dry, and how much of the warmth of a hut there is under it.
pub const UNDER_ROOF: f64 = 3.0;
pub const CABIN: f64 = 0.4;
