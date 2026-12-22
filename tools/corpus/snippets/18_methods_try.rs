fn methods(v: Vec<i32>) -> Result<i32, String> {
    let n = v.iter().map(|x| x * 2).filter(|x| *x > 0).sum::<i32>();
    let first = v.first().copied().unwrap_or_default();
    let s = "hello".to_string().to_uppercase();
    let parsed: i32 = "42".parse().map_err(|e| format!("{}", e))?;
    Ok(n + first + parsed + s.len() as i32)
}

fn chains(opt: Option<i32>) -> Option<i32> {
    let x = opt?;
    Some(x + 1)
}

struct Builder {
    n: i32,
}
impl Builder {
    fn new() -> Self {
        Builder { n: 0 }
    }
    fn add(mut self, x: i32) -> Self {
        self.n += x;
        self
    }
    fn build(self) -> i32 {
        self.n
    }
}

fn build_it() -> i32 {
    Builder::new().add(1).add(2).build()
}
