//! Data tables of the spec (embedded JSON), fixed-point math, and the numbers of the rules.
use std::collections::HashMap;
use std::sync::OnceLock;

// ---------------------------------------------------------------- JSON
#[derive(Debug, Clone)]
pub enum J {
    Null,
    Bool(bool),
    Num(i64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}
impl J {
    pub fn get(&self, k: &str) -> &J {
        if let J::Obj(v) = self {
            for (n, x) in v {
                if n == k {
                    return x;
                }
            }
        }
        &J::Null
    }
    pub fn i(&self) -> i64 {
        match self {
            J::Num(n) => *n,
            J::Bool(b) => *b as i64,
            _ => 0,
        }
    }
    pub fn s(&self) -> &str {
        if let J::Str(s) = self {
            s
        } else {
            ""
        }
    }
    pub fn arr(&self) -> &[J] {
        if let J::Arr(a) = self {
            a
        } else {
            &[]
        }
    }
}
struct P<'a> {
    b: &'a [u8],
    p: usize,
}
impl P<'_> {
    fn ws(&mut self) {
        while self.p < self.b.len() && self.b[self.p].is_ascii_whitespace() {
            self.p += 1
        }
    }
    fn val(&mut self) -> J {
        self.ws();
        match self.b[self.p] {
            b'{' => {
                self.p += 1;
                let mut v = vec![];
                loop {
                    self.ws();
                    match self.b[self.p] {
                        b'}' => {
                            self.p += 1;
                            return J::Obj(v);
                        }
                        b',' => self.p += 1,
                        _ => {
                            let k = self.string();
                            self.ws();
                            assert!(self.b[self.p] == b':');
                            self.p += 1;
                            let x = self.val();
                            v.push((k, x));
                        }
                    }
                }
            }
            b'[' => {
                self.p += 1;
                let mut v = vec![];
                loop {
                    self.ws();
                    match self.b[self.p] {
                        b']' => {
                            self.p += 1;
                            return J::Arr(v);
                        }
                        b',' => self.p += 1,
                        _ => v.push(self.val()),
                    }
                }
            }
            b'"' => J::Str(self.string()),
            b't' => {
                self.p += 4;
                J::Bool(true)
            }
            b'f' => {
                self.p += 5;
                J::Bool(false)
            }
            b'n' => {
                self.p += 4;
                J::Null
            }
            _ => {
                let s = self.p;
                while self.p < self.b.len() && matches!(self.b[self.p], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
                    self.p += 1
                }
                let t = std::str::from_utf8(&self.b[s..self.p]).unwrap();
                J::Num(t.parse::<i64>().unwrap_or_else(|_| t.parse::<f64>().unwrap() as i64))
            }
        }
    }
    fn string(&mut self) -> String {
        self.p += 1;
        let mut o: Vec<u8> = vec![];
        loop {
            let c = self.b[self.p];
            self.p += 1;
            match c {
                b'"' => return String::from_utf8(o).unwrap(),
                b'\\' => {
                    let e = self.b[self.p];
                    self.p += 1;
                    match e {
                        b'n' => o.push(b'\n'),
                        b't' => o.push(b'\t'),
                        b'r' => o.push(b'\r'),
                        b'b' => o.push(8),
                        b'f' => o.push(12),
                        b'u' => {
                            let h = u32::from_str_radix(std::str::from_utf8(&self.b[self.p..self.p + 4]).unwrap(), 16).unwrap();
                            self.p += 4;
                            let mut t = [0; 4];
                            o.extend(char::from_u32(h).unwrap_or('?').encode_utf8(&mut t).bytes());
                        }
                        x => o.push(x),
                    }
                }
                x => o.push(x),
            }
        }
    }
}
pub fn parse(s: &str) -> J {
    P { b: s.as_bytes(), p: 0 }.val()
}

// ---------------------------------------------------------------- math
pub const FU: i32 = 65536;
pub const ANG45: u32 = 0x2000_0000;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xC000_0000;

#[inline]
pub fn fmul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> 16) as i32
}
#[inline]
pub fn fdiv(a: i32, b: i32) -> i32 {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 {
            i32::MIN
        } else {
            i32::MAX
        }
    } else {
        (((a as i64) << 16) / b as i64) as i32
    }
}

pub struct Tables {
    /// tangent table directly followed by the sine table (chapter 02 §4)
    ts: Vec<i32>,
    pub atan: Vec<u32>,
    pub rnd: [u8; 256],
    pub gamma: Vec<[u8; 256]>,
}
static TABLES: OnceLock<Tables> = OnceLock::new();
fn ints(s: &str) -> Vec<i32> {
    parse(s).get("data").arr().iter().map(|x| x.i() as i32).collect()
}
pub fn tb() -> &'static Tables {
    TABLES.get_or_init(|| {
        let mut ts = ints(include_str!("../data/tangent.json"));
        ts.extend(ints(include_str!("../data/sine.json")));
        assert!(ts.len() == 4096 + 10240);
        let atan: Vec<u32> = parse(include_str!("../data/arctangent.json")).get("data").arr().iter().map(|x| x.i() as u32).collect();
        assert!(atan.len() == 2049);
        let r = ints(include_str!("../data/random.json"));
        let mut rnd = [0u8; 256];
        for i in 0..256 {
            rnd[i] = r[i] as u8
        }
        let gamma = parse(include_str!("../data/gamma.json"))
            .get("data")
            .arr()
            .iter()
            .map(|c| {
                let mut a = [0u8; 256];
                for (i, v) in c.arr().iter().enumerate() {
                    a[i] = v.i() as u8
                }
                a
            })
            .collect();
        Tables { ts, atan, rnd, gamma }
    })
}
/// sine entry by table index
#[inline]
pub fn fsin(i: usize) -> i32 {
    tb().ts[4096 + i]
}
#[inline]
pub fn fcos(i: usize) -> i32 {
    tb().ts[4096 + 2048 + i]
}
#[inline]
pub fn ftan(i: usize) -> i32 {
    tb().ts[i]
}
#[inline]
pub fn sina(a: u32) -> i32 {
    fsin((a >> 19) as usize)
}
#[inline]
pub fn cosa(a: u32) -> i32 {
    fcos((a >> 19) as usize)
}
fn slope_div(num: u32, den: u32) -> u32 {
    let i = if den < 512 { 2048 } else { (num.wrapping_shl(3) / (den >> 8)).min(2048) };
    tb().atan[i as usize]
}
/// Angle from one point to another, chapter 02 §5
pub fn angle_to(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
    let (x, y) = (x2.wrapping_sub(x1), y2.wrapping_sub(y1));
    if x == 0 && y == 0 {
        return 0;
    }
    let (ax, ay) = (x.wrapping_abs(), y.wrapping_abs());
    let (ux, uy) = (ax as u32, ay as u32);
    let big = ax > ay;
    let part = if big { slope_div(uy, ux) } else { slope_div(ux, uy) };
    match (x >= 0, y >= 0, big) {
        (true, true, true) => part,
        (true, true, false) => (ANG90 - 1).wrapping_sub(part),
        (false, true, false) => ANG90.wrapping_add(part),
        (false, true, true) => (ANG180 - 1).wrapping_sub(part),
        (false, false, true) => ANG180.wrapping_add(part),
        (false, false, false) => (ANG270 - 1).wrapping_sub(part),
        (true, false, false) => ANG270.wrapping_add(part),
        (true, false, true) => 0u32.wrapping_sub(part),
    }
}
/// Approximate distance, chapter 02 §6
pub fn aprox(dx: i32, dy: i32) -> i32 {
    let (a, b) = (dx.wrapping_abs(), dy.wrapping_abs());
    if a < b {
        a.wrapping_add(b).wrapping_sub(a >> 1)
    } else {
        a.wrapping_add(b).wrapping_sub(b >> 1)
    }
}

// ---------------------------------------------------------------- numbers of the rules
pub const V: bool = cfg!(feature = "vanilla");
const fn pick(spec: i32, orig: i32) -> i32 {
    if V {
        orig
    } else {
        spec
    }
}
pub const STEP_UP: i32 = pick(28, 24) * FU; // 05 §4.1
pub const GRAVITY: i32 = pick(FU * 3 / 2, FU); // 04 §4.2
pub const FRICTION: i32 = pick(0xE600, 0xE800); // 04 §4.1
pub const MAXBOB: i32 = pick(12, 16) * FU; // 04 §9.4
pub const WEAPON_SPEED: i32 = pick(8, 6) * FU; // 07 §2
pub const SHOTGUN_PELLETS: i32 = pick(6, 7); // 07 §3.3
pub const PISTOL_ROLL: (i32, i32) = if V { (3, 5) } else { (4, 4) }; // 07 §3.2
pub const ZOMBIE_ROLL: (i32, i32) = if V { (5, 3) } else { (4, 4) }; // 06 §6.2
pub const SERGEANT_BULLETS: i32 = pick(4, 3); // 06 §6.2
pub const CLIP_LOAD: i32 = pick(8, 10); // 07 §0.2
pub const STIM: i32 = pick(15, 10); // 07 §5.2
pub const BONUS_ADD: i32 = pick(8, 6); // 07 §5.1
pub const LOYALTY: i32 = pick(70, 100); // 07 §6
pub const ARMOR1_DIV: i32 = pick(4, 3); // 07 §6.2
pub const GIB_DIV: i32 = pick(2, 1); // 07 §7
pub const BLAST: i32 = pick(112, 128); // 06 §7
pub const MISSILE_ROLL: i32 = pick(6, 8); // 05 §3.2
pub const RELUCTANCE_CAP: i32 = pick(170, 200); // 06 §3.2
pub const DIR_SWAP: i32 = pick(150, 200); // 06 §4.3
pub const STEP_COUNT_MOD: i32 = pick(12, 16); // 06 §4.2
pub const IMP_ROLL: (i32, i32) = if V { (8, 3) } else { (6, 5) }; // 06 §6.3
pub const DOOR_SPEED: i32 = pick(3, 2) * FU; // 08 §5.2
pub const DOOR_WAIT: i32 = pick(110, 150); // 08 §5.2
pub const FAST_DARK: i32 = pick(20, 15); // 08 §3.1
pub const GLOW_SPEED: i32 = pick(5, 8); // 08 §4.4
pub const SLIME_TICS: i32 = pick(24, 32); // 08 §3.2

// ---------------------------------------------------------------- flags
pub const MF_SPECIAL: i32 = 1;
pub const MF_SOLID: i32 = 2;
pub const MF_SHOOTABLE: i32 = 4;
pub const MF_NOSECTOR: i32 = 8;
pub const MF_NOBLOCKMAP: i32 = 16;
pub const MF_AMBUSH: i32 = 32;
pub const MF_JUSTHIT: i32 = 64;
pub const MF_JUSTATTACKED: i32 = 128;
pub const MF_SPAWNCEILING: i32 = 256;
pub const MF_NOGRAVITY: i32 = 512;
pub const MF_DROPOFF: i32 = 0x400;
pub const MF_PICKUP: i32 = 0x800;
pub const MF_NOCLIP: i32 = 0x1000;
pub const MF_FLOAT: i32 = 0x4000;
pub const MF_TELEPORT: i32 = 0x8000;
pub const MF_MISSILE: i32 = 0x10000;
pub const MF_DROPPED: i32 = 0x20000;
pub const MF_SHADOW: i32 = 0x40000;
pub const MF_NOBLOOD: i32 = 0x80000;
pub const MF_CORPSE: i32 = 0x100000;
pub const MF_INFLOAT: i32 = 0x200000;
pub const MF_COUNTKILL: i32 = 0x400000;
pub const MF_COUNTITEM: i32 = 0x800000;
pub const MF_SKULLFLY: i32 = 0x1000000;
pub const MF_NOTDMATCH: i32 = 0x2000000;
pub const MF_TRANSSHIFT: i32 = 26;

// ---------------------------------------------------------------- game tables
macro_rules! acts {
    ($($id:ident = $s:expr),* $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Act { None, $($id),* }
        fn act_by_name(n: &str) -> Act {
            match n { "" => Act::None, $($s => Act::$id,)* x => panic!("unknown action {x}") }
        }
    };
}
acts! {
    Light0="light off", Light1="light 1", Light2="light 2", WeaponReady="weapon ready", Lower="lower weapon", Raise="raise weapon",
    Punch="punch", ReFire="refire", FirePistol="fire pistol", FireShotgun="fire shotgun", FireShotgun2="fire super shotgun",
    CheckReload="check reload", OpenShotgun2="open super shotgun", LoadShotgun2="load super shotgun", CloseShotgun2="close super shotgun",
    FireCGun="fire chaingun", GunFlash="gun flash", FireMissile="fire rocket", Saw="saw", FirePlasma="fire plasma", BFGsound="BFG charge sound",
    FireBFG="fire BFG", BFGSpray="BFG rays", Explode="explode", Pain="pain sound", PlayerScream="player death cry", Fall="become passable",
    XScream="gib sound", Look="look for a target", Chase="chase", FaceTarget="face target", PosAttack="zombieman shot", Scream="death cry",
    SPosAttack="shotgun guy shot", VileChase="arch-vile chase", VileStart="arch-vile start", VileTarget="arch-vile mark",
    VileAttack="arch-vile blast", StartFire="fire starts", Fire="fire follows", FireCrackle="fire follows with crackle", Tracer="homing",
    SkelWhoosh="revenant swing", SkelFist="revenant punch", SkelMissile="revenant launch", FatRaise="mancubus ready",
    FatAttack1="mancubus volley 1", FatAttack2="mancubus volley 2", FatAttack3="mancubus volley 3", BossDeath="last boss",
    CPosAttack="chaingunner shot", CPosRefire="chaingunner keeps firing", TroopAttack="imp attack", SargAttack="demon bite",
    HeadAttack="cacodemon attack", BruisAttack="baron attack", SkullAttack="lost soul charge", Metal="chase with metal step",
    SpidRefire="mastermind keeps firing", BabyMetal="chase with arachnotron step", BspiAttack="arachnotron shot", Hoof="chase with hoof step",
    CyberAttack="cyberdemon rocket", PainAttack="pain elemental attack", PainDie="pain elemental death", KeenDie="last Keen",
    BrainPain="Icon pain", BrainScream="Icon death explosions", BrainDie="Icon ends level", BrainAwake="Icon wakes", BrainSpit="spit cube",
    SpawnSound="cube flies with sound", SpawnFly="cube flies", BrainExplode="Icon explosion again",
}

#[derive(Clone, Debug)]
pub struct State {
    pub sprite: i32,
    pub frame: i32,
    pub tics: i32,
    pub act: Act,
    pub next: i32,
    pub misc1: i32,
    pub misc2: i32,
}
#[derive(Clone, Debug, Default)]
pub struct ThingType {
    pub ednum: i32,
    pub spawnstate: i32,
    pub health: i32,
    pub seestate: i32,
    pub seesound: i32,
    pub reaction: i32,
    pub attacksound: i32,
    pub painstate: i32,
    pub painchance: i32,
    pub painsound: i32,
    pub meleestate: i32,
    pub missilestate: i32,
    pub deathstate: i32,
    pub xdeathstate: i32,
    pub deathsound: i32,
    pub speed: i32,
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: i32,
    pub flags: i32,
    pub raisestate: i32,
}
#[derive(Clone, Debug)]
pub struct Weapon {
    pub ammo: i32,
    pub up: i32,
    pub down: i32,
    pub ready: i32,
    pub atk: i32,
    pub flash: i32,
}
#[derive(Clone, Debug)]
pub struct SfxInfo {
    pub name: String,
    pub prio: i32,
    pub link: i32,
    pub volume: i32,
}
pub struct Anim {
    pub flat: bool,
    pub first: String,
    pub last: String,
}

pub struct Data {
    pub states: Vec<State>,
    pub things: Vec<ThingType>,
    pub weapons: Vec<Weapon>,
    pub sprites: Vec<String>,
    pub sfx: Vec<SfxInfo>,
    pub music: Vec<String>,
    pub switches: Vec<(String, String, i32)>,
    pub anims: Vec<Anim>,
    /// key -> (text, patch name)
    pub texts: HashMap<String, (String, String)>,
    /// replaced backgrounds of the finale (BGFLAT.., BGCASTCALL)
    pub backs: HashMap<String, String>,
    /// cheat codes by the name a patch uses
    pub cheats: HashMap<String, Vec<u8>>,
}
impl Data {
    pub fn new() -> Data {
        let st = parse(include_str!("../data/states.json"));
        let states: Vec<State> = st
            .get("data")
            .arr()
            .iter()
            .map(|s| State {
                sprite: s.get("sprite number").i() as i32,
                frame: s.get("frame").i() as i32 | if s.get("full bright").i() != 0 { 32768 } else { 0 },
                tics: s.get("duration").i() as i32,
                act: act_by_name(s.get("action").s()),
                next: s.get("next").i() as i32,
                misc1: s.get("x offset").i() as i32,
                misc2: s.get("y offset").i() as i32,
            })
            .collect();
        assert!(states.len() == 967);
        let sfx: Vec<SfxInfo> = {
            let j = parse(include_str!("../data/sounds.json"));
            let a = j.get("data").arr();
            a.iter()
                .map(|s| SfxInfo {
                    name: s.get("name").s().to_string(),
                    prio: s.get("priority").i() as i32,
                    link: match s.get("plays instead") {
                        J::Str(n) => a.iter().position(|x| x.get("name").s() == n).unwrap() as i32,
                        J::Num(n) => *n as i32,
                        J::Obj(_) => s.get("plays instead").get("sound").i() as i32,
                        _ => 0,
                    },
                    volume: s.get("volume change").i() as i32,
                })
                .collect()
        };
        let snd = |x: &J| -> i32 {
            match x {
                J::Str(n) => sfx.iter().position(|s| &s.name == n).unwrap_or_else(|| panic!("sound {n}")) as i32,
                J::Num(n) => *n as i32,
                _ => 0,
            }
        };
        let stt = |x: &J| -> i32 { x.get("state").i() as i32 };
        let mut things: Vec<ThingType> = parse(include_str!("../data/things.json"))
            .get("data")
            .arr()
            .iter()
            .map(|t| ThingType {
                ednum: if let J::Num(n) = t.get("thing number") { *n as i32 } else { -1 },
                spawnstate: stt(t.get("first state")),
                health: t.get("health").i() as i32,
                seestate: stt(t.get("see state")),
                seesound: snd(t.get("see sound")),
                reaction: t.get("reaction time").i() as i32,
                attacksound: snd(t.get("attack sound")),
                painstate: stt(t.get("pain state")),
                painchance: t.get("pain chance").i() as i32,
                painsound: snd(t.get("pain sound")),
                meleestate: stt(t.get("melee state")),
                missilestate: stt(t.get("missile state")),
                deathstate: stt(t.get("death state")),
                xdeathstate: stt(t.get("gib state")),
                deathsound: snd(t.get("death sound")),
                speed: t.get("speed").i() as i32,
                radius: t.get("radius").i() as i32,
                height: t.get("height").i() as i32,
                mass: t.get("mass").i() as i32,
                damage: t.get("damage").i() as i32,
                activesound: snd(t.get("active sound")),
                flags: t.get("flags").i() as i32,
                raisestate: stt(t.get("raise state")),
            })
            .collect();
        assert!(things.len() == 137);
        if V {
            things[11].health = 60;
            things[1].painchance = 200;
        }
        let weapons = parse(include_str!("../data/weapons.json"))
            .get("data")
            .arr()
            .iter()
            .map(|w| Weapon {
                ammo: w.get("ammo number").i() as i32,
                up: stt(w.get("raise state")),
                down: stt(w.get("lower state")),
                ready: stt(w.get("ready state")),
                atk: stt(w.get("fire state")),
                flash: stt(w.get("flash state")),
            })
            .collect();
        let sprites = parse(include_str!("../data/sprites.json")).get("data").arr().iter().map(|s| s.s().to_string()).collect();
        let music = parse(include_str!("../data/music.json")).get("data").arr().iter().map(|s| s.get("name").s().to_string()).collect();
        let switches = parse(include_str!("../data/switches.json"))
            .get("data")
            .arr()
            .iter()
            .map(|s| (s.get("off").s().to_string(), s.get("on").s().to_string(), s.get("game").i() as i32))
            .collect();
        let anims = parse(include_str!("../data/animations.json"))
            .get("data")
            .arr()
            .iter()
            .map(|s| Anim { flat: s.get("kind").s() == "flat", first: s.get("first").s().into(), last: s.get("last").s().into() })
            .collect();
        let mut texts = HashMap::new();
        if let J::Obj(v) = parse(include_str!("../data/texts.json")).get("data") {
            for (k, t) in v {
                texts.insert(k.clone(), (t.get("text").s().to_string(), t.get("patch name").s().to_string()));
            }
        }
        let cheats = [
            ("change music", "idmus"),
            ("chainsaw", "idchoppers"),
            ("god mode", "iddqd"),
            ("ammo & keys", "idkfa"),
            ("ammo", "idfa"),
            ("no clipping 1", "idspispopd"),
            ("no clipping 2", "idclip"),
            ("invincibility", "idbeholdv"),
            ("berserk", "idbeholds"),
            ("invisibility", "idbeholdi"),
            ("radiation suit", "idbeholdr"),
            ("auto-map", "idbeholda"),
            ("lite-amp goggles", "idbeholdl"),
            ("behold menu", "idbehold"),
            ("level warp", "idclev"),
            ("player position", "idmypos"),
            ("map cheat", "iddt"),
        ]
        .iter()
        .map(|(a, b)| (a.to_string(), b.as_bytes().to_vec()))
        .collect();
        Data { states, things, weapons, sprites, sfx, music, switches, anims, texts, backs: HashMap::new(), cheats }
    }
    pub fn text(&self, key: &str) -> String {
        self.texts.get(key).map(|t| t.0.clone()).unwrap_or_else(|| panic!("missing text {key}"))
    }

    /// Chapter 15
    pub fn dehacked(&mut self, lump: &[u8], nocheats: bool) {
        let clean: Vec<u8> = lump.iter().copied().filter(|&c| c != 0).collect();
        let mut raw: Vec<Vec<u8>> = clean
            .split(|&c| c == b'\n')
            .map(|l| if l.last() == Some(&b'\r') { l[..l.len() - 1].to_vec() } else { l.to_vec() })
            .collect();
        if clean.last() == Some(&b'\n') {
            raw.pop();
        }
        if raw.is_empty() || !(raw[0] == b"Patch File for DeHackEd v3.0" || raw[0] == b"Patch File for DeHackEd v2.3") {
            eprintln!("DEHACKED: wrong first line, patch ignored");
            return;
        }
        #[derive(PartialEq, Clone, Copy)]
        enum B {
            No,
            Skip,
            Frame(i32),
            Strings,
            Cheat,
        }
        let orig_texts: HashMap<String, String> = self.texts.iter().map(|(k, v)| (k.clone(), v.0.clone())).collect();
        let orig_cheats = self.cheats.clone();
        let is_ws = |c: &u8| c.is_ascii_whitespace() || *c == 11;
        let mut blk = B::No;
        let mut ext = false;
        let mut n = 1;
        while n < raw.len() {
            let mut line: Vec<u8> = raw[n].clone();
            n += 1;
            if blk == B::Strings {
                // backslash rules come before everything else
                let mut out = vec![];
                let mut cur = line;
                loop {
                    let mut i = 0;
                    let mut join = false;
                    while i < cur.len() {
                        if cur[i] == b'\\' {
                            if i + 1 >= cur.len() {
                                join = true;
                                break;
                            }
                            i += 1;
                            out.push(if cur[i] == b'n' { b'\n' } else { cur[i] });
                        } else {
                            out.push(cur[i]);
                        }
                        i += 1;
                    }
                    if join && n < raw.len() {
                        let nx = &raw[n];
                        n += 1;
                        let s = nx.iter().position(|c| !is_ws(c)).unwrap_or(nx.len());
                        cur = nx[s..].to_vec();
                    } else {
                        break;
                    }
                }
                line = out;
            }
            let s = line.iter().position(|c| !is_ws(c)).unwrap_or(line.len());
            let l = &line[s..];
            if l.is_empty() {
                blk = B::No;
                continue;
            }
            if l[0] == b'#' {
                if String::from_utf8_lossy(l).contains("*allow-extended-strings*") {
                    ext = true
                }
                continue;
            }
            if blk == B::No {
                let t = String::from_utf8_lossy(l).to_string();
                let mut w = t.split_whitespace();
                let first = w.next().unwrap_or("");
                let num = w.next().and_then(|x| x.parse::<i32>().ok());
                blk = match first.to_ascii_lowercase().as_str() {
                    "frame" => {
                        if first == "Frame" && num.map_or(false, |n| (0..967).contains(&n)) {
                            B::Frame(num.unwrap())
                        } else {
                            B::Skip
                        }
                    }
                    "[strings]" => {
                        if ext {
                            B::Strings
                        } else {
                            B::No
                        }
                    }
                    "cheat" => B::Cheat,
                    "thing" | "weapon" | "ammo" | "misc" | "sound" | "text" | "pointer" => B::Skip,
                    _ => B::No,
                };
                continue;
            }
            let Some(eq) = l.iter().position(|&c| c == b'=') else { continue };
            let trim = |x: &[u8]| -> Vec<u8> {
                let a = x.iter().position(|c| !is_ws(c)).unwrap_or(x.len());
                let b = x.iter().rposition(|c| !is_ws(c)).map_or(a, |p| p + 1);
                x[a..b].to_vec()
            };
            let (name, value) = (trim(&l[..eq]), trim(&l[eq + 1..]));
            let name = String::from_utf8_lossy(&name).to_string();
            match blk {
                B::Frame(f) => {
                    let v = atoi(&value);
                    let key = name.to_ascii_lowercase();
                    if f == 966 {
                        let w = &mut self.weapons[0];
                        match key.as_str() {
                            "duration" => w.ammo = v,
                            "codep frame" => w.up = v,
                            "next frame" => w.down = v,
                            "unknown 1" => w.ready = v,
                            "unknown 2" => w.atk = v,
                            _ => {
                                eprintln!("DEHACKED: error in frame 966");
                                return;
                            }
                        }
                        continue;
                    }
                    let s = &mut self.states[f as usize];
                    match key.as_str() {
                        "sprite number" => s.sprite = v,
                        "sprite subnumber" => s.frame = v,
                        "duration" => s.tics = v,
                        "next frame" => s.next = v,
                        "unknown 1" => s.misc1 = v,
                        "unknown 2" => s.misc2 = v,
                        _ => {}
                    }
                }
                B::Strings => {
                    let val: String = value.iter().map(|&c| c as char).collect();
                    if name.starts_with("BGFLAT") || name == "BGCASTCALL" {
                        self.backs.insert(name, val);
                        continue;
                    }
                    if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") {
                        continue;
                    }
                    let hits: Vec<String> =
                        self.texts.iter().filter(|(k, v)| v.1 == name && !k.contains("CD-ROM")).map(|(k, _)| k.clone()).collect();
                    for k in &hits {
                        if k == "ask quicksave" || k == "ask quickload" {
                            let marks: Vec<&str> = val.split('%').skip(1).collect();
                            if marks.len() > 1 || marks.iter().any(|m| !m.starts_with('s')) {
                                continue;
                            }
                        }
                        let o = orig_texts[k].clone();
                        for (k2, v2) in self.texts.iter_mut() {
                            if k2 == k || (orig_texts[k2] == o && k2 != "empty slot" && !k2.starts_with("chat macro") && !k2.contains("CD-ROM")) {
                                v2.0 = val.clone();
                            }
                        }
                    }
                }
                B::Cheat => {
                    let key = name.to_ascii_lowercase();
                    if nocheats {
                        continue;
                    }
                    if let Some(o) = orig_cheats.get(&key) {
                        let mut v = value.clone();
                        if let Some(p) = v.iter().position(|&c| c == 255) {
                            v.truncate(p)
                        }
                        v.truncate(o.len());
                        if (key == "change music" || key == "level warp") && v.len() < o.len() {
                            v = vec![1, 1, 1, 1, 1, 1]; // never works
                        }
                        self.cheats.insert(key, v);
                    }
                }
                _ => {}
            }
        }
    }
}
pub fn atoi(b: &[u8]) -> i32 {
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_whitespace() {
        i += 1
    }
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = (v * 10 + (b[i] - b'0') as i64).min(1 << 40);
        i += 1;
    }
    (if neg { -v } else { v }) as i32
}
