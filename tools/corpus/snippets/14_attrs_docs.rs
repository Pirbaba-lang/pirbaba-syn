//! Inner doc for the file.
//! With a second line.
#![allow(unused)]
#![cfg_attr(feature = "x", deny(warnings))]

/// Outer doc comment.
/// Spanning two lines.
#[derive(Debug, Clone)]
#[cfg(feature = "serde")]
#[serde(rename_all = "camelCase")]
pub struct Config {
    /// Field doc.
    #[serde(default)]
    pub name: String,
    #[doc(hidden)]
    pub secret: u8,
}

#[inline]
#[must_use = "use the result"]
pub fn compute() -> i32 {
    42
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {}
}
