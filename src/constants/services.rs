//! Daily chores as work for others: cooks, water carriers and gravediggers, see goals/services.rs. `[chosen]` throughout, but
//! for what is said beside a number.

use super::goals::{BURYING, COOKING, WATERING};

/// One herder for so many cattle that families of a village keep, and how far from them it goes to work.
pub const CATTLE_FOR_ONE: usize = 5;
pub const HERDS_WITHIN: f64 = 30.0;
/// Nobody is taken on by whoever likes them less than this, however well they know the work.
pub const HATES: f32 = -0.8;

pub const SERVICES: [usize; 3] = [COOKING, WATERING, BURYING];
/// Grown people of a village for each who does this for them, and the fewest that a village has before it asks anybody to.
pub const SERVE_ONE_FOR: [i32; 3] = [6, 14, 14];
pub const SERVED_FROM: i32 = 8;
/// Ticks between two looks of a planner at whether there are enough of them.
pub const STAFFS_EVERY: i32 = 50;
/// How full somebody has to be to go on serving, and ticks a day that it does: most of the light.
pub const FIT_TO_SERVE: f64 = 0.4;
pub const A_DAY_OF_SERVICE: i32 = 360;
/// The same for a cook.
pub const FIT_TO_COOK: f64 = 0.25;
/// Armfuls in a basket on the back [real: people carry a third of their weight all day, which is ten days of food].
pub const COOKS_BASKET: f64 = 4.0;
/// Water in two pails on a yoke, where a body holds 100 and loses 66 a day [real: two pails hold 20 litres, and three are drunk
/// a day], and how much of it runs in within a tick.
pub const YOKE: f64 = 400.0;
pub const RUNS_IN: f64 = 80.0;
/// What is too little to go round with.
pub const TOO_LITTLE: f64 = 15.0;
/// Tiles around them in which they look for somebody to serve, and for food and a fire to cook it on.
pub const SERVES_WITHIN: f64 = 9.0;
pub const PICKS_WITHIN: f64 = 10.0;
pub const FIRE_WITHIN: i32 = 10;
/// Ticks that a basket of food takes over a fire.
pub const COOKS_FOR: u8 = 6;
/// How hungry and thirsty somebody has to be to be brought something, as the share that is there.
pub const FEEDS_BELOW: f64 = 0.85;
pub const WATERS_BELOW: f64 = 0.7;
/// Tiles from which somebody sees them coming and waits, and ticks after which they let somebody be whom they don't catch up with.
pub const SEES_THEM: f64 = 3.5;
pub const RUNS_AFTER: i32 = 35;
/// What somebody is given to take along: most of a day's food in its pouch, and water in a flask.
pub const LUNCH: f64 = 1.2;
pub const FLASK: f64 = 60.0;
/// One eats out of the pouch once the stomach is so empty, a bite at a time, and drinks out of the flask below so much water.
pub const LUNCH_FROM: f64 = 0.15;
pub const LUNCH_BITE: f64 = 0.3;
/// and nobody who is this full.
pub const LUNCH_BELOW: f64 = 0.85;
/// Poison, where the worst plant has 1, from which on a cook leaves a plant alone.
pub const TOO_BITTER: f64 = 0.5;
pub const SIPS_BELOW: f64 = 0.6;
/// How much sooner those are served who are at work.
pub const WORKERS_FIRST: f64 = 2.0;
/// What a store keeps that a cook leaves there.
pub const LEAVES_THERE: f64 = 1.0;
/// Where the village feeds those who have a trade: how full they have to be to go to work, ticks that they work a day, and how full
/// they may be and still have food from the store.
pub const FED_BY_ALL: f64 = 0.6;
pub const A_FULL_DAY: i32 = 360;
pub const STORE_FEEDS_BELOW: f64 = 0.65;
/// Below this share of its energy or water somebody is served before all others, and by so much.
pub const STARVES: f64 = 0.35;
pub const STARVING_FIRST: f64 = 10.0;
/// How far gone somebody dead may be and still wait until a gravedigger who is at another is done.
pub const DEAD_CAN_WAIT: f64 = 0.5 * super::plague::SOON_SMELLS;
