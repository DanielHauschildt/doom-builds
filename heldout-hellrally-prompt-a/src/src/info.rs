//! State, thing, sprite and sound tables (as in the v1.9 engine), loaded from
//! compact text tables and modifiable by DEHACKED.

use std::collections::HashMap;

pub const SPRITE_NAMES: &str = "TROO SHTG PUNG PISG PISF SHTF SHT2 CHGG CHGF MISG MISF SAWG PLSG PLSF BFGG BFGF BLUD PUFF BAL1 BAL2 PLSS PLSE MISL BFS1 BFE1 BFE2 TFOG IFOG PLAY POSS SPOS VILE FIRE FATB FBXP SKEL MANF FATT CPOS SARG HEAD BAL7 BOSS BOS2 SKUL SPID BSPI APLS APBX CYBR PAIN SSWV KEEN BBRN BOSF ARM1 ARM2 BAR1 BEXP FCAN BON1 BON2 BKEY RKEY YKEY BSKU RSKU YSKU STIM MEDI SOUL PINV PSTR PINS MEGA SUIT PMAP PVIS CLIP AMMO ROCK BROK CELL CELP SHEL SBOX BPAK BFUG MGUN CSAW LAUN PLAS SHOT SGN2 COLU SMT2 GOR1 POL2 POL5 POL4 POL3 POL1 POL6 GOR2 GOR3 GOR4 GOR5 SMIT COL1 COL2 COL3 COL4 CAND CBRA COL6 TRE1 TRE2 ELEC CEYE FSKU COL5 TBLU TGRN TRED SMBT SMGT SMRT HDB1 HDB2 HDB3 HDB4 HDB5 HDB6 POB1 POB2 BRS1 TLMP TLP2";

pub const SOUND_NAMES: &str = "none pistol shotgn sgcock dshtgn dbopn dbcls dbload plasma bfg sawup sawidl sawful sawhit rlaunc rxplod firsht firxpl pstart pstop doropn dorcls stnmov swtchn swtchx plpain dmpain popain vipain mnpain pepain slop itemup wpnup oof telept posit1 posit2 posit3 bgsit1 bgsit2 sgtsit cacsit brssit cybsit spisit bspsit kntsit vilsit mansit pesit sklatk sgtatk skepch vilatk claw skeswg pldeth pdiehi podth1 podth2 podth3 bgdth1 bgdth2 sgtdth cacdth skldth brsdth cybdth spidth bspdth vildth kntdth pedth skedth posact bgact dmact bspact bspwlk vilact noway barexp punch hoof metal chgun tink bdopn bdcls itmbk flame flamst getpow bospit boscub bossit bospn bosdth manatk mandth sssit ssdth keenpn keendt skeact skesit skeatk radio";

pub const MF_SPECIAL: u32 = 1;
pub const MF_SOLID: u32 = 2;
pub const MF_SHOOTABLE: u32 = 4;
pub const MF_NOSECTOR: u32 = 8;
pub const MF_NOBLOCKMAP: u32 = 16;
pub const MF_AMBUSH: u32 = 32;
pub const MF_JUSTHIT: u32 = 64;
pub const MF_JUSTATTACKED: u32 = 128;
pub const MF_SPAWNCEILING: u32 = 256;
pub const MF_NOGRAVITY: u32 = 512;
pub const MF_DROPOFF: u32 = 0x400;
pub const MF_PICKUP: u32 = 0x800;
pub const MF_NOCLIP: u32 = 0x1000;
pub const MF_SLIDE: u32 = 0x2000;
pub const MF_FLOAT: u32 = 0x4000;
pub const MF_TELEPORT: u32 = 0x8000;
pub const MF_MISSILE: u32 = 0x10000;
pub const MF_DROPPED: u32 = 0x20000;
pub const MF_SHADOW: u32 = 0x40000;
pub const MF_NOBLOOD: u32 = 0x80000;
pub const MF_CORPSE: u32 = 0x100000;
pub const MF_INFLOAT: u32 = 0x200000;
pub const MF_COUNTKILL: u32 = 0x400000;
pub const MF_COUNTITEM: u32 = 0x800000;
pub const MF_SKULLFLY: u32 = 0x1000000;
pub const MF_NOTDMATCH: u32 = 0x2000000;
#[allow(dead_code)]
pub const MF_TRANSLATION: u32 = 0xc000000;
#[allow(dead_code)]
pub const MF_TRANSSHIFT: u32 = 26;

pub const FF_FULLBRIGHT: i32 = 0x8000;
pub const FF_FRAMEMASK: i32 = 0x7fff;

fn flag_by_name(n: &str) -> u32 {
    match n {
        "SPECIAL" => MF_SPECIAL,
        "SOLID" => MF_SOLID,
        "SHOOTABLE" => MF_SHOOTABLE,
        "NOSECTOR" => MF_NOSECTOR,
        "NOBLOCKMAP" => MF_NOBLOCKMAP,
        "AMBUSH" => MF_AMBUSH,
        "JUSTHIT" => MF_JUSTHIT,
        "JUSTATTACKED" => MF_JUSTATTACKED,
        "SPAWNCEILING" => MF_SPAWNCEILING,
        "NOGRAVITY" => MF_NOGRAVITY,
        "DROPOFF" => MF_DROPOFF,
        "PICKUP" => MF_PICKUP,
        "NOCLIP" => MF_NOCLIP,
        "SLIDE" => MF_SLIDE,
        "FLOAT" => MF_FLOAT,
        "TELEPORT" => MF_TELEPORT,
        "MISSILE" => MF_MISSILE,
        "DROPPED" => MF_DROPPED,
        "SHADOW" => MF_SHADOW,
        "NOBLOOD" => MF_NOBLOOD,
        "CORPSE" => MF_CORPSE,
        "INFLOAT" => MF_INFLOAT,
        "COUNTKILL" => MF_COUNTKILL,
        "COUNTITEM" => MF_COUNTITEM,
        "SKULLFLY" => MF_SKULLFLY,
        "NOTDMATCH" => MF_NOTDMATCH,
        "TRANSLATION" => 0x4000000,
        "TRANSLATION1" => 0x4000000,
        "TRANSLATION2" => 0x8000000,
        _ => 0,
    }
}

pub fn parse_flags(s: &str) -> u32 {
    s.split(|c| c == '|' || c == '+' || c == ',' || c == ' ')
        .map(|x| flag_by_name(x.trim()))
        .fold(0, |a, b| a | b)
}

/// Action functions. Only a subset does anything in the kart game; the rest
/// exist so that DEHACKED pointer swaps stay meaningful.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    None,
    Explode,
    Scream,
    XScream,
    Fall,
    Pain,
    PlayerScream,
    BossDeath,
    Metal,
    Hoof,
    BabyMetal,
    Other(u16),
}

pub const ACTION_NAMES: &str = "NULL Light0 WeaponReady Lower Raise Punch ReFire FirePistol Light1 FireShotgun Light2 FireShotgun2 CheckReload OpenShotgun2 LoadShotgun2 CloseShotgun2 FireCGun GunFlash FireMissile Saw FirePlasma BFGsound FireBFG BFGSpray Explode Pain PlayerScream Fall XScream Look Chase FaceTarget PosAttack Scream SPosAttack VileChase VileStart VileTarget VileAttack StartFire Fire FireCrackle Tracer SkelWhoosh SkelFist SkelMissile FatRaise FatAttack1 FatAttack2 FatAttack3 BossDeath CPosAttack CPosRefire TroopAttack SargAttack HeadAttack BruisAttack SkullAttack Metal SpidRefire BabyMetal BspiAttack Hoof CyberAttack PainAttack PainDie KeenDie BrainPain BrainScream BrainDie BrainAwake BrainSpit SpawnSound SpawnFly BrainExplode";

pub fn action_by_name(n: &str) -> Action {
    let n = n.trim_start_matches("A_");
    match n {
        "-" | "NULL" | "" => Action::None,
        "Explode" => Action::Explode,
        "Scream" => Action::Scream,
        "XScream" => Action::XScream,
        "Fall" => Action::Fall,
        "Pain" => Action::Pain,
        "PlayerScream" => Action::PlayerScream,
        "BossDeath" => Action::BossDeath,
        "Metal" => Action::Metal,
        "Hoof" => Action::Hoof,
        "BabyMetal" => Action::BabyMetal,
        other => {
            let idx = ACTION_NAMES.split(' ').position(|x| x.eq_ignore_ascii_case(other)).unwrap_or(0);
            Action::Other(idx as u16)
        }
    }
}

#[derive(Clone, Debug)]
pub struct State {
    pub name: String,
    pub sprite: usize,
    pub frame: i32,
    pub tics: i32,
    pub action: Action,
    pub next: usize,
    pub misc1: i32,
    pub misc2: i32,
}

#[derive(Clone, Debug)]
pub struct MobjInfo {
    pub name: String,
    pub doomednum: i32,
    pub spawnstate: usize,
    pub seestate: usize,
    pub painstate: usize,
    pub deathstate: usize,
    pub xdeathstate: usize,
    pub meleestate: usize,
    pub missilestate: usize,
    pub raisestate: usize,
    pub spawnhealth: i32,
    pub reactiontime: i32,
    pub painchance: i32,
    pub speed: i32,
    pub radius: i32, // fixed
    pub height: i32, // fixed
    pub mass: i32,
    pub damage: i32,
    pub flags: u32,
    pub seesound: usize,
    pub attacksound: usize,
    pub painsound: usize,
    pub deathsound: usize,
    pub activesound: usize,
}

pub struct Info {
    pub sprites: Vec<String>,
    pub sounds: Vec<String>,
    pub states: Vec<State>,
    pub mobjs: Vec<MobjInfo>,
    pub strings: HashMap<String, String>,
    /// Par times in seconds: key (episode, map); Doom II uses episode 0... stored as (0,map).
    pub pars: HashMap<(i32, i32), i32>,
    state_index: HashMap<String, usize>,
    mobj_index: HashMap<String, usize>,
}

impl Info {
    pub fn new() -> Info {
        let sprites: Vec<String> = SPRITE_NAMES.split(' ').map(|s| s.to_string()).collect();
        let sounds: Vec<String> = SOUND_NAMES.split(' ').map(|s| s.to_string()).collect();
        let stext = include_str!("info_states.txt");
        let lines: Vec<Vec<&str>> = stext
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.split_whitespace().collect())
            .collect();
        let mut state_index = HashMap::new();
        for (i, l) in lines.iter().enumerate() {
            state_index.insert(l[0].to_string(), i);
        }
        let spr_idx = |n: &str| sprites.iter().position(|s| s == n).expect(n);
        let mut states = Vec::new();
        for l in &lines {
            let fr = l[2];
            let bright = fr.ends_with('*');
            let letter = fr.as_bytes()[0] as i32 - b'A' as i32;
            let frame = letter | if bright { FF_FULLBRIGHT } else { 0 };
            states.push(State {
                name: l[0].to_string(),
                sprite: spr_idx(l[1]),
                frame,
                tics: l[3].parse().unwrap(),
                action: action_by_name(l[4]),
                next: *state_index.get(l[5]).expect(l[5]),
                misc1: 0,
                misc2: 0,
            });
        }
        let snd = |n: &str| if n == "-" { 0 } else { sounds.iter().position(|s| s == n).expect(n) };
        let st = |n: &str| *state_index.get(n).expect(n);
        let mut mobjs = Vec::new();
        let mut mobj_index = HashMap::new();
        for l in include_str!("info_things.txt").lines() {
            if l.starts_with('#') || l.trim().is_empty() {
                continue;
            }
            let f: Vec<&str> = l.split_whitespace().collect();
            let m = MobjInfo {
                name: f[0].to_string(),
                doomednum: f[1].parse().unwrap(),
                spawnstate: st(f[2]),
                seestate: st(f[3]),
                painstate: st(f[4]),
                deathstate: st(f[5]),
                xdeathstate: st(f[6]),
                meleestate: 0,
                missilestate: 0,
                raisestate: 0,
                radius: f[7].parse::<i32>().unwrap() << 16,
                height: f[8].parse::<i32>().unwrap() << 16,
                speed: f[9].parse().unwrap(),
                spawnhealth: f[10].parse().unwrap(),
                mass: f[11].parse().unwrap(),
                painchance: f[12].parse().unwrap(),
                flags: if f[13] == "-" { 0 } else { parse_flags(f[13]) },
                seesound: snd(f[14]),
                painsound: snd(f[15]),
                deathsound: snd(f[16]),
                activesound: snd(f[17]),
                attacksound: snd(f[18]),
                reactiontime: 8,
                damage: 0,
            };
            mobj_index.insert(m.name.clone(), mobjs.len());
            mobjs.push(m);
        }
        // Missile damages of the original table.
        for (n, d) in [("ROCKET", 20), ("PLASMA", 5), ("BFG", 100), ("TROOPSHOT", 3), ("HEADSHOT", 5), ("BRUISERSHOT", 8), ("ARACHPLAZ", 5), ("TRACER", 10), ("FATSHOT", 8), ("SKULL", 3)] {
            let i = mobj_index[n];
            mobjs[i].damage = d;
        }
        let mut strings = HashMap::new();
        for (k, v) in default_strings() {
            strings.insert(k.to_string(), v.to_string());
        }
        Info { sprites, sounds, states, mobjs, strings, pars: HashMap::new(), state_index, mobj_index }
    }

    pub fn state(&self, name: &str) -> usize {
        *self.state_index.get(name).unwrap_or_else(|| panic!("no state {}", name))
    }
    pub fn mobj(&self, name: &str) -> usize {
        *self.mobj_index.get(name).unwrap_or_else(|| panic!("no mobj {}", name))
    }
    pub fn sound(&self, name: &str) -> usize {
        self.sounds.iter().position(|s| s == name).unwrap_or(0)
    }
    pub fn sprite(&self, name: &str) -> usize {
        self.sprites.iter().position(|s| s == name).unwrap_or(0)
    }
    pub fn string(&self, key: &str) -> String {
        self.strings.get(key).cloned().unwrap_or_default()
    }
    pub fn by_doomednum(&self, n: i32) -> Option<usize> {
        self.mobjs.iter().position(|m| m.doomednum == n)
    }
}

fn default_strings() -> Vec<(&'static str, &'static str)> {
    let mut v = vec![
        ("QUITMSG", "are you sure you want to\nquit this great game?"),
        ("NEWGAME", "you can't start a new game\nwhile in a network game.\n\npress a key."),
        ("NIGHTMARE", "are you sure? this skill level\nisn't even remotely fair.\n\npress y or n."),
        ("SAVEDEAD", "you can't save if you aren't playing!\n\npress a key."),
        ("QSPROMPT", "quicksave over your game named\n\n'%s'?\n\npress y or n."),
        ("QLPROMPT", "do you want to quickload the game named\n\n'%s'?\n\npress y or n."),
        ("EMPTYSTRING", "empty slot"),
        ("GGSAVED", "game saved."),
        ("AMSTR_FOLLOWON", "Follow Mode ON"),
        ("AMSTR_FOLLOWOFF", "Follow Mode OFF"),
        ("AMSTR_GRIDON", "Grid ON"),
        ("AMSTR_GRIDOFF", "Grid OFF"),
    ];
    v.push(("E1TEXT", ""));
    v
}
