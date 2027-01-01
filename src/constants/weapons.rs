//! Spears, bows and shields. Distances are `[chosen]`: a tile stands for 100 m, and an arm already
//! reaches 1.5 of them. What is real is the order, and roughly how one compares with the next.

/// Tiles within which a sound spear strikes.
pub const SPEAR_REACH: f64 = 2.3;
/// What a sound spear adds to a blow, next to 1 for bare hands, and the share of that which is left
/// when the other hand holds a shield.
pub const SPEAR_BLOW: f64 = 2.5;
pub const ONE_HANDED: f64 = 0.6;

/// Tiles that an arrow flies from a sound bow, and the share of that for one just begun.
pub const BOW_REACH: f64 = 5.0;
pub const POOR_BOW: f64 = 0.5;
/// Odds that an arrow hits someone who stands beside the archer, and tiles at which half are left
/// [chosen: trained people hit with 58% of thrown spears at 5 m and 17% at 20 m, Milks et al. 2019].
pub const AIM: f64 = 0.9;
pub const AIM_HALF: f64 = 4.0;
/// What is left of the odds when the target moves, stands among trees or reeds, or a storm blows.
pub const MOVING: f64 = 0.7;
pub const SCREENED: f64 = 0.5;
pub const BLOWN: f64 = 0.5;
/// Tiles by which each level that the archer stands higher brings the target nearer.
pub const HIGH_GROUND: f64 = 0.5;
/// Ticks that it takes to have the next arrow on the string, standing still.
pub const NOCK: i32 = 3;
/// Wounds an arrow from a sound bow deals a reference body [real: 30% of 191 people who were hit
/// died of it, Milner 2005] and an animal.
pub const ARROW: f64 = 0.30;
pub const ARROW_IN_ANIMAL: f64 = 1.5;
/// Energy that a shot costs.
pub const SHOT_COST: f64 = 0.15;

/// Share of a blow that a sound shield stops when it comes from within 60 degrees of where its
/// holder faces, the cosine of that, and how much of the shield a stopped wound of 1 breaks.
pub const COVERS: f64 = 0.8;
pub const FRONT: f64 = 0.5;
pub const SPLINTERS: f64 = 0.5;

/// Sharpness of the tool that carving wood takes, and what a tick of it wears away.
pub const CARVES: f64 = 0.1;
pub const CARVING: f64 = 0.02;
/// What a tick of work adds to a spear, a shield and a bow, from 0 to 1, and arrows made beside it.
pub const SPEAR_WORK: f64 = 0.10;
pub const SHIELD_WORK: f64 = 0.10;
pub const BOW_WORK: f64 = 0.10;
pub const FLETCHED: f64 = 1.0;
/// Share of a load of wood that a tick of work on a bow and its arrows uses up. Each arrow also takes a
/// point: of these a tick at the stones gives so many, and the iron out of one load of ore gives so many.
pub const BOW_WOOD: f64 = 0.05;
pub const KNAPPED: f64 = 1.0;
pub const FORGED: f64 = 12.0;
/// How much deeper iron points go than stone ones.
pub const IRON_POINTS: f64 = 0.5;
pub const QUIVER: f64 = 12.0;
/// What a blow takes from a spear and a shot from a bow, and what a tick takes from anything.
pub const SPEAR_WEAR: f64 = 0.01;
pub const BOW_WEAR: f64 = 0.01;
pub const WEATHERS: f64 = 1.0 / 4000.0;

/// Share of the pace and share of the hands' room that carrying a spear, a bow and a shield takes. A
/// bow is not carried beside the others.
pub const SLOWS: [f64; 3] = [0.05, 0.03, 0.12];
pub const FILLS: [f64; 3] = [0.25, 0.15, 0.35];

/// Wound that a hunter and a grazer deal, by teeth and hooves, whoever strikes them from within
/// their reach, and that reach in tiles.
pub const FIGHTS_BACK: [f64; 4] = [0.15, 0.05, 0.12, 0.08];
pub const KICK_REACH: f64 = 1.5;
