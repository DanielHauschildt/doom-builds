//! Minimal JSON reader for data/*.json (used by build.rs and the host).
#![allow(dead_code)]
#[derive(Debug, Clone)]
pub enum J { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<J>), Obj(Vec<(String, J)>) }
static NULL: J = J::Null;
impl J {
    pub fn get(&self, k: &str) -> &J {
        if let J::Obj(o) = self { for (n, v) in o { if n == k { return v; } } }
        &NULL
    }
    pub fn arr(&self) -> &[J] { if let J::Arr(a) = self { a } else { &[] } }
    pub fn obj(&self) -> &[(String, J)] { if let J::Obj(a) = self { a } else { &[] } }
    pub fn int(&self) -> i32 {
        match self { J::Num(n) => *n as i64 as i32, J::Bool(b) => *b as i32, _ => 0 }
    }
    pub fn str(&self) -> &str { if let J::Str(s) = self { s } else { "" } }
}
pub fn parse(s: &str) -> J { let b = s.as_bytes(); let mut p = 0; val(b, &mut p) }
fn ws(b: &[u8], p: &mut usize) { while *p < b.len() && b[*p].is_ascii_whitespace() { *p += 1; } }
fn val(b: &[u8], p: &mut usize) -> J {
    ws(b, p);
    match b[*p] {
        b'{' => {
            *p += 1; let mut o = vec![];
            loop {
                ws(b, p);
                if b[*p] == b'}' { *p += 1; return J::Obj(o); }
                if b[*p] == b',' { *p += 1; continue; }
                let k = string(b, p); ws(b, p); assert_eq!(b[*p], b':'); *p += 1;
                let v = val(b, p); o.push((k, v));
            }
        }
        b'[' => {
            *p += 1; let mut a = vec![];
            loop {
                ws(b, p);
                if b[*p] == b']' { *p += 1; return J::Arr(a); }
                if b[*p] == b',' { *p += 1; continue; }
                a.push(val(b, p));
            }
        }
        b'"' => J::Str(string(b, p)),
        b't' => { *p += 4; J::Bool(true) }
        b'f' => { *p += 5; J::Bool(false) }
        b'n' => { *p += 4; J::Null }
        _ => {
            let s = *p;
            while *p < b.len() && matches!(b[*p], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') { *p += 1; }
            J::Num(std::str::from_utf8(&b[s..*p]).unwrap().parse().unwrap())
        }
    }
}
fn string(b: &[u8], p: &mut usize) -> String {
    assert_eq!(b[*p], b'"'); *p += 1;
    let mut out: Vec<u8> = vec![];
    while b[*p] != b'"' {
        if b[*p] == b'\\' {
            *p += 1;
            match b[*p] {
                b'n' => out.push(b'\n'), b't' => out.push(b'\t'), b'r' => out.push(b'\r'),
                b'u' => {
                    let h = u32::from_str_radix(std::str::from_utf8(&b[*p + 1..*p + 5]).unwrap(), 16).unwrap();
                    *p += 4;
                    let mut t = [0u8; 4];
                    out.extend_from_slice(char::from_u32(h).unwrap_or('?').encode_utf8(&mut t).as_bytes());
                }
                c => out.push(c),
            }
            *p += 1;
        } else { out.push(b[*p]); *p += 1; }
    }
    *p += 1;
    String::from_utf8(out).unwrap()
}
/// Action names in states.json, sorted; ACT_<name> = index + 1.
pub fn actions(states: &J) -> Vec<String> {
    let mut v: Vec<String> = states.get("data").arr().iter().filter_map(|s| {
        if let J::Str(a) = s.get("action") { Some(a.clone()) } else { None }
    }).collect();
    v.sort(); v.dedup(); v
}
