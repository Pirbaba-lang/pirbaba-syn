fn ops(a: i32, b: i32, c: bool) -> i32 {
    let mut x = a + b * 2 - a / b % 3;
    x += 1;
    x -= 2;
    x *= 3;
    x <<= 1;
    x >>= 1;
    x &= 0xff;
    x |= 0x0f;
    x ^= 0x33;
    let y = -x + !x;
    let z = *&x;
    let w = x as i64 as f64;
    let cmp = a == b && a != b || a < b && a <= b || a > b && a >= b;
    let bits = (a & b) | (a ^ b) << 2 >> 1;
    let r1 = 0..10;
    let r2 = 0..=10;
    let r3 = ..10;
    let r4 = 0..;
    let r5 = ..;
    let _ = (cmp, bits, r1, r2, r3, r4, r5, w, z, y);
    x
}
