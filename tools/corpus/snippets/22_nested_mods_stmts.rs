pub mod outer {
    pub mod middle {
        pub mod inner {
            pub const DEEP: i32 = 1;
        }
    }
    fn helper() -> i32 {
        struct Local {
            x: i32,
        }
        impl Local {
            fn get(&self) -> i32 {
                self.x
            }
        }
        let l = Local { x: 5 };
        l.get()
    }
}

fn stmts() {
    let a = 1;
    let b: i32 = 2;
    let mut c;
    c = a + b;
    ;
    println!("{}", c);
    {
        let inner = c * 2;
        println!("{}", inner);
    }
    if c > 0 {
        return;
    }
}
