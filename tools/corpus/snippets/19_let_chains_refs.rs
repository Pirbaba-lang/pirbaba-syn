fn let_chains(a: Option<i32>, b: Option<i32>) -> i32 {
    if let Some(x) = a && let Some(y) = b && x < y {
        return x + y;
    }
    while let Some(x) = a && x > 0 {
        return x;
    }
    0
}

fn refs(x: i32) -> i32 {
    let r = &x;
    let m = &mut { x };
    let raw_const = &raw const x;
    let raw_mut = &raw mut { x };
    *r + *m
}

fn arrays() {
    let a = [1, 2, 3];
    let b = [0u8; 16];
    let c = [String::new(); 2];
    let d: [i32; 3] = [1, 2, 3];
    let _ = (a, b, c, d);
}

fn tuples() {
    let t = (1, "a");
    let single = (1,);
    let unit = ();
    let nested = ((1, 2), (3, 4));
    let _ = (t, single, unit, nested);
}
