//! The game state and its rules. No SDL here.
pub mod kart;
pub mod map;
pub mod mobj;
pub mod sight;
pub mod spec;
pub mod setup;

use crate::assets::Assets;
use crate::info::*;
use crate::level::*;
use crate::tables::*;
use crate::wad::Wad;
use std::rc::Rc;
use std::sync::OnceLock;

static TABLES: OnceLock<Tables> = OnceLock::new();
pub fn t() -> &'static Tables {
    TABLES.get_or_init(Tables::new)
}

pub const MAXPLAYERS: usize = 4;
pub const TICRATE: i32 = 35;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const MAXRADIUS: Fixed = 32 * FRACUNIT;
pub const GRAVITY: Fixed = FRACUNIT;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const USERANGE: Fixed = 64 * FRACUNIT;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
pub const ONFLOORZ: Fixed = MININT;
pub const ONCEILINGZ: Fixed = MAXINT;
pub const STOPSPEED: Fixed = 0x1000;

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_SPECIAL: u8 = 128;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BT_CHANGE: u8 = 4;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum GameMode {
    #[default]
    Retail,
    Commercial,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PlayerState {
    #[default]
    Live,
    Dead,
    Reborn,
}

pub const NUMPOWERS: usize = 6;
pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;
pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

#[derive(Clone, Default)]
pub struct Player {
    pub mo: Option<usize>,
    pub playerstate: PlayerState,
    pub cmd: TicCmd,
    pub viewz: Fixed,
    pub viewheight: Fixed,
    pub deltaviewheight: Fixed,
    pub bob: Fixed,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; NUMPOWERS],
    pub cards: [bool; 6],
    pub backpack: bool,
    pub frags: [i32; MAXPLAYERS],
    pub attackdown: bool,
    pub usedown: bool,
    pub cheats: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    pub message: Option<String>,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub didsecret: bool,
}

/// A thinker: map objects and the movers of sectors and lights.
pub enum Thinker {
    Mobj(Box<Mobj>),
    Spec(spec::SpecThinker),
}

#[derive(Clone, Default)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub angle: Angle,
    pub sprite: u16,
    pub frame: u32,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub validcount: i32,
    pub typ: usize,
    pub tics: i32,
    pub state: u16,
    pub flags: u32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: Option<usize>,
    pub tracer: Option<usize>,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub racer: Option<usize>,
    pub block: Option<usize>,
    pub in_sector: Option<usize>,
    /// power pack resting
    pub resting: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum SoundOrigin {
    None,
    Mobj(usize),
    Point(Fixed, Fixed),
}

#[derive(Clone, Copy, Debug)]
pub struct SoundEvent {
    pub sfx: u16,
    pub origin: SoundOrigin,
    pub x: Fixed,
    pub y: Fixed,
    pub full_volume: bool,
}

/// Strings that DEHACKED can change.
#[derive(Clone, Default)]
pub struct Strings {
    pub map: std::collections::HashMap<String, String>,
}
impl Strings {
    pub fn get(&self, k: &str) -> String {
        self.map.get(k).cloned().unwrap_or_default()
    }
}

pub struct Game {
    pub wad: Rc<Wad>,
    pub assets: Rc<Assets>,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub sfxinfo: Vec<SfxInfo>,
    pub strings: Strings,
    pub gamemode: GameMode,
    pub level: Level,
    pub thinkers: Vec<Option<Thinker>>,
    pub players: [Player; MAXPLAYERS],
    pub playeringame: [bool; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub rng: Rng,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub leveltime: i32,
    pub deathmatch: i32,
    pub netgame: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub validcount: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub playerstarts: [Option<MapThing>; MAXPLAYERS],
    pub deathmatchstarts: Vec<MapThing>,
    pub sounds: Vec<SoundEvent>,
    pub spec: spec::SpecState,
    pub tm: map::TmState,
    pub kart: kart::Kart,
    pub num_rivals_opt: i32,
    /// exit requested by the level (normal exit)
    pub exit_level: bool,
    pub secret_exit: bool,
    /// teleports and warps of racers this tic (for cameras), racer mobj ids
    pub snapped: Vec<usize>,
}

impl Game {
    pub fn new(wad: Rc<Wad>, assets: Rc<Assets>, gamemode: GameMode) -> Game {
        let level = Level {
            vertexes: vec![],
            sectors: vec![],
            sides: vec![],
            lines: vec![],
            segs: vec![],
            subsectors: vec![],
            nodes: vec![],
            things: vec![],
            bmaporgx: 0,
            bmaporgy: 0,
            bmapwidth: 0,
            bmapheight: 0,
            blockmap_lines: vec![],
            blocklinks: vec![],
            reject: vec![],
        };
        Game {
            wad,
            assets,
            states: states(),
            mobjinfo: mobjinfo(),
            sfxinfo: sfx(),
            strings: Strings::default(),
            gamemode,
            level,
            thinkers: Vec::new(),
            players: Default::default(),
            playeringame: [true, false, false, false],
            consoleplayer: 0,
            displayplayer: 0,
            rng: Rng::default(),
            gameskill: 2,
            gameepisode: 1,
            gamemap: 1,
            leveltime: 0,
            deathmatch: 0,
            netgame: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            validcount: 1,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            playerstarts: [None; MAXPLAYERS],
            deathmatchstarts: Vec::new(),
            sounds: Vec::new(),
            spec: spec::SpecState::default(),
            tm: map::TmState::default(),
            kart: kart::Kart::default(),
            num_rivals_opt: -1,
            exit_level: false,
            secret_exit: false,
            snapped: Vec::new(),
        }
    }

    #[inline]
    pub fn mo(&self, id: usize) -> &Mobj {
        match &self.thinkers[id] {
            Some(Thinker::Mobj(m)) => m,
            _ => panic!("not a mobj: {}", id),
        }
    }
    #[inline]
    pub fn mo_mut(&mut self, id: usize) -> &mut Mobj {
        match &mut self.thinkers[id] {
            Some(Thinker::Mobj(m)) => m,
            _ => panic!("not a mobj: {}", id),
        }
    }
    pub fn mobj_alive(&self, id: usize) -> bool {
        matches!(self.thinkers.get(id), Some(Some(Thinker::Mobj(_))))
    }
    pub fn try_mo(&self, id: Option<usize>) -> Option<&Mobj> {
        match id.and_then(|i| self.thinkers.get(i)) {
            Some(Some(Thinker::Mobj(m))) => Some(m),
            _ => None,
        }
    }
    pub fn add_thinker(&mut self, th: Thinker) -> usize {
        self.thinkers.push(Some(th));
        self.thinkers.len() - 1
    }
    pub fn sector_of(&self, id: usize) -> usize {
        self.level.subsectors[self.mo(id).subsector].sector
    }

    pub fn start_sound(&mut self, origin: Option<usize>, sfx: u16) {
        if sfx == 0 {
            return;
        }
        let (o, x, y) = match origin {
            Some(id) if self.mobj_alive(id) => {
                let m = self.mo(id);
                (SoundOrigin::Mobj(id), m.x, m.y)
            }
            _ => (SoundOrigin::None, 0, 0),
        };
        self.sounds.push(SoundEvent { sfx, origin: o, x, y, full_volume: false });
    }
    pub fn start_sound_full(&mut self, sfx: u16) {
        self.sounds.push(SoundEvent { sfx, origin: SoundOrigin::None, x: 0, y: 0, full_volume: true });
    }
    pub fn sector_sound(&mut self, sector: usize, sfx: u16) {
        let (x, y) = self.level.sectors[sector].soundorg;
        self.sounds.push(SoundEvent { sfx, origin: SoundOrigin::Point(x, y), x, y, full_volume: false });
    }

    /// P_Ticker with the kart steps.
    pub fn ticker(&mut self) {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_think(i);
            }
        }
        self.rivals_tic();
        self.run_thinkers();
        self.racers_after_thinkers();
        self.update_specials();
        self.leveltime += 1;
    }

    fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match &self.thinkers[i] {
                Some(Thinker::Mobj(_)) => self.mobj_thinker(i),
                Some(Thinker::Spec(_)) => self.spec_thinker(i),
                None => {}
            }
            i += 1;
        }
    }

    /// P_PlayerThink
    fn player_think(&mut self, p: usize) {
        let Some(mo) = self.players[p].mo else { return };
        if self.players[p].cheats & CF_NOCLIP != 0 {
            self.mo_mut(mo).flags |= MF_NOCLIP;
        } else {
            self.mo_mut(mo).flags &= !MF_NOCLIP;
        }
        if self.mo(mo).flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[p].cmd;
            c.angleturn = 0;
            c.forwardmove = (0xc800 / 512) as i8;
            c.sidemove = 0;
            self.mo_mut(mo).flags &= !MF_JUSTATTACKED;
        }
        // step 4 replaced by the racer's tic
        if let Some(r) = self.mo(mo).racer {
            self.racer_tic(r);
        }
        self.calc_height(p);
        let sec = self.sector_of(mo);
        if self.level.sectors[sec].special != 0 {
            self.player_in_special_sector(p);
        }
        let cmd = self.players[p].cmd;
        if cmd.buttons & BT_SPECIAL != 0 {
            self.players[p].cmd.buttons = 0;
        }
        if self.players[p].cmd.buttons & BT_USE != 0 {
            if !self.players[p].usedown {
                self.use_lines(mo);
                self.players[p].usedown = true;
            }
        } else {
            self.players[p].usedown = false;
        }
        let pl = &mut self.players[p];
        if pl.powers[PW_STRENGTH] != 0 {
            pl.powers[PW_STRENGTH] += 1;
        }
        if pl.powers[PW_INVULNERABILITY] != 0 {
            pl.powers[PW_INVULNERABILITY] -= 1;
        }
        if pl.powers[PW_INVISIBILITY] != 0 {
            pl.powers[PW_INVISIBILITY] -= 1;
            if pl.powers[PW_INVISIBILITY] == 0 {
                self.mo_mut(mo).flags &= !MF_SHADOW;
            }
        }
        let pl = &mut self.players[p];
        if pl.powers[PW_INFRARED] != 0 {
            pl.powers[PW_INFRARED] -= 1;
        }
        if pl.powers[PW_IRONFEET] != 0 {
            pl.powers[PW_IRONFEET] -= 1;
        }
        if pl.damagecount != 0 {
            pl.damagecount -= 1;
        }
        if pl.bonuscount != 0 {
            pl.bonuscount -= 1;
        }
        if pl.powers[PW_INVULNERABILITY] != 0 {
            if pl.powers[PW_INVULNERABILITY] > 4 * 32 || pl.powers[PW_INVULNERABILITY] & 8 != 0 {
                pl.fixedcolormap = 32;
            } else {
                pl.fixedcolormap = 0;
            }
        } else if pl.powers[PW_INFRARED] != 0 {
            if pl.powers[PW_INFRARED] > 4 * 32 || pl.powers[PW_INFRARED] & 8 != 0 {
                pl.fixedcolormap = 1;
            } else {
                pl.fixedcolormap = 0;
            }
        } else {
            pl.fixedcolormap = 0;
        }
    }

    /// P_CalcHeight
    fn calc_height(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let (momx, momy, z, ceilingz) = {
            let m = self.mo(mo);
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let onground = z <= self.mo(mo).floorz;
        let leveltime = self.leveltime;
        let pl = &mut self.players[p];
        pl.bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy)) >> 2;
        if pl.bob > 0x100000 || pl.bob < 0 {
            pl.bob = 0x100000;
        }
        if pl.cheats & CF_NOMOMENTUM != 0 || !onground {
            pl.viewz = z + VIEWHEIGHT;
            if pl.viewz > ceilingz - 4 * FRACUNIT {
                pl.viewz = ceilingz - 4 * FRACUNIT;
            }
            pl.viewz = z + pl.viewheight;
            return;
        }
        let angle = ((FINEANGLES as i32 / 20 * leveltime) as usize) & FINEMASK;
        let bob = fixed_mul(pl.bob / 2, t().sin(angle));
        if pl.playerstate == PlayerState::Live {
            pl.viewheight += pl.deltaviewheight;
            if pl.viewheight > VIEWHEIGHT {
                pl.viewheight = VIEWHEIGHT;
                pl.deltaviewheight = 0;
            }
            if pl.viewheight < VIEWHEIGHT / 2 {
                pl.viewheight = VIEWHEIGHT / 2;
                if pl.deltaviewheight <= 0 {
                    pl.deltaviewheight = 1;
                }
            }
            if pl.deltaviewheight != 0 {
                pl.deltaviewheight += FRACUNIT / 4;
                if pl.deltaviewheight == 0 {
                    pl.deltaviewheight = 1;
                }
            }
        }
        pl.viewz = z + pl.viewheight + bob;
        if pl.viewz > ceilingz - 4 * FRACUNIT {
            pl.viewz = ceilingz - 4 * FRACUNIT;
        }
    }

    /// P_PlayerInSpecialSector: in this variant only secrets count.
    fn player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let sec = self.sector_of(mo);
        if self.mo(mo).z != self.level.sectors[sec].floorheight {
            return;
        }
        if self.level.sectors[sec].special == 9 {
            self.players[p].secretcount += 1;
            self.level.sectors[sec].special = 0;
        }
    }
}
