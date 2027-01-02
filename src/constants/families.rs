//! Parents and children.

/// Tiles: a hand's reach, and how far milk goes.
pub const REACH: f64 = 1.5;
pub const MOTHER_REACH: f64 = 3.0;
/// Ticks an infant rides on its mother: 18 months.
pub const CARRIED: i32 = 180;
/// Ticks a child can live on its mother: 3 years [real].
pub const NURSING: i32 = 360;
/// Units a tick.
pub const MILK: f64 = 0.10;

/// Tiles from which a possible partner is noticed, and at which children are conceived.
pub const COURTING: f64 = 25.0;
pub const MATE_REACH: f64 = 2.5;
/// Mean difference in body genes beyond which two cannot have children.
pub const SPECIES_GAP: f64 = 0.30;
/// A parent must be at least this full, as a share of all one can store. From half full on children were born into every
/// shortage, so an island filled up until everybody was hungry [chosen: counted at 0.55, 0.75 and 0.85; and at 0.75 and 0.9 since a
/// full body lasts more than two days: at 0.9 the animals and a steady number of people are still there after four years].
pub const BIRTH_FULL: f64 = 0.9;
/// 45 years, for females [real: menopause a little later].
pub const FERTILE_END: i32 = 5400;
/// Ticks, 9 months [real].
pub const PREGNANCY: i32 = 90;
/// Units: the mother's paid over the pregnancy.
pub const MOTHER_COST: f64 = 10.0;
pub const FATHER_COST: f64 = 2.0;
/// Ticks before the same mother can conceive again: 3.5 years [real].
pub const BIRTH_REST: i32 = 420;
pub const FATHER_REST: i32 = 60;
/// Per gene of the body.
pub const MUTATION_RATE: f64 = 0.3;
pub const MUTATION_SIZE: f64 = 0.08;
/// Ticks for which someone who wants a child goes on wanting it.
pub const WOOING: i32 = 8;

// What families do for their children: see world/families.rs.
/// Ticks between two looks at how the children of each family are.
pub const FAMILIES_EVERY: i32 = 20;
/// How full, of 1, a child is that its parents bring food to, and how far from it they hear of that, in tiles.
pub const CHILD_IN_NEED: f64 = 0.5;
pub const KNOWS_CHILD: f64 = 24.0;
/// How full a small child is that eats at the table of strangers because there is nothing else.
pub const EATS_ANYWHERE: f64 = 0.3;
/// How full a child is that gets a ration from the store of its village.
pub const CHILD_RATION: f64 = 0.65;
/// Days of food for each mouth that a family with children wants to have at home while things grow, and how full a parent
/// has to be to go and get it.
pub const LARDER_DAYS: f64 = 1.0;
pub const FIT_TO_PROVIDE: f64 = 0.55;
/// Tiles around home from which it brings food, food on a plant that is worth that, and an armful that is worth carrying home.
pub const PROVIDES_FROM: i32 = 14;
pub const WORTH_BRINGING: f64 = 0.4;
/// How bitter food is, from 0 to 1, that nobody gives to a child, and tiles that a small child goes home from by itself.
pub const NOT_FOR_CHILDREN: f64 = 0.35;
pub const TODDLES: f64 = 12.0;
/// Ways for food for the larder that a parent makes in a day beside its work, and more of them for each child, up to so many children.
pub const WAYS_A_DAY: i32 = 2;
pub const CHILDREN_COUNT: i32 = 4;
/// How much longer a parent works in a day for each child, as a share [chosen].
pub const WORKS_LONGER: f64 = 0.12;
/// Ticks for which a parent lets it be when it found nothing for its children.
pub const TRIES_AGAIN: i32 = 60;
/// Tiles from which somebody takes in a child that has nobody.
pub const TAKEN_IN_FROM: f64 = 60.0;
