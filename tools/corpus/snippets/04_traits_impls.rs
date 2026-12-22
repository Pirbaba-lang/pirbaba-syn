pub trait Iterator2 {
    type Item;
    type Pair: Clone;
    const NAME: &'static str;
    const SIZE: usize = 0;
    fn next(&mut self) -> Option<Self::Item>;
    fn count(self) -> usize
    where
        Self: Sized,
    {
        0
    }
}

pub trait Sub: Iterator2 + Clone + Send {
    fn extra(&self);
}

trait Alias = Clone + Send;

struct Counter {
    n: usize,
}

impl Iterator2 for Counter {
    type Item = usize;
    type Pair = (usize, usize);
    const NAME: &'static str = "counter";
    fn next(&mut self) -> Option<usize> {
        self.n += 1;
        Some(self.n)
    }
}

impl Counter {
    pub fn new() -> Self {
        Counter { n: 0 }
    }
    fn reset(&mut self) {
        self.n = 0;
    }
}

unsafe trait Raw {}
unsafe impl Raw for Counter {}
