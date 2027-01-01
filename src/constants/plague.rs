//! The dead, and what comes of them: how bodies rot, how far and how strongly they make others ill, and what a
//! grave does to the ground. This is the one table for all of it. Everything here is [chosen], to be watched in
//! days where it takes weeks or months.

/// What a body was. The first two are the kinds of animals.
pub const A_PERSON: u8 = 4;
pub const NOBODY: u8 = 255;

/// Ticks until a body is bare bones, in full warmth: of a hunter, a grazer and a person. Wild things are
/// gnawed at from the first hour.
pub const ROTS_IN: [f64; 5] = [1400.0, 1400.0, 1400.0, 600.0, 2400.0];
/// The share of that pace that is left in the frost.
pub const FROZEN_ROT: f64 = 0.2;
/// Ticks for which bones still lie about.
pub const BONES_LAST: f64 = 2400.0;
/// The stages, by how far a body has rotted: fresh, swollen, rotting, bones.
pub const STAGES: [f64; 4] = [0.0, 0.12, 0.35, 1.0];
/// It gives nothing off while it is fresh, most from here to there, and less and less until it is bones.
pub const REEKS_FROM: f64 = 0.12;
pub const REEKS_MOST: [f64; 2] = [0.3, 0.7];
/// Somebody who died of an illness gives off that much from the start.
pub const DIED_SICK: f64 = 0.25;

/// Tiles from a body at which nothing of it is left in the air, and how strongly each kind fouls it, next to a
/// grown person.
pub const REEK_REACH: f64 = 4.0;
pub const REEK_OF: [f64; 5] = [0.05, 0.05, 0.05, 0.01, 1.0];
/// What an animal's body around it keeps in.
pub const WRAPPED: f64 = 0.4;
/// Ticks between two looks at how far the smell goes.
pub const REEK_EVERY: i32 = 4;

/// Odds a tick of falling ill, for no resistance: beside a body at its worst. Half
/// that smell does a quarter of it, so a fresh body that is soon seen to harms hardly anybody,
pub const REEK_INFECTS: f64 = 0.015;
/// on fouled ground for whoever has been there long,
pub const GROUND_INFECTS: f64 = 0.012;
/// and for a unit of biomass that grew on it, or came from a sick animal. Cooking takes most of that away.
pub const FOOD_INFECTS: f64 = 0.6;
pub const COOKED_CLEAN: f64 = 0.9;
/// Ticks on wholly fouled ground after which it has got into a body as far as it can, and off it until that is
/// gone. Whoever only crosses it has nothing to fear.
pub const STEEPS_IN: f64 = 150.0;
pub const DRAINS_IN: f64 = 600.0;
/// Of a tick, for a grazer that eats what grows there.
pub const GRASS_INFECTS: f64 = 0.004;

/// How much worse the illness of the dead is than the one that people have always passed on, and how easily it
/// goes from one who has it to the next, beside that one. It comes from bodies and foul ground and runs in short
/// chains: if it went round like the other, one body would do as much as twenty, and burying would be of no use.
pub const DEAD_FEVER: f64 = 1.5;
pub const DEAD_PASSES: f64 = 0.03;
/// Between people and animals it takes less easily.
pub const ACROSS_KINDS: f64 = 0.3;

/// A grave: ticks for which a plain one gives off into the ground, squares that it reaches, what each further
/// square gets of it, and how much an animal's body gives off next to a person's.
pub const SEEPS_FOR: f64 = 4800.0;
pub const SEEP_REACH: i32 = 3;
pub const SEEPS: [f64; 4] = [1.0, 0.8, 0.5, 0.2];
pub const SEEPS_OF: [f64; 5] = [0.5, 0.5, 0.5, 0.1, 1.0];
/// Ticks in which the ground takes up what comes, and in which two thirds of it are gone again.
pub const SEEPS_IN: f64 = 300.0;
pub const GROUND_HEALS: f64 = 2400.0;
/// From here on nothing can be sown and no seed comes up, and what somebody tends dies back.
pub const BARREN: f64 = 0.25;
pub const BLIGHTS: f64 = 0.004;
/// What a body gives the soil when it has rotted, as richness, unless it is in a plain grave.
pub const FEEDS: f64 = 0.3;

/// Ticks of work for bare hands and for a perfect tool: to dig a grave for a grown body and to close it, and to
/// open an animal and lay somebody into it.
pub const GRAVE_WORK: [f64; 2] = [10.0, 4.0];
pub const WRAP_WORK: [f64; 2] = [8.0, 3.0];
/// An animal's body has to be so large next to whoever goes into it, and no further rotten than this.
pub const ROOM_WITHIN: f64 = 0.55;
pub const TOO_FAR_GONE: f64 = 0.6;
/// Tiles from which one brings the two together, and that a body is carried away from any home.
pub const BEASTS_SEEN: f64 = 14.0;
pub const OUT_OF_THE_WAY: f64 = 7.0;
pub const CARRIED_OFF: i32 = 16;
/// Whoever sees to the dead hurries, by so much of their pace, and takes a body on a sled, where it weighs so much for a
/// grown one.
pub const HURRIES: f64 = 0.5;
pub const BIER_WEIGHS: f64 = 0.1;

/// The same illness in animals: ticks, odds in all of dying of it for a hunter and a grazer, their pace, ticks of being safe from it, odds a
/// tick for two that touch, and tiles for that.
pub const BEAST_SICK_FOR: i32 = 260;
pub const BEAST_DIES: [f64; 4] = [0.1, 0.25, 0.25, 0.0];
pub const BEAST_DRAGS: f64 = 0.65;
pub const BEAST_IMMUNE_FOR: i32 = 4000;
pub const BEAST_INFECTION: f64 = 0.004;
pub const BEAST_REACH: f64 = 1.5;
/// How easily it takes hold of a hunter and of a grazer. What lives on flesh is proof against most of it, or the
/// few hunters that an island feeds would all be gone in a few years.
pub const BEAST_YIELDS: [f64; 4] = [0.1, 1.0, 1.0, 0.0];
/// A body beside them does that much to animals next to people, who touch what they find.
pub const BEAST_SHUNS: f64 = 0.2;
/// Ticks between two looks at who infects whom among them.
pub const BEASTS_EVERY: i32 = 4;

/// What a watcher can have a whole island do with its dead, to compare: as each of them chooses, nothing at all,
/// a plain grave, or a grave in an animal's body, and where there is none, away from the homes.
pub const AS_THEY_CHOOSE: u8 = 0;
pub const LEFT_LYING: u8 = 1;
pub const PLAIN_GRAVES: u8 = 2;
pub const IN_BEASTS: u8 = 3;
/// Ticks between two looks at who is to do it, tiles from which they come, and tiles around people in which a
/// body matters.
pub const CUSTOM_EVERY: i32 = 10;
pub const CALLED_FROM: f64 = 10.0;
pub const MATTERS_WITHIN: f64 = 6.0;
/// How full of energy somebody has to be to be called, and how far a body has rotted when people are called from whatever
/// can wait, and not only from what hardly matters.
pub const FED_FOR_IT: f64 = 0.5;
pub const SOON_SMELLS: f64 = 0.06;

/// Where somebody caught it.
pub const FROM_NOWHERE: u8 = 0;
pub const FROM_WILD: u8 = 1;
pub const FROM_PEOPLE: u8 = 2;
pub const FROM_BEASTS: u8 = 3;
pub const FROM_BODIES: u8 = 4;
pub const FROM_GROUND: u8 = 5;
pub const FROM_FOOD: u8 = 6;
pub const SOURCES: usize = 7;
/// The ground that people set aside for their dead: a quarter between the lanes of a village, squares along x and along y with
/// the lane beside it. So many squares of it have to be fit for a grave.
pub const QUARTER: [i32; 2] = [7, 5];
pub const ROOM_FOR_DEAD: usize = 12;
/// Tiles from which a body is brought there, and by which its middle has to be away from any door. Farther off they are
/// buried where they fell.
pub const BROUGHT_FROM: f64 = 16.0;
pub const FROM_DOORS: f64 = 7.0;
/// So many homes within so many tiles have ground of their own.
pub const HOMES_WITH_GROUND: usize = 4;
pub const OF_ONE_PLACE: f64 = 10.0;
/// Dug before, it takes that much of the work.
pub const SOFT_THERE: f64 = 0.5;
/// How many a room below takes, one above the other in the walls, and the ticks it takes to close such a place with stones.
pub const VAULT_HOLDS: usize = 6;
pub const VAULT_WORK: f64 = 4.0;
/// Ticks that a bearer takes for a tile, to weigh one way against another, and ticks of way below from which on they bring
/// a torch.
pub const A_STEP: f64 = 5.0;
pub const DARK_WAY: u32 = 25;
/// No room further in than so many ticks is used. And shares of energy and of water below which whoever was sent down turns
/// back.
pub const DEEPEST_REST: u32 = 60;
/// Whoever is more tired than this stays above, or would fall asleep down there.
pub const TOO_TIRED_FOR_IT: f64 = 0.6;
pub const TURNS_BACK: [f64; 2] = [0.25, 0.25];
/// In `agents.goal_had`, for whoever buries somebody: from here on it is the block of a room, and otherwise a tile.
pub const BELOW_FROM: f64 = 1e9;
