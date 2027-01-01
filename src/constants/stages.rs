//! How much a village takes on at each stage of its growth. This is the one table of it: to change a number, change
//! it here, or on a running island with `World::set_most`. It says what is begun and kept up, and nobody is told what
//! to do instead. The steps at 8, 12 and 25 grown people are those at which a village shares out its work. The other
//! numbers were tried on islands for ten days and for four years, see results/trials.md.

pub struct Stage {
    pub name: &'static str,
    /// The fewest grown people who live there.
    pub from: usize,
    /// The most of each kind, in the order of STAGE_KINDS.
    pub most: [u16; STAGE_KINDS],
}

const fn stage(name: &'static str, from: usize, most: [u16; STAGE_KINDS]) -> Stage {
    Stage { name, from, most }
}

pub const STAGE_KINDS: usize = 9;
pub const STAGE_KIND_NAMES: [&str; STAGE_KINDS] = [
    "Fields of six beds",
    "Homes",
    "Homes being built at once",
    "Pieces of wall",
    "Pens",
    "Granaries",
    "Charcoal pits",
    "Smithies",
    "Watchtowers",
];
pub const OF_FIELDS: usize = 0;
pub const OF_HOMES: usize = 1;
pub const OF_BEGUN_HOMES: usize = 2;
pub const OF_WALLS: usize = 3;
pub const OF_PENS: usize = 4;
/// And from here on the core buildings, in the order of CORES.
pub const OF_CORES: usize = 5;

/// Fields hold people back most: these are about two thirds of what people made without a limit. Fewer gave more homes
/// in ten days, but a third fewer people after four years. Of homes there is room for more than anybody builds, since a
/// tight limit there left more people without a roof. A village never has more than one of each core building.
pub const PLACE_STAGES: [Stage; N_STAGES] = [
    stage("Under 8 grown people", 0, [3, 6, 4, 6, 2, 1, 0, 0, 0]),
    stage("8 to 11", 8, [5, 12, 6, 12, 2, 1, 1, 1, 1]),
    stage("12 to 24", 12, [8, 20, 8, 24, 3, 1, 1, 1, 1]),
    stage("25 to 49", 25, [16, 36, 14, 40, 4, 1, 1, 1, 1]),
    stage("50 to 99", 50, [32, 70, 24, 70, 6, 1, 1, 1, 1]),
    stage("100 and more", 100, [64, 140, 48, 120, 10, 1, 1, 1, 1]),
];
pub const N_STAGES: usize = 6;
/// Squares in a whole field.
pub const BEDS_OF_A_FIELD: usize = 6;
/// Ticks between two looks at what stands where.
pub const COUNTED_EVERY: i32 = 40;
/// Tiles between two homes up to which they belong to one place, and tiles around a home that belong to it.
pub const ONE_PLACE: i32 = 8;
pub const AROUND_HOMES: i32 = 12;
