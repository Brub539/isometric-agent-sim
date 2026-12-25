//! What a mind may do, what it is told, and the switches.

/// Rest, eight compass steps, then what mouth and hands can do right here.
pub const REST: u8 = 0;
/// Eats what is underfoot or what is held, whichever is more.
pub const EAT: u8 = 9;
pub const DRINK_UP: u8 = 10;
/// Gathers food into the hands.
pub const TAKE: u8 = 11;
/// Hands food to whoever it last walked up to, or else to the nearest.
pub const GIVE: u8 = 12;
/// Strikes whoever it last walked up to, or else the nearest.
pub const HIT: u8 = 13;
/// Works on a stone tool, where there are stones.
pub const MAKE: u8 = 14;
/// Lights a fire, or feeds it.
pub const KINDLE: u8 = 15;
/// Plants a seed out of the hand, or tends the plant that is here.
pub const FARM: u8 = 16;
/// Builds a home here, or mends the one that stands here, or bars its door.
pub const BUILD: u8 = 17;
/// Shows that it wants a child.
pub const WOO: u8 = 18;
/// Puts by at home: food, or with free hands wood.
pub const LAY_BY: u8 = 19;
/// Strikes the nearest animal within reach.
pub const HUNT: u8 = 20;
/// Strikes the door of others.
pub const BREAK: u8 = 21;
/// Lies down to sleep.
pub const SLEEP: u8 = 22;
/// Works on a spear, on a bow with its arrows, or on a shield, where there is wood; or takes up a
/// better one that lies here.
pub const SPEAR: u8 = 23;
pub const BOW: u8 = 24;
pub const SHIELD: u8 = 25;
/// Shoots at the nearest stranger in view.
pub const SHOOT: u8 = 26;
/// Puts down all weapons.
pub const LAY_DOWN: u8 = 27;
/// Drinks from an animal that stands still for it.
pub const DRAW_MILK: u8 = 28;
/// Takes up dung.
pub const GATHER: u8 = 29;
pub const N_ACTIONS: usize = 30;
/// A tile and the eight around it.
pub const AROUND: usize = 9;
/// Places that a mind can set out for, and all it can choose from: to rest, to go to one of them, or
/// to do one of the acts after the eight steps.
pub const WAYS: usize = 11;
pub const CHOICES: usize = N_ACTIONS - 8 + WAYS;

/// Half of a tile's diagonal: every direction is equally fast.
pub const D: f64 = std::f64::consts::FRAC_1_SQRT_2;
pub const DX: [f64; 9] = [0.0, 1.0, D, 0.0, -D, -1.0, -D, 0.0, D];
pub const DY: [f64; 9] = [0.0, 0.0, D, 1.0, D, 0.0, -D, -1.0, -D];
pub const STEP_X: [i32; 9] = [0, 1, 1, 0, -1, -1, -1, 0, 1];
pub const STEP_Y: [i32; 9] = [0, 0, 1, 1, 1, 0, -1, -1, -1];

/// Causes of death.
pub const LIVING: u8 = 0;
pub const STARVED: u8 = 1;
pub const OLD: u8 = 2;
pub const THIRST: u8 = 3;
pub const EXPOSURE: u8 = 4;
pub const KILLED: u8 = 5;
pub const ILLNESS: u8 = 6;
pub const POISONED: u8 = 7;
pub const FOUGHT: u8 = 8;

/// Tiles by day, 800 m; half of that in the dark.
pub const SIGHT: i32 = 8;

/// What a mind is told: the tile underfoot and the places it could go to, each described the same
/// way, so that a lesson about one holds for all. What is there counts for less the more the way
/// there costs.
pub const PLACES: usize = 1 + WAYS;
pub const PLACE: usize = 53;
/// Eight looks of plant.
pub const P_PLANT: usize = 0;
pub const P_MEAT: usize = 8;
/// From the notebook: is what grows here liked?
pub const P_LIKED: usize = 9;
/// People: that there is one, whether it gave to me or struck me, and what it is to me.
pub const P_FORAGER: usize = 10;
pub const P_TRUST: usize = 11;
pub const P_MATE: usize = 12;
pub const P_MOTHER: usize = 13;
pub const P_CHILD: usize = 14;
pub const P_KIN: usize = 15;
pub const P_HUNGRY: usize = 16;
pub const P_LADEN: usize = 17;
pub const P_SICK: usize = 18;
/// A hunter or a grazer.
pub const P_ANIMAL: usize = 19;
pub const P_WATER: usize = 21;
pub const P_FIRE: usize = 22;
/// Stones for tools, and wood or reeds to build with.
pub const P_STONE: usize = 23;
pub const P_WOOD: usize = 24;
/// A home and how strong it is, food stored in it, and whether it is one's own.
pub const P_HOME: usize = 25;
pub const P_STORE: usize = 26;
pub const P_MINE: usize = 27;
/// The ground.
pub const P_SLOW: usize = 28;
pub const P_COVER: usize = 29;
pub const P_UNDERFOOT: usize = 30;
/// How cheap the way there is, and whether it leads nowhere in particular: on into the unknown, or
/// away from danger.
pub const P_NEAR: usize = 31;
pub const P_ONWARD: usize = 32;
/// Whether the place is only remembered, how long ago it was seen, and what was there.
pub const P_RECALLED: usize = 33;
pub const P_AGO: usize = 34;
pub const P_FOOD_WAS: usize = 35;
pub const P_WATER_WAS: usize = 36;
pub const P_HARM_WAS: usize = 37;
/// How many grown members of the household are in a home, and whether its door is being struck.
pub const P_GUARDS: usize = 38;
pub const P_RAIDED: usize = 39;
/// Someone there is asleep.
pub const P_ASLEEP: usize = 40;

/// Weapons of whoever is there, whether a shield there is turned towards me, the odds that my arrow
/// would hit there, and whether weapons lie on the ground.
pub const P_SPEAR: usize = 41;
pub const P_BOW: usize = 42;
pub const P_SHIELD: usize = 43;
pub const P_COVERED: usize = 44;
pub const P_SHOT: usize = 45;
pub const P_ARMS: usize = 46;

/// The grazer there: how used to people it is, whether it is young, whether it has milk, and how many
/// stand with it. And the grass and the dung on that ground.
pub const P_CALM: usize = 47;
pub const P_YOUNG: usize = 48;
pub const P_IN_MILK: usize = 49;
pub const P_HERD: usize = 50;
pub const P_GRASS: usize = 51;
pub const P_DUNG: usize = 52;

/// And what it feels of itself.
pub const SELF: usize = 61;
pub const S_ENERGY: usize = 0;
pub const S_GUT: usize = 1;
pub const S_WATER: usize = 2;
pub const S_COLD: usize = 3;
pub const S_HOT: usize = 4;
pub const S_AIR: usize = 5;
pub const S_HURT: usize = 6;
pub const S_PAIN: usize = 7;
pub const S_TIRED: usize = 8;
pub const S_SICK: usize = 9;
pub const S_POISON: usize = 10;
pub const S_BITTER: usize = 11;
pub const S_SWEET: usize = 12;
pub const S_AGE: usize = 13;
pub const S_INFANT: usize = 14;
pub const S_FEMALE: usize = 15;
pub const S_READY: usize = 16;
pub const S_PREGNANT: usize = 17;
pub const S_COMPANY: usize = 18;
pub const S_LIGHT: usize = 19;
pub const S_SEASON: usize = 20;
pub const S_STORM: usize = 21;
pub const S_BLOCKED: usize = 22;
pub const S_MOVED: usize = 23;
pub const S_SWIMS: usize = 24;
pub const S_HOLDS: usize = 25;
pub const S_TOOL: usize = 26;
pub const S_HELPED: usize = 27;
pub const S_STRUCK: usize = 28;
pub const S_ATE: usize = 29;
pub const S_WORKED: usize = 30;
/// Always 1.
pub const S_ONE: usize = 31;
/// Whom a gift or a blow would go to: how hungry, one's own child, of the family, and how it treated me.
pub const S_FEEDS: usize = 32;
pub const S_FEEDS_CHILD: usize = 33;
pub const S_FEEDS_KIN: usize = 34;
pub const S_FEEDS_TRUST: usize = 35;
/// Whom a blow would land on: how much it holds, of the family, and how it treated me.
pub const S_FACES: usize = 36;
pub const S_FACES_KIN: usize = 37;
pub const S_FACES_TRUST: usize = 38;
/// What is in the store of the strangers whose door is within reach, and how many are in there.
pub const S_RAIDS: usize = 39;
pub const S_GUARDS: usize = 40;
/// How much that door withstands, or one's own when at home, and how much wood is by the wall there.
pub const S_DOOR: usize = 41;
pub const S_WOOD: usize = 42;
/// Whoever a blow would land on is asleep, and how wet one's own skin is.
pub const S_FACES_ASLEEP: usize = 43;
pub const S_SOAKED: usize = 44;

/// How sound the spear, the bow and the shield are that it carries, and how full the quiver is.
pub const S_SPEAR: usize = 45;
pub const S_BOW: usize = 46;
pub const S_SHIELD: usize = 47;
pub const S_ARROWS: usize = 48;
/// An arrow struck me just now; how many strangers could hit me with an arrow now, and how many
/// with a blow; and whether any of those stands where my shield does not cover me.
pub const S_SHOT: usize = 49;
pub const S_BOWS: usize = 50;
pub const S_FOES: usize = 51;
pub const S_BARE: usize = 52;

/// The grazer that a blow would land on: that there is one, how used to people it is, whether it is
/// young, whether it has milk, how fat it is, and how many stand with it.
pub const S_PREY: usize = 53;
pub const S_PREY_CALM: usize = 54;
pub const S_PREY_YOUNG: usize = 55;
pub const S_PREY_MILK: usize = 56;
pub const S_PREY_FAT: usize = 57;
pub const S_PREY_HERD: usize = 58;
/// How rich the soil underfoot is, and how much dung it carries.
pub const S_SOIL: usize = 59;
pub const S_DUNG: usize = 60;

/// The switches. Each part of the world can be tested by its absence.
pub const AGEING: u32 = 1 << 0;
pub const NIGHT: u32 = 1 << 1;
pub const TEMPERATURE: u32 = 1 << 2;
pub const THIRSTY: u32 = 1 << 3;
pub const WEATHER: u32 = 1 << 4;
pub const SOIL: u32 = 1 << 5;
pub const COMPANY: u32 = 1 << 6;
pub const HUNTERS: u32 = 1 << 7;
pub const DISEASE: u32 = 1 << 8;
/// What a look means and which waters last differ from island to island.
pub const HIDDEN_FACTS: u32 = 1 << 9;
/// Plants and animals evolve.
pub const ARMS_RACE: u32 = 1 << 10;
/// Rare looks of plant and rare markers of foragers have it easier.
pub const RARITY: u32 = 1 << 11;
/// The climate wanders.
pub const CLIMATE: u32 = 1 << 12;
/// The things hands can do, each with all that follows from it.
pub const TOOLS: u32 = 1 << 13;
pub const FIRE: u32 = 1 << 14;
pub const FARMING: u32 = 1 << 15;
pub const GIFTS: u32 = 1 << 16;
pub const FIGHTING: u32 = 1 << 17;
pub const HOMES: u32 = 1 << 18;
/// Learners are shown what a tool, a home and food put by are worth. See `wealth`.
pub const HINTS: u32 = 1 << 19;
/// Doors can be broken.
pub const RAIDS: u32 = 1 << 20;
/// Only sleep takes tiredness away.
pub const SLEEPING: u32 = 1 << 21;
/// Rain wets the skin, and wind blows away its warmth.
pub const EXPOSED: u32 = 1 << 22;
/// Walls, doors and towers.
pub const WALLS: u32 = 1 << 23;
/// Spears, bows and shields.
pub const WEAPONS: u32 = 1 << 24;
/// Grazers eat gardens and what lies in the open, get used to people, give milk and dung, and live
/// by the grass of the season.
pub const HERDS: u32 = 1 << 25;
pub const PARTS: [&str; 26] = [
    "ageing",
    "night",
    "temperature",
    "thirst",
    "weather",
    "soil",
    "company",
    "hunters",
    "disease",
    "hidden_facts",
    "arms_race",
    "rarity",
    "climate",
    "tools",
    "fire",
    "farming",
    "gifts",
    "fighting",
    "homes",
    "hints",
    "raids",
    "sleep",
    "exposure",
    "walls",
    "weapons",
    "herds",
];
