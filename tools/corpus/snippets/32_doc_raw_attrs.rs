#![doc = " crate docs "]
#![doc = r#" raw crate docs "#]

#[doc = " outer docs "]
#[doc = r#" raw outer docs "#]
#[cfg_attr(feature = r#"x, y"#, derive(Debug))]
pub struct RawAttrs {
    #[serde(rename = r#"a,b"#, alias = "c")]
    pub field: i32,
    #[custom(value = r##"x ) y"##, list = [1, 2])]
    pub other: bool,
}

#[doc = concat!("joined", " docs")]
pub fn documented() {}

#[path = r#"nested,mod.rs"#]
mod nested;
