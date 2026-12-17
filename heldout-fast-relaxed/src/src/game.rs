// Game state, objects, thinkers, level setup and the tic (chapters 01, 03, 04).
use crate::fixed::*;
use crate::info::*;
use crate::level::*;
use crate::spec::Mover;
use crate::tables::*;
use crate::textures::*;
use crate::wad::*;
use std::sync::Arc;

pub const MAXPLAYERS: usize = 4;
pub const NUMPOWERS: usize = 6;
pub const NUMCARDS: usize = 6;
pub const NUMWEAPONS: usize = 9;
pub const NUMAMMO: usize = 4;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const MAXHEALTH: i32 = 100;
pub const ONFLOORZ: Fixed = i32::MIN;
pub const ONCEILINGZ: Fixed = i32::MAX;
pub const MAPBLOCKSHIFT: i32 = 23;
pub const MAXRADIUS: Fixed = 32 * FRACUNIT;

pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;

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
pub const BT_SPECIALMASK: u8 = 3;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;

pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode {
    Shareware,
    Registered,
    Retail,
    Commercial,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState {
    Level,
    Intermission,
    Finale,
    DemoScreen,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameAction {
    Nothing,
    LoadLevel,
    NewGame,
    Completed,
    Victory,
    WorldDone,
    PlayDemo,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct Pspdef {
    pub state: i32, // -1 = empty
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

#[derive(Clone)]
pub struct Player {
    pub mo: i32,
    pub playerstate: i32,
    pub cmd: TicCmd,
    pub viewz: Fixed,
    pub viewheight: Fixed,
    pub deltaviewheight: Fixed,
    pub bob: Fixed,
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
    pub message: Option<String>,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub attacker: i32,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub psprites: [Pspdef; 2],
    pub didsecret: bool,
    pub turbo_marked: bool,
}

impl Player {
    pub fn new() -> Player {
        Player {
            mo: -1,
            playerstate: PST_LIVE,
            cmd: TicCmd::default(),
            viewz: 0,
            viewheight: 0,
            deltaviewheight: 0,
            bob: 0,
            health: 0,
            armorpoints: 0,
            armortype: 0,
            powers: [0; NUMPOWERS],
            cards: [false; NUMCARDS],
            backpack: false,
            frags: [0; MAXPLAYERS],
            readyweapon: 0,
            pendingweapon: 0,
            weaponowned: [false; NUMWEAPONS],
            ammo: [0; NUMAMMO],
            maxammo: [0; NUMAMMO],
            attackdown: false,
            usedown: false,
            cheats: 0,
            refire: 0,
            killcount: 0,
            itemcount: 0,
            secretcount: 0,
            message: None,
            damagecount: 0,
            bonuscount: 0,
            attacker: -1,
            extralight: 0,
            fixedcolormap: 0,
            psprites: [Pspdef { state: -1, tics: 0, sx: 0, sy: 0 }; 2],
            didsecret: false,
            turbo_marked: false,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: i32,
    pub sprev: i32,
    pub bnext: i32,
    pub bprev: i32,
    pub subsector: i32,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub angle: Angle,
    pub type_: usize,
    pub tics: i32,
    pub state: i32,
    pub sprite: i32,
    pub frame: i32,
    pub flags: u32,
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
    pub removed: bool,
    pub sector: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Thinker {
    Mobj(u32),
    Mover(u32),
}

#[derive(Clone, Copy, Default)]
pub struct Intercept {
    pub frac: Fixed,
    pub isaline: bool,
    pub idx: i32,
}

#[derive(Clone, Copy, Default)]
pub struct Divline {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

pub struct Game {
    pub wad: Arc<Wad>,
    pub texdefs: TexDefs,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: Vec<WeaponInfo>,
    pub texts: Vec<(String, String, String)>,
    pub gamemode: GameMode,
    pub ultimate: bool, // version Ultimate Doom (else 1.9)
    pub lv: Level,
    pub mobjs: Vec<Mobj>,
    pub movers: Vec<Mover>,
    pub thinkers: Vec<Thinker>,
    pub players: [Player; MAXPLAYERS],
    pub playeringame: [bool; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub playerstarts: [MapThing; MAXPLAYERS],
    pub playerstart_seen: [bool; MAXPLAYERS],
    pub deathmatchstarts: Vec<MapThing>,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub leveltime: i32,
    pub gametic: i32,
    pub prndindex: usize,
    pub face_rndindex: usize,
    pub netgame: bool,
    pub deathmatch: i32,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub prev_skill_for_fast: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub paused: bool,
    pub secretexit: bool,
    pub demoplayback: bool,
    pub skytexture: i32,
    pub skyflatnum: i32,
    pub viewactive: bool,
    pub levelstarttic: i32,
    // map/collision globals (chapter 05 §0.2)
    pub tmthing: i32,
    pub tmflags: u32,
    pub tmx: Fixed,
    pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub floatok: bool,
    pub tmfloorz: Fixed,
    pub tmceilingz: Fixed,
    pub tmdropoffz: Fixed,
    pub ceilingline: i32,
    pub spechit: Vec<i32>,
    pub numspechit: i32,
    pub crushchange: i32,
    pub nofit: i32,
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    pub validcount: i32,
    pub intercepts: Vec<Intercept>,
    pub trace: Divline,
    pub earlyout: bool,
    pub bestslidefrac: Fixed,
    pub secondslidefrac: Fixed,
    pub bestslideline: i32,
    pub secondslideline: i32,
    pub slidemo: i32,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub linetarget: i32,
    pub shootthing: i32,
    pub shootz: Fixed,
    pub la_damage: i32,
    pub attackrange: Fixed,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub bulletslope: Fixed,
    pub usething: i32,
    pub bombsource: i32,
    pub bombspot: i32,
    pub bombdamage: i32,
    pub sightzstart: Fixed,
    pub strace: Divline,
    pub t2x: Fixed,
    pub t2y: Fixed,
    pub onground: bool,
    pub soundtarget: i32,
    // monster AI globals
    pub vileobj: i32,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub corpsehit: i32,
    pub braintargets: Vec<i32>,
    pub braintargeton: usize,
    pub brain_easy: bool,
    // specials
    pub activeceilings: [i32; 30],
    pub activeplats: [i32; 30],
    pub buttonlist: [crate::spec::Button; 16],
    pub linespeciallist: Vec<i32>,
    pub levelTimer: bool,
    pub levelTimeCount: i32,
    pub anims: Vec<crate::spec::Anim>,
    pub switchlist: Vec<i32>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub itemrespawnque: Vec<(MapThing, i32)>,
    pub bodyque: [i32; 32],
    pub bodyqueslot: usize,
    // intermission / finale
    pub wi: crate::wi::Intermission,
    pub wminfo_next: i32,
    pub finale: crate::wi::Finale,
    pub dofrags_prev: bool,
    // status bar face state etc
    pub st: crate::stbar::StState,
    pub hu: crate::stbar::HuState,
    pub demo: Vec<u8>,
    pub demo_p: usize,
    pub demo_ended: bool,
    pub level_seq: u32,
    /// changes whenever a side's textures change or a new level starts (picture snapshots)
    pub sides_version: u32,
    /// changes whenever texturetranslation or flattranslation change (picture snapshots)
    pub trans_version: u32,
}

pub fn texts_init() -> Vec<(String, String, String)> {
    TEXTS.iter().map(|&(k, t, p)| (k.to_string(), t.to_string(), p.to_string())).collect()
}

impl Game {
    pub fn new(wad: Arc<Wad>, gamemode: GameMode, ultimate: bool) -> Game {
        let texdefs = TexDefs::load(&wad);
        let skyflatnum = {
            let n = name8("F_SKY1");
            match wad.check8(&n) {
                Some(l) => l as i32 - texdefs.firstflat as i32,
                None => -1,
            }
        };
        let empty_level = Level {
            vertexes: vec![],
            sectors: vec![],
            numsectors: 0,
            sides: vec![],
            lines: vec![],
            segs: vec![],
            subsectors: vec![],
            nodes: vec![],
            things: vec![],
            linebuffer: vec![],
            reject: vec![],
            blockmaplump: vec![],
            bmaporgx: 0,
            bmaporgy: 0,
            bmapwidth: 0,
            bmapheight: 0,
            blocklinks: vec![],
            ssgrid: crate::level::SsGrid::build(&[], &[]),
            line_vc: vec![],
            seg_line: vec![],
            sight: vec![],
        };
        let mut g = Game {
            wad,
            texdefs,
            states: STATES_INIT.to_vec(),
            mobjinfo: MOBJINFO_INIT.to_vec(),
            weaponinfo: WEAPONINFO_INIT.to_vec(),
            texts: texts_init(),
            gamemode,
            ultimate,
            lv: empty_level,
            mobjs: Vec::new(),
            movers: Vec::new(),
            thinkers: Vec::new(),
            players: [Player::new(), Player::new(), Player::new(), Player::new()],
            playeringame: [false; 4],
            consoleplayer: 0,
            displayplayer: 0,
            playerstarts: [MapThing::default(); 4],
            playerstart_seen: [false; 4],
            deathmatchstarts: Vec::new(),
            gameskill: 2,
            gameepisode: 1,
            gamemap: 1,
            leveltime: 0,
            gametic: 0,
            prndindex: 0,
            face_rndindex: 0,
            netgame: false,
            deathmatch: 0,
            respawnmonsters: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            prev_skill_for_fast: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            paused: false,
            secretexit: false,
            demoplayback: false,
            skytexture: 0,
            skyflatnum,
            viewactive: false,
            levelstarttic: 0,
            tmthing: -1,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            floatok: false,
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: -1,
            spechit: Vec::new(),
            numspechit: 0,
            crushchange: 0,
            nofit: 0,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            validcount: 1,
            intercepts: Vec::with_capacity(256),
            trace: Divline::default(),
            earlyout: false,
            bestslidefrac: 0,
            secondslidefrac: 0,
            bestslideline: -1,
            secondslideline: -1,
            slidemo: -1,
            tmxmove: 0,
            tmymove: 0,
            linetarget: -1,
            shootthing: -1,
            shootz: 0,
            la_damage: 0,
            attackrange: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            bulletslope: 0,
            usething: -1,
            bombsource: -1,
            bombspot: -1,
            bombdamage: 0,
            sightzstart: 0,
            strace: Divline::default(),
            t2x: 0,
            t2y: 0,
            onground: false,
            soundtarget: -1,
            vileobj: -1,
            viletryx: 0,
            viletryy: 0,
            corpsehit: -1,
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: false,
            activeceilings: [-1; 30],
            activeplats: [-1; 30],
            buttonlist: [crate::spec::Button::default(); 16],
            linespeciallist: Vec::new(),
            levelTimer: false,
            levelTimeCount: 0,
            anims: Vec::new(),
            switchlist: Vec::new(),
            texturetranslation: Vec::new(),
            flattranslation: Vec::new(),
            itemrespawnque: Vec::new(),
            bodyque: [-1; 32],
            bodyqueslot: 0,
            wi: crate::wi::Intermission::default(),
            wminfo_next: 0,
            finale: crate::wi::Finale::default(),
            dofrags_prev: false,
            st: crate::stbar::StState::default(),
            hu: crate::stbar::HuState::default(),
            demo: Vec::new(),
            demo_p: 0,
            demo_ended: false,
            level_seq: 0,
            sides_version: 0,
            trans_version: 0,
        };
        let n = g.texdefs.textures.len();
        g.texturetranslation = (0..n as i32 + 1).collect();
        g.flattranslation = (0..g.texdefs.numflats as i32 + 1).collect();
        g.init_switch_list();
        g.init_picanims();
        g
    }

    pub fn text(&self, key: &str) -> String {
        for (k, t, pn) in self.texts.iter() {
            if k == key || pn == key {
                return t.clone();
            }
        }
        key.to_string()
    }

    // ---------------- random (chapter 02 §9) ----------------
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        RNDTABLE[self.prndindex] as i32
    }
    #[inline]
    pub fn p_subrandom(&mut self) -> i32 {
        let r = self.p_random();
        r - self.p_random()
    }
    pub fn face_random(&mut self) -> i32 {
        self.face_rndindex = (self.face_rndindex + 1) & 0xff;
        RNDTABLE[self.face_rndindex] as i32
    }

    #[inline(always)]
    pub fn mo(&self, i: i32) -> &Mobj {
        &self.mobjs[i as usize]
    }
    #[inline(always)]
    pub fn mom(&mut self, i: i32) -> &mut Mobj {
        &mut self.mobjs[i as usize]
    }

    // ---------------- subsectors ----------------
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        let nodes = &self.lv.nodes;
        if nodes.is_empty() {
            return 0;
        }
        let gr = &self.lv.ssgrid;
        let gx = (x as i64 - gr.x0 as i64) >> crate::level::SSGRID_SHIFT;
        let gy = (y as i64 - gr.y0 as i64) >> crate::level::SSGRID_SHIFT;
        let mut nodenum = nodes.len() - 1;
        if gx >= 0 && gy >= 0 && gx < gr.w as i64 && gy < gr.h as i64 {
            let e = gr.cells[(gy * gr.w as i64 + gx) as usize];
            if e & 0x8000_0000 != 0 {
                return (e & 0x7fff) as usize;
            }
            nodenum = e as usize;
        }
        loop {
            let node = &nodes[nodenum];
            let side = point_on_node_side(x, y, node);
            let c = node.children[side];
            if c & 0x8000 != 0 {
                return (c & 0x7fff) as usize;
            }
            nodenum = c as usize;
        }
    }

    // ---------------- linking (chapter 05 §2) ----------------
    pub fn set_thing_position(&mut self, t: i32) {
        let (x, y, flags) = {
            let m = self.mo(t);
            (m.x, m.y, m.flags)
        };
        let ss = self.point_in_subsector(x, y);
        let sec = self.lv.subsectors[ss].sector;
        {
            let m = self.mom(t);
            m.subsector = ss as i32;
            m.sector = sec;
        }
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            let head = self.lv.sectors[sec as usize].thinglist;
            {
                let m = self.mom(t);
                m.sprev = -1;
                m.snext = head;
            }
            if head != -1 {
                self.mom(head).sprev = t;
            }
            self.lv.sectors[sec as usize].thinglist = t;
        }
        if flags & MF_NOT_IN_BLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.lv.bmaporgx) >> MAPBLOCKSHIFT;
            let by = y.wrapping_sub(self.lv.bmaporgy) >> MAPBLOCKSHIFT;
            if bx >= 0 && bx < self.lv.bmapwidth && by >= 0 && by < self.lv.bmapheight {
                let idx = (by * self.lv.bmapwidth + bx) as usize;
                if idx < self.lv.blocklinks.len() {
                    let head = self.lv.blocklinks[idx];
                    {
                        let m = self.mom(t);
                        m.bprev = -1;
                        m.bnext = head;
                    }
                    if head != -1 {
                        self.mom(head).bprev = t;
                    }
                    self.lv.blocklinks[idx] = t;
                    return;
                }
            }
            let m = self.mom(t);
            m.bnext = -1;
            m.bprev = -1;
        }
    }

    pub fn unset_thing_position(&mut self, t: i32) {
        let (flags, snext, sprev, bnext, bprev, sec, x, y) = {
            let m = self.mo(t);
            (m.flags, m.snext, m.sprev, m.bnext, m.bprev, m.sector, m.x, m.y)
        };
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            if snext != -1 {
                self.mom(snext).sprev = sprev;
            }
            if sprev != -1 {
                self.mom(sprev).snext = snext;
            } else {
                self.lv.sectors[sec as usize].thinglist = snext;
            }
        }
        if flags & MF_NOT_IN_BLOCKMAP == 0 {
            if bnext != -1 {
                self.mom(bnext).bprev = bprev;
            }
            if bprev != -1 {
                self.mom(bprev).bnext = bnext;
            } else {
                let bx = x.wrapping_sub(self.lv.bmaporgx) >> MAPBLOCKSHIFT;
                let by = y.wrapping_sub(self.lv.bmaporgy) >> MAPBLOCKSHIFT;
                if bx >= 0 && bx < self.lv.bmapwidth && by >= 0 && by < self.lv.bmapheight {
                    let idx = (by * self.lv.bmapwidth + bx) as usize;
                    if idx < self.lv.blocklinks.len() {
                        self.lv.blocklinks[idx] = bnext;
                    }
                }
            }
        }
    }

    // ---------------- objects (chapter 04 §3) ----------------
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: usize) -> i32 {
        let info = self.mobjinfo[type_];
        let reactiontime = if self.gameskill != 4 { info.reactiontime } else { 0 };
        let lastlook = self.p_random() % MAXPLAYERS as i32;
        let st = self.states[info.spawnstate as usize];
        let idx = self.mobjs.len() as i32;
        self.mobjs.push(Mobj {
            x,
            y,
            z: 0,
            snext: -1,
            sprev: -1,
            bnext: -1,
            bprev: -1,
            subsector: 0,
            floorz: 0,
            ceilingz: 0,
            radius: info.radius,
            height: info.height,
            momx: 0,
            momy: 0,
            momz: 0,
            angle: 0,
            type_,
            tics: st.tics,
            state: info.spawnstate,
            sprite: st.sprite as i32,
            frame: st.frame as i32,
            flags: info.flags,
            health: info.spawnhealth,
            movedir: 0,
            movecount: 0,
            target: -1,
            reactiontime,
            threshold: 0,
            player: -1,
            lastlook,
            spawnpoint: MapThing::default(),
            tracer: -1,
            removed: false,
            sector: 0,
        });
        self.set_thing_position(idx);
        let sec = self.mo(idx).sector as usize;
        let (fh, ch) = (self.lv.sectors[sec].floorheight, self.lv.sectors[sec].ceilingheight);
        let m = self.mom(idx);
        m.floorz = fh;
        m.ceilingz = ch;
        m.z = if z == ONFLOORZ {
            fh
        } else if z == ONCEILINGZ {
            ch.wrapping_sub(info.height)
        } else {
            z
        };
        self.thinkers.push(Thinker::Mobj(idx as u32));
        idx
    }

    pub fn remove_mobj(&mut self, t: i32) {
        let (flags, type_, sp) = {
            let m = self.mo(t);
            (m.flags, m.type_, m.spawnpoint)
        };
        if flags & MF_PICKUP != 0 && flags & MF_DROPPED == 0 && type_ != MT_INV && type_ != MT_INS {
            if self.itemrespawnque.len() >= 127 {
                self.itemrespawnque.remove(0);
            }
            self.itemrespawnque.push((sp, self.leveltime));
        }
        self.unset_thing_position(t);
        self.mom(t).removed = true;
    }

    /// Returns false if the object was removed (state 0).
    pub fn set_mobj_state(&mut self, mobj: i32, mut state: i32) -> bool {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mom(mobj).state = 0;
                self.remove_mobj(mobj);
                return false;
            }
            let st = self.states[state as usize];
            {
                let m = self.mom(mobj);
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite as i32;
                m.frame = st.frame as i32;
            }
            if st.action != Action::None {
                self.call_mobj_action(st.action, mobj);
            }
            state = st.next as i32;
            if self.mo(mobj).tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                fatal("P_SetMobjState: infinite state cycle");
            }
        }
        true
    }

    // ---------------- thinkers ----------------
    pub fn add_mover(&mut self, m: Mover) -> i32 {
        let idx = self.movers.len() as i32;
        self.movers.push(m);
        self.thinkers.push(Thinker::Mover(idx as u32));
        idx
    }

    pub fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(m) => {
                    if !self.mobjs[m as usize].removed {
                        self.mobj_thinker(m as i32);
                    }
                }
                Thinker::Mover(k) => {
                    let mv = &self.movers[k as usize];
                    if !mv.removed && !mv.paused {
                        self.run_mover(k as i32);
                    }
                }
            }
            i += 1;
        }
        self.compact_thinkers();
    }

    pub fn compact_thinkers(&mut self) {
        let mobjs = &self.mobjs;
        let movers = &self.movers;
        self.thinkers.retain(|t| match *t {
            Thinker::Mobj(m) => !mobjs[m as usize].removed,
            Thinker::Mover(k) => !movers[k as usize].removed,
        });
    }

    // ---------------- the level tic (chapter 04 §1) ----------------
    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_think(i);
            }
        }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
    }

    // ---------------- level setup (chapter 03 §3) ----------------
    pub fn map_lump_name(&self, episode: i32, map: i32) -> String {
        if self.gamemode == GameMode::Commercial {
            format!("MAP{:02}", map)
        } else {
            format!("E{}M{}", episode, map)
        }
    }

    pub fn setup_level(&mut self) {
        self.level_seq = self.level_seq.wrapping_add(1);
        self.sides_version = self.sides_version.wrapping_add(1);
        self.trans_version = self.trans_version.wrapping_add(1);
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        for i in 0..MAXPLAYERS {
            self.players[i].killcount = 0;
            self.players[i].secretcount = 0;
            self.players[i].itemcount = 0;
        }
        self.players[self.consoleplayer].viewz = 1;
        // all objects and movers of the previous level are gone
        self.mobjs.clear();
        self.movers.clear();
        self.thinkers.clear();
        for i in 0..MAXPLAYERS {
            self.players[i].attacker = -1;
            self.players[i].mo = -1;
        }
        let name = self.map_lump_name(self.gameepisode, self.gamemap);
        let lumpnum = match self.wad.check(&name) {
            Some(l) => l,
            None => fatal(&format!("W_GetNumForName: {} not found!", name)),
        };
        self.leveltime = 0;
        let wad = self.wad.clone();
        self.lv = Level::load(&wad, lumpnum, &Lookup { td: &self.texdefs, wad: &wad });
        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        // things
        let things = self.lv.things.clone();
        for mt in things.iter() {
            if self.gamemode != GameMode::Commercial {
                match mt.type_ {
                    68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84 => break,
                    _ => {}
                }
            }
            self.spawn_map_thing(*mt);
        }
        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = -1;
                    self.deathmatch_spawn_player(i);
                }
            }
        }
        self.itemrespawnque.clear();
        self.spawn_specials();
    }

    pub fn spawn_map_thing(&mut self, mt: MapThing) {
        if mt.type_ == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(mt);
            }
            return;
        }
        if mt.type_ <= 0 {
            return;
        }
        if mt.type_ <= 4 {
            let p = (mt.type_ - 1) as usize;
            self.playerstarts[p] = mt;
            self.playerstart_seen[p] = true;
            if self.deathmatch == 0 {
                self.spawn_player(mt);
            }
            return;
        }
        if !self.netgame && (mt.options & 16) != 0 {
            return;
        }
        let bit: i32 = if self.gameskill == -1 {
            // bit 30 of the sign-extended value (C: 1 << -1 is undefined; spec rule)
            1 << 30
        } else if self.gameskill == 4 {
            4
        } else if self.gameskill <= 1 {
            1
        } else {
            1 << (self.gameskill - 1)
        };
        if (mt.options as i32) & bit == 0 {
            return;
        }
        let mut i = usize::MAX;
        for (k, info) in self.mobjinfo.iter().enumerate() {
            if info.doomednum == mt.type_ as i32 {
                i = k;
                break;
            }
        }
        if i == usize::MAX {
            fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.type_, mt.x, mt.y));
        }
        if self.deathmatch != 0 && self.mobjinfo[i].flags & MF_NOT_IN_DEATHMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == MT_SKULL || self.mobjinfo[i].flags & MF_COUNTS_AS_KILL != 0) {
            return;
        }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let z = if self.mobjinfo[i].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mobj = self.spawn_mobj(x, y, z, i);
        self.mom(mobj).spawnpoint = mt;
        if self.mo(mobj).tics > 0 {
            let r = self.p_random();
            let m = self.mom(mobj);
            m.tics = 1 + (r % m.tics);
        }
        let fl = self.mo(mobj).flags;
        if fl & MF_COUNTS_AS_KILL != 0 {
            self.totalkills += 1;
        }
        if fl & MF_COUNTS_AS_ITEM != 0 {
            self.totalitems += 1;
        }
        let m = self.mom(mobj);
        m.angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        if mt.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
    }

    pub fn spawn_player(&mut self, mt: MapThing) {
        let pn = (mt.type_ as i32 - 1) as usize;
        if pn >= MAXPLAYERS || !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PST_REBORN {
            self.player_reborn(pn);
        }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let mobj = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        if mt.type_ > 1 {
            self.mom(mobj).flags |= ((mt.type_ as u32 - 1) << 26) as u32;
        }
        let health = self.players[pn].health;
        {
            let m = self.mom(mobj);
            m.angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
            m.player = pn as i32;
            m.health = health;
        }
        {
            let p = &mut self.players[pn];
            p.mo = mobj;
            p.playerstate = PST_LIVE;
            p.refire = 0;
            p.message = None;
            p.damagecount = 0;
            p.bonuscount = 0;
            p.extralight = 0;
            p.fixedcolormap = 0;
            p.viewheight = VIEWHEIGHT;
        }
        self.setup_psprites(pn);
        if self.deathmatch != 0 {
            for c in 0..NUMCARDS {
                self.players[pn].cards[c] = true;
            }
        }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }

    pub fn player_reborn(&mut self, pn: usize) {
        let old = self.players[pn].clone();
        let mut p = Player::new();
        p.frags = old.frags;
        p.killcount = old.killcount;
        p.itemcount = old.itemcount;
        p.secretcount = old.secretcount;
        p.usedown = true;
        p.attackdown = true;
        p.playerstate = PST_LIVE;
        p.health = crate::dehacked::initial_health();
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST as usize] = true;
        p.weaponowned[WP_PISTOL as usize] = true;
        p.ammo[AM_CLIP] = crate::dehacked::initial_bullets();
        p.maxammo = [200, 50, 300, 50];
        p.turbo_marked = old.turbo_marked;
        self.players[pn] = p;
    }

    pub fn check_spot(&mut self, pn: usize, mt: MapThing) -> bool {
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        if self.players[pn].mo == -1 {
            for i in 0..pn {
                if self.playeringame[i] {
                    let m = self.players[i].mo;
                    if m != -1 && self.mo(m).x == x && self.mo(m).y == y {
                        return false;
                    }
                }
            }
            return true;
        }
        let mo = self.players[pn].mo;
        if !self.check_position(mo, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            let old = self.bodyque[self.bodyqueslot % 32];
            if !self.mo(old).removed {
                self.remove_mobj(old);
            } else {
                self.remove_mobj_again(old);
            }
        }
        self.bodyque[self.bodyqueslot % 32] = mo;
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let fz = self.lv.sectors[self.lv.subsectors[ss].sector as usize].floorheight;
        const SHIFT: [(i32, i32); 8] = [
            (1310700, 500),
            (926460, 927160),
            (-500, 1310700),
            (-927160, 926460),
            (500, 876761216),
            (1311720, -1309700),
            (500, 500),
            (927160, 1311720),
        ];
        let an = ((mt.angle as i32 as u32) / 45) as usize % 8;
        let (sx, sy) = SHIFT[an];
        let _fog = self.spawn_mobj(x.wrapping_add(sx), y.wrapping_add(sy), fz, MT_TFOG);
        true
    }

    /// Removing an object that was already removed: in the original it would be freed twice.
    /// The spec doesn't cover this; we only unlink again if it is still linked.
    pub fn remove_mobj_again(&mut self, _t: i32) {}

    pub fn deathmatch_spawn_player(&mut self, pn: usize) {
        let selections = self.deathmatchstarts.len();
        if selections < 4 {
            fatal(&format!("Only {} deathmatch spots, 4 required", selections));
        }
        for _ in 0..20 {
            let i = (self.p_random() as usize) % selections;
            let mut mt = self.deathmatchstarts[i];
            if self.check_spot(pn, mt) {
                mt.type_ = pn as i16 + 1;
                self.spawn_player(mt);
                return;
            }
        }
        let mt = self.playerstarts[pn];
        if !self.playerstart_seen[pn] && self.players[pn].mo == -1 {
            fatal("no deathmatch start and no player start");
        }
        self.spawn_player(mt);
    }

    pub fn do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
        } else {
            let mo = self.players[pn].mo;
            if mo != -1 {
                self.mom(mo).player = -1;
            }
            if self.deathmatch != 0 {
                self.deathmatch_spawn_player(pn);
                return;
            }
            if self.check_spot(pn, self.playerstarts[pn]) {
                self.spawn_player(self.playerstarts[pn]);
                return;
            }
            for i in 0..MAXPLAYERS {
                if self.check_spot(pn, self.playerstarts[i]) {
                    let mut mt = self.playerstarts[i];
                    mt.type_ = pn as i16 + 1;
                    self.spawn_player(mt);
                    return;
                }
            }
            self.spawn_player(self.playerstarts[pn]);
        }
    }

    // ---------------- game flow (chapter 01 §4-§6) ----------------
    pub fn init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused {
            self.paused = false;
        }
        if skill > 4 {
            skill = 4;
        }
        if self.ultimate {
            if episode == 0 {
                episode = 4;
            }
        } else {
            if episode < 1 {
                episode = 1;
            }
            if episode > 3 {
                episode = 3;
            }
        }
        if self.gamemode == GameMode::Shareware && episode > 1 {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if self.gamemode != GameMode::Commercial && map > 9 {
            map = 9;
        }
        self.prndindex = 0;
        self.face_rndindex = 0;
        self.respawnmonsters = skill == 4 || self.respawnparm;
        // fast monsters
        if self.fastparm || (skill == 4 && self.prev_skill_for_fast != 4) {
            for i in 477..=489 {
                self.states[i].tics >>= 1;
            }
            self.mobjinfo[MT_BRUISERSHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.prev_skill_for_fast == 4 {
            for i in 477..=489 {
                self.states[i].tics <<= 1;
            }
            self.mobjinfo[MT_BRUISERSHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT].speed = 10 * FRACUNIT;
        }
        self.prev_skill_for_fast = skill;
        for i in 0..MAXPLAYERS {
            self.players[i].playerstate = PST_REBORN;
        }
        self.paused = false;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        self.viewactive = true;
        // sky
        let skyname = if self.gamemode == GameMode::Commercial {
            if map < 12 {
                "SKY1"
            } else if map < 21 {
                "SKY2"
            } else {
                "SKY3"
            }
        } else {
            match episode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = self.texdefs.check_texture(&name8(skyname));
        self.do_load_level();
    }

    pub fn do_load_level(&mut self) {
        self.gamestate = GameState::Level;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD {
                self.players[i].playerstate = PST_REBORN;
            }
            self.players[i].frags = [0; 4];
            self.players[i].turbo_marked = false;
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.paused = false;
        self.levelstarttic = self.gametic;
    }

    pub fn player_finish_level(&mut self, pn: usize) {
        let mo = self.players[pn].mo;
        let p = &mut self.players[pn];
        p.powers = [0; NUMPOWERS];
        p.cards = [false; NUMCARDS];
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.damagecount = 0;
        p.bonuscount = 0;
        if mo != -1 {
            self.mom(mo).flags &= !MF_SHADOWED;
        }
    }

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }
    pub fn secret_exit_level(&mut self) {
        if self.gamemode == GameMode::Commercial && self.wad.check("MAP31").is_none() {
            self.secretexit = false;
        } else {
            self.secretexit = true;
        }
        self.gameaction = GameAction::Completed;
    }

    pub fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_finish_level(i);
            }
        }
        self.st.palette_reset();
        if self.gamemode != GameMode::Commercial {
            match self.gamemap {
                8 => {
                    self.gameaction = GameAction::Victory;
                    return;
                }
                9 => {
                    for i in 0..MAXPLAYERS {
                        self.players[i].didsecret = true;
                    }
                }
                _ => {}
            }
        }
        let didsecret = self.players[self.consoleplayer].didsecret;
        let last = self.gamemap - 1;
        // next map (0-based in wminfo.next)
        if self.gamemode == GameMode::Commercial {
            if self.secretexit {
                match self.gamemap {
                    15 => self.wminfo_next = 30,
                    31 => self.wminfo_next = 31,
                    _ => {}
                }
            } else {
                match self.gamemap {
                    31 | 32 => self.wminfo_next = 15,
                    _ => self.wminfo_next = self.gamemap,
                }
            }
        } else {
            if self.secretexit {
                self.wminfo_next = 8;
            } else if self.gamemap == 9 {
                match self.gameepisode {
                    1 => self.wminfo_next = 3,
                    2 => self.wminfo_next = 5,
                    3 => self.wminfo_next = 6,
                    4 => self.wminfo_next = 2,
                    _ => {}
                }
            } else {
                self.wminfo_next = self.gamemap;
            }
        }
        let partime = if self.gamemode == GameMode::Commercial {
            35 * crate::wi::CPARS.get((self.gamemap - 1) as usize).copied().unwrap_or(0)
        } else if self.gameepisode < 4 {
            35 * crate::wi::PARS[self.gameepisode as usize][self.gamemap as usize]
        } else {
            35 * crate::wi::CPARS.get(self.gamemap as usize).copied().unwrap_or(0)
        };
        let _ = last;
        let _ = didsecret;
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.wi_start(partime);
    }

    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.gamemode == GameMode::Commercial {
            let m = self.gamemap;
            let start = match m {
                15 | 31 => self.secretexit,
                6 | 11 | 20 | 30 => true,
                _ => false,
            };
            if start {
                self.f_start_finale();
            }
        }
    }

    pub fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo_next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }
}

#[inline]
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
    if (node.dy ^ node.dx ^ dx ^ dy) < 0 {
        if (node.dy ^ dx) < 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(node.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, node.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}
