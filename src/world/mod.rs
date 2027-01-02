//! The island: land, water, weather, plants and animals.

use crate::columns::table;
use crate::constants::{BOAT_KINDS, GOALS, LOTS, N_PLANNERS, NOBODY, ON_A_RACK, STAGE_KINDS};

pub mod alarms;
pub mod animals;
pub mod below;
pub mod blaze;
pub mod blight;
pub mod board;
pub mod boats;
pub mod bodies;
pub mod burial;
pub mod buckets;
pub mod circle;
pub mod climate;
pub mod calls;
pub mod chores;
pub mod center;
pub mod cores;
pub mod council;
pub mod currents;
pub mod covers;
pub mod ditches;
pub mod doors;
pub mod fish;
pub mod families;
pub mod floods;
mod growth;
pub mod harvest;
pub mod judge;
pub mod lore;
pub mod points;
pub mod sides;
pub mod haze;
pub mod hay;
pub mod heaps;
pub mod goods;
pub mod holes;
pub mod shoals;
pub mod resting;
pub mod vaults;
pub mod ground;
pub mod herds;
pub mod holds;
pub mod homes;
pub mod hunting;
pub mod ice;
pub mod jobs;
pub mod layout;
pub mod limits;
pub mod migrations;
pub mod muck;
pub mod ladders;
pub mod levelling;
mod lifts;
pub mod mines;
pub mod owners;
mod packs;
pub mod passage;
pub mod paths;
pub mod pens;
pub mod pits;
pub mod plan;
pub mod planners;
pub mod rise;
pub mod plants;
pub mod posts;
pub mod plots;
pub mod pots;
pub mod healers;
pub mod relief;
pub mod ring;
mod quakes;
pub mod salt;
pub mod rivers;
pub mod rounds;
pub mod shores;
pub mod signs;
pub mod slides;
pub mod soil;
pub mod squares;
pub mod stages;
pub mod stands;
pub mod stores;
pub mod sunlight;
pub mod drives;
pub mod teams;
pub mod terrain;
pub mod tides;
pub mod tracks;
pub mod trees;
pub mod upkeep;
pub mod village;
pub mod volcano;
pub mod water;
pub mod waterworks;
mod wary;
pub mod winds;
pub mod works;

table! {
    /// What changes on the ground, one row a tile. A tile is `y * width + x`.
    Tiles {
        /// Fresh water stands or runs here now.
        wet: bool = false,
        /// It is frozen over.
        ice: bool = false,
        moist: f64 = 0.0,
        rich: f64 = 0.0,
        grass: f64 = 0.0,
        /// Roots and acorns that boars dig for, and mice that snakes live on, from 0 to 1.
        roots: f64 = 0.0,
        mice: f64 = 0.0,
        plant_at: i32 = -1,
        /// Food that lies here: its look or -1, biomass, poison and bitterness.
        pile_look: i8 = -1,
        pile: f64 = 0.0,
        pile_toxin: f64 = 0.0,
        pile_bitter: f64 = 0.0,
        pile_foul: f64 = 0.0,
        /// The share of it that is dry grain.
        pile_dry: f64 = 0.0,
        /// Whose it is, see `Whose::code`.
        pile_whose: i32 = 0,
        /// Food buried here, who buried it, and until when the earth is loose enough to see.
        pit_look: i8 = -1,
        pit: f64 = 0.0,
        pit_toxin: f64 = 0.0,
        pit_bitter: f64 = 0.0,
        pit_by: i32 = -1,
        pit_loose: i32 = -1,
        /// The row of the home that stands here, or -1.
        home: i32 = -1,
        /// The row of the wall, door or tower that stands here, or -1.
        work: i32 = -1,
        /// The row of a planned building that stands here, or -1.
        site: i32 = -1,
        /// The tile that everything in the building here lies on, if it is another one, or -1.
        heart: i32 = -1,
        /// Ticks that a fire here still burns.
        fire: i32 = 0,
        /// How hard it burns here, from 0 to 1, with a fire that nobody tends.
        blaze: f64 = 0.0,
        /// How wet everything here is from water that was poured over it, from 0 to 1.
        doused: f64 = 0.0,
        /// How much wood stands here, from 0 to 1.
        trees: f64 = 0.0,
        /// How much of their life the trees here have behind them, from 0 to 1.
        old: f64 = 0.0,
        /// How much wood lies here from trees that fell by themselves, in the measure of `trees`.
        fallen: f64 = 0.0,
        /// The tick until which the stumps of trees that were cut here put out shoots.
        stumps: i32 = 0,
        /// How loose people have worked the ground, from 0 to 1.
        tilled: f64 = 0.0,
        /// How far the cover against winter over it is built, from 0 to 1: see covers.rs.
        shelter: f64 = 0.0,
        /// How bare feet have trodden the ground, from 0 to 1.
        worn: f64 = 0.0,
        /// How lately a plow has turned it, from 0 to 1: the weeds lie under.
        turned: f64 = 0.0,
        /// Nutrients in the dung that lies here, in the measure of `rich`.
        dung: f64 = 0.0,
        /// How strongly the air here smells of the dead, and how far they have fouled the ground, from 0 to 1.
        reek: f64 = 0.0,
        foul: f64 = 0.0,
        /// Somebody is buried here.
        grave: bool = false,
        /// This ground is set aside for the dead.
        rest: bool = false,
        /// Hay and straw that lie here, as the energy that an animal gets out of them.
        hay: f64 = 0.0,
        /// The row of the weapons that lie here, or -1.
        arms: i32 = -1,
        /// Loads of wood, stone and ore that somebody put down here, and how far the topmost stone is cut or
        /// the ore smelted.
        heap_wood: f64 = 0.0,
        heap_stone: f64 = 0.0,
        heap_ore: f64 = 0.0,
        heap_earth: f64 = 0.0,
        heap_cut: f64 = 0.0,
        /// Whose the loads are that lie here, see `Whose::code`: of whoever put down the last.
        heap_whose: i32 = 0,
        /// How sound the track for carts is that lies here, from 0 to 1. Just above 0 it is only marked out.
        rails: f64 = 0.0,
    }
}

table! {
    /// One row for every plant. An empty one has no biomass.
    Plants {
        tile: u32 = 0,
        /// The tile of its parent, or one of FIRST and SOWN.
        from: i32 = -1,
        look: u8 = 0,
        biomass: f64 = 0.0,
        /// Grain in its ears, on top of that. Nobody can eat it before it is ripe.
        grain: f64 = 0.0,
        /// How well it has been tended of late, from 0 to 1. A tended plant grows larger.
        care: f64 = 0.0,
        toxin: f64 = 0.0,
        bitter: f64 = 0.0,
    }
}

table! {
    /// One row for every home. One without strength is an empty row.
    Homes {
        tile: u32 = 0,
        /// 1 is a windbreak, 2 a hut, 3 a house.
        strength: f64 = 0.0,
        /// The uid of the owner, or -1, and the family it belongs to.
        owner: i32 = -1,
        family: i32 = -1,
        /// The people who live here together, see `Agents::house`.
        house: i32 = -1,
        /// The tick in which one of them was last seen here.
        kept: i32 = 0,
        /// The row of the village whose store it is, or -1.
        village: i32 = -1,
        since: i32 = 0,
        /// What the door still withstands: above what is sound for these walls it is barred.
        door: f64 = 0.0,
        /// Barrels, whole ones and what is done of the next.
        barrels: f64 = 0.0,
        /// Salt for the food that lies here, in pouches.
        salt: f64 = 0.0,
        /// A copper kettle on the hearth, from 1 when it is new down to 0 when there is none.
        kettle: f64 = 0.0,
        /// The same for a pot of clay; and doses of herbs that a healer left here.
        pot: f64 = 0.0,
        herbs: f64 = 0.0,
        /// Firewood by the wall, in loads.
        wood: f64 = 0.0,
        /// Loads of wood and of stone in the walls of a house, HOUSE_LOADS together when it is done.
        timber: f64 = 0.0,
        rock: f64 = 0.0,
        /// How much of a load from the trees beside it has been set in so far.
        cut: f64 = 0.0,
        /// The tick in which a step was finished: a windbreak, a hut, a load set in.
        done: i32 = -1000,
        /// The tick of the last blow on the door.
        struck: i32 = -1000,
        /// The tick until which it stands open, because somebody inside opened it.
        ajar: i32 = -1000,
        /// The squares it stands on: the one with the least x and y, how many along x and along y, and which
        /// way its door looks: 0 along y, 1 along x, 2 against y, 3 against x.
        corner: u32 = 0,
        wide: u8 = 1,
        deep: u8 = 1,
        way: u8 = 0,
        /// 0 for a home, or which of the core buildings it is, by its number in SIZES. See world/cores.rs.
        what: u8 = 0,
        /// It has been finished, and has not fallen in since.
        sound: bool = false,
        /// Ticks that a charcoal pit still smolders. What lies in the buildings is goods like any other, see world/goods.rs.
        smolders: i32 = 0,
        /// How many mice there are in a granary, from 0 to 1, and the tick in which somebody was last in there.
        mice: f64 = 0.0,
        seen: i32 = 0,
        /// How sound the drum is that hangs there, from 0 for none to 1, or below 0 how much of a log is hollowed out.
        drum: f64 = 0.0,
        /// The tick until which nobody here looks for room for a pen again.
        no_pen: i32 = 0,
    }
}

table! {
    /// Weapons that lie on the ground, one row for a tile. One with nothing in it is empty.
    Arms {
        tile: u32 = 0,
        spear: f64 = 0.0,
        bow: f64 = 0.0,
        shield: f64 = 0.0,
        arrows: f64 = 0.0,
        /// How sound a horn is that lies here too.
        horn: f64 = 0.0,
        /// Whose they are, see `Whose::code`, and since when they have lain here.
        whose: i32 = 0,
        since: i32 = 0,
    }
}

table! {
    /// Buckets that stand about. One that isn't sound at all is an empty row.
    Buckets {
        tile: u32 = 0,
        sound: f64 = 0.0,
        /// How much water is in it, 1 for a full one of a sound make.
        water: f64 = 0.0,
        /// Whose it is, see `Whose::code`, and since when it stands here.
        whose: i32 = 0,
        since: i32 = 0,
    }
}

table! {
    /// One row for every tile that people have raised. One without loads is an empty row.
    Works {
        tile: u32 = 0,
        /// Loads of each. A blow or a fire can leave a part of one, which stands as high as before.
        wood: f64 = 0.0,
        stone: f64 = 0.0,
        /// It has a doorway, and how much of the door is left: 0 for none, 1 for a sound one.
        gate: bool = false,
        /// Split rails, that last as long as a whole load would.
        rails: bool = false,
        door: f64 = 0.0,
        /// Who raised it: a uid, the family, and the tile of their home or -1. Whoever is of that
        /// family or lives in that home knows how its latch opens.
        owner: i32 = -1,
        family: i32 = -1,
        household: i32 = -1,
        /// The family that raised it, see `Agents::house`, and the row of the village that had it raised, or -1.
        house: i32 = -1,
        village: i32 = -1,
        /// The tick of the last blow on it.
        struck: i32 = -1000,
        since: i32 = 0,
    }
}

table! {
    /// Planned buildings that somebody who watches has put on the island, to see how they look there. Nobody
    /// uses them yet. One without squares is an empty row.
    Sites {
        what: u8 = 0,
        corner: u32 = 0,
        wide: u8 = 0,
        deep: u8 = 0,
        way: u8 = 0,
    }
}

table! {
    /// One row for every village that has a store. One without a number is an empty row.
    Villages {
        number: i32 = -1,
        /// The tile of its store, who gave that, and when.
        tile: u32 = 0,
        by: i32 = -1,
        since: i32 = 0,
        /// The uid of the planner, whom its people trust the most: this one says what work the store pays for.
        planner: i32 = -1,
        /// Biomass that it owes for work that is done or under way.
        debts: f64 = 0.0,
        /// How many live there, and how many of those are grown up.
        people: i32 = 0,
        grown: i32 = 0,
        /// The rows of its core buildings among the homes, in the order of CORES, or -1.
        core: [i32; 5] = [-1; 5],
        /// The uids of those who help the planner to run the village, or -1.
        deputies: [i32; crate::constants::DEPUTIES] = [-1; crate::constants::DEPUTIES],
        /// Biomass to be kept back for the winter for each of them.
        keep: f64 = 0.0,
        /// Biomass over time: brought by its people, taken as rations, paid for work, and stolen.
        brought: f64 = 0.0,
        shared: f64 = 0.0,
        paid: f64 = 0.0,
        robbed: f64 = 0.0,
        /// The tick in which its planner last heard that something was done: see world/calls.rs.
        told: i32 = -1000,
        /// How sound the spears are that lean in its store beside the one at hand, or 0.
        rack: [f64; ON_A_RACK] = [0.0; ON_A_RACK],
        /// When somebody was last struck or chased off on the way to a mine.
        beset: i32 = i32::MIN / 2,
        /// Food that it hands out in a day, as of late.
        feeds: f64 = 0.0,
        /// The ways of constants/planners.rs that are open to it, a bit for each; how many it chose itself; which one it is at now,
        /// or -1, and since when.
        ways: i64 = 0,
        /// Those that came to nothing, and how often the work of the present one had been done when it began.
        in_vain: i64 = 0,
        plan_had: f32 = 0.0,
        /// Dung that its people have brought to beds, and buckets of water.
        dunged: f32 = 0.0,
        watered: f32 = 0.0,
        /// How many of its people were hungry when it made that choice, and since when it is done with it.
        hungry_then: f32 = 0.0,
        plan_ended: i32 = -100000,
        chose: i32 = 0,
        plan: i32 = -1,
        plan_since: i32 = 0,
        /// Of its knowledge that much is used up. Which step it saves for, or -1, and why, like `why`.
        spent: f64 = 0.0,
        saves_for: i32 = -1,
        saves_why: [i32; 3] = [-1; 3],
        /// Its clan, as the first center that it chose made it (see `makes` in OPENINGS), or -1 as long as it is a camp.
        clan: i32 = -1,
        /// The most steps that it can have by now. It never falls.
        places: i32 = 0,
        /// Its stage, a row of constants/rise.rs.
        stage: i32 = 0,
        /// What its people know how to do, and how often each kind of work was done there.
        lore: f64 = 0.0,
        learnt: [f32; GOALS] = [0.0; GOALS],
        /// The uids of its planners, in the order of PLANNERS, or -1; and since when the first of them is that.
        seats: [i32; N_PLANNERS] = [-1; N_PLANNERS],
        sits_since: i32 = -1,
        /// Whom the head teaches what it knows.
        heir: i32 = -1,
        /// Of the work of each side, lately: how many stretches of it ended, and how many of these with a piece that was done.
        side_ended: [f32; N_PLANNERS] = [0.0; N_PLANNERS],
        side_done: [f32; N_PLANNERS] = [0.0; N_PLANNERS],
        /// What the last choice came from: the trouble, and then what made the difference, see world/judge.rs.
        why: [i32; 3] = [-1; 3],
        /// How many of each kind of STAGE_KINDS it has, fields in beds, and how many it may have by what it has unlocked.
        has: [i32; STAGE_KINDS] = [0; STAGE_KINDS],
        may_have: [i32; STAGE_KINDS] = [0; STAGE_KINDS],
        /// What it lacks for the next stage: grown people, rooms, rooms of stone and upgrades.
        lacks: [i32; crate::constants::N_ASKS] = [0; crate::constants::N_ASKS],
    }
}

table! {
    /// Work that a village offers and pays for out of its store. One without a number is an empty row.
    Jobs {
        number: i32 = -1,
        /// The row of the village, and the uid of whoever offered it.
        village: i32 = -1,
        by: i32 = -1,
        /// What there is to do (see constants/goals.rs), on which tile, and for whom: a uid, or -1 for all.
        goal: u8 = 0,
        tile: u32 = 0,
        person: i32 = -1,
        /// For CARRY: what, as a number of `Good`, and from where, see `Spot::code`.
        good: u8 = 1,
        from: i32 = -1,
        /// It is not paid with food but in turns: whoever does it is served the sooner.
        turns: bool = false,
        /// What it is for: the row in OPENINGS that somebody was called for, or -1 for everyday work.
        way: i8 = -1,
        /// It is for a maintainer: see world/upkeep.rs.
        upkeep: bool = false,
        /// The skill of the best in the village whose trade it is, or -1: see `World::is_asked`.
        skill: f64 = 0.0,
        /// Work without an end is paid by the time, SHIFT ticks of it with the full wage; else each piece is.
        by_day: bool = false,
        /// The way of the village that it is a step of, or -1, and how much the village needs it, from 0 to 1: see world/calls.rs.
        step: i32 = -1,
        press: f32 = 0.0,
        /// The ore that is meant, for work in a mine: see `agents.seam`.
        seam: i32 = -1,
        /// The most that is paid for a piece or a shift, and what is offered now: more the longer nobody comes.
        pay: f64 = 0.0,
        offers: f64 = 0.0,
        /// Pieces left to do, or how many are wanted at a time; how many are at it; and pieces, or shifts, done.
        parts: i32 = 0,
        taken: i32 = 0,
        done: f64 = 0.0,
        /// Biomass earned with it so far, since when it is offered, and how often in a row somebody gave it up.
        spent: f64 = 0.0,
        since: i32 = 0,
        /// When it was first offered, and whether it is to make a house of a hut that stands.
        begun: i32 = 0,
        larger: bool = false,
        failed: i32 = 0,
    }
}

table! {
    /// One row for every boat, also for one that is still on the stocks. One without a number is an empty row.
    Boats {
        number: i32 = -1,
        x: f64 = 0.0,
        y: f64 = 0.0,
        /// Which way its bow looks, one tile long.
        bow_x: f64 = 1.0,
        bow_y: f64 = 0.0,
        /// How many it has of each part of BOAT_PARTS, which one is being made or -1, and how far that is, from 0 to 1.
        parts: [f64; BOAT_KINDS] = [0.0; BOAT_KINDS],
        makes: i32 = -1,
        begun: f64 = 0.0,
        /// How sound it is, from 0 to 1, and how full of water.
        sound: f64 = 1.0,
        water: f64 = 0.0,
        /// It lies tied up, or on the stocks.
        tied: bool = true,
        /// Whose it is, see `Whose::code`, and the tick in which one of them last used it.
        whose: i32 = 0,
        kept: i32 = 0,
        /// The water that it goes to, or -1; the row of whoever steers, or -1; how many are aboard, and how many
        /// of them row now, together with what strength.
        to: i32 = -1,
        helm: i32 = -1,
        crew: i32 = 0,
        rowers: i32 = 0,
        pull: f64 = 0.0,
        /// How much of its speed the sails give, and that speed, tiles a tick.
        sail: f64 = 0.0,
        speed: f64 = 0.0,
        /// Since when somebody has waited for others to come aboard, or -1.
        waits: i32 = -1,
        /// Loads of each, and food as in the hands.
        wood: f64 = 0.0,
        stone: f64 = 0.0,
        ore: f64 = 0.0,
        look: i8 = -1,
        food: f64 = 0.0,
        toxin: f64 = 0.0,
        bitter: f64 = 0.0,
        dry: f64 = 0.0,
        barrels: f64 = 0.0,
        /// How much of that food salt has been rubbed into; and whole fish that nobody has cut up yet.
        cured: f64 = 0.0,
        whole: f64 = 0.0,
        /// Rods, worn ones as less, bait, and pouches of salt: see LOTS. How far the next rod is, how many are out now and were in the tick before.
        lots: [f64; LOTS] = [0.0; LOTS],
        rod_done: f64 = 0.0,
        lines: i32 = 0,
        lines_were: i32 = 0,
        /// What was landed last, a row of FISH_KINDS or -1, and in which tick.
        landed: i32 = -1,
        landed_at: i32 = -1000,
        /// How much people have missed more of each part on their trips.
        missed: [f64; BOAT_KINDS] = [0.0; BOAT_KINDS],
    }
}

/// Something that happened between people, for the record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub kind: Kind,
    /// Who did it, and to whom: uids, or -1.
    pub who: i32,
    pub whom: i32,
    pub tile: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Kind {
    Built,
    Ruined,
    Inherited,
    /// A home changed families.
    Taken,
    /// Someone took from a store that is not theirs.
    Stole,
    Struck,
    /// A blow that won food.
    Robbed,
    /// Strangers broke into a home.
    Raided,
    DrivenOut,
    Gave,
    /// Someone brought down an animal.
    Hunted,
    /// The door of a home gave way.
    BrokenIn,
    /// A door was barred from inside.
    Barred,
    /// An arrow fell to the ground, or hit someone. `whom` is -2 less the row of an animal.
    Missed,
    Pierced,
    /// A shield stopped a blow or an arrow.
    Blocked,
    /// A load was put on a wall, and a wall is gone: taken down by whoever knows how it is tied,
    /// broken, or worn out (then nobody did it).
    Raised,
    Razed,
    /// A door in a wall gave way.
    Breached,
    /// Fire took hold of a tile.
    Ablaze,
    /// Somebody slipped into the home of others while its door was open, and somebody came to live in the home of
    /// others by sleeping there.
    LetIn,
    MovedIn,
    /// Someone buried food, or dug some up that the other had buried.
    Buried,
    DugUp,
    /// Someone took food out of the hands of a sleeper, or worked softly at the door of others.
    Lifted,
    Sneaked,
    /// Somebody made iron out of a load of ore.
    Forged,
    /// A load of earth was dug out of the ground, or heaped up; a pillar was set.
    Dug,
    Heaped,
    Propped,
    /// Somebody took what belongs to others from where it lay.
    Pilfered,
    /// A family gave its hut to the village as a store.
    Dedicated,
    /// Work was offered, and a piece of it was done and is paid for.
    Offered,
    Earned,
    /// A post was put up that says whose land it is, or one of others was taken down.
    Posted,
    Unposted,
    /// A boat was launched, or got another part; one went down.
    Launched,
    Refitted,
    Sank,
    /// Somebody fell, or jumped, from a tall step. `whom` is how high that was, in half levels.
    Fell,
    /// A ladder was set up.
    Laddered,
    /// Something was taken that grows on the land of others.
    Poached,
    /// Water was poured out over a tile, or into a bucket there; a bucket went from hand to hand; and one was set down.
    Poured,
    HandedOn,
    SetDown,
    /// Somebody cut a block out of the ground (`whom` is what it was made of), brought ore home, a roof came down, and
    /// water broke in.
    Delved,
    Hauled,
    CavedIn,
    Flooded,
    /// Somebody became the helper of a master, had learnt all there was to learn, or parted with them before that.
    Bound,
    Learnt,
    Parted,
    /// Somebody died here; an animal's body was opened and somebody laid into it; a body was buried, plainly or
    /// within an animal; and somebody fell ill, whom: where that came from (see FROM_WILD and on).
    Died,
    Wrapped,
    Interred,
    LaidToRest,
    FellIll,
    /// Ground was set aside for the dead, or a room below: `whom` is its block, or -1.
    SetAside,
    /// The earth shook: `who` is how much, in parts of a hundred, and `whom` how many walls of stone cracked. A slope
    /// slid over `whom` tiles. The volcano broke out.
    Shook,
    Slid,
    Erupted,
    /// A core building was finished, and a charge of charcoal.
    CoreBuilt,
    Charred,
    /// A deer left a horn.
    HornFound,
    /// Somebody sounded the alarm. `whom` is -1, or whoever it was about.
    Alarm,
    /// Somebody brought an animal to where it is to stay. `whom` is -2 less its row.
    Herded,
    /// Somebody slaughtered an animal of the family's own.
    Slaughtered,
    /// One of the cattle has learnt to pull. `whom` is its family.
    BrokeIn,
    /// Several people drove cattle into a pen. `who` called them, `whom` is the family of the pen.
    Driven,
    /// An animal turned on somebody and struck: `who` is -2 less its row, `whom` a person, or -2 less the row of another animal.
    Charged,
    /// Somebody plans for a village now: `whom` is which side, see PLANNERS. Its head chose what to open next, and that came to
    /// something or to nothing: `whom` is which of OPENINGS. And somebody was called for the work of one.
    Seated,
    Chose,
    PlanDone,
    PlanFailed,
    Called,
    /// A healer has treated somebody, `whom`. Somebody has baked pots, for `whom` homes.
    Treated,
    Potted,
    /// A planner lost its seat, since too little was done on its side: who, and which side.
    Replaced,
    /// A village moved on to its next stage: `who` runs it, and `whom` is its stage now.
    MovedOn,
}

table! {
    /// The dead: one row for every body that lies somewhere, is carried or is in the ground. One that is NOBODY
    /// is an empty row.
    Bodies {
        /// HUNTER, GRAZER, A_PERSON or NOBODY.
        what: u8 = NOBODY,
        tile: u32 = 0,
        /// Where on the tile, for the eye.
        x: f64 = 0.0,
        y: f64 = 0.0,
        uid: i32 = -1,
        house: i32 = -1,
        /// Next to a grown one.
        size: f64 = 0.0,
        /// It died of an illness.
        ill: bool = false,
        /// How far it has rotted, from 0 to 1 for bare bones, and on to 2 when those are gone.
        rot: f64 = 0.0,
        /// The kind of animal that it was laid into, or NOBODY.
        within: u8 = NOBODY,
        /// How far that work has come, and how deep the grave is, from 0 to 1.
        wrapped: f64 = 0.0,
        grave: f64 = 0.0,
        /// It is in the ground.
        buried: bool = false,
        /// How much a plain grave still gives off, from 1 to 0.
        seeps: f64 = 0.0,
        /// The block of the room below ground that it was laid into, or -1.
        below: i32 = -1,
        /// The row of whoever carries it, or -1.
        by: i32 = -1,
        since: i32 = 0,
    }
}

table! {
    /// One row for every animal. One with no food left is dead.
    Animals {
        x: f64 = 0.0,
        y: f64 = 0.0,
        kind: u8 = 0,
        uid: i32 = -1,
        /// Its mother: her uid and her row, or -1 for the first animals.
        mother: i32 = -1,
        mother_row: i32 = -1,
        age: i32 = 0,
        food: f64 = 0.0,
        hurt: f64 = 0.0,
        /// Next to an average animal of its kind; both are inherited.
        speed: f64 = 1.0,
        sight: f64 = 1.0,
        mode: u8 = 0,
        clock: i32 = 0,
        /// Ticks until it can bite again.
        pause: i32 = 0,
        /// Whom it runs after or from: a forager's row, or -2 - the row of an animal.
        prey: i32 = -1,
        /// The way that it runs when it charges, in radians, or 9.
        line: f64 = 9.0,
        heading: u8 = 1,
        /// How used to people it is, from 0 to 1.
        calm: f64 = 0.0,
        /// The tick in which it last bore young, where that matters.
        bore: i32 = i32::MIN / 2,
        /// Ticks for which it still has milk.
        milk: i32 = 0,
        /// The middle of the range it keeps to.
        range_x: f64 = 0.0,
        range_y: f64 = 0.0,
        /// Who has it on a rope, by uid and row, or -1; and the family that keeps it, see `Agents::house`, or -1.
        led: i32 = -1,
        led_row: i32 = -1,
        owner: i32 = -1,
        /// Is it in its hole, where nobody sees it? Only snakes ever are.
        hid: bool = false,
        /// The tile with feed that draws it, or -1.
        lure: i32 = -1,
        /// Which trail it follows with its herd, or -1, and the tile of it that it has come to.
        drove: i8 = -1,
        mile: u16 = 0,
        /// How well it knows the work, how tired it is of it, from 0 to 1, and what it is about: see world/teams.rs.
        taught: f64 = 0.0,
        spent: f64 = 0.0,
        errand: u8 = 0,
        /// The plan by which people drive it, a row of `plans`, or -1.
        pressed: i32 = -1,
        /// Nutrients on their way through it.
        waste: f64 = 0.0,
        /// Ticks for which it is still ill, and for which it cannot fall ill again.
        sick: i32 = 0,
        immune: i32 = 0,
    }
}

table! {
    /// What the families have whose cattle work for them. The cattle themselves are in `animals`, by their owner.
    Teams {
        /// The family, or -1 for an empty row.
        house: i32 = -1,
        /// How sound the plow and the sledge are, from 0 for none to 1.
        plow: f64 = 0.0,
        sledge: f64 = 0.0,
        /// Seed, with what it is.
        seed: f64 = 0.0,
        seed_look: i8 = -1,
        seed_toxin: f64 = 0.0,
        seed_bitter: f64 = 0.0,
        /// Dung that is on the way to the fields.
        muck: f64 = 0.0,
        /// Who works with the team now, or -1, and the tile that they work at.
        used_by: i32 = -1,
        field: i32 = -1,
        /// What is on the sledge, and for which family.
        load: f64 = 0.0,
        load_look: i8 = -1,
        load_toxin: f64 = 0.0,
        load_bitter: f64 = 0.0,
        load_foul: f64 = 0.0,
        load_dry: f64 = 0.0,
        load_for: i32 = -1,
        /// The store that it is for, by its tile, or -1 for the home of that family.
        load_to: i32 = -1,
        /// Until when the team waits where somebody let go of it, before it goes home.
        waits: i32 = -1,
        /// Tick by which the plow has to be in the ground again, or whoever leads the team gives up this line.
        by: i32 = -1,
        /// Tick in which its plow was last in the ground.
        cuts: i32 = -9,
        /// Tiles plowed, food brought home and days lent so far, for whoever counts.
        plowed: f64 = 0.0,
        hauled: f64 = 0.0,
        lent: f64 = 0.0,
    }
}
