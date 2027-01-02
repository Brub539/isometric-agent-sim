//! What feeds a field: dung that is carried to it, water in dry weeks, and a ditch from the river. All numbers are
//! chosen unless it says otherwise. What a bed gains by it follows from the soil, see `World::growing`: it grows by
//! whatever there is least of, food in the ground or water.

/// Share of the food for plants in what people eat that ends up on the heap by their home [real: night soil, ashes and
/// scraps went back to the fields of old farms; a good part is lost on the way].
pub const PEOPLE_GIVE: f64 = 0.35;
/// Somebody has to have so much of it before it is worth a mention, and ticks between two looks at that.
pub const A_SHOVELFUL: f64 = 0.02;
pub const HEAPS_EVERY: i32 = 40;
/// Tiles from a home within which it is put on the heap, tiles around it where that can lie, and tiles that it keeps from water
/// that people drink.
pub const AT_HOME: f64 = 3.0;
pub const HEAP_WITHIN: i32 = 3;
pub const HEAP_FROM_WATER: i32 = 2;
/// Food in the ground of a bed below which somebody who looks after it brings dung first, and above which no more is dug in.
pub const POOR_SOIL: f64 = 0.65;
pub const RICH_SOIL: f64 = 0.95;
/// Tiles around a bed from which dung is fetched, and how much has to lie there.
pub const DUNG_WITHIN: i32 = 7;
pub const WORTH_A_LOAD: f64 = 0.15;
/// How many armfuls go into a basket, and the share of one with which somebody sets out for its field.
pub const BASKET: f64 = 2.0;
pub const A_GOOD_LOAD: f64 = 0.7;
/// Ticks for which somebody who found none doesn't look again.
pub const LOOKS_LATER: i32 = 120;
/// Dung that an ox takes along for each tile it plows, where people bring dung to their fields.
pub const PLOWS_IN: f64 = 0.25;

/// How well kept a bed has to be, from 0 to 1, for nobody to weed it: what a bed bears goes with the square of that, and to
/// weed it again in time takes only a few ticks. It was .6 before.
pub const WEEDED_FROM: f64 = 0.85;

/// Water in the ground of a bed below which somebody fetches a bucket for it, and by how much more food there has to be
/// in it than water: a poor bed gains nothing by it.
pub const DRY_BED: f64 = 0.5;
pub const WATER_LACKS: f64 = 0.1;
/// Tiles from a bed within which water is near enough.
pub const WATER_FOR_BEDS: u8 = 9;
/// Ticks between two looks at how far it is to water from each tile.
pub const FINDS_WATER_EVERY: i32 = 200;

/// The longest ditch that a village digs in one go, in tiles, and how many it has.
pub const DITCH_LONG: usize = 7;
pub const DITCHES: usize = 3;
/// Tiles around the store in which fields get one, and tiles from a ditch at which it still wets the ground.
pub const DITCH_AROUND: i32 = 16;
pub const DITCH_WETS: i32 = 3;
/// Water in the ground, all beds along it together, that it has to bring for each tile that is dug.
pub const WORTH_A_DITCH: f64 = 0.18;
/// Ticks between two looks for where one could go, ticks until the water is in where somebody has dug, and the most loads of earth
/// that are taken out of a tile.
pub const DITCHES_EVERY: i32 = 400;
pub const WATER_COMES: i32 = 90;
pub const DITCH_DEEP: i32 = 3;
