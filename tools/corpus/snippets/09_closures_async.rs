fn closures() {
    let add = |a: i32, b: i32| a + b;
    let inc = |x| x + 1;
    let typed = |x: i32| -> i32 { x * 2 };
    let moved = move |s: String| s.len();
    let pair = |(a, b)| a + b;
    let no_args = || 42;
    let _ = (add, inc, typed, moved, pair, no_args);
}

async fn run() {
    let fut = async { 1 + 2 };
    let fut2 = async move { fut.await };
    let _ = fut2.await;
}

fn blocks() -> i32 {
    let a = { let x = 1; x + 1 };
    let b = unsafe { *(&a as *const i32) };
    let c = const { 2 + 3 };
    a + b + c
}
