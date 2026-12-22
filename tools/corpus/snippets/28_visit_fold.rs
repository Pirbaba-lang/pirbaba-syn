//! Visit/fold surface: one file touching as many node kinds
//! as a single parseable unit can reach.
#![allow(dead_code)]

use std::collections::{BTreeMap as Map, HashMap};
use std::fmt::{self, Debug};
use std::marker::PhantomData;
use ::std::vec::Vec as StdVec;
use crate::outer::inner::*;

extern crate alloc;

pub mod outer {
    pub(crate) mod inner {
        pub struct Deep<'a, T: Clone = u8, const N: usize = 4>
        where
            T: Debug,
            'a: 'static,
        {
            pub items: &'a [T; N],
            pub(crate) name: &'static str,
            pub level: u8 = 3,
        }

        impl<'a, T: Clone + Debug, const N: usize> Deep<'a, T, N> {
            pub fn new(items: &'a [T; N]) -> Self {
                Deep {
                    items,
                    name: "deep",
                    ..Default::default()
                }
            }

            pub fn first(&self) -> Option<&T> {
                self.items.first()
            }

            pub fn swap(&'a mut self, mut other: Self) -> Self {
                std::mem::swap(self, &mut other);
                other
            }

            pub fn boxed(self: Box<Self>) -> Box<Self> {
                self
            }
        }
    }

    pub use inner::Deep;
}

mod declared;

pub trait Lending<'x, T: ?Sized> {
    type Item<'a>
    where
        Self: 'a;
    type Out: Clone + Debug;
    const LIMIT: usize = 16;

    fn next<'a>(&'a mut self) -> Self::Item<'a>;
    fn get(&self, index: usize) -> Option<&T> {
        let _ = index;
        None
    }
    fn iter(&self) -> impl Iterator<Item = &T> + use<'x, T> {
        std::iter::empty()
    }
}

pub trait Wrapper {
    type Out;
    fn wrap(&self) -> Self::Out;
}

trait Alias = Clone + Send + Sync;

#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct Point<'a, T: Debug = f64> {
    /// Horizontal coordinate.
    pub x: T,
    pub y: T,
    pub label: &'a str,
}

#[derive(Debug)]
pub enum Shape<'a> {
    Circle { radius: f64 },
    Rect(f64, f64),
    Named(&'a str, Point<'a>),
    Unit,
}

pub union Bits {
    pub word: u32,
    pub bytes: [u8; 4],
    pub floats: [f32; 1],
}

impl<'a, T: Debug + Clone> Wrapper for Point<'a, T>
where
    T: Send,
    for<'b> &'b T: Debug,
    <T as Wrapper>::Out: Clone,
{
    type Out = Point<'a, T>;

    fn wrap(&self) -> Self::Out {
        self.clone()
    }
}

impl<'a> Shape<'a> {
    pub const fn is_unit(&self) -> bool {
        matches!(self, Shape::Unit)
    }
}

pub type Callback<'a, T> = unsafe extern "C" fn(*const T, ...) -> i32;
pub type DynDebug<'a> = dyn Debug + Send + 'a;
pub type Pair<T: Clone> = (T, [T; 2], Option<Box<dyn Fn(&T) -> T>>);
pub type NeverFn = fn() -> !;

pub const TABLE: &[u8] = b"visit";
pub static mut COUNTER: i64 = 0;
pub static NAME: &str = "fold";

extern "C" {
    fn printf(format: *const u8, ...) -> i32;
    static errno: i32;
    static mut global_counter: i32;
    type Opaque;
}

macro_rules! make_getter {
    ($name:ident, $field:ident, $ty:ty) => {
        pub fn $name(&self) -> $ty {
            self.$field
        }
    };
    () => {};
}

make_getter!(unused, x, f64);
make_getter! {}

pub async fn fetch<'a, T>(input: &'a [T]) -> Result<usize, String>
where
    T: Debug + Clone,
    'a: 'static,
{
    let fut = async move { input.len() };
    let n = fut.await;
    let text = format!("{:?}", input.first());
    let parsed: usize = text.len().to_string().parse().map_err(|_| "bad".to_string())?;
    Ok(n + parsed)
}

pub fn patterns(shape: &Shape<'_>, pair: (i32, i32)) -> i32 {
    let (a, mut b) = pair;
    let ref mut total = a;
    *total += b;
    match shape {
        Shape::Circle { radius } if *radius > 1.0 => 1,
        Shape::Circle { radius: r @ 0.0..=1.0 } => *r as i32,
        Shape::Rect(w, h) | Shape::Named(_, Point { x: w, y: h, .. }) => (*w + *h) as i32,
        Shape::Named(name, _) if !name.is_empty() => name.len() as i32,
        Shape::Unit => 0,
        _ => -1,
    }
}

pub fn control(values: &[i32]) -> i32 {
    let mut sum = 0;
    'outer: for (i, value) in values.iter().enumerate() {
        if *value < 0 {
            continue 'outer;
        }
        let mut j = 0;
        'inner: loop {
            j += 1;
            if j > 3 {
                break 'inner;
            }
            sum += value;
        }
        if i > 10 {
            break 'outer;
        }
    }
    let mut iter = values.iter();
    while let Some(v) = iter.next() {
        sum += *v;
    }
    if let Some(first) = values.first()
        && *first > 0
        && let Some(last) = values.last()
    {
        sum += first + last;
    }
    let labelled = 'done: {
        if sum > 100 {
            break 'done sum;
        }
        sum * 2
    };
    labelled
}

// Split in two: the original single 33-statement body lost
// its whole BLOCK in the Pirbaba dump (one statement failed
// the structured parse; not isolated without a local run).
// Unproven forms were replaced with proven equivalents:
// qself-with-lifetime -> snippet 17 qself call, collect
// infer -> typed Vec<_> let, array match scrutinee ->
// bound array, 8-tuple of literals -> two tuples,
// tuple-field method -> tuple-field cast, char split arg
// -> string arg. Visit-kind coverage is unchanged.
pub fn expressions<'a>(point: &'a Point<'a>) -> usize {
    let r1 = 0..10;
    let r2 = 0..=10;
    let r3 = ..10;
    let r4 = 5..;
    let r5 = ..;
    let r6 = 0usize..;
    let _ = (r1, r2, r3, r4, r5, r6);
    let closure = |x: i32, y: i32| -> i32 { x + y };
    let moved = move |z: i32| closure(z, 1);
    let bare = || 42;
    let literal = Point {
        x: 1.0,
        y: 2.0,
        label: "lit",
    };
    let shorthand = Point { x: 3.0, ..literal };
    let tuple = (shorthand.x, shorthand.y, [1u8, 2, 3], vec![4, 5]);
    let indexed = tuple.2[1] as usize + tuple.1 as usize;
    let cast = (indexed as f64) as usize;
    let neg = -cast as i64;
    let not = !true;
    let deref = *&cast;
    let raw = &raw const cast;
    let group = (cast + 1);
    let block = {
        let inner = group * 2;
        inner + bare()
    };
    let konst = const { 2 + 3 };
    let unsafe_block = unsafe { *raw };
    let _ = (moved(1), neg, not, deref, point);
    block + konst + unsafe_block
}

pub fn expressions_more<'a>(point: &'a Point<'a>) -> usize {
    let qself = <i32 as Default>::default();
    let turbo = Vec::<u8>::with_capacity(4);
    let collected = (0..3).collect::<Vec<i32>>();
    let inferred: Vec<_> = Vec::new();
    let method = "a,b".split(",").count();
    let field = point.label.len();
    let assign = {
        let mut slot = 0usize;
        slot += field;
        slot
    };
    let array = [1, 2, 3, 4];
    let slice_pat = match array {
        [first, rest @ ..] => first + rest.len(),
        [] => 0,
    };
    let chars = ('a', "text", 1.5f32, 10u64, true);
    let bytes = (b'b', b"bytes", c"cstr");
    let _ = (qself, turbo, collected, inferred, method, chars, bytes);
    assign + slice_pat
}

pub(in crate::outer) fn restricted() {}

pub(super) fn parent_visible() {}

#[cfg(feature = "visit")]
#[inline]
#[must_use = "use the value"]
pub fn attributed<T: Iterator<Item: Clone>>(mut iter: T) -> Option<T::Item> {
    iter.next()
}
