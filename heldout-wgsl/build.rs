//! Concatenates the hand-written WGSL files, numbers the VM labels (`case q_X:`) and
//! emits named constants taken from data/*.json. No code is translated or generated.
#[path = "src/json.rs"]
mod json;
use std::{collections::{HashMap, HashSet}, env, fs, path::Path};

const SIM: &[&str] = &["00_types", "01_math", "02_maputl", "10_move", "11_mobj", "12_enemy", "13_weapon", "14_spec", "15_game"];
const KERNELS: &[(&str, &[&str])] = &[
    ("sim", SIM),
    ("post", &["00_types", "01_math", "02_maputl", "31_post"]),
    ("render", &["00_types", "01_math", "02_maputl", "30_render"]),
    ("ui", &["00_types", "01_math", "32_ui"]),
    ("hash", &["00_types", "02_maputl", "01_math", "20_hash"]),
];

fn load(f: &str) -> json::J {
    let p = format!("data/{f}.json");
    println!("cargo:rerun-if-changed={p}");
    json::parse(&fs::read_to_string(p).unwrap())
}

fn main() {
    println!("cargo:rerun-if-changed=wgsl");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/json.rs");
    let out = env::var("OUT_DIR").unwrap();
    let mut consts: Vec<(String, i64)> = vec![];
    let enums = load("enums"); let e = enums.get("data");
    for k in ["sprites", "states", "mobjtypes", "sfx", "music"] {
        let l = e.get(k).arr();
        assert!(!l.is_empty(), "enum {k}");
        for (i, n) in l.iter().enumerate() { consts.push((n.str().to_string(), i as i64)); }
    }
    for (k, v) in load("mobjflags").get("data").obj() { consts.push((k.clone(), v.int() as i64)); }
    let states = load("states");
    for (i, a) in json::actions(&states).iter().enumerate() { consts.push((format!("ACT_{a}"), i as i64 + 1)); }
    for (i, s) in load("strings").arr().iter().enumerate() { consts.push((format!("STR_{}", s.arr()[0].str()), i as i64)); }
    consts.push(("NUMMOBJTYPES".into(), load("mobjinfo").get("data").arr().len() as i64));
    let cmap: HashMap<&str, i64> = consts.iter().map(|(a, b)| (a.as_str(), *b)).collect();

    for (name, files) in KERNELS {
        let mut src = String::new();
        for f in *files {
            src += &format!("//---- {f}.wgsl\n");
            src += &fs::read_to_string(format!("wgsl/{f}.wgsl")).unwrap();
        }
        // VM labels: numbered consecutively per vm_* function
        let mut labels: Vec<String> = vec![]; let mut groups: Vec<(String, usize)> = vec![];
        let mut cur = String::new();
        for l in src.lines() {
            if let Some(r) = l.strip_prefix("fn vm_") { cur = format!("vm_{}", r.split('(').next().unwrap()); }
            else if let Some(r) = l.trim_start().strip_prefix("case q_") {
                labels.push(format!("q_{}", r.split(':').next().unwrap()));
                if groups.last().map(|g| g.0 != cur).unwrap_or(true) { groups.push((cur.clone(), 0)); }
                groups.last_mut().unwrap().1 = labels.len();
            }
        }
        let mut seen = HashSet::new();
        for l in &labels { assert!(seen.insert(l.clone()), "duplicate label {l}"); }
        let mut disp = String::from("    ");
        for (g, end) in &groups { disp += &format!("if (pc <= {end}) {{ {g}(); }} else "); }
        disp += "{ fatal(99, pc); }";
        src = src.replace("//@DISPATCH", &disp);
        // only constants that are used
        let mut head = String::new(); let mut done = HashSet::new();
        for (i, l) in labels.iter().enumerate() { head += &format!("const {l} = {};\n", i + 1); done.insert(l.as_str()); }
        for tok in src.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
            if let Some(v) = cmap.get(tok) {
                if done.insert(tok) { head += &format!("const {tok} = {v};\n"); }
            }
        }
        fs::write(Path::new(&out).join(format!("{name}.wgsl")), head + &src).unwrap();
    }
}
