//! Tables stored column by column, and a way to look at any column by its name from outside.

/// A column of numbers in memory, whatever they are.
#[derive(Clone, Copy)]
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
                match self {
                    $(Column::$kind(v) => ($name, v.as_ptr() as *const u8, v.len(), $size),)*
                }
            };
        }
        raw!(I8 "i1" 1 U8 "u1" 1 U16 "u2" 2 I32 "i4" 4 U32 "u4" 4 I64 "i8" 8 F32 "f4" 4 F64 "f8" 8)
    }
}

pub trait AsColumn {
    fn column(&self) -> Column<'_>;
}

macro_rules! as_column {
    ($($t:ty => $kind:ident)*) => {
        $(impl AsColumn for [$t] {
            fn column(&self) -> Column<'_> {
                Column::$kind(self)
            }
        })*
    };
}
as_column!(i8 => I8 u8 => U8 u16 => U16 i32 => I32 u32 => U32 i64 => I64 f32 => F32 f64 => F64);

impl AsColumn for [bool] {
    fn column(&self) -> Column<'_> {
        // SAFETY: a bool is one byte, always 0 or 1.
        Column::U8(unsafe { std::slice::from_raw_parts(self.as_ptr() as *const u8, self.len()) })
    }
}

impl<const N: usize> AsColumn for [[f64; N]] {
    fn column(&self) -> Column<'_> {
        Column::F64(self.as_flattened())
    }
}

impl<const N: usize> AsColumn for [[f32; N]] {
    fn column(&self) -> Column<'_> {
        Column::F32(self.as_flattened())
    }
}

impl<const N: usize> AsColumn for [[i32; N]] {
    fn column(&self) -> Column<'_> {
        Column::I32(self.as_flattened())
    }
}

/// Finds one of some lists by name: `find!(name; self.map: level kind)`.
macro_rules! find {
    ($name:expr; $owner:expr => $($field:ident)*) => {
        match $name {
            $(stringify!($field) => Some($owner.$field[..].column()),)*
            _ => None,
        }
    };
}

/// A struct of equally long lists: its fields, and what a new row holds.
macro_rules! table {
    ($(#[$doc:meta])* $name:ident { $($(#[$note:meta])* $field:ident: $t:ty = $blank:expr,)* }) => {
        $(#[$doc])*
        #[derive(Clone)]
        pub struct $name {
            $($(#[$note])* pub $field: Vec<$t>,)*
        }

        impl $name {
            pub fn new(rows: usize) -> Self {
                $name { $($field: vec![$blank; rows],)* }
            }

            /// Makes row i as good as new.
            #[allow(dead_code)]
            pub fn clear(&mut self, i: usize) {
                $(self.$field[i] = $blank;)*
            }

            /// Adds a blank row and returns its number.
            #[allow(dead_code)]
            pub fn push(&mut self) -> usize {
                let row = self.len();
                $(self.$field.push($blank);)*
                row
            }

            pub fn len(&self) -> usize {
                [$(self.$field.len()),*][0]
            }

            pub fn column(&self, name: &str) -> Option<$crate::columns::Column<'_>> {
                use $crate::columns::AsColumn;
                $crate::columns::find!(name; self => $($field)*)
            }
        }
    };
}

pub(crate) use {find, table};
