fn pats(v: Option<(i32, String)>) -> i32 {
    let (a, mut b) = (1, 2);
    let Some((x, ref name)) = v else {
        return 0;
    };
    let _ = name;
    match (a, b, x) {
        (0, _, _) => 0,
        (1, 2, y @ 3..=9) => y,
        | (2, _, _) | (3, _, _) => 5,
        (ref r, ref mut m, _) => *r + *m,
    }
}

fn more(s: &[i32], e: Result<i32, String>) -> i32 {
    let [first, second, .., last] = s else {
        return -1;
    };
    let (Ok(n) | Err(_)) = e;
    match s {
        [] => 0,
        [only] => *only,
        [head, tail @ ..] => *head + tail.len() as i32,
    }
}

struct P {
    x: i32,
    y: i32,
}

fn struct_pat(p: P) -> i32 {
    let P { x, y: renamed, .. } = p;
    let &P { x: a, .. } = &p;
    x + renamed + a
}
