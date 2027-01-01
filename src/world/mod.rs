//! The island: land, water, weather, plants and animals.

use crate::columns::table;

pub mod animals;
pub mod blaze;
pub mod board;
pub mod climate;
pub mod council;
pub mod doors;
mod growth;
pub mod harvest;
pub mod heaps;
pub mod ground;
pub mod herds;
pub mod holds;
pub mod homes;
pub mod hunting;
pub mod jobs;
pub mod ladders;
pub mod levelling;
pub mod limits;
pub mod mines;
pub mod owners;
pub mod passage;
pub mod paths;
pub mod pits;
pub mod plants;
pub mod posts;
pub mod plots;
pub mod relief;
pub mod rivers;
pub mod signs;
pub mod soil;
pub mod squares;
pub mod stores;
pub mod sunlight;
pub mod terrain;
pub mod trees;
pub mod village;
pub mod water;
pub mod waterworks;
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
        plant_at: i32 = -1,
        /// Food that lies here: its look or -1, biomass, poison and bitterness.
        pile_look: i8 = -1,
        pile: f64 = 0.0,
        pile_toxin: f64 = 0.0,
        pile_bitter: f64 = 0.0,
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
        /// How loose people have worked the ground, from 0 to 1.
        tilled: f64 = 0.0,
        /// How bare feet have trodden the ground, from 0 to 1.
        worn: f64 = 0.0,
        /// Nutrients in the dung that lies here, in the measure of `rich`.
        dung: f64 = 0.0,
        /// The row of the weapons that lie here, or -1.
        arms: i32 = -1,
        /// Loads of wood, stone and ore that somebody put down here, and how far the topmost stone is cut or
        /// the ore smelted.
        heap_wood: f64 = 0.0,
        heap_stone: f64 = 0.0,
        heap_ore: f64 = 0.0,
        heap_earth: f64 = 0.0,
        heap_cut: f64 = 0.0,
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
        /// Whose they are, see `Whose::code`, and since when they have lain here.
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
        /// Biomass to be kept back for the winter for each of them.
        keep: f64 = 0.0,
        /// Biomass over time: brought by its people, taken as rations, paid for work, and stolen.
        brought: f64 = 0.0,
        shared: f64 = 0.0,
        paid: f64 = 0.0,
        robbed: f64 = 0.0,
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
        /// Work without an end is paid by the time, SHIFT ticks of it with the full wage; else each piece is.
        by_day: bool = false,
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
        failed: i32 = 0,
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
    /// Somebody fell, or jumped, from a tall step. `whom` is how high that was, in half levels.
    Fell,
    /// A ladder was set up.
    Laddered,
    /// Something was taken that grows on the land of others.
    Poached,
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
        heading: u8 = 1,
        /// How used to people it is, from 0 to 1.
        calm: f64 = 0.0,
        /// Ticks for which it still has milk.
        milk: i32 = 0,
        /// The middle of the range it keeps to.
        range_x: f64 = 0.0,
        range_y: f64 = 0.0,
        /// The tile with feed that draws it, or -1.
        lure: i32 = -1,
        /// Nutrients on their way through it.
        waste: f64 = 0.0,
    }
}
