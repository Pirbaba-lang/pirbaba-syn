fn id<'a, T: Clone + Send, const N: usize>(x: &'a [T; N]) -> &'a [T; N]
where
    T: Debug,
    'a: 'static,
    for<'b> &'b T: IntoIterator,
{
    x
}

struct Wrap<T: ?Sized> {
    inner: T,
}

trait Greet<'a, T: 'a> {
    fn greet(&self, who: &'a T);
}

impl<'a, T: Clone> Wrap<T>
where
    T: Send + Sync,
{
    fn get(&self) -> &T {
        &self.inner
    }
}
