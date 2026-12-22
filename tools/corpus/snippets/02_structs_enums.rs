/// A point in space.
#[derive(Debug, Clone, PartialEq)]
pub struct Point<T: Clone> {
    pub x: T,
    y: T,
    pub(crate) label: String,
}

pub struct Tuple(pub u8, String, [u8; 4]);
pub struct Unit;
struct Generic<'a, T = u8, const N: usize = 3>(&'a [T; N]);

pub enum Shape {
    Circle { radius: f64 },
    Rect(f64, f64),
    Point,
    Named { x: i32, y: i32 },
}

#[repr(i32)]
enum Code {
    Ok = 0,
    Fail = 1,
    Other = 1 + 2,
}

pub union Bits {
    pub int: u32,
    pub float: f32,
}
