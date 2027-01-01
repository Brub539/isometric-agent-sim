//! What nature puts on large maps, see world/layout. Each has a bit, and a map can be made without it.

use super::{DAY, MEAT, YEAR};

pub const EVERY_WONDER: u32 = u32::MAX;

/// Maps with sides from here on are laid out as a world of their own: one great island or several.
pub const GREAT: usize = 160;

/// Tiles of land from which on an isle has life, on such a map.
pub const ISLET: usize = 25;

/// Lakes of 20 to 50 tiles across.
pub const GREAT_LAKES: u32 = 1;
/// Rivers that carry much water have beds of 3 to 7 tiles.
pub const BROAD_RIVERS: u32 = 1 << 1;
/// Whoever swims far from the shore tires and drowns.
pub const DEEP_WATER: u32 = 1 << 2;
/// Mountain ranges from shore to shore, with a few passes.
pub const MOUNTAINS: u32 = 1 << 3;
/// Currents of the sea.
pub const SEA_CURRENTS: u32 = 1 << 4;
/// Tiles a tick of the fastest one: half as fast as a person swims.
pub const SEA_CURRENT: f64 = 0.045;

/// Tiles off the shore from which on nobody can stand.
pub const DEEP: u8 = 2;
/// Ticks that a healthy grown person with free hands stays afloat [chosen: about nine tiles, and with the
/// shallows on both sides a water of ten], and ticks ashore until it could do so again.
pub const AFLOAT: f64 = 110.0;
pub const BREATHER: f64 = 400.0;
/// How much of that strength has to be gone before a swimmer thinks of nothing but the shore.
pub const HALF_SPENT: f64 = 0.5;
/// C too cold that make the strength go twice as fast.
pub const COLD_WATER: f64 = 25.0;
/// Of a fatal wound per tick for whoever has no strength left.
pub const GOES_UNDER: f64 = 1.0 / 15.0;
/// Units a tick, on top of the way: ten tiles of deep water cost about a quarter of a day's food [real: swimming
/// takes several times what walking does; the size is chosen].
pub const SWIM_COST: f64 = 0.3;
/// Tiles of level grass that people would rather walk than cross one tile of deep water, and tiles off the shore
/// that they never set out for.
pub const DEEP_DETOUR: f64 = 9.0;
pub const SWUM_FROM_SHORE: u8 = 5;
/// Tiles a tick that the current of a broad river pushes a swimmer in deep water.
pub const DEEP_CURRENT: f64 = 0.06;

/// Great lakes freeze over in cold winters, from the shores inwards.
pub const FROZEN_LAKES: u32 = 1 << 5;
/// C of a whole day below which they do. [chosen: in an ordinary winter that comes on one island in three, in a hard
/// one on two of three]
pub const LAKE_FREEZES: f64 = 10.5;
/// Degrees below it times ticks after which the ice is one tile further out, and after which it holds one more
/// grown person with free hands on the same spot.
pub const ICE_SPREADS: f64 = 110.0;
pub const ICE_THICKENS: f64 = 200.0;
/// No winter makes the ice thicker than this, in the same measure, so that spring gets the better of it.
pub const THICKEST_ICE: f64 = 3500.0;
/// So many persons the ice has to hold before people take it for a way: one with all that can be carried.
pub const ICE_TRUSTED: f64 = 2.0;

/// Great herds that cross the land twice a year, see migrations.rs.
pub const MIGRATIONS: u32 = 1 << 6;
/// Tiles of an isle for each of them, and the most on one.
pub const LAND_FOR_A_HERD: usize = 4500;
pub const MOST_HERDS: usize = 3;
/// Animals in one at first, and tiles from the middle of its ground to its edge.
pub const GREAT_HERD: usize = 90;
pub const HERD_SPREADS: i32 = 9;
/// Tiles between its two grounds, at least, as the crow flies.
pub const SHORTEST_TRAIL: f64 = 45.0;
/// Tiles a tick on the way: a good day for a trail of 150 [real: caribou and wildebeest do tens of km a day].
pub const HERD_PACE: f64 = 0.2;
/// Share of what a grazer needs that one of a great herd gets by on in winter [real: reindeer burn about 40% less
/// then than in summer].
pub const WINTER_THRIFT: f64 = 0.6;

/// Salt flats, see salt.rs.
pub const SALT_FLATS: u32 = 1 << 7;
/// Tiles of land for each of them, and tiles from the middle of one to its edge.
pub const LAND_FOR_A_FLAT: usize = 14000;
pub const FLAT_REACH: (f64, f64) = (5.0, 9.0);
/// Tiles of walking from which people know of salt, and from which a grazer smells it.
pub const KNOWS_SALT: i32 = 45;
/// Tiles from home to it from which on they would rather make a barrel, and biomass at home that is worth the way.
pub const FETCH_SALT: i32 = 26;
pub const WORTH_SALTING: f64 = 0.8;
pub const SMELLS_SALT: i32 = 16;
/// Ticks between two visits of a grazer to lick, and how long it is drawn there.
pub const LICKS_EVERY: i32 = 1000;
pub const LICKS_FOR: i32 = 140;
/// Ticks in which a grown person scrapes up a pouch of it, and rubs one into food.
pub const SCRAPING: f64 = 50.0;
pub const SALTING: f64 = 15.0;
/// Pouches that a home has room for, and biomass of food times ticks that one lasts: 8 for a winter of 2,400.
pub const SALT_ROOM: f64 = 3.0;
pub const SALT_LASTS: f64 = 8.0 * 2400.0;
/// How fast salted food rots, next to fresh [real: salt pork keeps for a year or more].
pub const SALTED: f64 = 0.05;

/// High land whose river leaves it over a fall, and the canyon below that.
pub const WATERFALLS: u32 = 1 << 8;
pub const CANYONS: u32 = 1 << 9;
/// Flat land with several arms where the greatest river meets the sea.
pub const DELTAS: u32 = 1 << 10;

/// The yearly floods, see floods.rs.
pub const FLOODS: u32 = 1 << 11;
/// Ticks of the year between which the great rivers stand above their banks, and tiles that they reach at most.
pub const RISES: (f64, f64) = (100.0, 800.0);
pub const FLOOD_REACH: usize = 8;
/// What a flood does for the soil, from 0 to 1 [real: the Nile's silt fed Egypt without any dung].
pub const MUD: f64 = 0.6;
/// Shares of a heap that it carries off, and of a plant that it breaks.
pub const SWEEPS: f64 = 0.7;
pub const DROWNS_PLANTS: f64 = 0.3;
/// How high the first one is, from 0 to 1.
pub const FIRST_SPATE: f64 = 0.5;

/// Fish that come up the rivers in autumn, see fish.rs.
pub const FISH_RUNS: u32 = 1 << 12;
/// The tick of the year at which they come in from the sea, ticks that a run lasts in one place, and ticks that they
/// take for a tile upstream.
pub const RUN_BEGINS: i32 = 1900;
pub const RUN_LASTS: i32 = 520;
pub const UPSTREAM: i32 = 4;
/// Tiles from the sea that they get to.
pub const FURTHEST_UP: u16 = 90;
/// Biomass of fish in a shallow at most, and what comes after when some were taken, each time the soil is looked after.
pub const SHOAL: f64 = 0.6;
pub const FISH_COME: f64 = 0.08;
/// What the dead ones do for each bank, by their biomass.
pub const FISH_FEEDS: f64 = 0.1;

/// Land where hardly any rain falls, see layout/deserts.rs, and the springs in it.
pub const DESERTS: u32 = 1 << 13;
pub const OASES: u32 = 1 << 14;
/// What a spring gives in a tick, in tiles of water: what the sun takes from it, and enough for about a band.
pub const SPRING_GIVES: f64 = 0.0045;

/// Years in which it hardly rains.
pub const DROUGHTS: u32 = 1 << 15;
/// One year in so many after the first is one, and the share of the rain that falls in it.
pub const DRY_ODDS: f64 = 0.25;
pub const DRY_RAIN: f64 = 0.25;

/// Wet flat ground with reeds and pools, see layout/swamps.rs.
pub const SWAMPS: u32 = 1 << 16;
/// How many times more often than elsewhere people fall ill in one while the days are warm [real: malaria and other
/// fevers of the marshes; the size is chosen], and from which warmth of the days on, C.
pub const BOG_FEVER: f64 = 20.0;
pub const FEVER_FROM: f64 = 17.0;
/// Tiles from which nobody sees what is among the reeds.
pub const REEDS_HIDE: u8 = 3;

/// Fog, see haze.rs.
pub const FOGS: u32 = 1 << 17;
/// Odds that it comes in a calm night of spring or autumn. In summer it is rarer, in winter more frequent.
pub const FOG_ODDS: f64 = 0.45;
/// When it comes up and when it is gone, in days from dawn on, tiles that a bank of it reaches, and how far one sees
/// in the thickest.
pub const FOG_HOURS: (f64, f64) = (-0.1, 0.2);
pub const FOG_REACH: (f64, f64) = (10.0, 19.0);
pub const IN_FOG: f64 = 2.0;

/// Bars of sand that the sea bares at low water, see tides.rs.
pub const TIDES: u32 = 1 << 18;
/// Ticks from one low water to the next [real: a little more than half a day], and between two looks at it.
pub const TIDE: i32 = DAY / 2;
pub const TIDE_EVERY: i32 = 10;
/// Tiles that a bar is long at most, how many there are on a map at most, and how far the sea has to fall for the
/// middle of one to be bare.
pub const LONGEST_BAR: u8 = 17;
pub const MOST_BARS: usize = 4;
pub const BAR_MIDDLE: f64 = 0.45;
/// How many tiles from the shore flats go, from which height of the noise that says where they are, and how much
/// further the sea has to fall for each tile.
pub const FLATS_WIDE: u8 = 3;
pub const FLATS_FROM: f64 = 0.68;
pub const FLATS_FALL: f64 = 0.24;
/// What the mussels on a tile look like as food, their biomass, and on how many tiles there are any.
pub const MUSSELS: u8 = MEAT;
pub const MUSSELS_LIE: f64 = 0.12;
pub const MUSSELS_ON: f64 = 0.2;

/// Springs of hot water, see layout/volcano.rs. Around one it is never colder than so warm, C, as far as so many
/// tiles from its middle, less and less.
pub const HOT_SPRINGS: u32 = 1 << 19;
pub const STEAM: f64 = 27.0;
pub const STEAMS: f64 = 6.5;

/// Slopes that slide where the trees that held them were cut, see slides.rs.
pub const LANDSLIDES: u32 = 1 << 20;
/// Half levels from which on a step is steep, how much wood has to have held it, and how much of that has to be gone.
pub const STEEP: i32 = 3;
pub const HELD_BY: f64 = 0.3;
pub const LET_GO: f64 = 0.5;
/// Ticks in which dead roots lose their hold [real: some years], and how damp the ground has to be.
pub const ROOTS_ROT: f64 = 2400.0;
pub const SOGGY: f64 = 0.45;
/// Odds that a slope without any roots slides, each time the soil is looked after in a storm.
pub const SLIDES: f64 = 0.1;
/// Tiles along the edge that come down at once at most, and how far over the ground below.
pub const SLIDE_WIDE: i32 = 2;
pub const SLIDE_RUNS: usize = 4;
/// What it does to whoever is under it, in fatal wounds.
pub const BURIES: f64 = 0.8;

/// A volcano, see volcano.rs.
pub const VOLCANO: u32 = 1 << 21;
/// Ticks until it wakes for the first time, the least and how much more at most, and between two times.
pub const WAKES_FIRST: (i32, i32) = (2200, 5200);
pub const WAKES_AGAIN: (i32, i32) = (2 * YEAR, 3 * YEAR);
/// Ticks that it smokes before, and that it goes on.
pub const SMOKES: i32 = 500;
pub const ERUPTS: i32 = 240;
/// Ticks from one tile to the next that lava takes, the least tiles that a stream gets and how many more at most, and
/// how long it glows.
pub const LAVA_EVERY: i32 = 6;
pub const LAVA_RUNS: (usize, usize) = (26, 22);
pub const LAVA_GLOWS: i32 = 420;
/// Fatal wounds in a tick on it.
pub const LAVA_BURNS: f64 = 0.12;
/// Ticks until the rock it leaves has crumbled to soil, the least and how many more [real: centuries; it is chosen so
/// that whoever sees one may live to farm there].
pub const CRUMBLES: (i32, i32) = (YEAR / 2, YEAR);
/// Tiles that ash falls on, times the reach of the mountain, and how much better everything grows on fresh ash [real
/// idea: the richest fields of many lands lie under volcanoes]. What is left of it after a year.
pub const ASH_FALLS: f64 = 3.2;
pub const ASH_FEEDS: f64 = 0.9;
pub const ASH_KEEPS: f64 = 0.75;
/// The share of the leaves that the thickest ash smothers.
pub const ASH_SMOTHERS: f64 = 0.7;
/// Stones that it throws in a tick, how many tiles far, and what one does.
pub const SPEWS: f64 = 0.35;
pub const THROWN: f64 = 1.2;
pub const STONE_HITS: f64 = 0.6;

/// Earthquakes, see quakes.rs.
pub const EARTHQUAKES: u32 = 1 << 22;
/// Ticks until the first, the least and how many more at most, and between two.
pub const QUAKE_FIRST: (i32, i32) = (1700, 3600);
pub const QUAKE_AGAIN: (i32, i32) = (3200, 6400);
/// Odds that its middle is where a river runs along or over the fault, if any does.
pub const BY_RIVERS: f64 = 0.7;
/// Ticks until the earth shakes once more, a little.
pub const AFTERSHOCK: (i32, i32) = (50, 200);
/// Tiles from its middle that one is felt, the least and how many more with its strength.
pub const FELT: (f64, f64) = (26.0, 44.0);
/// The share of its stone that a wall right there loses at most, and of the wood in one. Posts and poles give way and
/// stand again [real: adobe and rubble kill, timber frames sway].
pub const CRACKS: f64 = 0.95;
pub const SWAYS: f64 = 0.08;
/// Half the tiles along the fault that are lifted, and how far beside it.
pub const SCARP: f64 = 20.0;
pub const SCARP_WIDE: f64 = 3.5;
