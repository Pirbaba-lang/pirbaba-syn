pub const fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub async fn fetch(url: &str) -> Result<String, Error> {
    todo!()
}

pub unsafe extern "C" fn raw(ptr: *mut u8) -> i32 {
    0
}

fn patterns((a, b): (i32, i32), mut c: i32, _: bool) -> i32 {
    a + b + c
}

struct S;
impl S {
    fn by_value(self) {}
    fn by_ref(&self) {}
    fn by_mut(&mut self) {}
    fn by_lifetime<'a>(&'a self) -> &'a Self {
        self
    }
    fn by_box(self: Box<Self>) {}
    fn by_rc(self: std::rc::Rc<Self>) {}
}
