//! What a mind may do, what it is told, and the switches.

// --- actions ---

/// Rest, eight compass steps, then what hands and mouth can do. EAT takes what is underfoot, or
/// failing that what is held.
pub const REST: u8 = 0;
pub const EAT: u8 = 9;
pub const DRINK_UP: u8 = 10;
pub const TAKE: u8 = 11;
pub const DROP: u8 = 12;
pub const GIVE: u8 = 13;
pub const HIT: u8 = 14;
pub const CRACK: u8 = 15;
pub const SOAK: u8 = 16;
pub const COOK: u8 = 17;
pub const LIGHT: u8 = 18;
pub const PLANT: u8 = 19;
pub const BUILD: u8 = 20;
pub const CALL: u8 = 21;

/// 24.
pub const N_ACTIONS: usize = 24;
pub const D: f64 = 0.7071067811865476;
pub const DX: [f64; 9] = [0.0, 1.0, 0.7071067811865476, 0.0, -0.7071067811865476, -1.0, -0.7071067811865476, 0.0, 0.7071067811865476];
pub const DY: [f64; 9] = [0.0, 0.0, 0.7071067811865476, 1.0, 0.7071067811865476, 0.0, -0.7071067811865476, -1.0, -0.7071067811865476];
pub const STEP_X: [i32; 9] = [0, 1, 1, 0, -1, -1, -1, 0, 1];
pub const STEP_Y: [i32; 9] = [0, 0, 1, 1, 1, 0, -1, -1, -1];

/// (sign x + 1) * 3 + (sign y + 1) -> action.
pub const STEP_TO_ACTION: [u8; 9] = [6, 5, 4, 7, 0, 3, 8, 1, 2];
pub const LIVING: u8 = 0;
pub const STARVED: u8 = 1;
pub const OLD: u8 = 2;
pub const THIRST: u8 = 3;
pub const EXPOSURE: u8 = 4;
pub const KILLED: u8 = 5;
pub const ILLNESS: u8 = 6;
pub const BURNED: u8 = 7;
pub const POISONED: u8 = 8;
pub const FOUGHT: u8 = 9;

// --- what a mind is told ---

// Nine places, each described the same way: here, then the eight directions. A lesson about one place
// therefore holds for all of them. Nearness runs from 1 (touching) to 0 (out of sight).
pub const P_PLANT: usize = 0;
pub const P_MEAT: usize = 8;
pub const P_FORAGER: usize = 9;
pub const P_FACE: usize = 10;
pub const P_TRUST: usize = 11;
pub const P_MATE: usize = 12;
pub const P_FAMILY: usize = 13;
pub const P_ANIMAL: usize = 14;
pub const P_CRY: usize = 18;
pub const P_VOICE: usize = 22;
pub const P_TRACK: usize = 25;
pub const P_WATER: usize = 29;
pub const P_FIRE: usize = 30;
pub const P_SLOPE: usize = 31;
pub const P_BLOCKED: usize = 32;
pub const P_SLOW: usize = 33;
pub const P_OPEN: usize = 34;
pub const P_COVER: usize = 35;
pub const P_FOOD_WAS: usize = 36;
pub const P_WATER_WAS: usize = 37;
pub const P_HARM_WAS: usize = 38;
pub const P_HEARTH: usize = 39;
pub const P_SHELTER: usize = 40;
pub const P_UNDERFOOT: usize = 41;
pub const P_LIKED: usize = 42;
pub const P_FEARED: usize = 43;
pub const PLACES: usize = 9;

/// Numbers per place.
pub const PLACE: usize = 44;
pub const S_ENERGY: usize = 0;
pub const S_GUT: usize = 1;
pub const S_WATER: usize = 2;
pub const S_COLD: usize = 3;
pub const S_HOT: usize = 4;
pub const S_HURT: usize = 5;
pub const S_TIRED: usize = 6;
pub const S_SICK: usize = 7;
pub const S_POISON: usize = 8;
pub const S_AGE: usize = 9;
pub const S_LIGHT: usize = 10;
pub const S_WARM_YEAR: usize = 11;
pub const S_STORM: usize = 12;
pub const S_AIR: usize = 13;
pub const S_BLOCKED: usize = 14;
pub const S_EFFORT: usize = 15;
pub const S_MOVED: usize = 16;
pub const S_BITTER: usize = 17;
pub const S_SWEET: usize = 18;
pub const S_HOLDS: usize = 19;
pub const S_PREGNANT: usize = 20;
pub const S_READY: usize = 21;
pub const S_FEMALE: usize = 22;
pub const S_INFANT: usize = 23;
pub const S_SWIMS: usize = 24;
pub const S_PAIN: usize = 25;
pub const S_HELPED: usize = 26;
pub const S_STRUCK: usize = 27;
pub const S_COMPANY: usize = 28;
pub const S_BODY: usize = 29;
pub const S_WORKED: usize = 36;
pub const S_DID: usize = 37;

/// S_BODY: 7 genes if they are told; S_DID: 10 for the last action; then 1.
pub const SELF: usize = 48;

/// Which of the ten an action counts as.
pub const DID: [usize; 24] = [0, 1, 1, 1, 1, 1, 1, 1, 1, 2, 3, 4, 4, 5, 6, 7, 7, 7, 8, 8, 8, 9, 9, 9];

/// 444.
pub const SENSES: usize = 444;

// --- the switches ---

pub const BIRTHS: u32 = 1 << 0;
pub const SEXES: u32 = 1 << 1;
pub const AGEING: u32 = 1 << 2;
pub const GENES: u32 = 1 << 3;
pub const SOCIAL: u32 = 1 << 4;
pub const SUN: u32 = 1 << 5;
pub const TEMPERATURE: u32 = 1 << 6;
pub const THIRSTY: u32 = 1 << 7;
pub const SEASONS: u32 = 1 << 8;
pub const WEATHER: u32 = 1 << 9;
pub const SOIL: u32 = 1 << 10;
pub const SLOPES: u32 = 1 << 11;
pub const DISEASE: u32 = 1 << 12;
pub const ANIMALS: u32 = 1 << 13;
pub const SHUFFLED_PLANTS: u32 = 1 << 14;
pub const SHUFFLED_PLACES: u32 = 1 << 15;
pub const SHUFFLED_ANIMALS: u32 = 1 << 16;
pub const FACES: u32 = 1 << 17;
pub const HIDDEN_BODY: u32 = 1 << 18;
pub const CALLS: u32 = 1 << 19;
pub const TREATMENTS: u32 = 1 << 20;
pub const BUILDINGS: u32 = 1 << 21;
