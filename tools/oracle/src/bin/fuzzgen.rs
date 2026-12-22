//! syn-fuzzgen: deterministic differential-fuzz corpus generator.
//!
//! Modes:
//!   syn-fuzzgen grammar <outdir> <seed> <count>
//!   syn-fuzzgen mutation <snippet-dir> <outdir> <seed> <count>
//!
//! Grammar mode emits valid-ish Rust files composed from nested
//! type/expr/pat/item/meta templates. Mutation mode tokenizes the
//! committed corpus snippets with a small source scanner, applies
//! exactly one seeded token mutation per output, and records the
//! source/operator in manifest.tsv. No external crates: the PRNG is
//! xorshift64* so a seed/count pair reproduces byte-identical files.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

#[derive(Clone)]
struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        // Avoid the all-zero xorshift fixed point while keeping the
        // user-visible seed exactly as documented.
        Self {
            state: if seed == 0 {
                0x9e37_79b9_7f4a_7c15
            } else {
                seed
            },
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn below(&mut self, n: usize) -> usize {
        assert!(n > 0);
        (self.next_u64() % n as u64) as usize
    }

    fn pick<'a, T>(&mut self, values: &'a [T]) -> &'a T {
        &values[self.below(values.len())]
    }

    fn chance(&mut self, numerator: usize, denominator: usize) -> bool {
        self.below(denominator) < numerator
    }
}

struct Gen {
    rng: Rng,
    id: usize,
}

impl Gen {
    fn fresh(&mut self, prefix: &str) -> String {
        self.id += 1;
        format!("{prefix}{}", self.id)
    }

    fn ident(&mut self) -> String {
        self.rng
            .pick(&[
                "alpha", "beta", "value", "item", "count", "total", "name", "data", "left",
                "right", "input", "output", "node", "state", "result", "x", "y", "z",
            ])
            .to_string()
    }

    fn type_name(&mut self) -> String {
        self.rng
            .pick(&[
                "i32", "u64", "usize", "bool", "char", "f64", "String", "Value", "Node",
                "crate::model::Record", "std::collections::HashMap", "Option", "Vec", "Box",
                "Result", "std::borrow::Cow",
            ])
            .to_string()
    }

    fn lifetime(&mut self) -> String {
        self.rng.pick(&["'a", "'b", "'static", "'_"]).to_string()
    }

    fn literal(&mut self) -> String {
        self.rng
            .pick(&[
                "0",
                "1",
                "42u32",
                "0x2a",
                "0b1010",
                "1_000usize",
                "2.5f64",
                "1e3",
                "true",
                "false",
                "'x'",
                "'\\n'",
                "b'y'",
                "\"text\"",
                "\"line\\nnext\"",
                "r#\"raw, text\"#",
                "b\"bytes\"",
                "c\"cstr\"",
                "br#\"raw bytes\"#",
            ])
            .to_string()
    }

    // Trait bounds only: ?Sized / lifetime bounds are not
    // valid as dyn/impl/supertrait bounds in these template
    // positions (syn rejects `dyn 'a`, `dyn ?Sized + 'a`).
    fn bound(&mut self, depth: usize) -> String {
        match self.rng.below(if depth == 0 { 5 } else { 9 }) {
            0 => "Clone".into(),
            1 => "Send".into(),
            2 => "Sync".into(),
            3 => "std::fmt::Debug".into(),
            4 => format!("Iterator<Item = {}>", self.cast_ty(0)),
            5 => format!("Trait<Item: {}>", self.bound(depth - 1)),
            6 => format!(
                "for<'a> Fn(&'a {}) -> {}",
                self.ty_nested(depth - 1),
                self.ty_nested(depth - 1)
            ),
            7 => format!("Fn({}) -> {}", self.ty_nested(depth - 1), self.ty_nested(depth - 1)),
            _ => format!("Trait<Assoc = {}, FLAG = true>", self.cast_ty(0)),
        }
    }

    fn pat_literal(&mut self) -> String {
        self.rng
            .pick(&["0", "1", "42u32", "true", "false", "'x'", "b'y'", "\"text\""])
            .to_string()
    }

    fn cast_ty(&mut self, _depth: usize) -> String {
        match self.rng.below(6) {
            0 => self.type_name(),
            1 => format!("Vec<{}>", self.type_name()),
            2 => format!("&{} str", self.lifetime()),
            3 => format!("*const {}", self.type_name()),
            4 => format!("({}, {})", self.type_name(), self.type_name()),
            _ => format!("[{}; 3]", self.type_name()),
        }
    }

    fn bounds(&mut self, depth: usize) -> String {
        let n = 1 + self.rng.below(3);
        (0..n)
            .map(|_| self.bound(depth))
            .collect::<Vec<_>>()
            .join(" + ")
    }

    fn ty(&mut self, depth: usize) -> String { self.ty_impl(depth, false) }
    fn ty_nested(&mut self, depth: usize) -> String { self.ty_impl(depth, true) }
    fn ty_impl(&mut self, depth: usize, nested: bool) -> String {
        if depth == 0 {
            return match self.rng.below(8) {
                0 => self.type_name(),
                1 => format!("Vec<{}>", self.type_name()),
                2 => format!("Option<{}>", self.type_name()),
                3 => format!("&{} str", self.lifetime()),
                4 => format!("[{}; {}]", self.type_name(), self.rng.pick(&["3", "N", "{ 1 + 2 }"])),
                5 => format!("({}, {})", self.type_name(), self.type_name()),
                6 => "!".into(),
                _ => "_".into(),
            };
        }
        match self.rng.below(18) {
            0 => format!("Vec<{}>", self.ty_nested(depth - 1)),
            1 => format!("Option<{}>", self.ty_nested(depth - 1)),
            2 => format!("Result<{}, String>", self.ty_nested(depth - 1)),
            3 => format!("&{} {}", self.lifetime(), self.cast_ty(0)),
            4 => format!("&{} mut {}", self.lifetime(), self.cast_ty(0)),
            5 => format!("[{}]", self.ty_nested(depth - 1)),
            6 => format!(
                "[{}; {}]",
                self.ty_nested(depth - 1),
                self.rng.pick(&["0", "4", "N", "{ 2 + 3 }"])
            ),
            7 => format!("({}, {})", self.ty_nested(depth - 1), self.ty_nested(depth - 1)),
            8 => format!("({})", self.ty_nested(depth - 1)),
            9 => format!("*const {}", self.ty_nested(depth - 1)),
            10 => format!("*mut {}", self.ty_nested(depth - 1)),
            11 => format!(
                "fn({}) -> {}",
                self.ty_nested(depth - 1),
                self.ty_nested(depth - 1)
            ),
            12 => format!(
                "unsafe extern \"C\" fn({}) -> {}",
                self.ty_nested(depth - 1),
                self.ty_nested(depth - 1)
            ),
            13 if !nested => format!("impl {} + use<'a>", self.bounds(depth - 1)),
            14 if !nested => format!("dyn {} + {}", self.bound(depth - 1), self.lifetime()),
            13 | 14 => format!("Box<dyn {}>", self.bound(depth - 1)),
            15 => format!(
                "<{} as Trait>::Assoc",
                self.cast_ty(0)
            ),
            16 => format!(
                "std::collections::HashMap<String, {}>",
                self.ty_nested(depth - 1)
            ),
            _ => format!("Box<dyn {}>", self.bound(depth - 1)),
        }
    }

    fn pat(&mut self, depth: usize) -> String {
        if depth == 0 {
            return match self.rng.below(8) {
                0 => self.ident(),
                1 => format!("mut {}", self.ident()),
                2 => format!("ref {}", self.ident()),
                3 => "_".into(),
                4 => self.pat_literal(),
                5 => "None".into(),
                6 => format!("Some({})", self.ident()),
                _ => format!("{} @ 0..=9", self.ident()),
            };
        }
        match self.rng.below(12) {
            0 => format!("Some({})", self.pat_nested(depth - 1)),
            1 => format!("Ok({})", self.pat_nested(depth - 1)),
            2 => format!("({}, {})", self.pat_nested(depth - 1), self.pat_nested(depth - 1)),
            3 => format!(
                "Point {{ x: {}, y }}",
                self.pat_nested(depth - 1)
            ),
            4 => format!("[{}, .., {}]", self.pat_nested(depth - 1), self.pat_nested(depth - 1)),
            5 => format!(
                "{} | {}",
                self.rng.pick(&["None", "Some(value)", "0", "'x'"]),
                self.rng.pick(&["None", "Some(other)", "1", "'y'"])
            ),
            6 => format!("&{}", self.pat_nested(depth - 1)),
            7 => format!("{}..={}", self.rng.below(5), 5 + self.rng.below(10)),
            8 => format!("{}..", self.rng.below(5)),
            9 => format!("..{}", 5 + self.rng.below(10)),
            10 => format!("({})", self.pat_nested(depth - 1)),
            _ => format!("Variant::Tuple({}, {})", self.pat_nested(depth - 1), self.pat_nested(depth - 1)),
        }
    }

    // let / let-else patterns: syn rejects or/range/ref
    // patterns with type ascription or else clause, and
    // `let _ = .. else` / `if let _ = ..`
    fn pat_simple(&mut self) -> String {
        match self.rng.below(5) {
            0 => self.ident(),
            1 => format!("Some({})", self.ident()),
            2 => format!("Ok({})", self.ident()),
            3 => format!("({}, {})", self.ident(), self.ident()),
            _ => format!("mut {}", self.ident()),
        }
    }

    // nested pattern position: no or/range at this level
    fn pat_nested(&mut self, depth: usize) -> String {
        if depth == 0 {
            return self.pat_simple();
        }
        match self.rng.below(6) {
            0 => format!("Some({})", self.pat_nested(depth - 1)),
            1 => format!("Ok({})", self.pat_nested(depth - 1)),
            2 => format!("({}, {})", self.pat_nested(depth - 1), self.pat_nested(depth - 1)),
            3 => format!("Point {{ x: {}, y }}", self.pat_nested(depth - 1)),
            4 => format!("[{}, .., {}]", self.pat_simple(), self.pat_simple()),
            _ => format!("&{}", self.pat_simple()),
        }
    }

    // if-let / while-let pattern: or/range allowed, `_` not
    fn pat_cond(&mut self) -> String {
        match self.rng.below(7) {
            0 => format!("Some({})", self.ident()),
            1 => "Some(value) | None".into(),
            2 => "0..=9".into(),
            3 => format!("Point {{ x: {}, y }}", self.ident()),
            4 => format!("[{}, .., {}]", self.ident(), self.ident()),
            5 => self.pat_literal(),
            _ => format!("Ok({})", self.ident()),
        }
    }

    fn ty_closure(&mut self) -> String {
        self.rng
            .pick(&[
                "i32",
                "&'static str",
                "Vec<Node>",
                "Option<i32>",
                "[Value; 3]",
                "_",
                "Box<dyn Clone>",
            ])
            .to_string()
    }

    fn expr(&mut self, depth: usize) -> String {
        if depth == 0 {
            return match self.rng.below(9) {
                0 => self.literal(),
                1 => self.ident(),
                2 => format!("{}::{}", self.rng.pick(&["crate", "self", "super"]), self.ident()),
                3 => format!("Point {{ x: {}, y: {} }}", self.literal(), self.literal()),
                4 => format!("vec![{}, {}]", self.literal(), self.literal()),
                5 => format!("Some({})", self.literal()),
                6 => "None".into(),
                7 => format!("({})", self.literal()),
                _ => format!("{}::VALUE", self.rng.pick(&["Config", "Limits", "Defaults"])),
            };
        }
        match self.rng.below(28) {
            0 => format!(
                "({} {} {})",
                self.expr(depth - 1),
                self.rng.pick(&["+", "-", "*", "/", "%", "==", "!=", "<", ">=", "&&", "||", "<<", ">>", "&", "|", "^"]),
                self.expr(depth - 1)
            ),
            1 => format!("({} as {})", self.expr(depth - 1), self.cast_ty(depth - 1)),
            2 => format!(
                "{}({}, {})",
                self.rng.pick(&["compute", "convert", "make_value", "crate::util::run"]),
                self.expr(depth - 1),
                self.expr(depth - 1)
            ),
            3 => format!(
                "({}).{}({})",
                self.expr(depth - 1),
                self.rng.pick(&["clone", "len", "map", "unwrap_or", "to_string"]),
                self.expr(depth - 1)
            ),
            4 => format!("({})[{}]", self.expr(depth - 1), self.expr(0)),
            5 => format!("({}).{}", self.expr(depth - 1), self.rng.pick(&["x", "y", "0", "1", "value"])),
            6 => format!("[{}, {}, {}]", self.expr(depth - 1), self.expr(depth - 1), self.expr(depth - 1)),
            7 => format!("[{}; {}]", self.expr(depth - 1), self.rng.pick(&["2", "4", "N"])),
            8 => format!("({}, {})", self.expr(depth - 1), self.expr(depth - 1)),
            9 => format!("&({})", self.expr(depth - 1)),
            10 => format!("&mut ({})", self.expr(depth - 1)),
            11 => format!("&raw const {}", self.ident()),
            12 => format!("*({})", self.expr(depth - 1)),
            13 => format!("-({})", self.expr(depth - 1)),
            14 => format!("!({})", self.expr(depth - 1)),
            15 => format!(
                "if ({}) {{ {} }} else {{ {} }}",
                self.expr(depth - 1),
                self.expr(depth - 1),
                self.expr(depth - 1)
            ),
            16 => format!(
                "if let {} = ({}) && ({}) {{ {} }} else {{ {} }}",
                self.pat_cond(),
                self.expr(depth - 1),
                self.expr(0),
                self.expr(depth - 1),
                self.expr(depth - 1)
            ),
            17 => format!(
                "match ({}) {{ {} if ({}) => {}, _ => {} }}",
                self.expr(depth - 1),
                self.pat(depth - 1),
                self.expr(0),
                self.expr(depth - 1),
                self.expr(depth - 1)
            ),
            18 => format!(
                "|{}: {}| {}",
                self.ident(),
                self.ty_closure(),
                self.expr(depth - 1)
            ),
            19 => format!(
                "async move |{}: {}| {}",
                self.ident(),
                self.ty_closure(),
                self.expr(depth - 1)
            ),
            20 => format!("async move {{ {} }}", self.expr(depth - 1)),
            21 => format!("unsafe {{ {} }}", self.expr(depth - 1)),
            22 => format!("const {{ {} }}", self.expr(depth - 1)),
            23 => format!("{{ let {} = {}; {} }}", self.ident(), self.expr(depth - 1), self.expr(depth - 1)),
            24 => format!("({})?", self.expr(depth - 1)),
            25 => format!("({}).await", self.expr(depth - 1)),
            26 => format!(
                "Point {{ x: {}, ..{} }}",
                self.expr(depth - 1),
                self.ident()
            ),
            _ => format!(
                "format!(\"{{}}:{{}}\", {}, {})",
                self.expr(depth - 1),
                self.expr(depth - 1)
            ),
        }
    }

    fn stmt(&mut self, depth: usize) -> String {
        match self.rng.below(9) {
            0 => format!(
                "let {}: {} = ({});",
                self.pat_simple(),
                self.ty_nested(depth),
                self.expr(depth)
            ),
            1 => format!(
                "let {} = ({}) else {{ return {}; }};",
                self.pat_simple(),
                self.expr(depth),
                self.expr(0)
            ),
            2 => format!("{} = {};", self.ident(), self.expr(depth)),
            3 => format!("{} += {};", self.ident(), self.expr(depth)),
            4 => format!("{};", self.expr(depth)),
            5 => format!(
                "for {} in ({}) {{ let _ = {}; }}",
                self.pat_simple(),
                self.expr(depth),
                self.ident()
            ),
            6 => format!(
                "while let {} = ({}) && ({}) {{ break; }}",
                self.pat_cond(),
                self.expr(depth),
                self.expr(0)
            ),
            7 => {
                let id = self.id;
                format!("struct Local{} {{ value: {} }}", id, self.ty(depth))
            }
            _ => {
                let id = self.id;
                format!("macro_rules! local{} {{ () => {{ {} }} }}", id, self.expr(0))
            }
        }
    }

    fn meta_attr(&mut self) -> String {
        match self.rng.below(10) {
            0 => "#[derive(Debug, Clone)]".into(),
            1 => "#[cfg_attr(feature = \"serde\", derive(Debug))]".into(),
            2 => "#[cfg_attr(feature = r#\"x, y\"#, derive(Clone))]".into(),
            3 => "#[repr(C, align(8))]".into(),
            4 => "#[doc = \" generated docs \"]".into(),
            5 => "#[doc = r#\" raw generated docs \"#]".into(),
            6 => "#[custom(name = \"value\", nested(flag, count = 3))]".into(),
            7 => "#[custom(rename = r#\"a,b\"#, values = [1, 2])]".into(),
            8 => "#[inline]".into(),
            _ => "#[allow(dead_code)]".into(),
        }
    }

    fn generics(&mut self) -> (String, String) {
        match self.rng.below(7) {
            0 => (String::new(), String::new()),
            1 => ("<'a, T: Clone + Send>".into(), String::new()),
            2 => (
                "<T = u8, const N: usize = 3>".into(),
                "where T: Clone".into(),
            ),
            3 => (
                "<'a, T, const B: bool = true, const C: char = 'x'>".into(),
                "where T: Iterator<Item = &'a str>".into(),
            ),
            4 => (
                "<T: Trait<Item: Clone>>".into(),
                "where T::Item: Send".into(),
            ),
            5 => ("<'a: 'b, 'b, T: ?Sized>".into(), String::new()),
            _ => (
                "<T: for<'a> Fn(&'a str) -> &'a str>".into(),
                String::new(),
            ),
        }
    }

    fn item(&mut self, index: usize) -> String {
        let name = format!("Generated{index}_{}", self.id);
        self.id += 1;
        let attr = if self.rng.chance(1, 3) {
            format!("{}\n", self.meta_attr())
        } else {
            String::new()
        };
        match self.rng.below(11) {
            0 => {
                let (generics, where_clause) = self.generics();
                format!(
                    "{attr}pub struct {name}{generics} {where_clause} {{ pub value: {}, pub other: {} }}",
                    self.ty(2),
                    self.ty(1)
                )
            }
            1 => format!(
                "{attr}pub enum {name} {{ Unit, Tuple({}), Named {{ value: {} }}, Discr = {} }}",
                self.ty(2),
                self.ty(1),
                self.rng.below(20)
            ),
            2 => {
                let (generics, where_clause) = self.generics();
                let mut body = String::new();
                for _ in 0..(1 + self.rng.below(3)) {
                    body.push_str(&self.stmt(2));
                    body.push('\n');
                }
                format!(
                    "{attr}pub fn generated_{index}{generics}(input: {}, other: {}) -> {} {where_clause} {{ {body} {} }}",
                    self.ty(2),
                    self.ty(1),
                    self.ty(2),
                    self.expr(2)
                )
            }
            3 => format!(
                "{attr}pub trait {name}: {} {{ type Item<'a> where Self: 'a; const NAME: &'static str; fn get(&self) -> {}; }}",
                self.bounds(1),
                self.ty(1)
            ),
            4 => format!(
                "{attr}impl {name} {{ pub fn new(value: {}) -> Self {{ Self {{ value }} }} }} struct {name} {{ value: {} }}",
                self.ty(1),
                self.ty(1)
            ),
            5 => format!(
                "{attr}pub type {name} = {};",
                self.ty(3)
            ),
            6 => format!(
                "{attr}pub const {name}: {} = ({});",
                self.ty_nested(1),
                self.expr(2)
            ),
            7 => format!(
                "{attr}pub static {name}: {} = ({});",
                self.ty_nested(1),
                self.expr(1)
            ),
            8 => format!(
                "pub use std::collections::{{HashMap as Map{index}, BTreeMap, self}};"
            ),
            9 => format!(
                "{attr}pub mod module_{index} {{ pub struct Inner {{ pub value: {} }} pub fn make() -> Inner {{ Inner {{ value: {} }} }} }}",
                self.ty(1),
                self.expr(1)
            ),
            _ => format!(
                "{attr}pub union {name} {{ pub int: u32, pub float: f32 }}"
            ),
        }
    }

    fn file(&mut self, index: usize) -> String {
        let mut out = String::new();
        if self.rng.chance(1, 5) {
            out.push_str("#![allow(dead_code)]\n");
        }
        if self.rng.chance(1, 7) {
            out.push_str("#![doc = \" generated crate \"]\n");
        }
        out.push_str("pub struct Point { pub x: i32, pub y: i32 }\n");
        out.push_str("pub trait Trait { type Assoc; const FLAG: bool; }\n");
        let items = 2 + self.rng.below(3);
        for item_index in 0..items {
            out.push_str(&self.item(index * 10 + item_index));
            out.push_str("\n\n");
        }
        out
    }
}

fn write_file(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create output directory");
    }
    fs::write(path, text).expect("write generated file");
}

fn grammar(outdir: &Path, seed: u64, count: usize) {
    fs::create_dir_all(outdir).expect("create grammar output directory");
    let mut manifest = String::from("file\tseed\tindex\n");
    for index in 0..count {
        // Derive an independent stream per file from the committed
        // master seed so adding files at the end does not rewrite
        // earlier cases.
        let file_seed = seed ^ (index as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut gen = Gen {
            rng: Rng::new(file_seed),
            id: index * 100,
        };
        let name = format!("grammar-{:05}.rs", index + 1);
        write_file(&outdir.join(&name), &gen.file(index));
        manifest.push_str(&format!("{name}\t{seed}\t{index}\n"));
    }
    write_file(&outdir.join("manifest.tsv"), &manifest);
}

#[derive(Clone, Debug)]
struct Token {
    kind: &'static str,
    text: String,
}

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn is_ident_continue(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

fn scan_quoted(chars: &[char], mut i: usize) -> usize {
    // chars[i] is the opening quote.
    i += 1;
    while i < chars.len() {
        match chars[i] {
            '\\' => i += 2,
            '"' => return i + 1,
            _ => i += 1,
        }
    }
    i
}

fn scan_raw_string(chars: &[char], start: usize, prefix_len: usize) -> Option<usize> {
    let mut i = start + prefix_len;
    let mut hashes = 0usize;
    while i < chars.len() && chars[i] == '#' {
        hashes += 1;
        i += 1;
    }
    if i >= chars.len() || chars[i] != '"' {
        return None;
    }
    i += 1;
    while i < chars.len() {
        if chars[i] == '"' {
            let mut ok = true;
            for offset in 0..hashes {
                if chars.get(i + 1 + offset) != Some(&'#') {
                    ok = false;
                    break;
                }
            }
            if ok {
                return Some(i + 1 + hashes);
            }
        }
        i += 1;
    }
    Some(i)
}

fn scan_char_literal(chars: &[char], start: usize) -> Option<usize> {
    // A lifetime is 'ident with no closing quote in the char-literal
    // position. Escaped and single-character forms are literals.
    if chars.get(start + 1) == Some(&'\\') {
        let mut i = start + 2;
        if chars.get(i) == Some(&'u') && chars.get(i + 1) == Some(&'{') {
            while i < chars.len() && chars[i] != '}' {
                i += 1;
            }
            i += 1;
        } else if chars.get(i) == Some(&'x') {
            i += 3;
        } else {
            i += 1;
        }
        if chars.get(i) == Some(&'\'') {
            return Some(i + 1);
        }
        return None;
    }
    if start + 2 < chars.len() && chars[start + 2] == '\'' {
        return Some(start + 3);
    }
    None
}

fn tokenize_source(source: &str) -> Vec<Token> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0usize;

    // Keep a shebang as one token; joining it later with a newline
    // preserves its position at the start of the mutated file.
    if source.starts_with("#!") && !source.starts_with("#![") {
        let end = source.find('\n').unwrap_or(source.len());
        tokens.push(Token {
            kind: "shebang",
            text: source[..end].to_string(),
        });
        i = source[..end].chars().count();
    }

    const PUNCT3: &[&str] = &["<<=", ">>=", "..=", "..."];
    const PUNCT2: &[&str] = &[
        "::", "->", "=>", "..", "<<", ">>", "<=", ">=", "==", "!=", "&&", "||", "+=", "-=",
        "*=", "/=", "%=", "&=", "|=", "^=",
    ];

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let start = i;

        // Comments (including doc comments) are single tokens.
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            tokens.push(Token {
                kind: "comment",
                text: chars[start..i].iter().collect(),
            });
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            let mut depth = 0usize;
            while i < chars.len() {
                if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            tokens.push(Token {
                kind: "comment",
                text: chars[start..i].iter().collect(),
            });
            continue;
        }

        // Raw strings and raw identifiers.
        let rest: String = chars[i..].iter().take(4).collect();
        let raw_prefix = if rest.starts_with("br#") || rest.starts_with("br\"") {
            Some(2)
        } else if rest.starts_with("cr#") || rest.starts_with("cr\"") {
            Some(2)
        } else if rest.starts_with("r#") || rest.starts_with("r\"") {
            Some(1)
        } else {
            None
        };
        if let Some(prefix_len) = raw_prefix {
            if let Some(end) = scan_raw_string(&chars, i, prefix_len) {
                tokens.push(Token {
                    kind: "literal",
                    text: chars[start..end].iter().collect(),
                });
                i = end;
                continue;
            }
            if rest.starts_with("r#")
                && chars.get(i + 2).map_or(false, |next| is_ident_start(*next))
            {
                i += 2;
                while i < chars.len() && is_ident_continue(chars[i]) {
                    i += 1;
                }
                tokens.push(Token {
                    kind: "ident",
                    text: chars[start..i].iter().collect(),
                });
                continue;
            }
        }

        // Prefixed quoted strings / byte chars.
        if (c == 'b' || c == 'c') && chars.get(i + 1) == Some(&'"') {
            let end = scan_quoted(&chars, i + 1);
            tokens.push(Token {
                kind: "literal",
                text: chars[start..end].iter().collect(),
            });
            i = end;
            continue;
        }
        if c == 'b' && chars.get(i + 1) == Some(&'\'') {
            if let Some(end) = scan_char_literal(&chars, i + 1) {
                tokens.push(Token {
                    kind: "literal",
                    text: chars[start..end].iter().collect(),
                });
                i = end;
                continue;
            }
        }
        if c == '"' {
            let end = scan_quoted(&chars, i);
            tokens.push(Token {
                kind: "literal",
                text: chars[start..end].iter().collect(),
            });
            i = end;
            continue;
        }
        if c == '\'' {
            if let Some(end) = scan_char_literal(&chars, i) {
                tokens.push(Token {
                    kind: "literal",
                    text: chars[start..end].iter().collect(),
                });
                i = end;
            } else {
                i += 1;
                while i < chars.len() && is_ident_continue(chars[i]) {
                    i += 1;
                }
                tokens.push(Token {
                    kind: "lifetime",
                    text: chars[start..i].iter().collect(),
                });
            }
            continue;
        }
        if c.is_ascii_digit() {
            i += 1;
            while i < chars.len() {
                let next = chars[i];
                if next.is_alphanumeric() || next == '_' {
                    i += 1;
                } else if next == '.'
                    && chars.get(i + 1).map_or(false, |after| after.is_ascii_digit())
                {
                    i += 1;
                } else {
                    break;
                }
            }
            tokens.push(Token {
                kind: "literal",
                text: chars[start..i].iter().collect(),
            });
            continue;
        }
        if is_ident_start(c) {
            i += 1;
            while i < chars.len() && is_ident_continue(chars[i]) {
                i += 1;
            }
            tokens.push(Token {
                kind: "ident",
                text: chars[start..i].iter().collect(),
            });
            continue;
        }

        let remaining: String = chars[i..].iter().take(3).collect();
        if let Some(punct) = PUNCT3.iter().find(|punct| remaining.starts_with(**punct)) {
            i += punct.len();
            tokens.push(Token {
                kind: "punct",
                text: (*punct).to_string(),
            });
            continue;
        }
        let remaining2: String = chars[i..].iter().take(2).collect();
        if let Some(punct) = PUNCT2.iter().find(|punct| remaining2.starts_with(**punct)) {
            i += punct.len();
            tokens.push(Token {
                kind: "punct",
                text: (*punct).to_string(),
            });
            continue;
        }
        i += 1;
        tokens.push(Token {
            kind: "punct",
            text: c.to_string(),
        });
    }
    tokens
}

fn join_tokens(tokens: &[Token]) -> String {
    let mut out = String::new();
    for (index, token) in tokens.iter().enumerate() {
        if index > 0 {
            out.push(' ');
        }
        out.push_str(&token.text);
        if token.kind == "comment" && token.text.starts_with("//") {
            out.push('\n');
        }
        if token.kind == "shebang" {
            out.push('\n');
        }
    }
    out.push('\n');
    out
}

fn collect_snippets(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let entries = fs::read_dir(dir).expect("read snippet directory");
    for entry in entries {
        let path = entry.expect("snippet entry").path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            files.push(path);
        }
    }
    files.sort();
    files
}

fn mutation(snippet_dir: &Path, outdir: &Path, seed: u64, count: usize) {
    fs::create_dir_all(outdir).expect("create mutation output directory");
    let snippets = collect_snippets(snippet_dir);
    assert!(!snippets.is_empty(), "no .rs snippets found");

    // Tokenize each snippet once; BTreeMap keeps the manifest and
    // source selection deterministic.
    let mut tokenized: BTreeMap<String, Vec<Token>> = BTreeMap::new();
    for path in &snippets {
        let source = fs::read_to_string(path).expect("read snippet");
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .expect("snippet file name")
            .to_string();
        tokenized.insert(name, tokenize_source(&source));
    }
    let names: Vec<String> = tokenized.keys().cloned().collect();

    let punct_pool = [
        "+", "-", "*", "/", "%", "==", "!=", "<", ">", "<=", ">=", "&&", "||", "&", "|",
        "^", "<<", ">>", "=", "+=", "->", "=>", "::", ".", ",", ";", ":", "?", "!", "#",
        "@", "$", "~", "..", "..=", "...",
    ];
    let ident_pool = [
        "alpha", "beta", "value", "item", "count", "mut", "ref", "move", "async", "const",
        "unsafe", "where", "impl", "trait", "struct", "enum", "fn", "let", "match", "if",
        "else", "for", "while", "loop", "return", "break", "continue", "gen", "yield",
        "r#move", "Self", "self", "super", "crate",
    ];
    let literal_pool = [
        "0", "1", "42u32", "0x2a", "2.5f64", "true", "false", "'x'", "\"mutated\"",
        "r#\"raw, mutated\"#", "b\"bytes\"", "c\"cstr\"",
    ];

    let mut manifest =
        String::from("file\tseed\tindex\tsource\top\ttoken_index\told\tnew\n");
    for index in 0..count {
        let file_seed = seed ^ (index as u64).wrapping_mul(0xd1b5_4a32_d192_ed03);
        let mut rng = Rng::new(file_seed);
        let source_name = names[rng.below(names.len())].clone();
        let mut tokens = tokenized[&source_name].clone();
        assert!(!tokens.is_empty(), "snippet tokenized to nothing");
        let token_index = rng.below(tokens.len());
        let old = tokens[token_index].text.clone();
        let op_roll = rng.below(100);
        let (op, new_text) = if op_roll < 25 {
            tokens.remove(token_index);
            ("delete", String::new())
        } else if op_roll < 45 {
            let duplicate = tokens[token_index].clone();
            tokens.insert(token_index, duplicate);
            ("duplicate", old.clone())
        } else if op_roll < 60 && token_index + 1 < tokens.len() {
            tokens.swap(token_index, token_index + 1);
            ("swap", tokens[token_index].text.clone())
        } else {
            let kind = tokens[token_index].kind;
            let replacement = match kind {
                "punct" => rng.pick(&punct_pool).to_string(),
                "ident" | "lifetime" => {
                    if kind == "lifetime" {
                        rng.pick(&["'a", "'b", "'static", "'_"]).to_string()
                    } else {
                        rng.pick(&ident_pool).to_string()
                    }
                }
                "literal" => rng.pick(&literal_pool).to_string(),
                _ => {
                    tokens.remove(token_index);
                    String::new()
                }
            };
            if replacement.is_empty() {
                ("delete", replacement)
            } else {
                tokens[token_index].text = replacement.clone();
                ("replace", replacement)
            }
        };
        let name = format!("mutation-{:05}.rs", index + 1);
        write_file(&outdir.join(&name), &join_tokens(&tokens));
        let clean = |text: &str| text.replace(['\t', '\n', '\r'], " ");
        manifest.push_str(&format!(
            "{name}\t{seed}\t{index}\t{source_name}\t{op}\t{token_index}\t{}\t{}\n",
            clean(&old),
            clean(&new_text)
        ));
    }
    write_file(&outdir.join("manifest.tsv"), &manifest);
}

fn usage() -> ! {
    eprintln!(
        "usage:\n  syn-fuzzgen grammar <outdir> <seed> <count>\n  syn-fuzzgen mutation <snippet-dir> <outdir> <seed> <count>"
    );
    exit(2)
}

fn parse_u64(text: &str) -> u64 {
    text.parse().unwrap_or_else(|_| usage())
}

fn parse_usize(text: &str) -> usize {
    text.parse().unwrap_or_else(|_| usage())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(|arg| arg.as_str()) {
        Some("grammar") if args.len() == 5 => {
            grammar(
                Path::new(&args[2]),
                parse_u64(&args[3]),
                parse_usize(&args[4]),
            );
        }
        Some("mutation") if args.len() == 6 => {
            mutation(
                Path::new(&args[2]),
                Path::new(&args[3]),
                parse_u64(&args[4]),
                parse_usize(&args[5]),
            );
        }
        _ => usage(),
    }
}
