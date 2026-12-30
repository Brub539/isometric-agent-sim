//! Animals that live beside people: what they eat, how they come to bear us, and what a living one
//! gives.

/// Biomass a grown grazer eats in a tick from a plant that is as well tended as can be. Its grazing
/// on full grass is worth about as much [chosen].
pub const BROWSING: f64 = 0.012;
/// Leaves times care from which a garden plant is worth the way.
pub const TENDER: f64 = 0.2;
/// Growth of grass per tick in full warmth. Over a year it comes to about GRASS_RATE [chosen].
pub const GRASS_SUMMER: f64 = 0.0033;

/// Tiles from which a grazer notices that people are about and mean no harm.
pub const USED_TO: f64 = 6.0;
/// Calm gained a tick with somebody that near, and while eating what lies there beside them, and
/// lost in a tick without anybody [real idea: habituation; the times are chosen].
pub const SOOTHED: f64 = 1.0 / 200.0;
pub const FED_CALM: f64 = 1.0 / 20.0;
pub const FORGETS: f64 = 1.0 / 3000.0;
/// How many times faster the young get used to people, and the share of its mother's calm that one
/// is born with.
pub const YOUNG_LEARN: f64 = 3.0;
pub const BORN_CALM: f64 = 0.5;
/// What is left of the calm of a grazer that sees another one struck, and from how many tiles.
pub const ALARMED: f64 = 0.5;
pub const ALARM_REACH: f64 = 5.0;
/// Calm from which a grazer stands still for a hand.
pub const TAME: f64 = 0.5;

/// How much of the calm with its keeper is left with a stranger, below which calm it takes to somebody
/// else, and ticks in which the middle of its range follows a keeper it is tame with, who is no
/// further off than that many tiles [real idea: animals know who feeds them; the numbers are chosen].
pub const WITH_STRANGERS: f64 = 0.25;
pub const TAKES_TO: f64 = 0.1;
pub const KEEPER_DRIFT: f64 = 30.0;
pub const KEEPER_NEAR: f64 = 25.0;

/// Tiles from the middle of its range at which a grazer turns back, and ticks in which that middle
/// follows it [real idea: home ranges].
pub const RANGE: f64 = 6.0;
pub const RANGE_DRIFT: f64 = 400.0;

/// Ticks after a birth for which there is milk, what a tick of milking draws from the animal's
/// stores, the share of it that feeds, and the stores below which she gives none.
pub const IN_MILK: i32 = 600;
pub const MILKING: f64 = 1.5;
pub const MILK_FEEDS: f64 = 0.9;
pub const MILK_FLOOR: f64 = 40.0;
/// Biomass in the gut, and draughts of water, for each unit of energy in milk [real: 2.7 MJ and
/// nine tenths water in a kilogram].
pub const MILK_BULK: f64 = 0.02;
pub const MILK_WATER: f64 = 1.0;

/// Meat on a grazer goes with its stores: the share that a starved one still has, and the stores at
/// which it carries as much as MEAT_ON says.
pub const LEAN: f64 = 0.5;
pub const USUAL_STORES: f64 = 65.0;
/// How many times faster than plant food meat rots, on top, in full warmth. In the cold it keeps.
pub const SPOILS: f64 = 5.0;

/// Tiles from which a hungry grazer notices gardens and plant food that lies about or is held out,
/// ticks between two looks, and biomass eaten from a heap in a tick.
pub const SMELLS: f64 = 5.0;
pub const LOOKS_EVERY: i32 = 8;
pub const FEEDING: f64 = 0.02;
/// C above which a grazer lies up in the shade, and tiles that it goes for shade or for water.
pub const HOT_FOR_GRAZERS: f64 = 26.0;
pub const HOUR_REACH: i32 = 8;
/// Share of the energy of leaves and roots that a grazer gets out of them, and the poison from which
/// it leaves them alone.
pub const FEED_WORTH: f64 = 0.5;
pub const REFUSES: f64 = 0.3;

/// Units of energy that a grazer gets out of grass for each unit of nutrients in it: the same as in
/// plants, PLANT_ENERGY / HARVEST_NUTRIENT.
pub const GRASS_NUTRIENT: f64 = 400.0;
/// Share of what is in its gut that it drops in a tick, and the share of dung on the ground that
/// the soil takes in in a tick.
pub const DROPS: f64 = 1.0 / 200.0;
pub const BREAKS_DOWN: f64 = 0.0005;
/// Dung in the arms of a grown body, what it gathers in a tick, and digs into a garden in one.
pub const ARMFUL: f64 = 0.30;
pub const FORKFUL: f64 = 0.05;
/// Less than this is not worth stooping for.
pub const A_PAT: f64 = 0.02;
