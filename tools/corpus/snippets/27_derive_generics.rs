// DeriveInput surface: generics and split_for_impl shapes.
use std::fmt::Debug;

pub struct Defaults<'a, T: Clone = (), const N: usize = 3, const FLAG: bool = true> {
    pub items: &'a [T; N],
    pub value: T,
}

pub struct LifetimeBounds<'a: 'static, 'b, T: 'a + 'b> {
    pub first: &'a T,
    pub second: &'b T,
}

pub struct Reordered<T, 'a> {
    pub value: &'a T,
}

pub struct MayDangle<#[may_dangle] T> {
    pub value: T,
}

pub struct Unsized<T: ?Sized> {
    pub value: T,
}

pub struct PreciseCapture<'a, T>
where
    T: Fn(&'a u8) -> &'a u8 + use<'a>,
{
    pub func: T,
    pub marker: std::marker::PhantomData<&'a ()>,
}

pub struct GatBounds<'a, T>
where
    T: Lending<Item<'a> = &'a u8, Out: Clone, PANIC = false>,
{
    pub source: T,
    pub marker: std::marker::PhantomData<&'a ()>,
}

pub struct WherePredicates<'a, T, U>
where
    T: Debug + Clone,
    U: IntoIterator<Item = T>,
    'a: 'static,
    for<'b> &'b U: IntoIterator,
    <T as Wrapper>::Out: Clone,
{
    pub value: &'a T,
    pub rest: U,
}

pub enum GenericEnum<'a, T: Clone = u8, const N: usize = 2> {
    Slice(&'a [T; N]),
    Owned(T),
    Empty,
}

pub union GenericUnion<T: Copy, const N: usize> {
    pub value: T,
    pub bytes: [u8; N],
}
