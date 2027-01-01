//! What hands can do. Each act gives something at once, and more the longer it is kept up.

/// Biomass a reference body can carry in a net, and gathers in a tick.
pub const HANDS: f64 = 1.5;
pub const HANDFUL: f64 = 0.2;
/// Ticks for which others see that somebody was struck, and by whom, and how much nearer such a
/// striker seems than others.
pub const OUTCRY: i32 = 10;
pub const GLARING: f64 = 3.0;
/// Units of energy that any work with the hands costs a tick.
pub const WORK_COST: f64 = 0.08;

/// Sharpness that a tick of work gives a stone tool, from 0 to 1, and what a tick of use takes
/// away.
pub const SHARPEN: f64 = 0.1;
pub const TOOL_WEAR: f64 = 0.010;
/// How much more an edge of iron does than one of stone, and the share of the wear it is spared.
pub const IRON_EDGE: f64 = 2.0;
pub const IRON_LASTS: f64 = 0.9;
/// Ticks at a fire in which a load of ore becomes iron, and ticks of the fire that each of them takes;
/// and the ticks in which a sharp tool cuts a rough stone into blocks.
pub const SMELTING: f64 = 20.0;
pub const SMELT_BURNS: i32 = 4;
pub const DRESSING: f64 = 12.0;
/// Sharpness of the tool that breaks ore out of the rock.
pub const PICK: f64 = 0.3;
/// What a perfect stone tool adds to the energy in food, by cracking, slicing and grinding [real: pounding
/// and slicing saves some 17% of chewing, and opens foods that teeth cannot, Zink & Lieberman 2016]. An edge
/// of iron adds twice as much: nothing is left on the bone or in the husk. It adds as well
/// and to a blow.
pub const TOOL_FOOD: f64 = 0.4;
pub const TOOL_BLOW: f64 = 1.5;

/// Odds a tick of lighting a fire, ticks that one more tick of feeding adds, and how long it can
/// burn.
pub const CATCH: f64 = 0.25;
pub const FUEL: i32 = 40;
pub const FUEL_FULL: i32 = 200;
/// Tiles, C, and what cooking adds to the energy in food [real: 0.3 to 0.9] and takes from its
/// poison.
pub const FIRE_REACH: f64 = 2.5;
pub const FIRE_WARMTH: f64 = 4.0;
pub const COOKED: f64 = 0.5;
pub const COOKED_SAFER: f64 = 0.6;

/// Biomass used up by planting, water that a tick of tending brings, and the growth it adds, next
/// to the most a plant can grow alone. The nutrients for it come out of the soil, so a garden has
/// to lie fallow in turn.
pub const SEEDLING: f64 = 0.10;
pub const WATERED: f64 = 0.10;
pub const TENDED: f64 = 18.0;
/// How much larger than a wild plant a well-tended one grows, what a tick of tending adds to its
/// care, from 0 to 1, and the ticks that care lasts [real idea: crops give several times what their
/// wild kin do].
pub const BRED: f64 = 2.0;
pub const CARE: f64 = 0.05;
pub const CARE_LASTS: f64 = 2000.0;

/// Wounds a reference body deals an animal or another forager with its bare hands. Whoever is
/// struck loses what it holds.
pub const STRIKE: f64 = 0.30;
pub const BLOW: f64 = 0.08;
pub const STRIKE_COST: f64 = 0.3;
/// Wounds that kill an animal, and biomass of meat on it, by kind.
pub const TOUGH: [f64; 4] = [3.6, 1.2, 1.4, 0.4];
pub const MEAT_ON: [f64; 4] = [0.8, 1.5, 1.2, 0.2];
