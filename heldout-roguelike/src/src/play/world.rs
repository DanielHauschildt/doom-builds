//! The game world: objects, players, movers and the shared results (chapters 04, 05).
use crate::fixed::*;
use crate::info::*;
use crate::level::*;

pub const MAXPLAYERS: usize = 4;
pub const MAXRADIUS: Fixed = 32 * FRACUNIT;
pub const MAPBLOCKSHIFT: i32 = 23;
pub const ONFLOORZ: Fixed = i32::MIN;
pub const ONCEILINGZ: Fixed = i32::MAX;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
pub const GRAVITY: Fixed = FRACUNIT;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const USERANGE: Fixed = 64 * FRACUNIT;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;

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
pub const MF_DROPOFF: i32 = 0x400;
pub const MF_PICKUP: i32 = 0x800;
pub const MF_NOCLIP: i32 = 0x1000;
pub const MF_SLIDE: i32 = 0x2000;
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
pub const MF_TRANSLATION: i32 = 0xc000000;
pub const MF_TRANSSHIFT: i32 = 26;

// mobj types (things.json order)
pub mod mt {
    pub const PLAYER: usize = 0;
    pub const POSSESSED: usize = 1;
    pub const SHOTGUY: usize = 2;
    pub const VILE: usize = 3;
    pub const FIRE: usize = 4;
    pub const UNDEAD: usize = 5;
    pub const TRACER: usize = 6;
    pub const SMOKE: usize = 7;
    pub const FATSO: usize = 8;
    pub const FATSHOT: usize = 9;
    pub const CHAINGUY: usize = 10;
    pub const TROOP: usize = 11;
    pub const SERGEANT: usize = 12;
    pub const SHADOWS: usize = 13;
    pub const HEAD: usize = 14;
    pub const BRUISER: usize = 15;
    pub const BRUISERSHOT: usize = 16;
    pub const KNIGHT: usize = 17;
    pub const SKULL: usize = 18;
    pub const SPIDER: usize = 19;
    pub const BABY: usize = 20;
    pub const CYBORG: usize = 21;
    pub const PAIN: usize = 22;
    pub const WOLFSS: usize = 23;
    pub const KEEN: usize = 24;
    pub const BOSSBRAIN: usize = 25;
    pub const BOSSSPIT: usize = 26;
    pub const BOSSTARGET: usize = 27;
    pub const SPAWNSHOT: usize = 28;
    pub const SPAWNFIRE: usize = 29;
    pub const BARREL: usize = 30;
    pub const TROOPSHOT: usize = 31;
    pub const HEADSHOT: usize = 32;
    pub const ROCKET: usize = 33;
    pub const PLASMA: usize = 34;
    pub const BFG: usize = 35;
    pub const ARACHPLAZ: usize = 36;
    pub const PUFF: usize = 37;
    pub const BLOOD: usize = 38;
    pub const TFOG: usize = 39;
    pub const IFOG: usize = 40;
    pub const TELEPORTMAN: usize = 41;
    pub const EXTRABFG: usize = 42;
    pub const CLIP: usize = 63;
    pub const SHOTGUN: usize = 77;
    pub const CHAINGUN: usize = 73;
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}
pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BT_SPECIAL: u8 = 128;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;

#[derive(Clone, Default)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: Option<MobjId>,
    pub sprev: Option<MobjId>,
    pub bnext: Option<MobjId>,
    pub bprev: Option<MobjId>,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub validcount: i32,
    pub ty: usize,
    pub tics: i32,
    pub state: i32,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: Option<MobjId>,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: Option<MobjId>,
    pub removed: bool,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct PspDef {
    /// None: empty
    pub state: Option<i32>,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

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

pub const AM_CLIP: usize = 0;
pub const AM_SHELL: usize = 1;
pub const AM_CELL: usize = 2;
pub const AM_MISL: usize = 3;
pub const AM_NOAMMO: i32 = 5;

pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

#[derive(Clone, Default)]
pub struct Player {
    pub mo: Option<MobjId>,
    pub playerstate: i32,
    pub cmd: TicCmd,
    pub viewz: Fixed,
    pub viewheight: Fixed,
    pub deltaviewheight: Fixed,
    pub bob: Fixed,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; 6],
    pub cards: [bool; 6],
    pub backpack: bool,
    pub frags: [i32; 4],
    pub readyweapon: i32,
    pub pendingweapon: i32,
    pub weaponowned: [bool; 9],
    pub ammo: [i32; 4],
    pub maxammo: [i32; 4],
    pub attackdown: bool,
    pub usedown: bool,
    pub cheats: i32,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    pub message: Option<String>,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub attacker: Option<MobjId>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
    /// turbo warning mark
    pub turbo_mark: bool,
}

// ---------------------------------------------------------------- movers

#[derive(Clone, Copy, Default, Debug)]
pub struct Door {
    pub ty: i32,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct FloorMove {
    pub ty: i32,
    pub crush: i32,
    pub sector: usize,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    pub speed: Fixed,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Ceiling {
    pub ty: i32,
    pub sector: usize,
    pub bottomheight: Fixed,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub crush: i32,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
    /// listed in activeceilings
    pub listed: bool,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Plat {
    pub sector: usize,
    pub speed: Fixed,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    pub status: i32,
    pub oldstatus: i32,
    pub crush: i32,
    pub tag: i32,
    pub ty: i32,
    /// in stasis (paused): takes no turn
    pub in_stasis: bool,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct LightFlash {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Strobe {
    pub sector: usize,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct FireFlicker {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}

#[derive(Clone, Copy, Debug)]
pub enum MoverKind {
    Door(Door),
    Floor(FloorMove),
    Ceiling(Ceiling),
    Plat(Plat),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Fire(FireFlicker),
}

#[derive(Clone, Debug)]
pub struct Mover {
    pub kind: MoverKind,
    pub removed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thinker {
    Mobj(MobjId),
    Mover(MoverId),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SoundOrigin {
    None,
    Mobj(MobjId),
    Sector(usize),
    Point(Fixed, Fixed),
    /// switch return place (index), position computed by the sound code from the button list
    Button(usize),
}

#[derive(Clone, Copy, Debug)]
pub enum SoundEvent {
    Start(SoundOrigin, i32),
    Stop(SoundOrigin),
}

#[derive(Clone, Copy, Default)]
pub struct Button {
    pub line: usize,
    pub where_: i32,
    pub btexture: i32,
    pub btimer: i32,
    pub soundorg: Option<usize>,
    pub used: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExitKind {
    None,
    Normal,
    Secret,
}

/// Everything that a tic of a level reads and writes.
pub struct World {
    pub info: Info,
    pub gamemode: GameMode,
    pub version: Version,
    pub commercial: bool,
    pub rng: Rng,
    pub level: Level,
    pub mobjs: Vec<Mobj>,
    pub movers: Vec<Mover>,
    pub thinkers: Vec<Thinker>,
    pub players: [Player; MAXPLAYERS],
    pub playeringame: [bool; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,

    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub netgame: bool,
    pub deathmatch: i32,
    pub respawnmonsters: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub leveltime: i32,
    pub gametic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub exit: ExitKind,
    pub demoplayback: bool,

    pub playerstarts: [MapThing; MAXPLAYERS],
    pub playerstart_seen: [bool; MAXPLAYERS],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: Vec<MobjId>,
    pub bodyqueslot: usize,
    pub itemrespawnque: std::collections::VecDeque<(MapThing, i32)>,

    pub activeceilings: [Option<MoverId>; 30],
    pub activeplats: [Option<MoverId>; 30],
    pub buttonlist: [Button; 16],
    pub linespeciallist: Vec<usize>,
    pub anims: Vec<Anim>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub switchlist: Vec<i32>,
    pub numswitches: usize,
    pub textureheights: Vec<Fixed>,
    pub skyflatnum: i32,
    pub skytexture: i32,
    pub levelTimer: bool,
    pub levelTimeCount: i32,
    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,
    pub brain_easy: bool,

    // shared results of chapter 05 §0.2
    pub validcount: i32,
    pub tmthing: Option<MobjId>,
    pub tmflags: i32,
    pub tmx: Fixed,
    pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub tmfloorz: Fixed,
    pub tmceilingz: Fixed,
    pub tmdropoff: Fixed,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub floatok: bool,
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    pub attackrange: Fixed,
    pub linetarget: Option<MobjId>,
    pub onground: bool,
    pub crushchange: i32,
    pub nofit: bool,
    pub bulletslope: Fixed,
    /// sound events produced by this tic
    pub sounds: Vec<SoundEvent>,
    pub autmap_close_request: bool,
    pub statusbar_reset: bool,
    /// a cheat took effect (roguelike run mark)
    pub cheat_used: bool,
    pub roguelike: bool,
    pub run_seq: u32,
    pub run_end_request: bool,
    /// level-start mark for sector special 9 etc
    pub numsectors_real: usize,
    pub version12_dummy: bool,
}

#[inline]
pub fn state_def(w: &World, st: i32) -> &crate::data::StateDef {
    &w.info.states[st as usize]
}

impl World {
    pub fn new(info: Info, gamemode: GameMode, version: Version) -> World {
        World {
            info,
            gamemode,
            version,
            commercial: gamemode == GameMode::Commercial,
            rng: Rng::default(),
            level: Level::default(),
            mobjs: Vec::new(),
            movers: Vec::new(),
            thinkers: Vec::new(),
            players: Default::default(),
            playeringame: [false; MAXPLAYERS],
            consoleplayer: 0,
            displayplayer: 0,
            gameskill: 2,
            gameepisode: 1,
            gamemap: 1,
            netgame: false,
            deathmatch: 0,
            respawnmonsters: false,
            fastparm: false,
            nomonsters: false,
            leveltime: 0,
            gametic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            exit: ExitKind::None,
            demoplayback: false,
            playerstarts: [MapThing::default(); MAXPLAYERS],
            playerstart_seen: [false; MAXPLAYERS],
            deathmatchstarts: Vec::new(),
            bodyque: Vec::new(),
            bodyqueslot: 0,
            itemrespawnque: Default::default(),
            activeceilings: [None; 30],
            activeplats: [None; 30],
            buttonlist: [Button::default(); 16],
            linespeciallist: Vec::new(),
            anims: Vec::new(),
            texturetranslation: Vec::new(),
            flattranslation: Vec::new(),
            switchlist: Vec::new(),
            numswitches: 0,
            textureheights: Vec::new(),
            skyflatnum: 0,
            skytexture: 0,
            levelTimer: false,
            levelTimeCount: 0,
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: false,
            validcount: 1,
            tmthing: None,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoff: 0,
            ceilingline: None,
            spechit: Vec::new(),
            numspechit: 0,
            floatok: false,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            attackrange: 0,
            linetarget: None,
            onground: false,
            crushchange: 0,
            nofit: false,
            bulletslope: 0,
            sounds: Vec::new(),
            autmap_close_request: false,
            statusbar_reset: false,
            cheat_used: false,
            roguelike: false,
            run_seq: 0,
            run_end_request: false,
            numsectors_real: 0,
            version12_dummy: false,
        }
    }

    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id as usize]
    }
    #[inline]
    pub fn mom(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id as usize]
    }
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.rng.p_random()
    }
    pub fn start_sound(&mut self, origin: SoundOrigin, sfx: i32) {
        if sfx > 0 && crate::sound::start_draw(self, origin, sfx) {
            self.sounds.push(SoundEvent::Start(origin, sfx));
        }
    }
    pub fn start_sound_mo(&mut self, mo: Option<MobjId>, sfx: i32) {
        let o = match mo {
            Some(m) => SoundOrigin::Mobj(m),
            None => SoundOrigin::None,
        };
        self.start_sound(o, sfx);
    }
    pub fn is_ultimate_or_later(&self) -> bool {
        self.version >= Version::Ultimate
    }

    pub fn add_thinker_mover(&mut self, kind: MoverKind) -> MoverId {
        let id = self.movers.len() as MoverId;
        self.movers.push(Mover { kind, removed: false });
        self.thinkers.push(Thinker::Mover(id));
        id
    }
    pub fn remove_mover(&mut self, id: MoverId) {
        self.movers[id as usize].removed = true;
    }
    pub fn mover(&self, id: MoverId) -> &MoverKind {
        &self.movers[id as usize].kind
    }
    pub fn mover_mut(&mut self, id: MoverId) -> &mut MoverKind {
        &mut self.movers[id as usize].kind
    }

    /// Drops removed thinkers from the list, keeping the order.
    pub fn compact_thinkers(&mut self) {
        let mobjs = &self.mobjs;
        let movers = &self.movers;
        self.thinkers.retain(|t| match *t {
            Thinker::Mobj(m) => !mobjs[m as usize].removed,
            Thinker::Mover(m) => !movers[m as usize].removed,
        });
    }

    /// Mobj ids of existing objects in order of creation.
    pub fn mobj_order(&self) -> Vec<MobjId> {
        self.thinkers
            .iter()
            .filter_map(|t| match *t {
                Thinker::Mobj(m) if !self.mobjs[m as usize].removed => Some(m),
                _ => None,
            })
            .collect()
    }

    // ------------------------------------------------------------ positions

    /// Subsector of a point (chapter 05 §1.3).
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        let nodes = &self.level.nodes;
        if nodes.is_empty() {
            return 0;
        }
        let mut nodenum = nodes.len() as u32 - 1;
        while nodenum & NF_SUBSECTOR as u32 == 0 {
            let node = &nodes[nodenum as usize];
            let side = point_on_node_side(x, y, node);
            nodenum = node.children[side] as u32;
        }
        (nodenum & !(NF_SUBSECTOR as u32)) as usize
    }
    #[inline]
    pub fn sector_at(&self, x: Fixed, y: Fixed) -> usize {
        self.level.subsectors[self.point_in_subsector(x, y)].sector
    }
    #[inline]
    pub fn mobj_sector(&self, id: MobjId) -> usize {
        self.level.subsectors[self.mo(id).subsector].sector
    }

    /// P_UnsetThingPosition
    pub fn unset_thing_position(&mut self, id: MobjId) {
        let m = self.mobjs[id as usize].clone();
        if m.flags & MF_NOSECTOR == 0 {
            if let Some(n) = m.snext {
                self.mobjs[n as usize].sprev = m.sprev;
            }
            if let Some(p) = m.sprev {
                self.mobjs[p as usize].snext = m.snext;
            } else {
                let sec = self.level.subsectors[m.subsector].sector;
                self.level.sectors[sec].thinglist = m.snext;
            }
        }
        if m.flags & MF_NOBLOCKMAP == 0 {
            if let Some(n) = m.bnext {
                self.mobjs[n as usize].bprev = m.bprev;
            }
            if let Some(p) = m.bprev {
                self.mobjs[p as usize].bnext = m.bnext;
            } else {
                let bx = m.x.wrapping_sub(self.level.bmaporgx) >> MAPBLOCKSHIFT;
                let by = m.y.wrapping_sub(self.level.bmaporgy) >> MAPBLOCKSHIFT;
                if bx >= 0 && bx < self.level.bmapwidth && by >= 0 && by < self.level.bmapheight {
                    let idx = (by * self.level.bmapwidth + bx) as usize;
                    if idx < self.level.blocklinks.len() {
                        self.level.blocklinks[idx] = m.bnext;
                    }
                }
            }
        }
    }

    /// P_SetThingPosition
    pub fn set_thing_position(&mut self, id: MobjId) {
        let (x, y, flags) = {
            let m = &self.mobjs[id as usize];
            (m.x, m.y, m.flags)
        };
        let ss = self.point_in_subsector(x, y);
        self.mobjs[id as usize].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let sec = self.level.subsectors[ss].sector;
            let head = self.level.sectors[sec].thinglist;
            self.mobjs[id as usize].sprev = None;
            self.mobjs[id as usize].snext = head;
            if let Some(h) = head {
                self.mobjs[h as usize].sprev = Some(id);
            }
            self.level.sectors[sec].thinglist = Some(id);
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.level.bmaporgx) >> MAPBLOCKSHIFT;
            let by = y.wrapping_sub(self.level.bmaporgy) >> MAPBLOCKSHIFT;
            let mut linked = false;
            if bx >= 0 && by >= 0 && bx < self.level.bmapwidth && by < self.level.bmapheight {
                let idx = (by * self.level.bmapwidth + bx) as usize;
                if idx < self.level.blocklinks.len() {
                    let head = self.level.blocklinks[idx];
                    self.mobjs[id as usize].bprev = None;
                    self.mobjs[id as usize].bnext = head;
                    if let Some(h) = head {
                        self.mobjs[h as usize].bprev = Some(id);
                    }
                    self.level.blocklinks[idx] = Some(id);
                    linked = true;
                }
            }
            if !linked {
                self.mobjs[id as usize].bnext = None;
                self.mobjs[id as usize].bprev = None;
            }
        }
    }
}

/// Side test for the node tree (chapter 05 §1.3).
pub fn point_on_node_side(x: Fixed, y: Fixed, node: &Node) -> usize {
    if node.dx == 0 {
        if x <= node.x {
            return (node.dy > 0) as usize;
        }
        return (node.dy < 0) as usize;
    }
    if node.dy == 0 {
        if y <= node.y {
            return (node.dx < 0) as usize;
        }
        return (node.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    // sign check
    if ((node.dy ^ node.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((node.dy ^ dx) as u32) & 0x8000_0000 != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(node.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, node.dx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}
