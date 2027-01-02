//! The hours of each trade, see goals/hours.rs. `[chosen]` throughout. Ticks are counted from sunrise: a day has 800, the sun goes down
//! at 480, and there is light to work by from about 45 to 435.

use super::goals::*;

/// When people of a trade set to work, for how many ticks they are at it with their break, and when that is.
pub struct Hours {
    pub from: i32,
    pub long: i32,
    pub rests: i32,
}
const fn hours(from: i32, to: i32, rests: i32) -> Hours {
    Hours { from, long: to - from, rests }
}
/// In the order of TRADE_NAMES.
pub const HOURS: [Hours; TRADES] = {
    let mut all = [const { hours(44, 400, 225) }; TRADES];
    // The coal has to burn first.
    all[IRONWORK] = hours(60, 410, 240);
    // Keeps the store open when others come for their work.
    all[STEWARDSHIP] = hours(30, 380, 210);
    // The way there is long, and it is as dark below at any hour.
    all[MINING] = hours(44, 420, 240);
    // While the others work and when they rest. Its own break comes after that.
    all[COOKING] = hours(44, 430, 310);
    all[WATERING] = hours(44, 420, 310);
    all[HERDING] = hours(44, 430, 225);
    all
};
/// Ticks that a break lasts at most, and by how much those of one trade have theirs earlier or later, so that somebody is always there.
pub const A_BREAK: i32 = 70;
pub const BREAKS_APART: i32 = 30;
/// Ticks before its hours in which somebody eats and drinks for the day.
pub const BREAKFAST: i32 = 40;
/// How full of food and water somebody wants to be who has the time for it, with how much a break is over, how little will do once at work, and from where on nobody
/// leaves work for a bite.
pub const EATS_ITS_FILL: f64 = 0.95;
pub const HAS_EATEN: f64 = 0.9;
pub const WILL_DO: f64 = 0.5;
pub const NOT_YET_HUNGRY: f64 = 0.65;
/// The tick of the day from which people go home, and for whom that is too far, in tiles; and what makes them stay out or go out again in
/// the dark, as the share of food or water that is left.
pub const EVENING: i32 = 410;
pub const NEAR_HOME: f64 = 30.0;
pub const CANT_WAIT: f64 = 0.35;
/// Ticks that are added where more than one piece of work waits for each of a trade, and taken off where none does, and from some age on.
pub const MUCH_TO_DO: i32 = 36;
pub const LITTLE_TO_DO: i32 = 60;
pub const OLD_PEOPLE: i32 = 60;
pub const GROWN_OLD: i32 = 55 * super::body::LIFE_YEAR;
/// Ticks between two looks at how long a day is.
pub const SETS_HOURS: i32 = 40;
/// Turns that a night has for those who keep watch, the tick in which the first begins, and people whom a village has to have for that.
pub const TURNS_A_NIGHT: i32 = 2;
pub const NIGHTFALL: i32 = 470;
pub const WATCHED_FROM: i32 = 8;
/// Ticks between two looks at who is to keep watch now, and how fed somebody has to be for it.
pub const CHANGES_GUARD: i32 = 10;
pub const FIT_TO_WATCH: f64 = 0.45;
/// Tiles around them in which somebody has its family with it.
pub const WITH_FAMILY: f64 = 4.0;
/// What part of its day it is for somebody, in `agents.part`, for the page.
pub const FREE: u8 = 0;
pub const AT_ITS_WORK: u8 = 1;
pub const ON_A_BREAK: u8 = 2;
pub const WITH_THEIRS: u8 = 3;
pub const SLEEPS: u8 = 4;
pub const KEEPS_WATCH: u8 = 5;
