//! Crate docs line one.
//! Second inner doc line.
#![allow(dead_code)]

use std::collections::HashMap;
use std::fmt::{self, Debug as Dbg, Write};
use crate::foo::*;
use ::std::vec::Vec;

pub const MAX: u16 = 65535;
static mut COUNTER: i32 = 0;
pub(crate) static NAME: &str = "syn";
type Pair<T> = (T, T);
extern crate alloc as my_alloc;
pub mod inner {
    pub fn hidden() {}
}
mod declared;
