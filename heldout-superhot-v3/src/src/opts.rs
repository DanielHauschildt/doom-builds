//! Command line (spec/01 3.3, spec/12, spec/14).
#[derive(Clone, Default)]
pub struct Opts {
    pub iwad: String,
    pub files: Vec<String>,
    pub playdemo: Option<String>,
    pub timedemo: bool,
    pub record: Option<String>,
    pub nodraw: bool,
    pub statehash: Option<String>,
    pub statedump: Vec<i32>,
    pub maxtics: Option<i64>,
    pub framedump: Vec<(i32, String)>,
    pub videoout: Option<String>,
    pub audioout: Option<String>,
    pub screenblocks: i32,
    pub detail: i32,
    pub gameversion: Option<String>,
    pub pack: Option<String>,
    pub nodeh: bool,
    pub skill: i32,
    pub episode: i32,
    pub map: i32,
    pub autostart: bool,
    pub warp: Vec<String>,
    pub loadgame: Option<String>,
    pub nomonsters: bool,
    pub respawn: bool,
    pub fast: bool,
    pub deathmatch: i32,
    pub turbo: Option<i32>,
    pub timer: Option<i32>,
    pub avg: bool,
    pub scale: u32,
}

/// C atoi
fn atoi(s: &str) -> i32 {
    let t = s.trim_start();
    let end = t.char_indices().find(|&(i, c)| !(c.is_ascii_digit() || (i == 0 && (c == '-' || c == '+')))).map_or(t.len(), |x| x.0);
    t[..end].parse().unwrap_or(0)
}
fn digit(s: &str) -> i32 {
    s.bytes().next().unwrap_or(b'0') as i32 - 48
}

impl Opts {
    pub fn parse(args: &[String]) -> Result<Opts, String> {
        let mut o = Opts { screenblocks: 9, skill: 2, episode: 1, map: 1, scale: 3, ..Default::default() };
        let mut i = 0;
        while i < args.len() {
            let a = args[i].to_ascii_lowercase();
            i += 1;
            let mut need = |what: &str| -> Result<String, String> {
                let v = args.get(i).cloned().ok_or(format!("{a} needs {what}"))?;
                i += 1;
                Ok(v)
            };
            match a.as_str() {
                "-iwad" => o.iwad = need("a file")?,
                "-playdemo" | "-timedemo" => {
                    o.playdemo = Some(need("a demo")?);
                    o.timedemo = a == "-timedemo";
                }
                "-record" => o.record = Some(need("a name")?),
                "-nodraw" => o.nodraw = true,
                "-statehash" => o.statehash = Some(need("a file")?),
                "-statedump" => o.statedump.push(atoi(&need("a tic")?)),
                "-maxtics" => o.maxtics = Some(atoi(&need("a number")?) as i64),
                "-framedump" => {
                    let t = atoi(&need("a tic and a file")?);
                    o.framedump.push((t, need("a tic and a file")?));
                }
                "-videoout" => o.videoout = Some(need("a file")?),
                "-audioout" => o.audioout = Some(need("a file")?),
                "-screenblocks" => o.screenblocks = atoi(&need("a number")?).clamp(3, 11),
                "-detail" => o.detail = atoi(&need("0 or 1")?).clamp(0, 1),
                "-gameversion" => o.gameversion = Some(need("a version")?),
                "-pack" => o.pack = Some(need("a name")?),
                "-nodeh" => o.nodeh = true,
                "-skill" => {
                    o.skill = digit(&need("a number")?) - 1;
                    if o.skill < 0 {
                        return Err("-skill must be 1..5".into());
                    }
                    o.autostart = true;
                }
                "-episode" => {
                    o.episode = digit(&need("a number")?);
                    o.map = 1;
                    o.autostart = true;
                }
                "-warp" => o.autostart = true,
                "-loadgame" => o.loadgame = Some(need("a slot")?),
                "-nomonsters" => o.nomonsters = true,
                "-respawn" => o.respawn = true,
                "-fast" => o.fast = true,
                "-deathmatch" => o.deathmatch = 1,
                "-altdeath" => o.deathmatch = 2,
                "-timer" => o.timer = Some(atoi(&need("minutes")?)),
                "-avg" => o.avg = true,
                "-scale" => o.scale = atoi(&need("a number")?).clamp(1, 8) as u32,
                "-turbo" => {
                    o.turbo = Some(200);
                    if args.get(i).is_some_and(|s| s.starts_with(|c: char| c.is_ascii_digit())) {
                        o.turbo = Some(atoi(&args[i]).clamp(10, 400));
                        i += 1;
                    }
                }
                "-file" => {}
                _ => return Err(format!("unknown option {a}")),
            }
            if a == "-file" || a == "-warp" {
                while i < args.len() && !args[i].starts_with('-') {
                    if a == "-file" { &mut o.files } else { &mut o.warp }.push(args[i].clone());
                    i += 1;
                }
            }
        }
        if o.iwad.is_empty() {
            o.iwad = ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "freedoom2.wad", "freedoom1.wad"]
                .iter()
                .find(|f| std::path::Path::new(f).is_file())
                .map(|s| s.to_string())
                .ok_or("no IWAD found; use -iwad <file>")?;
        }
        Ok(o)
    }

    /// No window: everything is computed as fast as possible.
    pub fn headless(&self) -> bool {
        self.nodraw
            || self.timedemo
            || self.statehash.is_some()
            || !self.statedump.is_empty()
            || self.maxtics.is_some()
            || !self.framedump.is_empty()
            || self.videoout.is_some()
            || self.audioout.is_some()
            || !cfg!(feature = "window")
    }

    pub fn apply_warp(&mut self, commercial: bool) -> Result<(), String> {
        match &self.warp[..] {
            [] => {}
            [m] if commercial => self.map = atoi(m),
            [e, m, ..] if !commercial => {
                self.episode = digit(e);
                self.map = digit(m);
            }
            _ if commercial => return Err("-warp needs a map number".into()),
            _ => return Err("-warp needs an episode and a map".into()),
        }
        Ok(())
    }
}
