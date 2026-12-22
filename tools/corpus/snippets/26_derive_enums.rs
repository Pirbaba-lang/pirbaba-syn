// DeriveInput surface: enums and variants.
const BASE: isize = 10;

/// A shape in the plane.
#[derive(Debug, Clone, serde::Serialize)]
pub enum Shape<T> {
    /// A round shape.
    Circle(f64),
    Rect {
        pub w: f64,
        pub(crate) h: f64,
        #[serde(skip)]
        cached_area: f64 = 0.0,
        payload: Option<T> = None,
    },
    #[serde(other)]
    None,
    Point { x: i32, y: i32 },
    Pair(pub i32, #[serde(skip)] String),
    r#Move,
}

#[repr(isize)]
pub enum Code {
    Ok = 0,
    Fail = 1,
    Shifted = 1 << 4,
    Negative = -1,
    Hex = 0x10,
    FromBase = BASE + 1,
    Cast = BASE as isize,
}

pub enum GenericWhere<T>
where
    T: Clone,
{
    Value(T),
    Named { value: T },
    Empty,
}

#[cfg(feature = "extra")]
enum Gated {
    #[cfg(feature = "more")]
    Extra(u8),
    Plain,
}

enum Never {}

enum Single {
    Only,
}

#[derive(Debug)]
enum Nested {
    List(Vec<Vec<u8>>),
    Map(std::collections::HashMap<String, u8>),
    Ref(&'static str),
}
