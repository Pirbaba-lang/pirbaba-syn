macro_rules! make_fn {
    ($name:ident, $val:expr) => {
        fn $name() -> i32 {
            $val
        }
    };
    () => {};
}

make_fn!(answer, 42);
make_fn! {}

fn calls() {
    println!("hello {}", 42);
    let v = vec![1, 2, 3];
    let s = format!("{:?}", v);
    assert_eq!(v.len(), 3);
    let _ = s;
    todo!()
}

macro_rules! with_brackets {
    [$($x:expr),*] => { vec![$($x),*] };
}
