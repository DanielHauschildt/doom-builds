//! Minimal JSON parser for the embedded data tables.
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> &Json {
        static NULL: Json = Json::Null;
        if let Json::Obj(v) = self {
            for (k, val) in v {
                if k == key {
                    return val;
                }
            }
        }
        &NULL
    }
    pub fn idx(&self, i: usize) -> &Json {
        static NULL: Json = Json::Null;
        match self {
            Json::Arr(v) => v.get(i).unwrap_or(&NULL),
            _ => &NULL,
        }
    }
    pub fn arr(&self) -> &[Json] {
        match self {
            Json::Arr(v) => v,
            _ => &[],
        }
    }
    pub fn obj(&self) -> &[(String, Json)] {
        match self {
            Json::Obj(v) => v,
            _ => &[],
        }
    }
    pub fn i(&self) -> i64 {
        match self {
            Json::Num(n) => *n as i64,
            Json::Bool(b) => *b as i64,
            _ => 0,
        }
    }
    pub fn opt_i(&self) -> Option<i64> {
        match self {
            Json::Num(n) => Some(*n as i64),
            _ => None,
        }
    }
    pub fn b(&self) -> bool {
        matches!(self, Json::Bool(true))
    }
    pub fn s(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn is_null(&self) -> bool {
        matches!(self, Json::Null)
    }
    pub fn to_map(&self) -> BTreeMap<String, Json> {
        self.obj().iter().cloned().collect()
    }
}

pub fn parse(s: &str) -> Json {
    let b = s.as_bytes();
    let mut p = 0usize;
    let v = value(b, &mut p);
    v
}

fn ws(b: &[u8], p: &mut usize) {
    while *p < b.len() && (b[*p] as char).is_ascii_whitespace() {
        *p += 1;
    }
}

fn value(b: &[u8], p: &mut usize) -> Json {
    ws(b, p);
    match b[*p] {
        b'{' => {
            *p += 1;
            let mut v = Vec::new();
            loop {
                ws(b, p);
                if b[*p] == b'}' {
                    *p += 1;
                    break;
                }
                let k = match value(b, p) {
                    Json::Str(s) => s,
                    _ => panic!("json key"),
                };
                ws(b, p);
                assert_eq!(b[*p], b':');
                *p += 1;
                let val = value(b, p);
                v.push((k, val));
                ws(b, p);
                if b[*p] == b',' {
                    *p += 1;
                }
            }
            Json::Obj(v)
        }
        b'[' => {
            *p += 1;
            let mut v = Vec::new();
            loop {
                ws(b, p);
                if b[*p] == b']' {
                    *p += 1;
                    break;
                }
                v.push(value(b, p));
                ws(b, p);
                if b[*p] == b',' {
                    *p += 1;
                }
            }
            Json::Arr(v)
        }
        b'"' => {
            *p += 1;
            let mut out: Vec<u8> = Vec::new();
            while b[*p] != b'"' {
                if b[*p] == b'\\' {
                    *p += 1;
                    match b[*p] {
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'u' => {
                            let h = std::str::from_utf8(&b[*p + 1..*p + 5]).unwrap();
                            let c = u32::from_str_radix(h, 16).unwrap();
                            let ch = char::from_u32(c).unwrap_or('?');
                            let mut buf = [0u8; 4];
                            out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                            *p += 4;
                        }
                        c => out.push(c),
                    }
                    *p += 1;
                } else {
                    out.push(b[*p]);
                    *p += 1;
                }
            }
            *p += 1;
            Json::Str(String::from_utf8(out).unwrap())
        }
        b't' => {
            *p += 4;
            Json::Bool(true)
        }
        b'f' => {
            *p += 5;
            Json::Bool(false)
        }
        b'n' => {
            *p += 4;
            Json::Null
        }
        _ => {
            let st = *p;
            while *p < b.len() && matches!(b[*p], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
                *p += 1;
            }
            Json::Num(std::str::from_utf8(&b[st..*p]).unwrap().parse().unwrap())
        }
    }
}
