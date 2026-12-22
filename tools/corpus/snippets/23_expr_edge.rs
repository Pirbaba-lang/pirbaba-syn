fn edge() -> i32 {
    let a = (1 + 2) * 3;
    let b = - -1;
    let c = !!true;
    let d = *&*&a;
    let e = if true { 1 } else { 2 };
    let f = match a {
        1 => { let x = 2; x }
        _ => 3,
    };
    let g = loop { break 7 };
    let h = 'label: { break 'label 8 };
    let i = return_value();
    a + b + d + e + f + g + h + i
}

fn return_value() -> i32 {
    return 9;
}

fn assign_ops() {
    let mut x = 0;
    let mut y = 0;
    x = y = 5;
    let arr = [0; 3];
    let mut v = vec![1, 2];
    v[0] += 10;
    let _ = arr;
}
