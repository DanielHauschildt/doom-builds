//! Game state, the top-level ticker (g_game.c) and the thinker list (p_tick.c).
use crate::defs::*;
use crate::info::*;
use crate::interlude::{Finale, Intermission};
use crate::res::Res;
use crate::status::{Hud, StatusBar};
use crate::tables::*;

pub const MAXHEALTH: i32 = 100;
pub const VIEWHEIGHT: i32 = 41 * FU;
pub const BODYQUESIZE: usize = 32;
pub static MAXAMMO: [i32; 4] = [200, 50, 300, 50];

pub struct Animation {
    pub istexture: bool,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

/// Outcome of one call of `Game::ticker`.
#[derive(PartialEq, Eq)]
pub enum Tick {
    Ran,
    DemoEnded,
}

pub struct Game {
    pub res: Res,
    // --- global game state ---
    pub gametic: i32,
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub deathmatch: i32,
    pub netgame: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub respawnmonsters: bool,
    pub paused: bool,
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub playeringame: [bool; 4],
    pub players: Vec<Player>,
    pub secretexit: bool,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub demo: Vec<u8>,
    pub demo_p: usize,
    pub skytexture: i32,
    pub prndindex: usize,
    pub rndindex: usize,
    pub wi: Intermission,
    pub finale: Finale,
    pub st: StatusBar,
    pub hu: Hud,
    // --- level state ---
    pub leveltime: i32,
    pub th: Vec<Thinker>,
    pub m: Vec<Mobj>,
    pub doors: Vec<Door>,
    pub floors: Vec<Floor>,
    pub ceilings: Vec<Ceiling>,
    pub plats: Vec<Plat>,
    pub flashes: Vec<Flash>,
    pub strobes: Vec<Strobe>,
    pub glows: Vec<Glow>,
    pub flickers: Vec<Flicker>,
    pub activeceilings: [usize; 30],
    pub activeplats: [usize; 30],
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub linebuffer: Vec<usize>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub blockmaplump: Vec<i16>,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub bmaporgx: i32,
    pub bmaporgy: i32,
    pub blocklinks: Vec<usize>,
    pub reject: Vec<u8>,
    pub playerstarts: [MapThing; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: [usize; BODYQUESIZE],
    pub bodyqueslot: usize,
    pub itemque: std::collections::VecDeque<(MapThing, i32)>,
    pub anims: Vec<Animation>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub switchlist: Vec<i32>,
    pub linespecials: Vec<usize>,
    pub buttons: [Button; 16],
    pub validcount: i32,
    // --- p_map / p_maputl working variables ---
    pub tmbbox: [i32; 4],
    pub tmthing: usize,
    pub tmflags: i32,
    pub tmx: i32,
    pub tmy: i32,
    pub floatok: bool,
    pub tmfloorz: i32,
    pub tmceilingz: i32,
    pub tmdropoffz: i32,
    pub ceilingline: usize,
    pub spechit: [usize; 64],
    pub numspechit: i32,
    pub bestslidefrac: i32,
    pub bestslideline: usize,
    pub slidemo: usize,
    pub tmxmove: i32,
    pub tmymove: i32,
    pub linetarget: usize,
    pub shootthing: usize,
    pub shootz: i32,
    pub la_damage: i32,
    pub attackrange: i32,
    pub aimslope: i32,
    pub topslope: i32,
    pub bottomslope: i32,
    pub usething: usize,
    pub bombsource: usize,
    pub bombspot: usize,
    pub bombdamage: i32,
    pub crushchange: i32,
    pub nofit: bool,
    pub opentop: i32,
    pub openbottom: i32,
    pub openrange: i32,
    pub lowfloor: i32,
    pub trace: Divline,
    pub earlyout: bool,
    pub intercepts: Vec<Intercept>,
    pub sightzstart: i32,
    pub sighttop: i32,
    pub sightbottom: i32,
    pub strace: Divline,
    pub t2x: i32,
    pub t2y: i32,
    // --- enemy / weapon working variables ---
    pub soundtarget: usize,
    pub corpsehit: usize,
    pub viletryx: i32,
    pub viletryy: i32,
    pub braintargets: Vec<usize>,
    pub braintargeton: usize,
    pub braineasy: bool,
    pub bulletslope: i32,
    pub onground: bool,
}

impl Game {
    pub fn new(res: Res) -> Game {
        let ntex = res.textures.len() as i32;
        let nflat = res.numflats as i32;
        let mut g = Game {
            res,
            gametic: 0,
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            gameskill: 2,
            gameepisode: 1,
            gamemap: 1,
            deathmatch: 0,
            netgame: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            respawnmonsters: false,
            paused: false,
            consoleplayer: 0,
            displayplayer: 0,
            playeringame: [false; 4],
            players: vec![Player::default(); 4],
            secretexit: false,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            demo: Vec::new(),
            demo_p: 0,
            skytexture: 0,
            prndindex: 0,
            rndindex: 0,
            wi: Intermission::default(),
            finale: Finale::default(),
            st: StatusBar::default(),
            hu: Hud::default(),
            leveltime: 0,
            th: Vec::new(),
            m: Vec::new(),
            doors: Vec::new(),
            floors: Vec::new(),
            ceilings: Vec::new(),
            plats: Vec::new(),
            flashes: Vec::new(),
            strobes: Vec::new(),
            glows: Vec::new(),
            flickers: Vec::new(),
            activeceilings: [NIL; 30],
            activeplats: [NIL; 30],
            sectors: Vec::new(),
            sides: Vec::new(),
            lines: Vec::new(),
            linebuffer: Vec::new(),
            segs: Vec::new(),
            subsectors: Vec::new(),
            nodes: Vec::new(),
            blockmaplump: Vec::new(),
            bmapwidth: 0,
            bmapheight: 0,
            bmaporgx: 0,
            bmaporgy: 0,
            blocklinks: Vec::new(),
            reject: Vec::new(),
            playerstarts: [MapThing::default(); 4],
            deathmatchstarts: Vec::new(),
            bodyque: [NIL; BODYQUESIZE],
            bodyqueslot: 0,
            itemque: Default::default(),
            anims: Vec::new(),
            texturetranslation: (0..=ntex).collect(),
            flattranslation: (0..=nflat).collect(),
            switchlist: Vec::new(),
            linespecials: Vec::new(),
            buttons: [NO_BUTTON; 16],
            validcount: 1,
            tmbbox: [0; 4],
            tmthing: NIL,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            floatok: false,
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: NIL,
            spechit: [NIL; 64],
            numspechit: 0,
            bestslidefrac: 0,
            bestslideline: NIL,
            slidemo: NIL,
            tmxmove: 0,
            tmymove: 0,
            linetarget: NIL,
            shootthing: NIL,
            shootz: 0,
            la_damage: 0,
            attackrange: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            usething: NIL,
            bombsource: NIL,
            bombspot: NIL,
            bombdamage: 0,
            crushchange: 0,
            nofit: false,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            trace: Divline::default(),
            earlyout: false,
            intercepts: Vec::new(),
            sightzstart: 0,
            sighttop: 0,
            sightbottom: 0,
            strace: Divline::default(),
            t2x: 0,
            t2y: 0,
            soundtarget: NIL,
            corpsehit: NIL,
            viletryx: 0,
            viletryy: 0,
            braintargets: Vec::new(),
            braintargeton: 0,
            braineasy: false,
            bulletslope: 0,
            onground: false,
        };
        g.init_switch_list();
        g.init_pic_anims();
        g
    }

    // ---- random numbers ----

    pub fn random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 255;
        RNDTABLE[self.prndindex] as i32
    }
    pub fn subrandom(&mut self) -> i32 {
        let r = self.random();
        r - self.random()
    }
    /// The cosmetic generator (M_Random): never influences the game simulation.
    pub fn mrandom(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 255;
        RNDTABLE[self.rndindex] as i32
    }

    // ---- sound ----

    /// S_StartSound. Nothing is played, but an audible sound advances the cosmetic random
    /// number generator (pitch variation), which the status bar face depends on.
    pub fn sound(&mut self, org: Org, sfx: i32) {
        if sfx == sfx_None {
            return;
        }
        let lm = self.players[self.consoleplayer].mo;
        let pos = match org {
            Org::None => None,
            Org::Mo(i) if i == lm => None,
            Org::Mo(i) => Some((self.m[i].x, self.m[i].y)),
            Org::Pos(p) => Some(p),
        };
        if let Some((x, y)) = pos {
            if lm == NIL {
                return;
            }
            let adx = self.m[lm].x.wrapping_sub(x).wrapping_abs();
            let ady = self.m[lm].y.wrapping_sub(y).wrapping_abs();
            let mut dist = adx + ady - (adx.min(ady) >> 1);
            const CLOSE: i32 = 200 * FU;
            const CLIP: i32 = 1200 * FU;
            const SFXVOL: i32 = 64;
            if self.gamemap != 8 && dist > CLIP {
                return;
            }
            let vol = if dist < CLOSE {
                SFXVOL
            } else if self.gamemap == 8 {
                dist = dist.min(CLIP);
                15 + ((SFXVOL - 15) * ((CLIP - dist) >> FRACBITS)) / 1000
            } else {
                (SFXVOL * ((CLIP - dist) >> FRACBITS)) / 1000
            };
            if vol <= 0 {
                return;
            }
        }
        if (sfx_sawup..=sfx_sawhit).contains(&sfx) || (sfx != sfx_itemup && sfx != sfx_tink) {
            self.mrandom();
        }
    }
    pub fn sound_mo(&mut self, mo: usize, sfx: i32) {
        self.sound(Org::Mo(mo), sfx);
    }
    pub fn sound_sec(&mut self, sec: usize, sfx: i32) {
        let o = self.sectors[sec].soundorg;
        self.sound(Org::Pos(o), sfx);
    }

    // ---- thinkers ----

    pub fn init_thinkers(&mut self) {
        self.th.clear();
        self.th.push(Thinker { prev: 0, next: 0, func: Func::Null, obj: Obj::Cap });
    }
    pub fn add_thinker(&mut self, obj: Obj) -> usize {
        let i = self.th.len();
        let last = self.th[0].prev;
        self.th.push(Thinker { prev: last, next: 0, func: Func::Active, obj });
        self.th[last].next = i;
        self.th[0].prev = i;
        i
    }
    pub fn remove_thinker(&mut self, t: usize) {
        self.th[t].func = Func::Removed;
    }
    fn run_thinkers(&mut self) {
        let mut cur = self.th[0].next;
        while cur != 0 {
            let next;
            match self.th[cur].func {
                Func::Removed => {
                    next = self.th[cur].next;
                    let prev = self.th[cur].prev;
                    self.th[next].prev = prev;
                    self.th[prev].next = next;
                }
                Func::Null => next = self.th[cur].next,
                Func::Active => {
                    match self.th[cur].obj {
                        Obj::Cap => {}
                        Obj::Mobj(i) => self.mobj_thinker(i),
                        Obj::Door(i) => self.t_vertical_door(i, cur),
                        Obj::Floor(i) => self.t_move_floor(i, cur),
                        Obj::Ceiling(i) => self.t_move_ceiling(i),
                        Obj::Plat(i) => self.t_plat_raise(i),
                        Obj::Flash(i) => self.t_light_flash(i),
                        Obj::Strobe(i) => self.t_strobe_flash(i),
                        Obj::Glow(i) => self.t_glow(i),
                        Obj::Flicker(i) => self.t_fire_flicker(i),
                    }
                    next = self.th[cur].next;
                }
            }
            cur = next;
        }
    }
    /// All live mobjs in thinker list order.
    pub fn live_mobjs(&self) -> Vec<usize> {
        let mut v = Vec::new();
        let mut t = self.th[0].next;
        while t != 0 {
            if let (Func::Active, Obj::Mobj(i)) = (self.th[t].func, self.th[t].obj) {
                v.push(i);
            }
            t = self.th[t].next;
        }
        v
    }
    pub fn is_removed(&self, mo: usize) -> bool {
        self.th[self.m[mo].th].func == Func::Removed
    }

    fn p_ticker(&mut self) {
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

    // ---- g_game ----

    pub fn play_demo(&mut self, demo: Vec<u8>) {
        self.demo = demo;
        self.gameaction = GameAction::PlayDemo;
    }

    fn do_play_demo(&mut self) -> Result<(), String> {
        self.gameaction = GameAction::Nothing;
        if self.demo.len() < 13 || !(104..=109).contains(&self.demo[0]) {
            return Err(format!("unsupported demo version {}", self.demo.first().copied().unwrap_or(0)));
        }
        let h: Vec<i32> = self.demo[..13].iter().map(|&b| b as i32).collect();
        self.demo_p = 13;
        self.deathmatch = h[4];
        self.respawnparm = h[5] != 0;
        self.fastparm = h[6] != 0;
        self.nomonsters = h[7] != 0;
        self.consoleplayer = (h[8] as usize).min(3);
        for i in 0..4 {
            self.playeringame[i] = h[9 + i] != 0;
        }
        if self.playeringame[1] {
            self.netgame = true;
        }
        self.init_new(h[1], h[2], h[3]);
        Ok(())
    }

    fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        let skill = skill.min(4);
        let mut episode = episode.max(1);
        let mut map = map.max(1);
        if self.res.ultimate {
            episode = episode.min(4);
        } else if !self.res.commercial {
            episode = episode.min(3);
        }
        if map > 9 && !self.res.commercial {
            map = 9;
        }
        self.paused = false;
        self.rndindex = 0;
        self.prndindex = 0;
        self.respawnmonsters = skill == 4 || self.respawnparm;
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for s in S_SARG_RUN1..=S_SARG_PAIN2 {
                self.res.states[s as usize].tics >>= 1;
            }
            self.res.mobjinfo[MT_BRUISERSHOT as usize].speed = 20 * FU;
            self.res.mobjinfo[MT_HEADSHOT as usize].speed = 20 * FU;
            self.res.mobjinfo[MT_TROOPSHOT as usize].speed = 20 * FU;
        } else if skill != 4 && self.gameskill == 4 {
            for s in S_SARG_RUN1..=S_SARG_PAIN2 {
                self.res.states[s as usize].tics <<= 1;
            }
            self.res.mobjinfo[MT_BRUISERSHOT as usize].speed = 15 * FU;
            self.res.mobjinfo[MT_HEADSHOT as usize].speed = 10 * FU;
            self.res.mobjinfo[MT_TROOPSHOT as usize].speed = 10 * FU;
        }
        for p in self.players.iter_mut() {
            p.playerstate = PST_REBORN;
        }
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        // The sky is chosen here only: DOOM II v1.9 never changes it on level transitions.
        let sky = if self.res.commercial {
            if map < 12 { "SKY1" } else if map < 21 { "SKY2" } else { "SKY3" }
        } else {
            ["SKY1", "SKY2", "SKY3", "SKY4"][episode as usize - 1]
        };
        self.skytexture = self.res.texture_num(sky);
        self.do_load_level();
    }

    fn do_load_level(&mut self) {
        self.gamestate = GameState::Level;
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD {
                self.players[i].playerstate = PST_REBORN;
            }
            self.players[i].frags = [0; 4];
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.paused = false;
        self.hu.wipe_pending = true;
    }

    pub fn player_reborn(&mut self, n: usize) {
        let p = &mut self.players[n];
        let mut q = Player {
            frags: p.frags,
            killcount: p.killcount,
            itemcount: p.itemcount,
            secretcount: p.secretcount,
            usedown: true,
            attackdown: true,
            playerstate: PST_LIVE,
            health: MAXHEALTH,
            readyweapon: WP_PISTOL,
            pendingweapon: WP_PISTOL,
            maxammo: MAXAMMO,
            ..Player::default()
        };
        q.weaponowned[WP_FIST as usize] = true;
        q.weaponowned[WP_PISTOL as usize] = true;
        q.ammo[AM_CLIP] = 50;
        *p = q;
    }

    fn check_spot(&mut self, n: usize, mt: MapThing) -> bool {
        let x = mt.x << FRACBITS;
        let y = mt.y << FRACBITS;
        let mo = self.players[n].mo;
        if mo == NIL {
            // first spawn of level, before corpses
            return !(0..n).any(|i| {
                let o = self.players[i].mo;
                o != NIL && self.m[o].x == x && self.m[o].y == y
            });
        }
        if !self.check_position(mo, x, y) {
            return false;
        }
        // flush an old corpse if needed
        let slot = self.bodyqueslot % BODYQUESIZE;
        if self.bodyqueslot >= BODYQUESIZE {
            self.remove_mobj(self.bodyque[slot]);
        }
        self.bodyque[slot] = mo;
        self.bodyqueslot += 1;
        // spawn a teleport fog; negative table indices run into the preceding tangent table
        let ss = self.point_in_subsector(x, y);
        let an = ((ANG45 >> ANGSHIFT) as i32).wrapping_mul(mt.angle / 45);
        let (xa, ya) = match an {
            4096 => (FINETANGENT[2048], FINETANGENT[0]),
            5120 => (FINETANGENT[3072], FINETANGENT[1024]),
            6144 => (FINESINE[0], FINETANGENT[2048]),
            7168 => (FINESINE[1024], FINETANGENT[3072]),
            a => (fcos(a as usize & FINEMASK), fsin(a as usize & FINEMASK)),
        };
        let z = self.sectors[self.subsectors[ss].sector].floorheight;
        let fog = self.spawn_mobj(x.wrapping_add(20i32.wrapping_mul(xa)), y.wrapping_add(20i32.wrapping_mul(ya)), z, MT_TFOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.sound_mo(fog, sfx_telept);
        }
        true
    }

    fn deathmatch_spawn_player(&mut self, n: usize) {
        let sel = self.deathmatchstarts.len() as i32;
        for _ in 0..20 {
            let i = (self.random() % sel.max(1)) as usize;
            if self.check_spot(n, self.deathmatchstarts[i]) {
                self.deathmatchstarts[i].typ = n as i32 + 1;
                self.spawn_player(self.deathmatchstarts[i]);
                return;
            }
        }
        self.spawn_player(self.playerstarts[n]);
    }

    pub fn spawn_deathmatch_players(&mut self) {
        for i in 0..4 {
            if self.playeringame[i] {
                self.players[i].mo = NIL;
                self.deathmatch_spawn_player(i);
            }
        }
    }

    fn do_reborn(&mut self, n: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        // respawn at the start: first dissociate the corpse
        let mo = self.players[n].mo;
        if mo != NIL {
            self.m[mo].player = -1;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(n);
            return;
        }
        if self.check_spot(n, self.playerstarts[n]) {
            self.spawn_player(self.playerstarts[n]);
            return;
        }
        // try to spawn at one of the other players spots
        for i in 0..4 {
            if self.check_spot(n, self.playerstarts[i]) {
                self.playerstarts[i].typ = n as i32 + 1; // fake as other player
                self.spawn_player(self.playerstarts[i]);
                self.playerstarts[i].typ = i as i32 + 1;
                return;
            }
        }
        self.spawn_player(self.playerstarts[n]);
    }

    pub fn exit_level(&mut self, secret: bool) {
        self.secretexit = secret && (!self.res.commercial || self.res.wad.check("MAP31").is_some());
        self.gameaction = GameAction::Completed;
    }

    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..4 {
            if self.playeringame[i] {
                let p = &mut self.players[i];
                p.powers = [0; 6];
                p.cards = [false; 6];
                p.extralight = 0;
                p.fixedcolormap = 0;
                p.damagecount = 0;
                p.bonuscount = 0;
                let mo = p.mo;
                self.m[mo].flags &= !MF_SHADOW;
            }
        }
        let next;
        if !self.res.commercial {
            if self.gamemap == 8 {
                self.gameaction = GameAction::Victory;
                return;
            }
            if self.gamemap == 9 {
                for p in self.players.iter_mut() {
                    p.didsecret = true;
                }
            }
            next = if self.secretexit {
                8
            } else if self.gamemap == 9 {
                [3, 5, 6, 2][self.gameepisode as usize - 1]
            } else {
                self.gamemap
            };
        } else {
            next = match (self.secretexit, self.gamemap) {
                (true, 15) => 30,
                (true, 31) => 31,
                (true, _) => self.wi.next, // not set by the original: the previous value stays
                (false, 31 | 32) => 15,
                _ => self.gamemap,
            };
        }
        let key = if self.res.commercial { (1, self.gamemap) } else { (self.gameepisode, self.gamemap) };
        let par = self.res.pars.get(&key).copied().unwrap_or(0);
        self.gamestate = GameState::Intermission;
        self.start_intermission(next, par);
    }

    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.res.commercial {
            let text = match self.gamemap {
                15 | 31 => self.secretexit,
                6 | 11 | 20 | 30 => true,
                _ => false,
            };
            if text {
                self.start_finale();
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamemap = self.wi.next + 1;
        self.do_load_level();
    }

    /// Returns false at the end of the demo.
    fn read_demo_ticcmd(&mut self, i: usize) -> bool {
        let p = self.demo_p;
        if p + 4 > self.demo.len() || self.demo[p] == 0x80 {
            return false;
        }
        let d = &self.demo[p..p + 4];
        self.players[i].cmd = TicCmd {
            forwardmove: d[0] as i8,
            sidemove: d[1] as i8,
            angleturn: ((d[2] as u16) << 8) as i16,
            buttons: d[3],
        };
        self.demo_p += 4;
        true
    }

    /// G_Ticker: advances the game by one tic.
    pub fn ticker(&mut self) -> Result<Tick, String> {
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PST_REBORN {
                self.do_reborn(i);
            }
        }
        loop {
            match self.gameaction {
                GameAction::Nothing => break,
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::PlayDemo => self.do_play_demo()?,
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => self.start_finale(),
                GameAction::WorldDone => self.do_world_done(),
            }
        }
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            if !self.read_demo_ticcmd(i) {
                return Ok(Tick::DemoEnded);
            }
            if self.players[i].cmd.forwardmove > 0x32
                && self.gametic & 31 == 0
                && ((self.gametic >> 5) & 3) as usize == i
            {
                // sic: the name is the chat prefix, including its colon
                let (key, default) = [
                    ("HUSTR_PLRGREEN", "Green: "), ("HUSTR_PLRINDIGO", "Indigo: "),
                    ("HUSTR_PLRBROWN", "Brown: "), ("HUSTR_PLRRED", "Red: "),
                ][i];
                let name = self.res.strings.get(key).map_or(default, |s| s.as_str());
                self.players[self.consoleplayer].message = Some(format!("{name} is turbo!"));
            }
        }
        for i in 0..4 {
            let b = self.players[i].cmd.buttons;
            if self.playeringame[i] && b & BT_SPECIAL != 0 && b & 3 == 1 {
                self.paused = !self.paused;
            }
        }
        match self.gamestate {
            GameState::Level => {
                self.p_ticker();
                self.st_ticker();
                self.hu_ticker();
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => {}
        }
        Ok(Tick::Ran)
    }
}
