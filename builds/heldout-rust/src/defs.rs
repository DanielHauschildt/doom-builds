// Basic types, constants and fixed-point math (spec ch. 02).
#![allow(dead_code)]
pub type Fixed = i32;
pub type Angle = u32;

pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 1 << 16;
pub const MAXINT: i32 = i32::MAX;
pub const MININT: i32 = i32::MIN;
pub const ANG45: u32 = 0x20000000;
pub const ANG90: u32 = 0x40000000;
pub const ANG180: u32 = 0x80000000;
pub const ANG270: u32 = 0xC0000000;
pub const FINEANGLES: i32 = 8192;
pub const FINEMASK: i32 = 8191;
pub const ANGLETOFINESHIFT: u32 = 19;
pub const SLOPERANGE: i32 = 2048;
pub const DBITS: i32 = 5;

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub sprite: i32,
    pub frame: i32,
    pub tics: i32,
    pub action: crate::info::Action,
    pub nextstate: i32,
    pub misc1: i32,
    pub misc2: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct MobjInfo {
    pub doomednum: i32,
    pub spawnstate: i32,
    pub spawnhealth: i32,
    pub seestate: i32,
    pub seesound: i32,
    pub reactiontime: i32,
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

#[derive(Clone, Copy, Debug)]
pub struct SfxInfo {
    pub name: &'static str,
    pub singularity: i32,
    pub priority: i32,
    pub link: i32,
    pub pitch: i32,
    pub volume: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct WeaponInfo {
    pub ammo: i32,
    pub upstate: i32,
    pub downstate: i32,
    pub readystate: i32,
    pub atkstate: i32,
    pub flashstate: i32,
}

// mobj flags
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
pub const MF_DROPOFF: i32 = 1024;
pub const MF_PICKUP: i32 = 2048;
pub const MF_NOCLIP: i32 = 4096;
pub const MF_SLIDE: i32 = 8192;
pub const MF_FLOAT: i32 = 16384;
pub const MF_TELEPORT: i32 = 32768;
pub const MF_MISSILE: i32 = 65536;
pub const MF_DROPPED: i32 = 131072;
pub const MF_SHADOW: i32 = 262144;
pub const MF_NOBLOOD: i32 = 524288;
pub const MF_CORPSE: i32 = 1048576;
pub const MF_INFLOAT: i32 = 2097152;
pub const MF_COUNTKILL: i32 = 4194304;
pub const MF_COUNTITEM: i32 = 8388608;
pub const MF_SKULLFLY: i32 = 16777216;
pub const MF_NOTDMATCH: i32 = 33554432;
pub const MF_TRANSLATION: i32 = 201326592;
pub const MF_TRANSSHIFT: i32 = 26;

// line flags
pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

pub const MAXPLAYERS: usize = 4;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;
pub const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
pub const MAXRADIUS: i32 = 32 * FRACUNIT;
pub const GRAVITY: i32 = FRACUNIT;
pub const MAXMOVE: i32 = 30 * FRACUNIT;
pub const USERANGE: i32 = 64 * FRACUNIT;
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 32 * 64 * FRACUNIT;
pub const FLOATSPEED: i32 = 4 * FRACUNIT;
pub const ONFLOORZ: i32 = MININT;
pub const ONCEILINGZ: i32 = MAXINT;
pub const STOPSPEED: i32 = 0x1000;
pub const FRICTION: i32 = 0xE800;
pub const MAXBOB: i32 = 0x100000;
pub const BASETHRESHOLD: i32 = 100;
pub const ITEMQUESIZE: usize = 128;
pub const BODYQUESIZE: usize = 32;
pub const MAXHEALTH: i32 = 100;
pub const ANG5: u32 = ANG90 / 18;

// ticcmd buttons
pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 0x38;
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BT_SPECIAL: u8 = 0x80;
pub const BT_SPECIALMASK: u8 = 3;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 0x1C;
pub const BTS_SAVESHIFT: u8 = 2;

// weapons, ammo, powers, cards
pub const WP_FIST: i32 = 0;
pub const WP_PISTOL: i32 = 1;
pub const WP_SHOTGUN: i32 = 2;
pub const WP_CHAINGUN: i32 = 3;
pub const WP_MISSILE: i32 = 4;
pub const WP_PLASMA: i32 = 5;
pub const WP_BFG: i32 = 6;
pub const WP_CHAINSAW: i32 = 7;
pub const WP_SUPERSHOTGUN: i32 = 8;
pub const NUMWEAPONS: usize = 9;
pub const WP_NOCHANGE: i32 = 10;
pub const AM_CLIP: i32 = 0;
pub const AM_SHELL: i32 = 1;
pub const AM_CELL: i32 = 2;
pub const AM_MISL: i32 = 3;
pub const NUMAMMO: usize = 4;
pub const AM_NOAMMO: i32 = 5;
pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;
pub const NUMPOWERS: usize = 6;
pub const NUMCARDS: usize = 6;
pub const IT_BLUECARD: usize = 0;
pub const IT_YELLOWCARD: usize = 1;
pub const IT_REDCARD: usize = 2;
pub const IT_BLUESKULL: usize = 3;
pub const IT_YELLOWSKULL: usize = 4;
pub const IT_REDSKULL: usize = 5;
pub const INVULNTICS: i32 = 30 * 35;
pub const INVISTICS: i32 = 60 * 35;
pub const INFRATICS: i32 = 120 * 35;
pub const IRONTICS: i32 = 60 * 35;
pub const MAXAMMO: [i32; 4] = [200, 50, 300, 50];
pub const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;
pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const SK_BABY: i32 = 0;
pub const SK_EASY: i32 = 1;
pub const SK_MEDIUM: i32 = 2;
pub const SK_HARD: i32 = 3;
pub const SK_NIGHTMARE: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode { Shareware = 0, Registered = 1, Commercial = 2, Retail = 3, Indetermined = 4 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMission { Doom, Doom2, PackTnt, PackPlut, PackChex, PackHacx, None }

pub const EXE_DOOM_1_2: i32 = 0;
pub const EXE_DOOM_1_5: i32 = 1;
pub const EXE_DOOM_1_666: i32 = 2;
pub const EXE_DOOM_1_7: i32 = 3;
pub const EXE_DOOM_1_8: i32 = 4;
pub const EXE_DOOM_1_9: i32 = 5;
pub const EXE_HACX: i32 = 6;
pub const EXE_ULTIMATE: i32 = 7;
pub const EXE_FINAL: i32 = 8;
pub const EXE_FINAL2: i32 = 9;
pub const EXE_CHEX: i32 = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState { Level = 0, Intermission = 1, Finale = 2, DemoScreen = 3 }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameAction { Nothing, LoadLevel, NewGame, LoadGame, SaveGame, PlayDemo, Completed, Victory, WorldDone, Screenshot }

#[derive(Clone, Copy, Default, Debug)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

// ---------------- fixed point ----------------
#[inline]
pub fn fixed_mul(a: Fixed, b: Fixed) -> Fixed {
    ((a as i64 * b as i64) >> 16) as i32
}

#[inline]
pub fn fixed_div(a: Fixed, b: Fixed) -> Fixed {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 { MININT } else { MAXINT }
    } else {
        fixed_div2(a, b)
    }
}

pub fn fixed_div2(a: Fixed, b: Fixed) -> Fixed {
    if b == 0 { panic!("FixedDiv: divide by zero"); }
    let mut r = (a as i64) * 65536;
    let mut bb = b as i64;
    if bb < 0 { r = -r; bb = -bb; }
    if r >= (1i64 << 31) * bb || r < -(1i64 << 31) * bb {
        panic!("FixedDiv: divide by zero");
    }
    (r / bb) as i32
}

#[inline]
pub fn finesine(i: usize) -> i32 { crate::info::FINESINE[i] }
#[inline]
pub fn finecosine(i: usize) -> i32 { crate::info::FINESINE[i + 2048] }
#[inline]
pub fn fine(a: Angle) -> usize { (a >> ANGLETOFINESHIFT) as usize }

pub fn slope_div(num: u32, den: u32) -> i32 {
    if den < 512 { return SLOPERANGE; }
    let ans = (num << 3) / (den >> 8);
    if ans <= SLOPERANGE as u32 { ans as i32 } else { SLOPERANGE }
}

/// R_PointToAngle relative to (vx,vy)
pub fn point_to_angle2(vx: Fixed, vy: Fixed, x: Fixed, y: Fixed) -> Angle {
    let mut x = x.wrapping_sub(vx);
    let mut y = y.wrapping_sub(vy);
    if x == 0 && y == 0 { return 0; }
    let t = &crate::info::TANTOANGLE;
    if x >= 0 {
        if y >= 0 {
            if x > y { t[slope_div(y as u32, x as u32) as usize] }
            else { ANG90.wrapping_sub(1).wrapping_sub(t[slope_div(x as u32, y as u32) as usize]) }
        } else {
            y = y.wrapping_neg();
            if x > y { 0u32.wrapping_sub(t[slope_div(y as u32, x as u32) as usize]) }
            else { ANG270.wrapping_add(t[slope_div(x as u32, y as u32) as usize]) }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y { ANG180.wrapping_sub(1).wrapping_sub(t[slope_div(y as u32, x as u32) as usize]) }
            else { ANG90.wrapping_add(t[slope_div(x as u32, y as u32) as usize]) }
        } else {
            y = y.wrapping_neg();
            if x > y { ANG180.wrapping_add(t[slope_div(y as u32, x as u32) as usize]) }
            else { ANG270.wrapping_sub(1).wrapping_sub(t[slope_div(x as u32, y as u32) as usize]) }
        }
    }
}

#[inline]
pub fn aprox_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy { dx.wrapping_add(dy).wrapping_sub(dx >> 1) } else { dx.wrapping_add(dy).wrapping_sub(dy >> 1) }
}

pub fn clear_box(b: &mut [Fixed; 4]) {
    b[BOXTOP] = MININT; b[BOXRIGHT] = MININT;
    b[BOXBOTTOM] = MAXINT; b[BOXLEFT] = MAXINT;
}
pub fn add_to_box(b: &mut [Fixed; 4], x: Fixed, y: Fixed) {
    if x < b[BOXLEFT] { b[BOXLEFT] = x; } else if x > b[BOXRIGHT] { b[BOXRIGHT] = x; }
    if y < b[BOXBOTTOM] { b[BOXBOTTOM] = y; } else if y > b[BOXTOP] { b[BOXTOP] = y; }
}

/// ANG45 * (angle / 45) with C semantics
pub fn snap_angle(a: i16) -> Angle {
    let n = (a as i32) / 45;
    (ANG45 as i32).wrapping_mul(n) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn math() {
        assert_eq!(fixed_mul(3 << 16, 5 << 16), 15 << 16);
        assert_eq!(fixed_mul(-1, 1), -1);
        assert_eq!(fixed_mul(0x7FFFFFFF, 0x7FFFFFFF), -65536);
        assert_eq!(fixed_div(1 << 16, 0), MAXINT);
        assert_eq!(fixed_div(-1, 0), MININT);
        assert_eq!(fixed_div(0, 0), MAXINT);
        assert_eq!(fixed_div(1 << 16, 3 << 16), 21845);
        assert_eq!(fixed_div(-(1 << 16), 3 << 16), -21845);
        assert_eq!(fixed_div(0x7FFFFFFF, 0x20000), 1073741823);
        assert_eq!(fixed_div(0x7FFFFFFF, 0x1FFFF), MAXINT);
        assert_eq!(slope_div(0, 100), 2048);
        assert_eq!(slope_div(0x20000000, 0x40000000), 0);
        assert_eq!(point_to_angle2(0, 0, 1 << 16, 0), 0);
        assert_eq!(point_to_angle2(0, 0, 0, 1 << 16), 0x3FFFFFFF);
        assert_eq!(point_to_angle2(0, 0, -(1 << 16), 0), 0x7FFFFFFF);
        assert_eq!(point_to_angle2(0, 0, 0, -(1 << 16)), 0xC0000000);
        assert_eq!(point_to_angle2(0, 0, 100, 0), 0x20000000);
        assert_eq!(aprox_distance(3 << 16, 4 << 16), 360448);
        assert_eq!(finecosine(0), finesine(2048));
        assert_eq!(&crate::info::RNDTABLE[0..4], &[0, 8, 109, 220]);
        assert_eq!(snap_angle(-90), 0xC0000000);
    }
}

impl Default for GameMode { fn default() -> Self { GameMode::Indetermined } }

impl Default for GameMission { fn default() -> Self { GameMission::None } }

impl Default for GameState { fn default() -> Self { GameState::DemoScreen } }

impl Default for GameAction { fn default() -> Self { GameAction::Nothing } }

/// Contiguous original layout: finetangent[0..4096] followed by finesine[0..10240] (ch09 §6.4).
/// `ft(i)` with i in -4096..10240 relative to finesine.
#[inline]
pub fn fine_any(i: i32) -> i32 {
    if i < 0 { crate::info::FINETANGENT[(4096 + i) as usize] } else { crate::info::FINESINE[i as usize] }
}
