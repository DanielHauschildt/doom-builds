//! Minimal JSON reader for the data tables (no external crates available).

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
    pub fn parse(s: &str) -> Json {
        let b = s.as_bytes();
        let mut p = 0usize;
        let v = parse_value(b, &mut p);
        v
    }
    pub fn get(&self, key: &str) -> &Json {
        static NULL: Json = Json::Null;
        if let Json::Obj(v) = self {
            for (k, x) in v {
                if k == key {
                    return x;
                }
            }
        }
        &NULL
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
    pub fn s(&self) -> &str {
        match self {
            Json::Str(s) => s,
            _ => "",
        }
    }
    pub fn opt_s(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn b(&self) -> bool {
        matches!(self, Json::Bool(true))
    }
    pub fn is_null(&self) -> bool {
        matches!(self, Json::Null)
    }
}

fn ws(b: &[u8], p: &mut usize) {
    while *p < b.len() && (b[*p] as char).is_ascii_whitespace() {
        *p += 1;
    }
}

fn parse_value(b: &[u8], p: &mut usize) -> Json {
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
                let k = match parse_value(b, p) {
                    Json::Str(s) => s,
                    _ => panic!("json key"),
                };
                ws(b, p);
                assert_eq!(b[*p], b':');
                *p += 1;
                let x = parse_value(b, p);
                v.push((k, x));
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
                v.push(parse_value(b, p));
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
                    let c = b[*p];
                    *p += 1;
                    match c {
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'u' => {
                            let h = std::str::from_utf8(&b[*p..*p + 4]).unwrap();
                            *p += 4;
                            let cp = u32::from_str_radix(h, 16).unwrap();
                            let ch = char::from_u32(cp).unwrap_or('?');
                            let mut buf = [0u8; 4];
                            out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                        }
                        c => out.push(c),
                    }
                } else {
                    out.push(b[*p]);
                    *p += 1;
                }
            }
            *p += 1;
            Json::Str(String::from_utf8_lossy(&out).into_owned())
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
            let s = std::str::from_utf8(&b[st..*p]).unwrap();
            Json::Num(s.parse::<f64>().unwrap())
        }
    }
}
