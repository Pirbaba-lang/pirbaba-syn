pub fn async_closures() {
    let plain = async |x: i32| -> i32 { x + 1 };
    let captured = 3;
    let moved = async move |x: i32| x + captured;
    let constant = const async move |x: i32| x * 2;
    let nested = async move {
        let inner = async |value: i32| value + 1;
        inner(4).await
    };
    let _ = (plain, moved, constant, nested);
}
