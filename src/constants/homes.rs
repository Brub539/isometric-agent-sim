//! Homes, in three steps that are not alike: a windbreak out of what lies about, a hut of wood, and a
//! house, which takes loads of timber and stone, carried there one by one. Every bit of work helps
//! at once: between two steps everything lies between what the two have.

/// Strength of a windbreak, a hut and a house, and that of a hut just finished: below HUT its door no
/// longer shuts, so now and then it has to be mended.
pub const WINDBREAK: f64 = 1.0;
pub const HUT: f64 = 2.0;
pub const SOUND_HUT: f64 = 2.25;
pub const HOUSE: f64 = 3.0;
/// Ticks of work with bare hands that a windbreak takes, and a hut on top of that. A good tool halves
/// them [chosen].
pub const WINDBREAK_WORK: f64 = 6.0;
pub const HUT_WORK: f64 = 18.0;
/// Loads of wood or stone that make a house out of a hut, and ticks it takes to set one in. With
/// cutting and carrying some 250 ticks for one person [chosen: ten times a hut].
pub const HOUSE_LOADS: f64 = 12.0;
pub const SETTING: f64 = 8.0;
/// So much may be missing from a windbreak or a hut before there is anything to mend.
pub const SLIGHT: f64 = 0.05;
/// The share of its pace that work on a hut has without wood at hand, and the loads that a hut takes
/// out of the trees around it.
pub const NO_WOOD: f64 = 0.3;
pub const HUT_WOOD: f64 = 1.5;
/// Ticks in which the weather takes a whole step from a windbreak, a hut and a house. So the door of
/// a hut shuts for a year without storms, which is what lies between SOUND_HUT and HUT, and a house
/// wants three or four loads a year.
pub const LASTS: [f64; 3] = [400.0, 4800.0, 5000.0];
/// How many times that wear a storm brings, and water beside it in a wet season.
pub const STORM_WEAR: f64 = 8.0;
pub const FLOOD_WEAR: f64 = 6.0;
/// Rain, next to its long mean, that makes waters rise.
pub const FLOODS_ABOVE: f64 = 1.25;

/// What nothing, a windbreak, a hut and a house give. C that they keep out of the cold:
pub const HOME_WARMTH: [f64; 4] = [0.0, 4.0, 9.0, 16.0];
/// C that a fire gives on top, when walls keep its heat in:
pub const HEARTH: [f64; 4] = [0.0, 1.0, 4.0, 9.0];
/// People that fit in:
pub const ROOM: [f64; 4] = [2.0, 3.0, 5.0, 12.0];
/// The share of rot that they keep away from food:
pub const KEEPS: [f64; 4] = [0.0, 0.1, 0.5, 0.95];
/// What a sound door withstands. A blow of a reference body with bare hands takes BREAKS:
pub const DOORS: [f64; 4] = [0.0, 0.0, 0.7, 3.0];
/// How much of a flame a house of nothing but stone keeps off.
pub const STONE_KEEPS_FIRE: f64 = 0.8;

/// What a home of so much strength gives, by one of these tables.
#[inline]
pub fn gives(table: &[f64; 4], strength: f64) -> f64 {
    const AT: [f64; 4] = [0.0, WINDBREAK, SOUND_HUT, HOUSE];
    let below = (1..3).filter(|&k| strength >= AT[k]).count();
    let share = ((strength - AT[below]) / (AT[below + 1] - AT[below])).clamp(0.0, 1.0);
    table[below] + share * (table[below + 1] - table[below])
}

/// Whoever is struck at home and is this badly wounded is out of the door.
pub const DRIVEN_OUT: f64 = 0.4;
/// What a blow of a reference body with bare hands takes from a door.
pub const BREAKS: f64 = 0.08;
/// What a bar adds to a door, and the loads of wood that takes.
pub const BAR: f64 = 1.0;
pub const BAR_WOOD: f64 = 4.0;
/// Ticks for which a blow on a door is news, and tiles from which the household hears it.
pub const ALARM: i32 = 20;
pub const EARSHOT: f64 = 20.0;
/// Loads of wood that fit by the wall. Each feeds a fire once.
pub const WOODPILE: f64 = 10.0;
/// Strength that a fire beside it burns off a home in a tick.
pub const WALLS_BURN: f64 = 0.02;
/// Biomass that is enough for a winter.
pub const LARDER: f64 = 10.0;
