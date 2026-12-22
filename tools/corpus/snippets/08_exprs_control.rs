fn control(n: i32) -> i32 {
    let mut total = 0;
    'outer: for i in 0..n {
        for j in 0..n {
            if i == j {
                continue 'outer;
            }
            if j > 5 {
                break 'outer;
            }
            total += i * j;
        }
    }
    while total < 100 {
        total += 1;
    }
    'spin: loop {
        break 'spin total;
    }
    let label = if total > 50 { "big" } else if total > 10 { "mid" } else { "small" };
    let _ = label;
    match total {
        0 => 0,
        1 | 2 | 3 => 1,
        x if x < 10 => 2,
        _ => 3,
    }
}
