// Step 10 fuzz regressions: match scrutinee shapes,
// struct-pattern shorthand with mut/ref bindings.
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn match_paren_const() -> i32 {
    match (const { 1 }) {
        3.. if (true) => 1,
        _ => 2,
    }
}

pub fn match_paren_macro() -> i32 {
    match (vec![1, 2]) {
        _ => 2,
    }
}

pub fn while_let_match() {
    while let Some(x) = match (1) {
        _ => Some(1),
    } && (true)
    {
        break;
    }
}

pub fn for_match() {
    for x in (match (1) {
        _ => [1, 2],
    }) {
        let _ = x;
    }
}

pub fn struct_pat_shorthand(p: Point) -> i32 {
    let Point { x: mut x, y } = p;
    x += y;
    x
}

pub fn struct_pat_ref(p: Point) -> i32 {
    let Point { x: ref x, y } = p;
    *x + y
}

pub fn match_guard_range() -> i32 {
    match 5 {
        3.. if ((2.5f64) > 1.0) => 1,
        _ => 2,
    }
}

pub fn async_closure_arm() -> i32 {
    match 5 {
        _ => {
            let f = async move |state: _| (1);
            2
        }
    }
}

pub struct gen {
    pub x: i32,
}

pub fn gen_struct_literal() -> i32 {
    let l = gen { x: 5 };
    l.x
}

pub fn for_range_open() -> i32 {
    let mut total = 0;
    for i in 0.. {
        total += i;
        break;
    }
    total
}

use ::{self as root};

#[derive(Debug, Self)]
pub struct DeriveSelf;

#[doc = 'x']
pub struct DocChar;

// Step 16 strictness-remainder regressions: syn quirks
// that must keep accepting, with full dump comparison.
pub(in ::shapes) struct RestrictedLeadingColon;

pub trait AssocWhereEmpty {
    type Pair: where;
}

pub fn let_mut_self() -> i32 {
    let mut self = 1;
    self
}

pub fn closure_range_pat() -> i32 {
    let f = |value ... 9| value;
    f(3)
}

pub fn fn_arg_hack(Vec<i32>) {}

pub type BoundFnPtrPlus =
    impl Fn(u8) -> unsafe extern "C" fn(u8) -> u8 + Send + use<'a>;

pub(crate) static STATIC_NO_TYPE = &str = "syn";

static STATIC_NO_INIT: &str;

const CONST_NO_INIT: &str;

pub struct EmptyBounds<T: = u8> {
    pub value: T,
}

#[cfg_attr(all(feature = "x", unix), derive(Debug), gen(transparent))]
pub struct MetaGenKeyword(pub i32);
