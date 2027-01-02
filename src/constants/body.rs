//! Bodies: energy, water, warmth, genes and illness.

/// Ticks of body time [scaled].
pub const LIFE_YEAR: i32 = 120;
/// Nobody gets older than 130 years. Almost nobody gets near: see the odds of dying below.
pub const MAX_AGE: i32 = 130 * LIFE_YEAR;
/// 14 years.
pub const ADULT: i32 = 14 * LIFE_YEAR;

/// How much more a body can store than one day takes [chosen; real: weeks].
pub const FAT: f64 = 3.2;
/// Units a tick: Kleiber, 3.4 W x 60 kg^0.75 = 73 W [real].
pub const BASAL_COST: f64 = 0.158;
/// Rates of a body that are given for a tick (at rest, thirst, sweat) were worked out for a day of 400 ticks. This day has 800, so a tick
/// takes half as much: 73 W and 3 litres a day again. Walking is given by the tile and needs no change.
pub const TICKS_WERE: f64 = 400.0;
/// Units a tile: 2.5 J per kg and metre on the level [real: Minetti 2002].
pub const WALK_COST: f64 = 0.15;
/// Cost of walking up and down one level, a 20% slope, relative to the flat: the polynomial of
/// Minetti et al. (2002) at +0.2 and -0.2 [real].
pub const UPHILL: f64 = 3.151;
pub const DOWNHILL: f64 = 0.435;
/// Tiles a tick: 0.12 m/s, a forager's day range of about 7 km [real].
pub const BASE_SPEED: f64 = 0.25;
/// How many times that people walk when they go about their own business. The day range above is what comes of a whole day, and
/// people stop to eat, drink and work: with 1 they came to 3 km a day and had little time left for work [chosen: with 2.5 they come to
/// some 6 km, keep most of what 3 gives for work, and look less hurried on the page].
pub const BRISK: f64 = 2.5;
/// Tiles a tick that nobody gets past: they would step over walls.
pub const LONGEST_STRIDE: f64 = 0.95;
/// Tiles a tick that a river pushes a swimmer [chosen].
pub const CURRENT: f64 = 0.04;
/// Gompertz ageing, hunter-gatherer average [real: Gurven & Kaplan 2007]: 0.000147 a year at the
/// start, growing 8.6% a year, which doubles it every 8.1 years.
pub const GOMPERTZ_START: f64 = 1.47e-4 / LIFE_YEAR as f64;
/// The exponential of 0.086 / LIFE_YEAR.
pub const GOMPERTZ_GROWTH: f64 = 1.000716923533581;
/// The odds of dying stop rising near 105 years, at one in two each year [real: Barbi et al. 2018].
pub const OLDEST_ODDS: f64 = 0.7 / LIFE_YEAR as f64;
/// Tiredness gained walking, and lost resting if nobody needs sleep, per tick [chosen].
pub const TIRING: f64 = 1.0 / 1600.0;
pub const RESTING: f64 = 1.0 / 150.0;
/// Tiredness gained awake and lost in good sleep, per tick: with half a day's walking that makes
/// about six hours of sleep a day [real: 5.7 to 7.1 among foragers, Yetish et al. 2015].
pub const WEARYING: f64 = 1.0 / 1500.0;
pub const SLEEPS_OFF: f64 = 1.0 / 260.0;
/// Of a fatal wound, per tick [chosen], and how many times that asleep and awake.
pub const HEALING: f64 = 1.0 / 500.0;
pub const HEALS_ASLEEP: f64 = 2.0;
pub const HEALS_AWAKE: f64 = 0.5;
/// Nobody can fall asleep who is less tired than this.
pub const DROWSY: f64 = 0.5;
/// The same in the dark, which makes one sleepy [real: foragers sleep by night; the size is chosen].
pub const DROWSY_IN_THE_DARK: f64 = 0.0;
/// Ticks of a cycle of sleep [real: about 90 minutes]. Whoever sleeps through one lives there.
pub const SLEEP_CYCLE: i32 = 40;
/// What is left of good sleep in pouring rain, and where one shivers as hard as one can.
pub const WET_SLEEP: f64 = 0.4;
pub const COLD_SLEEP: f64 = 0.5;
/// What a sleeping body burns next to one that is awake and still, by day [real: about 0.8] and by
/// night [chosen]. A year has only six nights here, so each stands for more than a hundred real ones. At 0.8 a night's sleep would cost up to
/// half of all reserves. Now it costs a few hundredths, and a real one about one. Shivering comes on
/// top in full, so a cold bed is still dear.
pub const NAP_COST: f64 = 0.8;
pub const ASLEEP_COST: f64 = 0.1;
/// Poison cleared a tick, and the harm and the energy that one unit of it costs a tick.
pub const POISON_OUT: f64 = 0.01;
pub const POISON_HARM: f64 = 0.004;
pub const POISON_COST: f64 = 0.20;

/// C [real].
pub const BODY_TEMPERATURE: f64 = 37.0;
/// C, below which a body takes harm [real: moderate hypothermia near 32].
pub const COLD_CORE: f64 = 33.0;
/// Scholander and Irving's model [real]: below a critical air temperature, heat production rises in
/// proportion to the gap. A naked human's lies near 27 C; a good coat moves it down.
pub const BARE_CRITICAL: f64 = 27.0;
pub const COAT_GAIN: f64 = 8.0;
/// C above the critical temperature before sweating starts.
pub const COMFORT: f64 = 8.0;
/// Most extra heat, in multiples of the basal rate [real: shivering reaches about five times the rate
/// at rest].
pub const SHIVER: f64 = 4.0;
/// C that the core loses in a tick for each multiple of the basal rate it falls short.
pub const CHILLING: f64 = 0.10;
/// C that it wins back in a tick.
pub const WARMING: f64 = 0.01;
/// C, how much colder it feels in water, or with a wet skin.
pub const WET_CHILL: f64 = 6.0;
/// C, how much colder it feels to whoever sleeps on the bare ground [real: a body loses up to a half
/// more heat lying on cold earth than on bedding; the size is chosen].
pub const BARE_GROUND: f64 = 5.0;
/// C, how much colder the wind of a storm feels where nothing breaks it.
pub const WIND_CHILL: f64 = 4.0;
/// Ticks of storm until one is wet through, and to dry again, in the air and by a fire.
pub const SOAKING: f64 = 30.0;
pub const DRYING: f64 = 150.0;
pub const DRYING_BY_FIRE: f64 = 30.0;
/// Tiles, and the share of the extra heat that company saves [real: 15-53% in animals].
pub const HUDDLE_REACH: f64 = 2.5;
pub const HUDDLE_WARMTH: f64 = 0.4;

/// 9 litres, 15% of the body: losing it all is fatal [real].
pub const WATER_FULL: f64 = 100.0;
/// What someone who lands has left, so that thirst matters early in every life [chosen].
pub const ARRIVE_THIRSTY: f64 = 40.0;
/// A tick: 3 litres a day [real].
pub const WATER_LOSS: f64 = 0.083;
/// A tick for each degree too hot.
pub const SWEAT: f64 = 0.02;
/// A tick, in or beside fresh water.
pub const DRINK: f64 = 8.0;
/// Of a fatal wound, per tick with no water left.
pub const PARCHED: f64 = 0.01;

/// C that a body at work warms itself [real: the size is chosen].
pub const WORK_WARMS: f64 = 6.0;
/// How much of its pace and skill a body loses for each C too hot: about half in the sun of a hot noon
/// [real: Foster et al. 2021].
pub const HEAT_SLOWS: f64 = 0.06;

/// How hard each kind of work is, in multiples of WORK_COST on top of a body at rest [real: Ainsworth et al. 2011; making things by hand
/// takes some 2 times what rest does, hoeing and building 3.5, felling, quarrying and digging 5, breaking rock in a mine 6]. Work from
/// HEAVY on tires like walking.
pub const LIGHT_WORK: f64 = 1.0;
pub const FIELD_WORK: f64 = 2.5;
pub const HEAVY_WORK: f64 = 4.0;
pub const ROCK_WORK: f64 = 5.0;

/// Genes of the body, each from 0 to 1. Every one has a price, so none has a best value everywhere.
/// HACNS1 makes limbs that climb cheaply but burn more.
pub const HACNS1: usize = 0;
/// Long legs: fast in the open, slow in forest, marsh and rock.
pub const BIPEDALISM: usize = 1;
/// A gut that takes poison apart, and burns more.
pub const DIET: usize = 2;
/// How much company calms and warms.
pub const BOND: usize = 3;
pub const SIZE: usize = 4;
pub const COAT: usize = 5;
pub const RESISTANCE: usize = 6;
pub const BODY_GENES: usize = 7;
/// The first of four that only the immune system and mates can tell apart.
pub const MARKERS: usize = 7;
pub const N_GENES: usize = 11;
/// What a gene of 1 adds to the basal rate.
pub const LIMB_UPKEEP: f64 = 0.12;
pub const GUT_UPKEEP: f64 = 0.12;
pub const IMMUNE_UPKEEP: f64 = 0.10;

/// Illness: susceptible, infected, immune, susceptible again. Tiles, and odds per tick of contact
/// between two who are the same in every marker, for no resistance.
pub const CONTACT_REACH: f64 = 1.5;
pub const INFECTION: f64 = 0.05;
/// Per forager and tick, from the wild.
pub const SPILLOVER: f64 = 1.0 / 60_000.0;
pub const SICK_FOR: i32 = 250;
pub const IMMUNE_FOR: i32 = 2000;
/// Added to the basal rate [real: about 0.1 to 0.13 per C].
pub const FEVER: f64 = 0.25;
/// Of a fatal wound per tick, for no resistance.
pub const SICK_HARM: f64 = 0.0035;
