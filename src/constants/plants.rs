//! Plants, and eating them.

/// Kinds of plant by looks. What a look means differs from island to island, and changes as plants
/// evolve.
pub const LOOKS: usize = 8;
/// Poison and bitterness of the eight kinds that an island starts with. An island deals them out to
/// the eight looks, so nobody can be born knowing which look feeds and which one kills. Bitter
/// mostly means bad, but one kind is bitter and harmless, and one is deadly and tastes of nothing.
pub const KINDS: [(f64, f64); LOOKS] = [
    (0.0, 0.0),
    (0.0, 0.0),
    (0.1, 0.0),
    (0.1, 0.1),
    (0.0, 0.7),
    (0.5, 0.4),
    (0.7, 0.0),
    (1.0, 0.9),
];
/// Of all growth, what being as poisonous, and as bitter, as can be costs a plant [real idea:
/// defence takes from growth, Herms & Mattson 1992].
pub const POISON_PRICE: f64 = 0.35;
pub const BITTER_PRICE: f64 = 0.10;
/// Change of a trait from a plant to its seedling, one standard deviation.
pub const PLANT_MUTATION: f64 = 0.05;
/// Seedlings that look like another kind [real idea: mimicry].
pub const LOOK_MUTATION: f64 = 1.0 / 300.0;

/// How readily each ground is colonised. Nothing roots in bare rock, snow or water.
pub const GROWTH: [f64; 8] = [0.0, 0.0, 0.2, 1.0, 0.85, 0.6, 0.0, 0.0];
/// Units in a full-grown plant, 4 MJ [chosen].
pub const PLANT_ENERGY: f64 = 40.0;
/// Biomass nobody can get at, from which it grows again.
pub const ROOTS: f64 = 0.12;
/// Biomass of a seedling, of 1: next to nothing to eat yet.
pub const SPROUT: f64 = 0.15;
/// Leftovers smaller than this are nothing.
pub const WITHERED: f64 = 0.04;
/// Ticks between updates of one plant.
pub const PLANT_EVERY: i32 = 10;
/// Ticks between updates of one heap of food.
pub const PILE_EVERY: i32 = 10;
/// Logistic growth per tick with everything it needs.
pub const PLANT_RATE: f64 = 0.008;
/// Scales growth. It goes with the square of what the soil gives, so good ground is rich and the
/// rest is bare.
pub const PLENTY: f64 = 25.0;
/// Share of its leaves that a plant loses in a tick of hard frost.
pub const FROST_BITES: f64 = 0.015;
/// Biomass of a plant that frost cannot get at: nuts, roots and tubers. It feeds a few people through
/// the winter and not many [chosen: without it few people starve as surely as many, and sooner or
/// later every people dies out].
pub const FROSTPROOF: f64 = 0.10;
/// How far plants rest in the middle of winter, wherever they stand, from 0 for not at all to 1 for
/// altogether: they grow so much less, and lose WITHERS of their leaves in a tick, down to the ROOTS. At 1
/// nothing can be picked for a day and a half. [chosen: in milder winters nobody hunts, builds or
/// puts anything by, and in harder ones more than a third of the children starve]
pub const WINTER_REST: f64 = 0.5;
pub const WITHERS: f64 = 0.004;
/// Ticks, on average.
pub const PLANT_LIFE: f64 = 4000.0;
/// Soil nutrient bound in one unit of new biomass.
pub const HARVEST_NUTRIENT: f64 = 0.10;
/// How many times as much food a plant that is fully cared for in fully worked ground makes from the
/// same nutrients: a crop puts far more of itself into what people eat [real: early grain gave some
/// 700 kg a hectare without dung, enough for 1 to 2 people a year, where gatherers live on far less
/// than one; a tile is about a hectare. With 4, a sown and tended tile gives about 9 biomass a year,
/// 1.7 people's food before seed and losses, and wild ground 1.7 biomass, a third of one's].
pub const CROP_FOOD: f64 = 4.0;
/// Seeds per tick from a full-grown plant in average light [chosen]. There is no most of plants:
/// they fill the land until seeds find no room.
pub const SEEDS: f64 = 0.004;
/// Tiles a seed travels from its parent, the share that the wind takes, and how far.
pub const SPREAD_REACH: usize = 3;
pub const WINDBORNE: f64 = 0.03;
pub const WIND_REACH: usize = 12;
/// Tiles of land for each patch of one look that an island starts with.
pub const PATCH: usize = 20;
/// The more plants of one look, the more of their seedlings fall ill: none can be more than one
/// plant in three [real idea: Janzen-Connell].
pub const CROWDING: f64 = 3.0;

/// Holling's type II: intake = a * b / (1 + a * h * b) for biomass b. It saturates because handling
/// food takes time. The form is [real], the two rates are [chosen].
pub const SEARCH_RATE: f64 = 0.4;
pub const HANDLING: f64 = 10.0;
/// How well a newborn gathers from plants, next to a grown-up [real: children gather little, and
/// are fed by their parents into their teens, Kaplan et al. 2000].
pub const CHILD_SKILL: f64 = 0.05;
/// The share of its pace in finding food that darkness takes from a gatherer, and the light in which
/// one sees all there is [real: people and other apes gather by day; the numbers are chosen].
pub const DARK_HIDES: f64 = 1.0;
pub const FULL_LIGHT: f64 = 0.4;
/// Biomass a reference gut holds, and what it passes in a tick.
pub const GUT: f64 = 0.9;
pub const DIGEST: f64 = 0.03;
/// Poison in one unit of the most poisonous plant. It goes with the square: a trace does no harm.
pub const TOXICITY: f64 = 5.0;
/// Share of it that a gut made for it takes apart.
pub const DETOX: f64 = 0.8;
/// Meat has a look of its own. Energy next to that of plants.
pub const MEAT: u8 = LOOKS as u8;
pub const MEAT_ENERGY: f64 = 1.6;
/// So has fish, cut up or small. Whoever looks at food takes it for a kind of meat.
pub const A_FISH: u8 = MEAT + 1;
pub const FISH_ENERGY: f64 = 1.4;
/// Energy in food of this look, next to that of plants, and what a mind takes it for.
#[inline(always)]
pub fn richness(look: u8) -> f64 {
    match look {
        MEAT => MEAT_ENERGY,
        A_FISH => FISH_ENERGY,
        _ => 1.0,
    }
}
#[inline(always)]
pub fn seen_as(look: u8) -> usize {
    look.min(MEAT) as usize
}
/// Biomass that food on the ground loses in a tick, and that in the hand.
pub const ROT: f64 = 0.0015;
pub const HELD_ROT: f64 = 0.001;
/// Biomass that a plant under full care puts into its roots for each tick of growth at the best rate,
/// and the most that they hold.
pub const ROOT_RATE: f64 = 0.01;
pub const ROOT_HOLDS: f64 = 1.5;
/// Biomass that goes into the ground or out of it in a tick, and the share of the rot that the earth keeps
/// away.
pub const DIGS: f64 = 0.25;
pub const PIT_KEEPS: f64 = 0.8;
/// Tiles from which one sees where somebody digs, ticks for which the earth is loose, and places
/// that one keeps in mind.
pub const PIT_SEEN: f64 = 3.0;
pub const LOOSE_EARTH: i32 = 60;
pub const KNOWN_PITS: usize = 4;

/// The share of what a field gains that it gives as leaves all summer, and not as grain at the end. With 0 people starve while they
/// wait: with .4 they tended fields twice as much, and fewer grown people starved, in three trainings of three.
pub const LEAVES_IN_SUMMER: f64 = 0.4;
/// Parts of the year from which and until which grain stands ripe: the end of summer and the first half of autumn, so that
/// there are two days of light to bring it in. And the share of what still stands after that which falls in a tick.
pub const RIPE_FROM: f64 = 0.345;
pub const RIPE_TO: f64 = 0.58;
pub const SHEDS: f64 = 0.01;
/// The most grain that a plant bears which is fully cared for in fully worked ground, and how fast its ears fill, next to
/// PLANT_RATE [chosen: so that a well kept tile gives in a year what CROP_FOOD says, see there].
pub const EARS: f64 = 12.0;
pub const EARS_FILL: f64 = 0.002;
/// Times as much grain as EARS says and as fast, for the same soil [chosen: with 1 a village eats its harvest in a day,
/// with 2 its store meets a fifth of what it needs on the first day of winter; the islands hold as many people].
pub const GRAIN_YIELDS: f64 = 2.0;
/// How fast dry grain goes bad next to leaves, under a roof and in the rain [real: grain loses 10 to 25% in a year of
/// storing; ears that lie in the wet sprout or mould within weeks].
pub const DRY_ROTS: f64 = 0.05;
pub const DAMP_ROTS: f64 = 0.6;
/// How many times as much of grain as of leaves somebody carries, bound in sheaves [real: a back load of 25 kg of grain feeds
/// for more than a month, one of leaves and berries for days]. And the share of grain from which food counts as grain.
pub const SHEAVES: f64 = 5.0;
pub const MOSTLY: f64 = 0.5;
/// How full people are, of 1, from which on they leave grain alone: on the stalk, in their arms and under a roof. Children may a little sooner.
pub const NEEDS_GRAIN: f64 = 0.8;
/// Grain that a house reckons with for each of its mouths and each day until the end of winter.
pub const A_MOUTH_A_DAY: f64 = 1.5;
/// Grain on a plant from which on people eat of it there and then.
pub const FREE_TO_EAT: f64 = 2.0;
/// Handfuls of ears that are cut at a time.
pub const EARS_AT_ONCE: f64 = 2.0;
/// How many times as much dry grain as leaves or meat fits into the same room [real: a cubic metre holds some 700 kg of grain].
pub const GRAIN_PACKS: f64 = 4.0;
