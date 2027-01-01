//! Who owns what, the store of a village, and work that is paid for.

/// Ticks between two rounds in which estates are settled, and those after which a claim on weapons that
/// lie in the open lapses: two days [chosen].
pub const ESTATES_EVERY: i32 = 64;
pub const CLAIM_LASTS: i32 = 1600;
/// Ticks for which a family has to stay away before its home is anybody's: a day [chosen].
pub const GIVEN_UP: i32 = 800;
/// What is left of knowing each other, as one's own, after every tick in which somebody is seen to help
/// itself to what is not its own.
pub const AFTER_THEFT: f32 = 0.8;

/// Ticks between two rounds of counting who belongs to a village, tiles from its store within which one has
/// to live, and how much less of trust keeps somebody in than lets somebody in.
pub const VILLAGE_EVERY: i32 = 40;
pub const VILLAGE_REACH: f64 = 24.0;
pub const STILL_TRUSTS: f32 = 0.7;
/// Biomass that is kept back for the winter for each of a village's people, unless they settle on something
/// else, and the parts of the year between which it may be used up [chosen: food for half a day].
pub const KEEP_EACH: f64 = 1.0;
pub const WINTER_BEGINS: f64 = 0.6;
pub const WINTER_ENDS: f64 = 0.95;
/// Biomass that anybody hungry may take in a day, half of what a grown person eats; and how full, from 0 to
/// 1, one is at most to count as hungry and as starving.
pub const RATION: f64 = 1.2;
pub const NEEDY: f64 = 0.5;
pub const STARVING: f64 = 0.2;
/// How much more than the planner of a village somebody has to be trusted to become it.
pub const OUTDOES: f32 = 1.2;

/// What is offered first for a job, as a share of the most that is paid for it; ticks in which the offer rises
/// to that while nobody comes; what is left of it each time that somebody does; and ticks between two looks at
/// the board.
pub const OFFERS_FIRST: f64 = 0.4;
pub const OFFERS_RISE: f64 = 400.0;
pub const OFFERS_FALL: f64 = 0.95;
pub const JOBS_EVERY: i32 = 10;
/// Food to spare from which on a village can feed miners: what some four grown people eat in a day.
pub const MINES_FROM: f64 = 9.0;
/// The share of its grown people that a village sends into mines at a time, and how full those have to be.
pub const SENT_BELOW: f64 = 0.1;
pub const FULL_ENOUGH_TO_DIG: f64 = 0.65;
/// After somebody was struck or chased off on the way to a mine, guards go along for so many ticks: half a day.
pub const WATCHFUL: i32 = 400;
/// Guards who go along to a mine, for how many miners there one is enough, and how far one sees trouble coming: a beginner and a
/// master, in tiles. So near a guard has to be for somebody to feel safe with it.
pub const MINERS_A_GUARD: usize = 3;
pub const WATCHES: [f64; 2] = [6.0, 12.0];
pub const WARDS: f64 = 8.0;
/// Ticks for which somebody who struck one of them is not let off, and tiles that one is driven away from the mine.
pub const HUNTS_DOWN: i32 = 60;
pub const DRIVES_OFF: f64 = 14.0;
/// How full a village keeps those whom it sends, out of its store.
pub const FED_TO_SERVE: f64 = 0.8;
/// How full and how little thirsty those have to be who go back to what they had begun.
pub const BACK_TO_THE_MINE: (f64, f64) = (0.5, 0.6);
/// How little thirsty whoever sets out for the mine has to be, where that is a trade: more than half of those who turned back for a
/// need were thirsty.
pub const DRANK_FOR_THE_MINE: f64 = 0.8;
pub const FEWEST_TO_DIG: f64 = 6.0;
/// Food that whoever watches puts into a store at a time, in biomass: eight days for one grown person.
pub const GIFT: f64 = 20.0;
/// Ticks between two looks of the planner at what is missing.
pub const COUNCIL_EVERY: i32 = 25;
/// Burials that are offered at a time.
pub const BURIALS_OFFERED: usize = 3;
/// Tiles around the store in which the planner counts trees, and full woods there below which some are set.
pub const WOODS_NEAR: i32 = 8;
pub const WOODS_WANTED: f64 = 20.0;
/// Ticks of work that is paid by the time for which one gets the full wage: half a day; and tiles from the
/// place at which one is still at it.
pub const SHIFT: f64 = 400.0;
pub const AT_WORK: f64 = 2.5;
/// The same for work in a field, tiles; how many tend one for pay at a time; and tiles around the store in which the planner
/// looks for fields.
pub const AT_THE_FIELD: f64 = 7.0;
pub const TENDERS: i32 = 4;
pub const FIELDS_NEAR: i32 = 14;
/// Times in a row that a job may be given up before the offer is taken back.
pub const HOPELESS: i32 = 6;
/// Ticks for which one waits for one's pay before one thinks less of the planner.
pub const PAYDAY: i32 = 800;
pub const AFTER_CHEATED: f32 = 0.7;
/// Of what somebody brings to the store so much stays its own, to be fetched again; the rest is everybody's and
/// pays for work [chosen: a fifth for the village].
pub const STAYS_OWN: f64 = 0.8;
/// Grown people without a village who live within half of VILLAGE_REACH of an empty hut, and the families they
/// have to be of, for the hut to become their store.
pub const FOUNDERS: usize = 8;
/// Grown people who have to know each other well enough before whoever watches can have them found a village.
pub const A_VILLAGE: usize = 6;
pub const FOUNDING_FAMILIES: usize = 3;
/// Age from which one can be hired, ticks.
pub const HIRED_FROM: i32 = 720;

/// How many can lend a hand with one hut at a time, ticks until a planner who asks the best first asks anybody, and
/// how much less skill is as good [chosen].
pub const A_CREW: i32 = 2;
pub const ASKS_THE_BEST: i32 = 200;
/// Ticks until whoever has no trade is asked for work that takes one, and until people of another trade are.
pub const ASKS_LEARNERS: i32 = 60;
pub const ASKS_OTHERS: i32 = 400;
/// How well fed somebody has to be, from 0 to 1, for a planner to ask it to work for others.
pub const FIT_TO_WORK: f64 = 0.7;
pub const NEARLY_AS_GOOD: f64 = 0.1;
/// Grown people of a village for each offer on its board at most, and the least there can be at a time.
pub const HANDS_AN_OFFER: i32 = 3;
pub const SMALL_BOARD: usize = 3;
pub const GREAT_BOARD: usize = 12;
/// What work in turns is worth to whoever has a home, next to those whose turn it brings nearer.
pub const HAS_ALL: f64 = 0.4;
/// Walks for one good to one home that are offered at a time.
pub const WALKS: i32 = 3;
/// How little above a bare hut a store may be before the planner sees to it ahead of all else.
pub const STORE_AT_RISK: f64 = 0.4;
/// Ticks between two looks of a steward who is not at the store, and the share of a full board that a beginner of a
/// steward can keep in mind.
pub const SEES_FROM_AFAR: i32 = 200;
pub const BEGINNERS_BOARD: f64 = 0.6;
/// Offers that a steward makes at one look at most.
pub const LOOKS_AT_ONCE: usize = 4;
/// What bringing one armful of food to the store counts for, in biomass.
pub const AN_ARMFUL: f64 = 0.7;
/// What a load of grain brought in pays whoever cut it, out of some three that they bring; grown people for each field
/// that a steward has worked; and the biomass for each of its people that a village would like to have in its store:
/// two days, a winter's worth [chosen].
pub const A_SHEAF_PAYS: f64 = 1.0;
/// Grown people of a village for each field that it sends somebody to, what its own people can bring in of a field by themselves, and how
/// much has to stand there. Half of a load stays with the family whose field it is.
pub const CARRIERS_OF: i32 = 6;
pub const MORE_THAN_THEY_CAN: f64 = 12.0;
pub const WORTH_SENDING: f64 = 3.0;
pub const OWNERS_SHARE: f64 = 0.5;
pub const HANDS_A_FIELD: i32 = 8;
pub const A_WINTER: f64 = 5.0;
/// How well cared for a plant has to be for a hired hand to go on to the next, from 0 to 1.
pub const CARED_WELL: f64 = 0.8;
/// How much water and food, from 0 to 1, somebody wants to have in it who sets out for a shift, and tiles from which it
/// fetches them first.
pub const READY: f64 = 0.85;
pub const FETCHES_FROM: i32 = 12;
/// Grain in the arms that is worth a walk home, in biomass.
pub const A_SHEAF: f64 = 0.8;
/// Water by the wall of a home that is enough against a fire, in buckets [two of them, as is asked for at each hut].
pub const WATER_WANTED: f64 = 1.5;
/// Ticks after which standing work that nobody did has no keeper any more [chosen: two days].
pub const ROUND_LASTS: i32 = 1600;
/// How full one has to be to go to work of itself, without having made up one's mind to, as a share of all one can store.
pub const WELL_FED: f64 = 0.8;
/// How full one has to be to leave what is its own in the store until the winter, as a share of all one can store.
pub const CAN_WAIT: f64 = 0.6;
/// Tiles around the place where somebody began to farm that belong to the same piece of work, grain on a plant that is worth a
/// way, beds that a family looks after for each of its mouths, tiles from which one takes over what others left, and how often in a row
/// something comes to nothing before one lets it be.
pub const FIELD_REACH: i32 = 8;
pub const WORTH_A_WAY: f64 = 0.3;
pub const BEDS_FOR_ONE: f64 = 1.0;
pub const TAKES_OVER_FROM: i32 = 24;
pub const GIVES_UP_AFTER: u8 = 3;
/// How full, of 1, somebody has to be to go on with cutting grain, and ticks after which somebody with a partner in reach thinks about
/// what it wants, also in the middle of work.
pub const FIT_TO_REAP: f64 = 0.45;
pub const ASKS_ITSELF: i32 = 100;
/// Ticks between two counts of who lives where, and tiles from which the hungry go back to the table of their house or village.
pub const COUNTS_MOUTHS: i32 = 50;
pub const KNOWS_TABLE: f64 = 40.0;
/// Ticks between two rounds of news, tiles from the store within which one hears of all there is to do, and from a place of work.
pub const NEWS_EVERY: i32 = 4;
pub const HEARS_AT_STORE: f64 = 6.0;
pub const SEES_WORK: f64 = 6.0;
/// Tiles from which somebody is asked to lend a hand or to go on with something, ticks for which a village feeds whoever is about to
/// work for it, and how full, of 1, that one has to be at least.
pub const HAILS_FROM: f64 = 10.0;
pub const FED_FOR: i32 = 120;
pub const FIT_WHEN_FED: f64 = 0.45;
/// What is told, beside 1 to 3 in `World::word_for`: that there is work to do.
pub const OF_WORK: i32 = 4;
/// Times 32, the rows of jobs that somebody can keep in mind. Of jobs in later rows everybody knows.
pub const NEWS: usize = 8;
/// Ticks after which those who have nothing to do think again of what they have heard of.
pub const ASKS_AGAIN: i32 = 40;

/// Grown people of a village for each maintainer beyond the first, and how many pieces of upkeep are pointed out for each of them
/// at a time [chosen].
pub const MAINTAINERS_OF: i32 = 20;
pub const CHORES_EACH: usize = 2;
/// What a piece of upkeep pays, and a fence that is closed again, in biomass.
pub const CHORE_PAYS: f64 = 1.4;
pub const PEN_PAYS: f64 = 2.5;
/// How strong a hut is below which somebody sees to it: the door still shuts for a fifth of a year then. Ticks after which a home that
/// nobody went on with counts as left.
pub const MENDED_FROM: f64 = 2.1;
pub const LEFT_ALONE: i32 = 150;
/// What is left of a door, as a share of a sound one, below which it counts as broken.
pub const BROKEN_DOOR: f64 = 0.8;
/// How much of a fence has to stand for others than the family to mend it.
pub const PEN_WORTH_IT: f64 = 0.4;
/// Tiles around the store in which a village is kept in order, loads in a heap that are worth a way, and tiles from a home that is
/// being built within which wood is brought to it.
pub const TIDIES_WITHIN: i32 = 16;
pub const WORTH_TIDYING: f64 = 0.5;
pub const AT_A_SITE: i32 = 20;
/// Ticks after which a maintainer can take up a trade that takes more skill: two days [chosen].
pub const MOVES_ON: i32 = 1600;
/// Spears that lean in a store beside the one at hand, how sound one is that is worth keeping, and the firewood in a broken weapon.
pub const ON_A_RACK: usize = 8;
pub const STILL_GOOD: f64 = 0.3;
pub const BROKEN_BURNS: f64 = 0.1;
