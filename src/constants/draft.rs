//! Animals that work: what it takes to have one, what it does, and what it eats. A tile is 50 to 100 m across, by how fast
//! people walk or by how much grows on it, and a year has six days, so each stands for sixty.

/// Loads of wood in a plow with its yoke. A sledge takes as much [chosen: an ard is two beams]. Below this share of it left
/// either has to be made anew, and it is made within so many tiles of home.
pub const GEAR_WOOD: f64 = 1.0;
pub const WORN_GEAR: f64 = 0.3;
pub const BY_HOME: f64 = 2.5;
/// Work on either that is done in a tick by somebody who can carve, and how much of a plow an iron edge spares.
pub const JOINERS: f64 = 1.0 / 25.0;
/// Tiles from where a team stands at which it is put to work.
pub const TEAM_REACH: f64 = 16.0;
/// And with a sledge, which pays the more the farther the grain has to go [chosen].
pub const SLEDGE_REACH: f64 = 24.0;
/// Most animals that go before one plow.
pub const TEAM_HOLDS: usize = 2;

/// Ticks of teaching until one pulls and knows its way home, and how many times faster it goes beside one that knows
/// [real: oxen were broken in from two years on, in teams led by experienced ones, Collins 2010; the time is chosen].
pub const TAUGHT_IN: f64 = 120.0;
pub const BESIDE_ANOTHER: f64 = 2.0;
/// Below this it is of no use before a plow.
pub const BROKEN_IN: f64 = 0.99;

/// Pace of a person behind a plow, next to walking free, with a full team and with a single animal of full strength. Going
/// along one line turns that and the next one [real: what takes 40 days by hand a team does in 3 to 5, FAO 2011, and a single
/// animal does more than half of what a pair does, Starkey 1989. By hand a bed here takes some 20 ticks].
pub const PLOW_PACE: f64 = 1.0;
pub const ONE_PULLS: f64 = 0.7;
/// Pace beside a sledge, empty and full.
pub const SLEDGE_PACE: [f64; 2] = [1.0, 0.75];
/// Ticks of pulling after which an animal has to rest, and ticks of rest that make up for it [real: five to seven hours a
/// day, FAO; Walter of Henley has them plow until three in the afternoon].
pub const PULLS_FOR: f64 = 220.0;
pub const RESTS_FOR: f64 = 450.0;
/// Units of energy that a tick of pulling takes on top of what it lives on [real: rarely more than twice the upkeep over a
/// working day, FAO], and the stores below which nobody puts it to work.
pub const PULLING: f64 = 0.12;
pub const TOO_LEAN: f64 = 45.0;

/// Share of a tile that is turned for each tile of way behind the plow: where lines begin and end, one crosses only a part.
pub const TURNS_UP: f64 = 1.5;
/// How cared for what grows is where a plow has just gone: it turns the weeds under [chosen: a little less than by hand].
pub const PLOWED_CARE: f64 = 0.85;
/// How much slower plowed ground sets and weeds come back, at first, and the ticks in which that wears off: half a year.
pub const TURNED_KEEPS: f64 = 0.75;
pub const TURNED_LASTS: f64 = 2400.0;
/// Less than so much care, or ground less loose, is worth a furrow.
pub const WANTS_PLOW: f64 = 0.7;
/// Tiles along a line and across the lines within which a team looks for more to plow [real: long strips with a headland at
/// either end, because turning takes the time].
pub const LINE_REACH: i32 = 14;
pub const LINES_REACH: i32 = 6;
/// Ticks for which a team stands at the field when its plowman goes off for a drink or a bite, before it walks home.
pub const STANDS: i32 = 120;
/// Ticks for which a sledge that is not full waits on the field for whoever goes on loading it.
pub const STANDS_LOADED: i32 = 300;
/// What it takes to turn a team into another line, in tiles of way, and the most way for each bed there that is worth it.
pub const TURNING: f64 = 3.0;
pub const WAY_A_BED: f64 = 5.0;
/// How much the way to the next line counts next to how far that is from home, and how much worse a line is that
/// leaves single ones on both sides [chosen].
pub const WAY_COUNTS: f64 = 2.0;
pub const SPLITS: f64 = 1.3;
/// What each tile that a line lies farther from home counts next to a tile of way [real: fields next to the houses are worked
/// hardest, Bogaard et al. 2019].
pub const FAR_OUT: f64 = 3.0;
/// Ticks that one tries to get a plow to a line: some, and so many for each tile.
pub const GETS_THERE: [i32; 2] = [30, 10];
/// Ticks after which a load that did not get home is left where it is [chosen: most of a day of light].
pub const GETS_HOME: i32 = 500;
/// Wear on a plow and on a sledge in a tick of use.
pub const GEAR_WEARS: f64 = 1.0 / 4000.0;

/// Biomass on a full sledge [real: a back load is some 25 kg; an ox with a sledge draws ten times that].
pub const SLEDGE: f64 = 30.0;
/// Tiles around the sledge within which hands put onto it.
pub const ALONGSIDE_IT: f64 = 2.5;
/// Of each load of grain, what is kept as seed, up to the most that a family keeps [real: a quarter of a
/// medieval harvest was seed; here a seed is a tenth of a unit].
pub const SEED_KEPT: f64 = 0.1;
pub const SEED_MOST: f64 = 3.0;
/// Dung that is put on the ground of each tile that is plowed, as long as there is any at the pen.
pub const MUCK: f64 = 0.05;
/// Share of a load that the family has which lent its team.
pub const FOR_THE_LOAN: f64 = 0.1;
/// Ticks for which a hungry animal tries to get to the hay of its people before it looks elsewhere.
pub const HAY_TRIES: i32 = 60;
