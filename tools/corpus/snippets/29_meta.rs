#![allow(dead_code)]
#![cfg_attr(feature = "serde", deny(warnings))]

/// A widget.
#[derive(Debug, Clone, PartialEq)]
#[repr(C, align(8))]
#[serde(rename_all = "camelCase", default)]
pub struct Widget {
    /// The name.
    #[serde(rename = "widgetName")]
    pub name: String,
    #[cfg(feature = "extra")]
    pub extra: i32,
    #[doc(hidden)]
    pub hidden: bool,
}

#[cfg(all(feature = "x", unix, not(target_os = "windows")))]
pub fn gated() {}

#[cfg_attr(all(feature = "x", unix), derive(Debug), serde(transparent))]
pub struct Gated(pub i32);

#[inline]
#[must_use = "use the result"]
pub fn compute() -> i32 {
    42
}

#[doc = "literal doc form"]
pub fn documented() {}

#[path = "other.rs"]
pub mod other;

#[foo::bar(baz, qux = 1)]
pub fn qualified() {}

#[::foo::bar]
pub fn leading_colon() {}

#[foo[bar]]
pub fn bracket_delim() {}

#[foo{bar}]
pub fn brace_delim() {}

#[foo()]
pub fn empty_list() {}

#[foo(a, b,)]
pub fn trailing_comma() {}

#[unsafe(no_mangle)]
pub extern "C" fn exported() {}

#[link_section = ".text"]
pub static SECTIONED: i32 = 0;

#[target_feature(enable = "avx2")]
pub unsafe fn simd() {}

pub enum E {
    #[serde(other)]
    Other,
    #[cfg(feature = "v")]
    Variant(#[serde(skip)] i32),
}
