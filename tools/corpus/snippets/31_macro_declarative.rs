macro twice($e:expr) {
    $e + $e
}

macro noop() {}

pub macro greet() {
    "hi"
}

macro_rules! thrice {
    ($e:expr) => {
        $e + $e + $e
    };
}

fn f() -> i32 {
    1
}
