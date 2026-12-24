//! Every list a world is made of, by name, for whoever looks at it from outside.

use crate::settings::N_GENES;
use crate::simulation::World;

/// A column of numbers in memory, whatever they are.
pub enum Column<'a> {
    I8(&'a [i8]),
    U8(&'a [u8]),
    U16(&'a [u16]),
    I32(&'a [i32]),
    U32(&'a [u32]),
    I64(&'a [i64]),
    F32(&'a [f32]),
    F64(&'a [f64]),
}

impl Column<'_> {
    /// The name of its type, address, length and bytes in each number.
    pub fn raw(&self) -> (&'static str, *const u8, usize, usize) {
        macro_rules! raw {
            ($($kind:ident $name:literal $size:literal)*) => {
                match self { $(Column::$kind(v) => ($name, v.as_ptr() as *const u8, v.len(), $size),)* }
            };
        }
        raw!(I8 "i1" 1 U8 "u1" 1 U16 "u2" 2 I32 "i4" 4 U32 "u4" 4 I64 "i8" 8 F32 "f4" 4 F64 "f8" 8)
    }
}

pub trait AsColumn {
    fn column(&self) -> Column<'_>;
}
macro_rules! as_column {
    ($($t:ty => $kind:ident)*) => { $(impl AsColumn for [$t] {
        fn column(&self) -> Column<'_> {
            Column::$kind(self)
        }
    })* };
}
as_column!(i8 => I8 u8 => U8 u16 => U16 i32 => I32 u32 => U32 i64 => I64 f32 => F32 f64 => F64);
impl AsColumn for [bool] {
    fn column(&self) -> Column<'_> {
        // SAFETY: a bool is one byte, always 0 or 1.
        Column::U8(unsafe { std::slice::from_raw_parts(self.as_ptr() as *const u8, self.len()) })
    }
}
impl AsColumn for [[f64; N_GENES]] {
    fn column(&self) -> Column<'_> {
        Column::F64(self.as_flattened())
    }
}

impl World {
    /// One part of the world by name; see the lists in isosim/simulation.py.
    pub fn column(&self, name: &str) -> Option<Column<'_>> {
        macro_rules! find {
            (map: $($m:ident)*; facts: $($f:ident)*; world: $($v:ident)*; counters: $($c:ident)*) => {
                match name {
                    $(stringify!($m) => self.map.$m[..].column(),)*
                    $(stringify!($f) => self.facts.$f[..].column(),)*
                    $(stringify!($v) => self.$v[..].column(),)*
                    $(stringify!($c) => std::slice::from_ref(&self.$c).column(),)*
                    _ => return None,
                }
            };
        }
        Some(find!(
            map: level kind flowx flowy land fertile rain warmth horizon body;
            facts: nature rhythm treat animal_look animal_cry lasting dry oasis;
            world: moist rich burning scorched plant_at pile_look pile pile_quality track_look track_tick hearth shelter wet
                plantx planty look biomass count
                ax ay akind afood ahurt amode aclock await_ aprey aheading acry
                px py energy cap mass water core gut broth hurt felt poison tired held held_quality bitter sweet moved effort
                company frailty gained eaten gifts thinking genes unborn
                age team female uid line mother father mother_slot sire sire_slot sire_generation generation children rest
                pregnant ready mate sick immune carried held_look helped harmed voice last_action blocked heading died born
                conceived weather;
            counters: tick next_uid fires hearths planted))
    }
}
