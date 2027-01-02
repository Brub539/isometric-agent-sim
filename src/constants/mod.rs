//! Every number the world runs on, with its unit and where it comes from.
//!
//! Scale. One tile is 100 m across and one level 20 m high. One tick is 3.6 minutes, 400 to a day.
//! One unit of energy is 100 kJ. The reference body weighs 60 kg.
//!
//! Marks: `[real]` taken from a source at this scale, `[scaled]` a real relation whose size or
//! speed was changed so that it can be watched, `[chosen]` a game-design number with no source. The
//! README lists the sources.
//!
//! Two clocks run faster than the day, both `[scaled]`: a year of seasons lasts six days, and a
//! year of a body's life lasts 120 ticks. Without that nobody would see a winter, let alone a
//! grandchild.

mod advances;
mod animals;
mod below;
mod boats;
mod attack;
mod circle;
mod body;
mod buckets;
mod center;
mod cores;
mod draft;
mod drives;
mod families;
mod fields;
mod fish;
mod goals;
mod goods;
mod ground;
mod hands;
mod health;
mod herds;
mod herding;
mod homes;
mod land;
mod limits;
mod mind;
mod packs;
mod plague;
mod plan;
mod planners;
mod earned;
mod rise;
mod plants;
mod ring;
mod hours;
mod services;
mod sizes;
mod stages;
mod tracks;
mod standing;
mod steps;
mod stocks;
mod territory;
mod village;
mod walls;
mod weapons;
mod wonders;

pub use advances::*;
pub use animals::*;
pub use below::*;
pub use boats::*;
pub use attack::*;
pub use circle::*;
pub use body::*;
pub use buckets::*;
pub use center::*;
pub use cores::*;
pub use draft::*;
pub use drives::*;
pub use families::*;
pub use fields::*;
pub use fish::*;
pub use goals::*;
pub use goods::*;
pub use ground::*;
pub use hands::*;
pub use health::*;
pub use herds::*;
pub use herding::*;
pub use homes::*;
pub use land::*;
pub use limits::*;
pub use mind::*;
pub use packs::*;
pub use plague::*;
pub use plan::*;
pub use planners::*;
pub use earned::*;
pub use rise::*;
pub use plants::*;
pub use ring::*;
pub use hours::*;
pub use services::*;
pub use sizes::*;
pub use stages::*;
pub use tracks::*;
pub use standing::*;
pub use steps::*;
pub use stocks::*;
pub use territory::*;
pub use village::*;
pub use walls::*;
pub use weapons::*;
pub use wonders::*;
