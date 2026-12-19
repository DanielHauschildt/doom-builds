// Core data structures.
pub const MAXPLAYERS: usize = 4;
pub const NUMWEAPONS: usize = 9;
pub const NUMAMMO: usize = 4;
pub const NUMPOWERS: usize = 6;
pub const NUMCARDS: usize = 6;

pub const WP_FIST: i32 = 0;
pub const WP_PISTOL: i32 = 1;
pub const WP_SHOTGUN: i32 = 2;
pub const WP_CHAINGUN: i32 = 3;
pub const WP_MISSILE: i32 = 4;
pub const WP_PLASMA: i32 = 5;
pub const WP_BFG: i32 = 6;
pub const WP_CHAINSAW: i32 = 7;
pub const WP_SUPERSHOTGUN: i32 = 8;
pub const WP_NOCHANGE: i32 = 10;

pub const AM_CLIP: i32 = 0;
pub const AM_SHELL: i32 = 1;
pub const AM_CELL: i32 = 2;
pub const AM_MISL: i32 = 3;
pub const AM_NOAMMO: i32 = 5;

pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;

pub const INVULNTICS: i32 = 30 * 35;
pub const INVISTICS: i32 = 60 * 35;
pub const INFRATICS: i32 = 120 * 35;
pub const IRONTICS: i32 = 60 * 35;

pub const IT_BLUECARD: usize = 0;
pub const IT_YELLOWCARD: usize = 1;
pub const IT_REDCARD: usize = 2;
pub const IT_BLUESKULL: usize = 3;
pub const IT_YELLOWSKULL: usize = 4;
pub const IT_REDSKULL: usize = 5;

pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BT_SPECIAL: u8 = 128;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

pub const ST_HORIZONTAL: i32 = 0;
pub const ST_VERTICAL: i32 = 1;
pub const ST_POSITIVE: i32 = 2;
pub const ST_NEGATIVE: i32 = 3;

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

#[derive(Clone, Copy, Default)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

#[derive(Clone, Copy, Default)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_: i16,
    pub options: i16,
}

#[derive(Clone, Copy)]
pub struct Mobj {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub snext: i32,
    pub sprev: i32,
    pub angle: u32,
    pub sprite: i32,
    pub frame: i32,
    pub bnext: i32,
    pub bprev: i32,
    pub subsector: i32,
    pub floorz: i32,
    pub ceilingz: i32,
    pub radius: i32,
    pub height: i32,
    pub momx: i32,
    pub momy: i32,
    pub momz: i32,
    pub validcount: i32,
    pub type_: i32,
    pub tics: i32,
    pub state: i32,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: i32,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: i32,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: i32,
    pub thinker: usize,
    pub removed: bool,
    pub sector: i32,
}

impl Mobj {
    pub fn blank() -> Mobj {
        Mobj {
            x: 0, y: 0, z: 0, snext: -1, sprev: -1, angle: 0, sprite: 0, frame: 0, bnext: -1, bprev: -1,
            subsector: 0, floorz: 0, ceilingz: 0, radius: 0, height: 0, momx: 0, momy: 0, momz: 0,
            validcount: 0, type_: 0, tics: 0, state: 0, flags: 0, health: 0, movedir: 0, movecount: 0,
            target: -1, reactiontime: 0, threshold: 0, player: -1, lastlook: 0,
            spawnpoint: MapThing::default(), tracer: -1, thinker: 0, removed: false, sector: 0,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct PspDef {
    pub state: i32, // -1 = none
    pub tics: i32,
    pub sx: i32,
    pub sy: i32,
}

#[derive(Clone)]
pub struct Player {
    pub mo: i32,
    pub playerstate: i32,
    pub cmd: TicCmd,
    pub viewz: i32,
    pub viewheight: i32,
    pub deltaviewheight: i32,
    pub bob: i32,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; NUMPOWERS],
    pub cards: [bool; NUMCARDS],
    pub backpack: bool,
    pub frags: [i32; MAXPLAYERS],
    pub readyweapon: i32,
    pub pendingweapon: i32,
    pub weaponowned: [bool; NUMWEAPONS],
    pub ammo: [i32; NUMAMMO],
    pub maxammo: [i32; NUMAMMO],
    pub attackdown: bool,
    pub usedown: bool,
    pub cheats: i32,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    pub message: i32, // text id or -1; -2 = dynamic in message_str
    pub message_str: String,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub attacker: i32,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
}

impl Player {
    pub fn new() -> Player {
        Player {
            mo: -1, playerstate: PST_LIVE, cmd: TicCmd::default(), viewz: 0, viewheight: 0, deltaviewheight: 0,
            bob: 0, health: 0, armorpoints: 0, armortype: 0, powers: [0; NUMPOWERS], cards: [false; NUMCARDS],
            backpack: false, frags: [0; MAXPLAYERS], readyweapon: 0, pendingweapon: 0, weaponowned: [false; NUMWEAPONS],
            ammo: [0; NUMAMMO], maxammo: [0; NUMAMMO], attackdown: false, usedown: false, cheats: 0, refire: 0,
            killcount: 0, itemcount: 0, secretcount: 0, message: -1, message_str: String::new(), damagecount: 0,
            bonuscount: 0, attacker: -1, extralight: 0, fixedcolormap: 0, colormap: 0,
            psprites: [PspDef { state: -1, tics: 0, sx: 0, sy: 0 }; 2], didsecret: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum SpecData {
    None,
    Ceiling(i32),
    Door(i32),
    Floor(i32),
    Plat(i32),
}

#[derive(Clone, Copy)]
pub struct Sector {
    pub floorheight: i32,
    pub ceilingheight: i32,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: i32,
    pub blockbox: [i32; 4],
    pub soundorg_x: i32,
    pub soundorg_y: i32,
    pub validcount: i32,
    pub thinglist: i32,
    pub specialdata: SpecData,
    pub linecount: i32,
    pub lines: usize, // index into linebuffer
}

#[derive(Clone, Copy)]
pub struct Side {
    pub textureoffset: i32,
    pub rowoffset: i32,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: i32,
}

#[derive(Clone, Copy)]
pub struct Line {
    pub v1: usize,
    pub v2: usize,
    pub dx: i32,
    pub dy: i32,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub sidenum: [i32; 2],
    pub bbox: [i32; 4],
    pub slopetype: i32,
    pub frontsector: i32,
    pub backsector: i32,
    pub validcount: i32,
}

#[derive(Clone, Copy)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub offset: i32,
    pub angle: u32,
    pub sidedef: i32,
    pub linedef: usize,
    pub frontsector: i32,
    pub backsector: i32,
}

#[derive(Clone, Copy)]
pub struct Subsector {
    pub sector: i32,
    pub numlines: i32,
    pub firstline: i32,
}

#[derive(Clone, Copy)]
pub struct Node {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
    pub bbox: [[i32; 4]; 2],
    pub children: [u16; 2],
}

pub const NF_SUBSECTOR: u16 = 0x8000;

// ---- movers ----
#[derive(Clone, Copy)]
pub struct Ceiling {
    pub type_: i32,
    pub sector: i32,
    pub bottomheight: i32,
    pub topheight: i32,
    pub speed: i32,
    pub crush: i32,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
    pub thinker: usize,
}

#[derive(Clone, Copy)]
pub struct Door {
    pub type_: i32,
    pub sector: i32,
    pub topheight: i32,
    pub speed: i32,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
    pub thinker: usize,
}

#[derive(Clone, Copy)]
pub struct Floor {
    pub type_: i32,
    pub crush: i32,
    pub sector: i32,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: i32,
    pub speed: i32,
    pub thinker: usize,
}

#[derive(Clone, Copy)]
pub struct Plat {
    pub sector: i32,
    pub speed: i32,
    pub low: i32,
    pub high: i32,
    pub wait: i32,
    pub count: i32,
    pub status: i32,
    pub oldstatus: i32,
    pub crush: i32,
    pub tag: i32,
    pub type_: i32,
    pub thinker: usize,
}

#[derive(Clone, Copy)]
pub struct Light {
    pub kind: i32, // 0 flash (broken), 1 strobe, 2 glow, 3 fire flicker
    pub sector: i32,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
    pub darktime: i32,
    pub brighttime: i32,
    pub direction: i32,
    pub thinker: usize,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Think {
    Mobj(i32),
    Ceiling(i32),
    Door(i32),
    Floor(i32),
    Plat(i32),
    Light(i32),
    Removed,
}

#[derive(Clone, Copy)]
pub struct Button {
    pub line: i32,
    pub where_: i32, // 0 top 1 middle 2 bottom
    pub btexture: i32,
    pub btimer: i32,
    pub sector: i32, // soundorg sector, -1 none
}
pub const TICRATE: i32 = 35;
