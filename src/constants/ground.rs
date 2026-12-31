//! Ground that people dig away and build up, what a building needs under it, and water that is turned.
//! Sizes and speeds are [chosen] where nothing else is said.

/// Loads of earth that change the ground by one level, and by how many loads people can raise or lower a
/// tile at most.
pub const EARTH_LEVEL: i8 = 2;
pub const MOST_EARTH: i8 = 6;
/// Share of a load of earth that a tick of digging wins with bare hands, and what a perfect tool adds: 25
/// ticks and 8.
pub const DIGGING: f64 = 0.04;
pub const TOOL_DIGGING: f64 = 0.08;
/// Ticks in which rain and feet take back one load of what was dug or heaped up, on average: two years and
/// a half. Running water keeps its own bed open, that many times longer.
pub const EARTH_LASTS: f64 = 12_000.0;
pub const SCOURED: f64 = 4.0;

/// A tile is one plot, of 4 by 4 patches, as it is drawn. Each building needs so many of them firm: a
/// windbreak and a hut, a finished house and a tower, and whatever is sown.
pub const PATCHES: u32 = 16;
pub const FIRM_WINDBREAK: u32 = 8;
pub const FIRM_HUT: u32 = 12;
pub const FIRM_HOUSE: u32 = 16;
pub const FIRM_PLANT: u32 = 8;
/// Loads on a tile above which a wall is a tower, which wants FIRM_HUT.
pub const TOWER: f64 = 4.0;
/// Patches that one load of wood or stone holds up when it is set in as a pillar, and the pillars that
/// carry a floor.
pub const PILLAR_HOLDS: u32 = 4;
pub const PILLARS: u8 = 4;
/// A floor with a load of earth on it, for plants, and how wet that stays over water.
pub const BED: u8 = 5;
pub const BED_MOIST: f64 = 0.8;
/// How many times faster a building wears that lacks firm ground, and the ticks in which water that rose
/// over the ground takes a whole step from a home.
pub const SINKS: f64 = 12.0;
pub const WASHED_AWAY: f64 = 400.0;

/// Share of the water in rivers that comes from springs, which know only how wet it was of late, and the
/// ticks over which they forget.
pub const SPRINGS: f64 = 0.7;
pub const SPRINGS_MEMORY: f64 = 4000.0;
/// Share of what stands in an old bed that runs off in a tick.
pub const RUNS_OFF: f64 = 0.004;
/// Water on a tile, next to a full one, below which an old bed counts as dry.
pub const LAST_DROPS: f64 = 0.1;
/// How many times faster wood rots that stands in water.
pub const SOAKED_ROTS: f64 = 3.0;
