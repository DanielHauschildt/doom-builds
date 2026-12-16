//! Chapter 01 §1.2: the command line.
use doom_core::{fatal, Options};

pub struct Args(Vec<String>);
impl Args {
    /// Reads the words of the command line and puts in the files with options.
    pub fn new() -> Args {
        let mut out = Vec::new();
        let mut it = std::env::args().skip(1);
        while let Some(a) = it.next() {
            if let Some(f) = a.strip_prefix('@') {
                out.extend(response(f));
            } else if a.eq_ignore_ascii_case("-response") {
                if let Some(f) = it.next() {
                    out.extend(response(&f));
                }
            } else {
                out.push(a);
            }
        }
        if out.len() >= 100 {
            fatal("too many words on the command line");
        }
        Args(out)
    }
    fn find(&self, name: &str) -> Option<usize> { self.0.iter().position(|a| a.eq_ignore_ascii_case(name)) }
    pub fn has(&self, name: &str) -> bool { self.find(name).is_some() }
    pub fn get(&self, name: &str) -> Option<&str> { self.find(name).and_then(|i| self.0.get(i + 1)).map(|s| s.as_str()) }
    pub fn two(&self, name: &str) -> Option<(&str, &str)> {
        let i = self.find(name)?;
        Some((self.0.get(i + 1)?, self.0.get(i + 2)?))
    }
    pub fn num(&self, name: &str) -> Option<i32> { self.get(name).map(atoi) }
    /// All words after the option up to the next one with `-`.
    pub fn list(&self, name: &str) -> &[String] {
        let Some(i) = self.find(name) else { return &[] };
        let r = &self.0[i + 1..];
        &r[..r.iter().position(|a| a.starts_with('-')).unwrap_or(r.len())]
    }
    pub fn options(&self) -> Options {
        let digit = |s: &str| s.bytes().next().map_or(0, |c| c as i32 - 48);
        let mut o = Options {
            nomonsters: self.has("-nomonsters"),
            respawn: self.has("-respawn"),
            fast: self.has("-fast"),
            deathmatch: if self.has("-altdeath") { 2 } else { self.has("-deathmatch") as i32 },
            timer: if self.has("-avg") { 20 } else { self.num("-timer").unwrap_or(0) },
            solonet: self.has("-solo-net"),
            nodeh: self.has("-nodeh"),
            nocheats: self.has("-nocheats"),
            devparm: self.has("-devparm"),
            turbo: 100,
            dup: self.num("-dup").unwrap_or(1),
            pack: self.get("-pack").map(String::from),
            gameversion: self.get("-gameversion").map(String::from),
            shorttics: self.has("-shorttics"),
            start_skill: None,
            start_map: None,
            turned: if self.has("-left") { 1 << 30 } else if self.has("-right") { 3 << 30 } else { 0 },
            view: self.num("-view").unwrap_or(0),
        };
        if o.dup < 1 {
            fatal("Invalid ticdup value");
        }
        if !(0..=3).contains(&o.view) {
            fatal("-view needs a number from 0 to 3");
        }
        if self.has("-turbo") {
            o.turbo = self.num("-turbo").unwrap_or(200).clamp(10, 400);
        }
        let net = o.deathmatch != 0 || o.solonet;
        if let Some(s) = self.get("-skill") {
            o.start_skill = Some(digit(s) - 1);
        }
        if let Some(e) = self.get("-episode") {
            o.start_map = Some((digit(e), 1));
        }
        if let Some(i) = self.find("-warp") {
            if let Some(a) = self.0.get(i + 1) {
                // both readings are kept; the edition decides later
                o.start_map = Some((digit(a), self.0.get(i + 2).filter(|w| !w.starts_with('-')).map_or(1, |w| digit(w))));
            }
        }
        if (self.has("-record") || net) && o.start_map.is_none() {
            o.start_map = Some((1, 1));
        }
        o
    }
}
pub fn atoi(s: &str) -> i32 {
    let s = s.trim_start();
    let (neg, d) = match s.as_bytes().first() { Some(b'-') => (true, &s[1..]), Some(b'+') => (false, &s[1..]), _ => (false, s) };
    let n = d.bytes().take_while(|c| c.is_ascii_digit()).fold(0i64, |n, c| (n * 10 + (c - 48) as i64).min(i32::MAX as i64));
    (if neg { -n } else { n }) as i32
}
fn response(file: &str) -> Vec<String> {
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| fatal(format!("response file {file}: {e}")));
    let mut out = Vec::new();
    let mut c = text.chars().peekable();
    loop {
        while c.next_if(|c| c.is_whitespace()).is_some() {}
        let Some(&first) = c.peek() else { break };
        let mut w = String::new();
        if first == '"' {
            c.next();
            loop {
                match c.next() {
                    Some('"') => break,
                    Some(x) => w.push(x),
                    None => fatal(format!("response file {file}: a quote isn't closed")),
                }
            }
        } else {
            while let Some(x) = c.next_if(|c| !c.is_whitespace()) {
                w.push(x);
            }
        }
        out.push(w);
    }
    out
}
