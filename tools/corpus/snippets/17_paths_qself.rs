fn paths() {
    let a = std::collections::HashMap::<String, i32>::new();
    let b = Vec::<i32>::with_capacity(4);
    let c = <i32 as Default>::default();
    let d = <String>::new();
    let e = Option::<i32>::None;
    let f = core::option::Option::Some(1);
    let g = self::paths;
    let h = super::thing;
    let i = crate::root_item;
    let _ = (a, b, c, d, e, f, g, h, i);
}

type Assoc = <Vec<i32> as IntoIterator>::Item;
type Nested = std::collections::HashMap<String, Vec<Option<i32>>>;
type FnTrait = Box<dyn Fn(&i32, &i32) -> bool>;
type FnMutTrait = Box<dyn FnMut() -> i32>;
