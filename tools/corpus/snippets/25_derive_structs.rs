// DeriveInput surface: structs and unions.
use std::marker::PhantomData;

/// A documented point.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[repr(C)]
pub struct Point<T: Clone> {
    /// The x coordinate.
    pub x: T,
    pub(crate) y: T,
    #[serde(skip)]
    pub(super) cached: bool = false,
    label: String = String::new(),
    retries: u8 = 3,
    fallback: Option<T> = None,
}

#[derive(Debug)]
pub struct Pair(pub i32, pub(crate) String, [u8; 4]);

pub struct Marker;
pub(crate) struct Hidden;
struct EmptyNamed {}
struct EmptyTuple();
struct EmptyGenerics<> {
    value: i32,
}
struct EmptyWhere<T>
where
{
    value: T,
}

pub struct NamedWhere<T>
where
    T: Clone + Send,
{
    value: T,
}

pub struct TupleWhere<T>(pub T)
where
    T: Clone;

pub struct UnitWhere<T>
where
    T: Clone;

#[cfg(feature = "extra")]
#[derive(Default)]
pub(in crate::shapes) struct Restricted {
    pub(in super) inner: u32,
}

pub struct RawNames {
    pub r#type: u8,
    r#move: bool,
}

pub union Bits {
    pub int: u32,
    pub float: f32,
}

pub union GenericBits<T: Copy>
where
    T: Send,
{
    pub value: T,
    pub raw: u64,
    marker: PhantomData<T>,
}

#[derive()]
struct NoDerives {
    value: i32,
}
