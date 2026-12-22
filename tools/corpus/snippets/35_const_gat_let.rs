pub trait Lending {
    type Item<'a>
    where
        Self: 'a;

    fn next<'a>(&'a mut self) -> Self::Item<'a>;
}

pub struct Consts<
    const N: usize = { 1 + 2 },
    const B: bool = true,
    const C: char = 'x',
    const I: i32 = -1,
>;

pub type ExplicitConsts = Consts<4, false, 'y', -2>;
pub type BlockConsts = Consts<{ 2 + 3 }, { true }, { 'z' }, { -3 }>;

pub fn precise<'a>(value: &'a i32) -> impl Clone + use<'a> {
    value
}

pub fn precise_type<T: Clone>(value: T) -> impl Clone + use<T> {
    value
}

pub fn chains(first: Option<i32>, second: Option<i32>) -> i32 {
    if let Some(x) = first && let Some(y) = second && x < y {
        x
    } else if let Some(x) = first && x > 0 {
        x
    } else {
        0
    }
}

pub fn while_chain(mut value: Option<i32>) -> i32 {
    let mut total = 0;
    while let Some(x) = value && x > 0 {
        total += x;
        value = Some(x - 1);
    }
    total
}
