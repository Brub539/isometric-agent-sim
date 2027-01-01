//! Buckets that stand about, water poured where one wants it, and answering a fire. `[chosen]` throughout.

/// Tiles from which one reaches a bucket that stands there: also one by the wall of a home, from outside.
pub const BUCKET_REACH: f64 = 1.9;
/// Tiles that water flies when one throws it out of a bucket, and at which one hands a bucket to somebody.
pub const THROWS: f64 = 2.0;
pub const HANDS_ON: f64 = 1.8;
/// Water in a bucket, of a full one, below which it isn't worth carrying to a fire, or drinking from.
pub const A_SPLASH: f64 = 0.3;
/// Buckets that people keep by one home, and most that stand on one tile.
pub const BY_A_HOME: usize = 4;
pub const ON_A_TILE: usize = 6;
/// Share of a full bucket that dries up in the open in a tick, that rain brings in one, and what a tick wears off a
/// bucket that stands there.
pub const BUCKET_DRIES: f64 = 1.0 / 4000.0;
pub const RAIN_FILLS: f64 = 1.0 / 60.0;
pub const BUCKET_ROTS: f64 = 1.0 / 24_000.0;
/// What a tick of work adds to a bucket of bark, where trees stand and no reeds grow, next to one of reeds.
pub const OF_BARK: f64 = 0.5;

/// Buckets of water that it takes to wet a building through, for each step of its strength on one square, beyond the
/// one that wets bare ground: two or three for a hut, six for a whole house.
pub const SOAKS_UP: f64 = 0.75;
/// Wound that a tick beside a full blaze deals to whoever is not in it but within so many tiles.
pub const RADIATES: f64 = 0.002;
pub const HOT_WITHIN: f64 = 1.5;

/// Tiles from which one sees the smoke over one's own home or the store of one's village.
pub const SMOKE_SEEN: f64 = 16.0;
/// Tiles around what a fire was about that belong to the same fire, and in which one looks for water, for a bucket, and
/// for what a bucket is made of.
pub const ONE_FIRE: i32 = 4;
pub const WATER_WITHIN: i32 = 12;
pub const BUCKETS_SEEN: f64 = 10.0;
pub const REEDS_WITHIN: i32 = 8;

/// In `agents.pail_to`, in place of a tile: nothing in particular; to fill the bucket; to pour into one that stands here.
pub const AS_IT_IS: i32 = -1;
pub const TO_FILL: i32 = -2;
pub const INTO_ANOTHER: i32 = -3;

/// Water in the ground below which one thinks of watering a bed.
pub const THIRSTY_GROUND: f64 = 0.6;
