//! Word offsets of the WGSL structs in wgsl/00_types.wgsl (every scalar is 32 bits wide),
//! so the host never hard-codes a field position.
use std::collections::HashMap;
#[derive(Clone)]
pub struct Field { pub name: String, pub ofs: usize, pub elem: usize, pub words: usize, pub ty: String }
pub struct Layout { pub structs: HashMap<String, (Vec<Field>, usize)> }
fn strip(s: &str) -> String { s.lines().map(|l| l.split("//").next().unwrap()).collect::<Vec<_>>().join("\n") }
impl Layout {
    pub fn parse(src: &str) -> Layout {
        let src = strip(src);
        let mut consts: HashMap<String, usize> = HashMap::new();
        for l in src.lines() {
            if let Some(r) = l.strip_prefix("const ") {
                if let Some((n, v)) = r.split_once('=') {
                    if let Ok(v) = v.trim().trim_end_matches(';').parse::<usize>() { consts.insert(n.trim().into(), v); }
                }
            }
        }
        let mut lay = Layout { structs: HashMap::new() };
        let mut rest = src.as_str();
        while let Some(i) = rest.find("struct ") {
            rest = &rest[i + 7..];
            let b = rest.find('{').unwrap(); let e = rest.find('}').unwrap();
            let name = rest[..b].trim().to_string(); let body = &rest[b + 1..e];
            rest = &rest[e..];
            let mut fields = vec![]; let mut ofs = 0;
            // split on commas outside <>
            let mut depth = 0; let mut cur = String::new(); let mut parts = vec![];
            for c in body.chars() {
                match c { '<' => depth += 1, '>' => depth -= 1, _ => {} }
                if c == ',' && depth == 0 { parts.push(std::mem::take(&mut cur)); } else { cur.push(c); }
            }
            parts.push(cur);
            for p in parts {
                let Some((n, t)) = p.split_once(':') else { continue };
                let t: String = t.split_whitespace().collect();
                let (elem, words, ty) = lay.size(&t, &consts);
                fields.push(Field { name: n.trim().into(), ofs, elem, words, ty });
                ofs += words;
            }
            lay.structs.insert(name, (fields, ofs));
        }
        lay
    }
    fn size(&self, t: &str, consts: &HashMap<String, usize>) -> (usize, usize, String) {
        if t == "i32" || t == "u32" { return (1, 1, t.into()); }
        if let Some(r) = t.strip_prefix("array<") {
            let (et, n) = r.trim_end_matches('>').rsplit_once(',').unwrap();
            let n = n.parse::<usize>().unwrap_or_else(|_| consts[n]);
            let (_, w, ty) = self.size(et, consts);
            return (w, w * n, ty);
        }
        let w = self.structs.get(t).unwrap_or_else(|| panic!("type {t}")).1;
        (w, w, t.into())
    }
    pub fn words(&self, s: &str) -> usize { self.structs[s].1 }
    pub fn f(&self, s: &str, f: &str) -> &Field {
        self.structs[s].0.iter().find(|x| x.name == f).unwrap_or_else(|| panic!("{s}.{f}"))
    }
    pub fn ofs(&self, s: &str, f: &str) -> usize { self.f(s, f).ofs }
}
