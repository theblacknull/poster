//! JSON tối giản: giữ thứ tự khoá, đủ cho API và file dữ liệu.
#![allow(dead_code)]
use std::fmt::Write;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum V { #[default] Null, Bool(bool), Num(f64), Str(String), Arr(Vec<V>), Obj(Vec<(String, V)>) }
use V::*;
static NULL: V = Null;

impl From<&str> for V { fn from(s: &str) -> V { Str(s.into()) } }
impl From<String> for V { fn from(s: String) -> V { Str(s) } }
impl From<&String> for V { fn from(s: &String) -> V { Str(s.clone()) } }
impl From<bool> for V { fn from(b: bool) -> V { Bool(b) } }
impl From<f64> for V { fn from(n: f64) -> V { Num(n) } }
impl From<i64> for V { fn from(n: i64) -> V { Num(n as f64) } }
impl From<i32> for V { fn from(n: i32) -> V { Num(n as f64) } }
impl From<usize> for V { fn from(n: usize) -> V { Num(n as f64) } }
impl From<Vec<V>> for V { fn from(a: Vec<V>) -> V { Arr(a) } }
impl From<&V> for V { fn from(v: &V) -> V { v.clone() } }
impl<T: Into<V>> From<Option<T>> for V { fn from(o: Option<T>) -> V { o.map_or(Null, Into::into) } }

#[macro_export]
macro_rules! obj { ($($k:expr => $v:expr),* $(,)?) => { $crate::json::V::Obj(vec![$(($k.to_string(), $crate::json::V::from($v))),*]) } }
#[macro_export]
macro_rules! arr { ($($v:expr),* $(,)?) => { $crate::json::V::Arr(vec![$($crate::json::V::from($v)),*]) } }

impl V {
    pub fn get(&self, k: &str) -> &V { if let Obj(o) = self { o.iter().find(|(n, _)| n == k).map_or(&NULL, |(_, v)| v) } else { &NULL } }
    pub fn at(&self, path: &str) -> &V { path.split('.').fold(self, |v, k| v.get(k)) }
    pub fn has(&self, k: &str) -> bool { matches!(self, Obj(o) if o.iter().any(|(n, _)| n == k)) }
    pub fn s(&self, k: &str) -> &str { self.get(k).str() }
    pub fn str(&self) -> &str { if let Str(s) = self { s } else { "" } }
    pub fn b(&self, k: &str) -> bool { *self.get(k) == Bool(true) }
    pub fn n(&self, k: &str) -> Option<f64> { self.get(k).num() }
    pub fn i(&self, k: &str) -> i64 { self.n(k).unwrap_or(0.0) as i64 }
    pub fn num(&self) -> Option<f64> { if let Num(n) = self { Some(*n) } else { None } }
    pub fn is_null(&self) -> bool { *self == Null }
    pub fn list(&self) -> &[V] { if let Arr(a) = self { a } else { &[] } }
    pub fn pairs(&self) -> &[(String, V)] { if let Obj(o) = self { o } else { &[] } }
    pub fn list_mut(&mut self) -> &mut Vec<V> { if !matches!(self, Arr(_)) { *self = Arr(vec![]) } if let Arr(a) = self { a } else { unreachable!() } }
    /// Phần tử con, tạo mới (Null) nếu chưa có.
    pub fn sub(&mut self, k: &str) -> &mut V {
        if !matches!(self, Obj(_)) { *self = Obj(vec![]) }
        let Obj(o) = self else { unreachable!() };
        let i = o.iter().position(|(n, _)| n == k).unwrap_or_else(|| { o.push((k.into(), Null)); o.len() - 1 });
        &mut o[i].1
    }
    pub fn set(&mut self, k: &str, v: impl Into<V>) -> &mut V { *self.sub(k) = v.into(); self }
    pub fn del(&mut self, k: &str) -> &mut V { if let Obj(o) = self { o.retain(|(n, _)| n != k) } self }
    pub fn with(mut self, k: &str, v: impl Into<V>) -> V { self.set(k, v); self }
    /// Gộp sâu; null xoá khoá.
    pub fn merge(&mut self, patch: &V) {
        if let Obj(p) = patch {
            for (k, v) in p {
                if v.is_null() { self.del(k); } else if matches!(v, Obj(_)) && matches!(self.get(k), Obj(_)) { self.sub(k).merge(v) } else { self.set(k, v); }
            }
        }
    }
    pub fn dump(&self) -> String { let mut s = String::new(); self.write(&mut s); s }
    fn write(&self, o: &mut String) {
        match self {
            Null => o.push_str("null"),
            Bool(b) => o.push_str(if *b { "true" } else { "false" }),
            Num(n) if !n.is_finite() => o.push_str("null"),
            Num(n) if n.fract() == 0.0 && n.abs() < 9e15 => { let _ = write!(o, "{}", *n as i64); }
            Num(n) => { let _ = write!(o, "{n}"); }
            Str(s) => quote(s, o),
            Arr(a) => { o.push('['); for (i, v) in a.iter().enumerate() { if i > 0 { o.push(',') } v.write(o) } o.push(']') }
            Obj(m) => { o.push('{'); for (i, (k, v)) in m.iter().enumerate() { if i > 0 { o.push(',') } quote(k, o); o.push(':'); v.write(o) } o.push('}') }
        }
    }
}
fn quote(s: &str, o: &mut String) {
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"), '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"),
            // U+2028/2029 hợp lệ trong JSON; ký tự điều khiển thì phải thoát.
            c if (c as u32) < 0x20 => { let _ = write!(o, "\\u{:04x}", c as u32); }
            c => o.push(c),
        }
    }
    o.push('"');
}

struct P<'a> { b: &'a [u8], i: usize, depth: u32 }
pub fn parse(s: &str) -> Option<V> {
    let mut p = P { b: s.as_bytes(), i: 0, depth: 0 };
    if s.starts_with('\u{feff}') { p.i = 3 }
    let v = p.value()?;
    p.ws();
    (p.i == p.b.len()).then_some(v)
}
impl P<'_> {
    fn ws(&mut self) { while matches!(self.b.get(self.i), Some(b' ' | b'\n' | b'\r' | b'\t')) { self.i += 1 } }
    fn eat(&mut self, c: u8) -> Option<()> { self.ws(); (self.b.get(self.i) == Some(&c)).then(|| self.i += 1) }
    fn word(&mut self, w: &str, v: V) -> Option<V> { self.b[self.i..].starts_with(w.as_bytes()).then(|| { self.i += w.len(); v }) }
    fn value(&mut self) -> Option<V> {
        self.ws();
        match *self.b.get(self.i)? {
            b'n' => self.word("null", Null), b't' => self.word("true", Bool(true)), b'f' => self.word("false", Bool(false)),
            b'"' => self.string().map(Str),
            c @ (b'[' | b'{') => {
                // Chặn dữ liệu lồng quá sâu làm tràn ngăn xếp.
                self.depth += 1;
                if self.depth > 128 { return None }
                self.i += 1;
                let v = if c == b'[' { self.array() } else { self.object() };
                self.depth -= 1;
                v
            }
            _ => {
                let st = self.i;
                while matches!(self.b.get(self.i), Some(b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')) { self.i += 1 }
                std::str::from_utf8(&self.b[st..self.i]).ok()?.parse().ok().map(Num)
            }
        }
    }
    fn array(&mut self) -> Option<V> {
        let mut a = vec![];
        if self.eat(b']').is_some() { return Some(Arr(a)) }
        loop { a.push(self.value()?); if self.eat(b',').is_none() { self.eat(b']')?; return Some(Arr(a)) } }
    }
    fn object(&mut self) -> Option<V> {
        let mut o: Vec<(String, V)> = vec![];
        if self.eat(b'}').is_some() { return Some(Obj(o)) }
        loop {
            self.ws();
            let k = self.string()?;
            self.eat(b':')?;
            o.push((k, self.value()?));
            if self.eat(b',').is_none() { self.eat(b'}')?; return Some(Obj(o)) }
        }
    }
    fn hex(&mut self) -> Option<u32> { let h = std::str::from_utf8(self.b.get(self.i..self.i + 4)?).ok()?; self.i += 4; u32::from_str_radix(h, 16).ok() }
    fn string(&mut self) -> Option<String> {
        if self.b.get(self.i) != Some(&b'"') { return None }
        self.i += 1;
        let mut out: Vec<u8> = vec![];
        loop {
            let st = self.i;
            while !matches!(self.b.get(self.i)?, b'"' | b'\\') { self.i += 1 }
            out.extend_from_slice(&self.b[st..self.i]);
            self.i += 1;
            if self.b[self.i - 1] == b'"' { return String::from_utf8(out).ok() }
            let e = *self.b.get(self.i)?;
            self.i += 1;
            let c = match e {
                b'n' => '\n', b't' => '\t', b'r' => '\r', b'b' => '\u{8}', b'f' => '\u{c}',
                b'u' => {
                    let mut u = self.hex()?;
                    if (0xD800..0xDC00).contains(&u) && self.b[self.i..].starts_with(b"\\u") {
                        let save = self.i;
                        self.i += 2;
                        let l = self.hex()?;
                        if (0xDC00..0xE000).contains(&l) { u = 0x10000 + ((u - 0xD800) << 10) + (l - 0xDC00) } else { self.i = save }
                    }
                    char::from_u32(u).unwrap_or('\u{fffd}')
                }
                c => c as char,
            };
            out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn roundtrip() {
        let s = r#"{"a":[1,-2.5,true,null,"x\n\"\\\u0001"],"b":{"c":"đậm 😀"},"d":1798269198598}"#;
        assert_eq!(parse(s).unwrap().dump(), s);
        assert_eq!(parse(r#""\ud83d\ude00\ud800x""#).unwrap().str(), "😀\u{fffd}x");
    }
    #[test] fn rejects_bad() { for s in ["", "{", "[1,]", "{\"a\"}", "1 2", "\"abc", "nul"] { assert!(parse(s).is_none(), "{s}") } assert!(parse(&"[".repeat(5000)).is_none()); }
    #[test] fn merges() {
        let mut a = parse(r#"{"x":{"a":1,"b":2},"y":1}"#).unwrap();
        a.merge(&parse(r#"{"x":{"b":null,"c":3},"y":{"z":1}}"#).unwrap());
        assert_eq!(a.dump(), r#"{"x":{"a":1,"c":3},"y":{"z":1}}"#);
    }
}
