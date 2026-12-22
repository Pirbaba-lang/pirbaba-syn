trait Lending {
    type Item<'a>
    where
        Self: 'a;
    fn next<'a>(&'a mut self) -> Self::Item<'a>;
}

fn bound_args<T: Iterator<Item = u8>>(t: T) {}
fn bound_constraint<T: Iterator<Item: Clone>>(t: T) {}
fn precise<'a>(x: &'a i32) -> impl Clone + use<'a> {
    x
}
fn paren_bound<T: (Clone)>(t: T) {}
fn maybe_sized<T: ?Sized>(t: &T) {}
fn lifetime_bound<'a, T: 'a>(t: &'a T) {}
fn for_bound<F: for<'a> Fn(&'a i32) -> &'a i32>(f: F) {}
