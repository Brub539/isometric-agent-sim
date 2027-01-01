//! Goods: whatever people win, make, carry and use up. To add one, add a row here and its name to `Good`.
//! Where they are: world/goods.rs.

/// One unit is a load of what goes on the shoulder, a unit of biomass of food, and a pouchful of what is small.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Good {
    Food,
    Wood,
    Stone,
    Ore,
    Earth,
    Salt,
    Bait,
    Rod,
    Coal,
    Copper,
    Gold,
    Barrel,
    Clay,
    Flint,
    /// Rich ore from deep down, as `Ore` is what one finds in the grass.
    Iron,
    Gems,
    /// What a smithy makes: iron blades for tools, and iron points for arrows.
    Blade,
    Point,
    /// Weapons that lie about, one bundle each. They are kept as `Arms`.
    Gear,
}

/// How a body carries something.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Carried {
    /// On the shoulder, one load at a time.
    Shoulder,
    /// In both arms, as much as they hold.
    Arms,
    /// In a pouch at the belt, which leaves the hands free.
    Pouch,
}

pub struct GoodKind {
    pub name: &'static str,
    pub carried: Carried,
    /// The room that a unit takes, in loads.
    pub room: f64,
    /// The share that rots in a tick where it lies in the open.
    pub rots: f64,
    /// How much of it one barrel holds, or 0 for what gains nothing by one.
    pub a_barrel: f64,
    /// The most that lies in one heap in the open.
    pub heap: f64,
}

/// The one table of goods, in the order of `Good` [chosen].
#[rustfmt::skip]
pub const GOODS: [GoodKind; 19] = [
    GoodKind { name: "food",   carried: Carried::Arms,     room: 1.0 / 3.0, rots: 0.0,            a_barrel: 3.0, heap: f64::MAX },
    GoodKind { name: "wood",   carried: Carried::Shoulder, room: 1.0,       rots: 1.0 / 20_000.0, a_barrel: 0.0, heap: 8.0 },
    GoodKind { name: "stone",  carried: Carried::Shoulder, room: 1.0,       rots: 0.0,            a_barrel: 0.0, heap: 8.0 },
    GoodKind { name: "ore",    carried: Carried::Shoulder, room: 1.0,       rots: 0.0,            a_barrel: 0.0, heap: 8.0 },
    GoodKind { name: "earth",  carried: Carried::Shoulder, room: 1.0,       rots: 0.0,            a_barrel: 0.0, heap: 8.0 },
    // Rain takes what somebody carries of salt and bait in an hour or two, and a great heap of salt in six days.
    GoodKind { name: "salt",   carried: Carried::Pouch,    room: 0.1,       rots: 1.0 / 5_000.0,  a_barrel: 8.0, heap: 40.0 },
    GoodKind { name: "bait",   carried: Carried::Pouch,    room: 0.1,       rots: 1.0 / 600.0,    a_barrel: 8.0, heap: 8.0 },
    GoodKind { name: "rod",    carried: Carried::Shoulder, room: 0.2,       rots: 1.0 / 20_000.0, a_barrel: 6.0, heap: 8.0 },
    GoodKind { name: "coal",   carried: Carried::Shoulder, room: 1.0,       rots: 0.0,            a_barrel: 0.0, heap: 8.0 },
    GoodKind { name: "copper", carried: Carried::Shoulder, room: 1.0,       rots: 0.0,            a_barrel: 0.0, heap: 8.0 },
    GoodKind { name: "gold",   carried: Carried::Pouch,    room: 0.1,       rots: 0.0,            a_barrel: 0.0, heap: 40.0 },
    GoodKind { name: "barrel", carried: Carried::Shoulder, room: 0.5,       rots: 1.0 / 20_000.0, a_barrel: 0.0, heap: 4.0 },
    GoodKind { name: "clay",   carried: Carried::Shoulder, room: 1.0,       rots: 0.0,            a_barrel: 0.0, heap: 8.0 },
    GoodKind { name: "flint",  carried: Carried::Shoulder, room: 1.0,       rots: 0.0,            a_barrel: 0.0, heap: 8.0 },
    GoodKind { name: "iron",   carried: Carried::Shoulder, room: 1.0,       rots: 0.0,            a_barrel: 0.0, heap: 8.0 },
    GoodKind { name: "gems",   carried: Carried::Pouch,    room: 0.1,       rots: 0.0,            a_barrel: 0.0, heap: 40.0 },
    GoodKind { name: "blade",  carried: Carried::Pouch,    room: 0.1,       rots: 1.0 / 20_000.0, a_barrel: 0.0, heap: 8.0 },
    GoodKind { name: "point",  carried: Carried::Pouch,    room: 0.01,      rots: 1.0 / 20_000.0, a_barrel: 0.0, heap: 72.0 },
    GoodKind { name: "gear",   carried: Carried::Shoulder, room: 0.3,       rots: 0.0,            a_barrel: 0.0, heap: 1.0 },
];

impl Good {
    pub const ALL: [Good; 19] = {
        use Good::*;
        [Food, Wood, Stone, Ore, Earth, Salt, Bait, Rod, Coal, Copper, Gold, Barrel, Clay, Flint, Iron, Gems, Blade, Point, Gear]
    };

    pub fn info(self) -> &'static GoodKind {
        &GOODS[self as usize]
    }

    /// Can one win it out of the land, by the farmer's, the woodsman's or the miner's work?
    pub fn grows(self) -> bool {
        matches!(self, Good::Food | Good::Wood | Good::Stone | Good::Ore)
    }

    pub fn from(n: u8) -> Good {
        Good::ALL[n as usize]
    }
}

/// Firewood that is enough for a home that people live in, loads; and salt for each unit of food that lies there.
pub const WOOD_AT_HOME: f64 = 5.0;
pub const SALT_FOR_FOOD: f64 = 0.1;
/// A place that lacks less than this lacks nothing, and what is less than this is not worth a walk.
pub const WORTH_CARRYING: f64 = 0.25;
