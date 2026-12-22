struct Point {
    x: i32,
    y: i32,
}

enum Shape {
    Circle { radius: f64 },
    Rect(f64, f64),
    Unit,
}

fn make(x: i32) -> Point {
    let base = Point { x: 0, y: 0 };
    let p = Point { x, ..base };
    let q = Point { y: 5, ..p };
    q
}

fn area(s: Shape) -> f64 {
    match s {
        Shape::Circle { radius } => radius * radius,
        Shape::Rect(w, h) => w * h,
        Shape::Unit => 0.0,
    }
}

fn access(p: &Point, v: &[i32]) -> i32 {
    let a = p.x + p.y;
    let b = v[0] + v[p.x as usize];
    let tuple = (1, "two", 3.0);
    a + b + tuple.0
}
