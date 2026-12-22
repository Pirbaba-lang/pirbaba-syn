struct r#type {
    r#match: i32,
    r#async: bool,
}

fn r#fn(r#let: i32) -> i32 {
    r#let + 1
}

enum r#enum {
    r#struct,
    r#impl(i32),
}

fn keywords() {
    let r#move = 1;
    let _ = r#move;
}
