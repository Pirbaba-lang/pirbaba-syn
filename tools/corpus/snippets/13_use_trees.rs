use std::collections::{HashMap, HashSet};
use std::io::{self, Read, Write as _};
use std::fmt::Debug;
use a::b::c::{d, e::f, g::{h, i as j}};
use crate::{self as root, foo};
use super::super::thing;
use self::local::Item;
pub use std::vec::Vec;
pub(crate) use std::string::String;
use std::prelude::v1::*;
use ::alloc::boxed::Box;
mod local {
    pub struct Item;
}
