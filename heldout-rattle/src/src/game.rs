// The game state and the game flow (chapter 01, 12).
use crate::defs::*;
use crate::fixed::*;
use crate::maputl::*;
use crate::mobj::*;
use crate::movers::*;
use crate::spec::*;
use crate::tables::*;
use crate::wad::*;

pub const GS_LEVEL: i32 = 0;
pub const GS_INTERMISSION: i32 = 1;
pub const GS_FINALE: i32 = 2;
pub const GS_DEMOSCREEN: i32 = 3;

pub const GA_NOTHING: i32 = 0;
pub const GA_LOADLEVEL: i32 = 1;
pub const GA_NEWGAME: i32 = 2;
pub const GA_LOADGAME: i32 = 3;
pub const GA_SAVEGAME: i32 = 4;
pub const GA_PLAYDEMO: i32 = 5;
pub const GA_COMPLETED: i32 = 6;
pub const GA_VICTORY: i32 = 7;
pub const GA_WORLDDONE: i32 = 8;
pub const GA_SCREENSHOT: i32 = 9;

pub const SHAREWARE: i32 = 0;
pub const REGISTERED: i32 = 1;
pub const COMMERCIAL: i32 = 2;
pub const RETAIL: i32 = 3;

pub const MISSION_DOOM: i32 = 0;
pub const MISSION_DOOM2: i32 = 1;
pub const MISSION_TNT: i32 = 2;
pub const MISSION_PLUTONIA: i32 = 3;
pub const MISSION_CHEX: i32 = 4;
pub const MISSION_HACX: i32 = 5;

pub const EXE_1_2: i32 = 1;
pub const EXE_1_5: i32 = 2;
pub const EXE_1_666: i32 = 3;
pub const EXE_1_7: i32 = 4;
pub const EXE_1_8: i32 = 5;
pub const EXE_1_9: i32 = 6;
pub const EXE_HACX: i32 = 7;
pub const EXE_ULTIMATE: i32 = 8;
pub const EXE_FINAL: i32 = 9;
pub const EXE_FINAL2: i32 = 10;
pub const EXE_CHEX: i32 = 11;

pub const SK_BABY: i32 = 0;
pub const SK_EASY: i32 = 1;
pub const SK_MEDIUM: i32 = 2;
pub const SK_HARD: i32 = 3;
pub const SK_NIGHTMARE: i32 = 4;

pub const BODYQUESIZE: usize = 32;
pub const DEMOMARKER: u8 = 0x80;

pub const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
pub const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330,
    420, 300, 180, 120, 30,
];

#[derive(Clone, Copy, Default)]
pub struct WbPlayer {
    pub in_: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
}

#[derive(Clone, Copy, Default)]
pub struct WbStart {
    pub epsd: i32,
    pub didsecret: bool,
    pub last: i32,
    pub next: i32,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
}

#[derive(Clone)]
pub struct TexPatch {
    pub originx: i32,
    pub originy: i32,
    pub patch: i32, // lump number, -1 missing
}

#[derive(Clone)]
pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
}

pub struct Game {
    pub wad: Wad,
    pub iwadname: String,
    pub gamemode: i32,
    pub gamemission: i32,
    pub gameversion: i32,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: Vec<WeaponInfo>,
    pub texts: Vec<String>,
    pub cheat_codes: Vec<Vec<u8>>,
    pub finale_flats: Vec<(String, String)>,
    pub rng: Rng,

    // players and game
    pub players: Vec<Player>,
    pub playeringame: [bool; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub gamestate: i32,
    pub oldgamestate: i32,
    pub gameaction: i32,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub deathmatch: i32,
    pub netgame: bool,
    pub netdemo: bool,
    pub timelimit: i32,
    pub level_timer: bool,
    pub level_time_count: i32,
    pub leveltime: i32,
    pub gametic: i32,
    pub paused: bool,
    pub usergame: bool,
    pub menuactive: bool,
    pub automapactive: bool,
    pub viewactive: bool,
    pub secretexit: bool,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub turbodetected: [bool; 4],
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadgame_name: String,

    // demos
    pub demoplayback: bool,
    pub demorecording: bool,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub nodrawers: bool,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub defdemoname: String,
    pub demoname: String,
    pub demo_maxsize: usize,
    pub starttime: u64,
    pub demo_quit_key: bool,
    pub turn_carry: i16,

    // title loop
    pub demosequence: i32,
    pub advancedemo: bool,
    pub pagetic: i32,
    pub pagename: String,

    // intermission state
    pub wminfo: WbStart,
    pub wi: crate::wi::WiState,
    pub fin: crate::finale::FinState,

    // level data
    pub firstflat: i32,
    pub numflats: i32,
    pub textures: Vec<Texture>,
    pub skyflatnum: i32,
    pub skytexture: i32,
    pub vertexes: Vec<(i32, i32)>,
    pub sectors: Vec<Sector>,
    pub numsectors: usize,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub segs: Vec<Seg>,
    pub blockmaplump: Vec<i16>,
    pub bmaporgx: i32,
    pub bmaporgy: i32,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<i32>,
    pub rejectmatrix: Vec<u8>,
    pub linebuffer: Vec<i32>,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,

    // objects and movers
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Think>,
    pub ceilings: Vec<Ceiling>,
    pub doors: Vec<Door>,
    pub floors: Vec<Floor>,
    pub plats: Vec<Plat>,
    pub lights: Vec<Light>,
    pub activeceilings: [i32; MAXCEILINGS],
    pub activeplats: [i32; MAXPLATS],
    pub buttons: [Button; MAXBUTTONS],
    pub anims: Vec<Anim>,
    pub switchlist: Vec<i32>,
    pub linespeciallist: Vec<usize>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub playerstarts: [MapThing; MAXPLAYERS],
    pub playerstart_seen: [bool; MAXPLAYERS],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: [i32; BODYQUESIZE],
    pub bodyqueslot: usize,
    pub itemrespawnque: [MapThing; ITEMQUESIZE],
    pub itemrespawntime: [i32; ITEMQUESIZE],
    pub iquehead: usize,
    pub iquetail: usize,
    pub braintargets: Vec<i32>,
    pub braintargeton: usize,
    pub brain_easy: i32,

    // results of chapter 05
    pub tmthing: i32,
    pub tmflags: i32,
    pub tmx: i32,
    pub tmy: i32,
    pub tmbbox: [i32; 4],
    pub tmfloorz: i32,
    pub tmceilingz: i32,
    pub tmdropoffz: i32,
    pub ceilingline: i32,
    pub spechit: Vec<i32>,
    pub numspechit: i32,
    pub floatok: bool,
    pub in_change_sector: bool,
    pub crushchange: bool,
    pub nofit: bool,
    pub slidemo: i32,
    pub bestslidefrac: i32,
    pub bestslideline: i32,
    pub tmxmove: i32,
    pub tmymove: i32,
    pub attackrange: i32,
    pub shootthing: i32,
    pub shootz: i32,
    pub topslope: i32,
    pub bottomslope: i32,
    pub aimslope: i32,
    pub linetarget: i32,
    pub la_damage: i32,
    pub usething: i32,
    pub bombspot: i32,
    pub bombsource: i32,
    pub bombdamage: i32,
    pub openrange: i32,
    pub opentop: i32,
    pub openbottom: i32,
    pub lowfloor: i32,
    pub validcount: i32,
    pub intercepts: Vec<Intercept>,
    pub trace: DivLine,
    pub earlyout: bool,
    pub bulletslope: i32,
    pub strace: DivLine,
    pub t2x: i32,
    pub t2y: i32,
    pub sightzstart: i32,
    pub s_topslope: i32,
    pub s_bottomslope: i32,
    pub soundtarget: i32,
    pub viletryx: i32,
    pub viletryy: i32,
    pub corpsehit: i32,
    pub onground: bool,

    // subsystems
    pub snd: crate::sound::SoundState,
    pub mus: crate::music::MusicState,
    pub ui: crate::ui::UiState,
    pub r: crate::render::RenderState,
    pub io: crate::sys::IoState,
    pub inp: crate::input::InputState,
    pub menu: crate::menu::MenuState,
    pub am: crate::automap::AmState,
    pub cfg: crate::config::Config,
}

impl Game {
    pub fn new(wad: Wad) -> Game {
        let blank_btn = Button { line: -1, where_: 0, btexture: 0, btimer: 0, sector: -1 };
        let mut players = Vec::new();
        for _ in 0..MAXPLAYERS {
            players.push(Player::new());
        }
        let mut texts = Vec::new();
        for t in TEXTS.iter() {
            texts.push(t.0.to_string());
        }
        Game {
            wad,
            iwadname: String::new(),
            gamemode: COMMERCIAL,
            gamemission: MISSION_DOOM2,
            gameversion: EXE_1_9,
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            weaponinfo: WEAPONINFO.to_vec(),
            texts,
            cheat_codes: Vec::new(),
            finale_flats: Vec::new(),
            rng: Rng::new(),
            players,
            playeringame: [false; MAXPLAYERS],
            consoleplayer: 0,
            displayplayer: 0,
            gameskill: 0,
            gameepisode: 1,
            gamemap: 1,
            gamestate: GS_DEMOSCREEN,
            oldgamestate: -1,
            gameaction: GA_NOTHING,
            respawnmonsters: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            deathmatch: 0,
            netgame: false,
            netdemo: false,
            timelimit: 0,
            level_timer: false,
            level_time_count: 0,
            leveltime: 0,
            gametic: 0,
            paused: false,
            usergame: false,
            menuactive: false,
            automapactive: false,
            viewactive: true,
            secretexit: false,
            d_skill: 2,
            d_episode: 1,
            d_map: 1,
            turbodetected: [false; 4],
            savegameslot: 0,
            savedescription: String::new(),
            loadgame_name: String::new(),
            demoplayback: false,
            demorecording: false,
            singledemo: false,
            timingdemo: false,
            nodrawers: false,
            demobuffer: Vec::new(),
            demo_p: 0,
            defdemoname: String::new(),
            demoname: String::new(),
            demo_maxsize: 0x20000,
            starttime: 0,
            demo_quit_key: false,
            turn_carry: 0,
            demosequence: -1,
            advancedemo: false,
            pagetic: 0,
            pagename: String::new(),
            wminfo: WbStart::default(),
            wi: crate::wi::WiState::new(),
            fin: crate::finale::FinState::new(),
            firstflat: 0,
            numflats: 0,
            textures: Vec::new(),
            skyflatnum: 0,
            skytexture: 0,
            vertexes: Vec::new(),
            sectors: Vec::new(),
            numsectors: 0,
            sides: Vec::new(),
            lines: Vec::new(),
            subsectors: Vec::new(),
            nodes: Vec::new(),
            segs: Vec::new(),
            blockmaplump: Vec::new(),
            bmaporgx: 0,
            bmaporgy: 0,
            bmapwidth: 0,
            bmapheight: 0,
            blocklinks: Vec::new(),
            rejectmatrix: Vec::new(),
            linebuffer: Vec::new(),
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            ceilings: Vec::new(),
            doors: Vec::new(),
            floors: Vec::new(),
            plats: Vec::new(),
            lights: Vec::new(),
            activeceilings: [-1; MAXCEILINGS],
            activeplats: [-1; MAXPLATS],
            buttons: [blank_btn; MAXBUTTONS],
            anims: Vec::new(),
            switchlist: Vec::new(),
            linespeciallist: Vec::new(),
            texturetranslation: Vec::new(),
            flattranslation: Vec::new(),
            playerstarts: [MapThing::default(); MAXPLAYERS],
            playerstart_seen: [false; MAXPLAYERS],
            deathmatchstarts: Vec::new(),
            bodyque: [-1; BODYQUESIZE],
            bodyqueslot: 0,
            itemrespawnque: [MapThing::default(); ITEMQUESIZE],
            itemrespawntime: [0; ITEMQUESIZE],
            iquehead: 0,
            iquetail: 0,
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: 0,
            tmthing: -1,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: -1,
            spechit: Vec::new(),
            numspechit: 0,
            floatok: false,
            in_change_sector: false,
            crushchange: false,
            nofit: false,
            slidemo: -1,
            bestslidefrac: 0,
            bestslideline: -1,
            tmxmove: 0,
            tmymove: 0,
            attackrange: 0,
            shootthing: -1,
            shootz: 0,
            topslope: 0,
            bottomslope: 0,
            aimslope: 0,
            linetarget: -1,
            la_damage: 0,
            usething: -1,
            bombspot: -1,
            bombsource: -1,
            bombdamage: 0,
            openrange: 0,
            opentop: 0,
            openbottom: 0,
            lowfloor: 0,
            validcount: 0,
            intercepts: Vec::new(),
            trace: DivLine::default(),
            earlyout: false,
            bulletslope: 0,
            strace: DivLine::default(),
            t2x: 0,
            t2y: 0,
            sightzstart: 0,
            s_topslope: 0,
            s_bottomslope: 0,
            soundtarget: -1,
            viletryx: 0,
            viletryy: 0,
            corpsehit: -1,
            onground: false,
            snd: crate::sound::SoundState::new(),
            mus: crate::music::MusicState::new(),
            ui: crate::ui::UiState::new(),
            r: crate::render::RenderState::new(),
            io: crate::sys::IoState::new(),
            inp: crate::input::InputState::new(),
            menu: crate::menu::MenuState::new(),
            am: crate::automap::AmState::new(),
            cfg: crate::config::Config::new(),
        }
    }

    pub fn init_spec_tables(&mut self) {
        self.init_pic_anims();
        self.init_switch_list();
    }

    pub fn text(&self, id: usize) -> String {
        self.texts[id].clone()
    }

    // ---------------- game flow ----------------

    pub fn player_reborn(&mut self, p: usize) {
        let frags = self.players[p].frags;
        let kc = self.players[p].killcount;
        let ic = self.players[p].itemcount;
        let sc = self.players[p].secretcount;
        let mut np = Player::new();
        np.frags = frags;
        np.killcount = kc;
        np.itemcount = ic;
        np.secretcount = sc;
        np.usedown = true;
        np.attackdown = true;
        np.playerstate = PST_LIVE;
        np.health = 100;
        np.readyweapon = WP_PISTOL;
        np.pendingweapon = WP_PISTOL;
        np.weaponowned[WP_FIST as usize] = true;
        np.weaponowned[WP_PISTOL as usize] = true;
        np.ammo[AM_CLIP as usize] = 50;
        np.maxammo = crate::inter::MAXAMMO;
        np.viewz = 0;
        np.psprites = [PspDef { state: -1, tics: 0, sx: 0, sy: 0 }; 2];
        self.players[p] = np;
    }

    fn check_spot(&mut self, p: usize, mt: MapThing) -> bool {
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        if self.players[p].mo < 0 {
            for i in 0..p {
                if !self.playeringame[i] {
                    continue;
                }
                let mo = self.players[i].mo;
                if mo >= 0 && self.mobjs[mo as usize].x == x && self.mobjs[mo as usize].y == y {
                    return false;
                }
            }
            return true;
        }
        let mo = self.players[p].mo;
        if !self.check_position(mo, x, y) {
            return false;
        }
        if self.bodyqueslot >= BODYQUESIZE {
            let old = self.bodyque[self.bodyqueslot % BODYQUESIZE];
            if old >= 0 {
                self.remove_mobj(old);
            }
        }
        self.bodyque[self.bodyqueslot % BODYQUESIZE] = mo;
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let fh = self.sectors[self.subsectors[ss].sector as usize].floorheight;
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
        let dir = ((mt.angle as i32) / 45).rem_euclid(8) as usize;
        let (dx, dy) = SHIFT[dir];
        let fog = self.spawn_mobj(x.wrapping_add(dx), y.wrapping_add(dy), fh, MT_TELEPORT_FOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound_mobj(fog, SFX_TELEPT);
        }
        true
    }

    pub fn deathmatch_spawn_player(&mut self, p: usize, loading: bool) {
        let selections = self.deathmatchstarts.len();
        if selections < 4 {
            crate::fatal(&format!("Only {} deathmatch spots, 4 required", selections));
        }
        for _ in 0..20 {
            let i = (self.rng.p() as usize) % selections;
            let mt = self.deathmatchstarts[i];
            if self.check_spot(p, mt) {
                self.deathmatchstarts[i].type_ = (p + 1) as i16;
                let mt = self.deathmatchstarts[i];
                self.spawn_player(mt);
                return;
            }
        }
        if !self.playerstart_seen[p] {
            if loading {
                crate::fatal("G_DeathMatchSpawnPlayer: no player start");
            }
            return;
        }
        let mt = self.playerstarts[p];
        self.spawn_player(mt);
    }

    fn do_reborn(&mut self, p: usize) {
        if !self.netgame {
            self.gameaction = GA_LOADLEVEL;
            return;
        }
        let mo = self.players[p].mo;
        if mo >= 0 {
            self.mobjs[mo as usize].player = -1;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(p, false);
            return;
        }
        let own = self.playerstarts[p];
        if self.check_spot(p, own) {
            self.spawn_player(own);
            return;
        }
        for i in 0..MAXPLAYERS {
            let st = self.playerstarts[i];
            if self.check_spot(p, st) {
                self.playerstarts[i].type_ = (p + 1) as i16;
                let st2 = self.playerstarts[i];
                self.spawn_player(st2);
                self.playerstarts[i].type_ = (i + 1) as i16;
                return;
            }
        }
        self.spawn_player(own);
    }

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GA_COMPLETED;
    }

    pub fn secret_exit_level(&mut self) {
        if self.gamemode == COMMERCIAL && self.wad.check_num_for_name("MAP31") < 0 {
            self.secretexit = false;
        } else {
            self.secretexit = true;
        }
        self.gameaction = GA_COMPLETED;
    }

    fn player_finish_level(&mut self, p: usize) {
        self.players[p].powers = [0; NUMPOWERS];
        self.players[p].cards = [false; NUMCARDS];
        let mo = self.players[p].mo;
        if mo >= 0 {
            self.mobjs[mo as usize].flags &= !MF_SHADOWED;
        }
        self.players[p].extralight = 0;
        self.players[p].fixedcolormap = 0;
        self.players[p].damagecount = 0;
        self.players[p].bonuscount = 0;
    }

    fn do_completed(&mut self) {
        self.gameaction = GA_NOTHING;
        if self.io.log_events {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    let p = &self.players[i];
                    eprintln!(
                        "tic {}: E{}M{} completed{} leveltime {} player {} kills {}/{} items {}/{} secrets {}/{} health {}",
                        self.gametic, self.gameepisode, self.gamemap, if self.secretexit { " (secret)" } else { "" }, self.leveltime, i,
                        p.killcount, self.totalkills, p.itemcount, self.totalitems, p.secretcount, self.totalsecret, p.health
                    );
                }
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_finish_level(i);
            }
        }
        if self.automapactive {
            self.am_stop();
        }
        self.viewactive = false;
        if self.gamemode != COMMERCIAL {
            if self.gameversion == EXE_CHEX {
                if self.gamemap == 5 {
                    self.gameaction = GA_VICTORY;
                    return;
                }
            } else {
                match self.gamemap {
                    8 => {
                        self.gameaction = GA_VICTORY;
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
        }
        let cp = self.consoleplayer;
        self.wminfo.didsecret = self.players[cp].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.gamemode == COMMERCIAL {
            if self.secretexit {
                match self.gamemap {
                    15 => self.wminfo.next = 30,
                    31 => self.wminfo.next = 31,
                    _ => {}
                }
            } else {
                match self.gamemap {
                    31 | 32 => self.wminfo.next = 15,
                    _ => self.wminfo.next = self.gamemap,
                }
            }
        } else if self.secretexit {
            self.wminfo.next = 8;
        } else if self.gamemap == 9 {
            match self.gameepisode {
                1 => self.wminfo.next = 3,
                2 => self.wminfo.next = 5,
                3 => self.wminfo.next = 6,
                4 => self.wminfo.next = 2,
                _ => {}
            }
        } else {
            self.wminfo.next = self.gamemap;
        }
        self.wminfo.maxkills = self.totalkills;
        self.wminfo.maxitems = self.totalitems;
        self.wminfo.maxsecret = self.totalsecret;
        self.wminfo.maxfrags = 0;
        if self.gamemode == COMMERCIAL {
            if self.gamemap >= 1 && self.gamemap <= 32 {
                self.wminfo.partime = 35 * CPARS[(self.gamemap - 1) as usize];
            } else if self.gamemap == 33 {
                self.wminfo.partime = -168538955;
            }
        } else if self.gameepisode < 4 && self.gameepisode >= 1 && self.gamemap >= 0 && self.gamemap <= 9 {
            self.wminfo.partime = 35 * PARS[self.gameepisode as usize][self.gamemap as usize];
        } else if self.gamemap >= 0 && (self.gamemap as usize) < 32 {
            self.wminfo.partime = 35 * CPARS[self.gamemap as usize];
        }
        self.wminfo.pnum = cp;
        for i in 0..MAXPLAYERS {
            self.wminfo.plyr[i].in_ = self.playeringame[i];
            self.wminfo.plyr[i].skills = self.players[i].killcount;
            self.wminfo.plyr[i].sitems = self.players[i].itemcount;
            self.wminfo.plyr[i].ssecret = self.players[i].secretcount;
            self.wminfo.plyr[i].stime = self.leveltime;
            self.wminfo.plyr[i].frags = self.players[i].frags;
        }
        self.gamestate = GS_INTERMISSION;
        self.viewactive = false;
        self.automapactive = false;
        self.wi_start();
    }

    pub fn world_done(&mut self) {
        self.gameaction = GA_WORLDDONE;
        if self.secretexit {
            let cp = self.consoleplayer;
            self.players[cp].didsecret = true;
        }
        if self.gamemode == COMMERCIAL {
            match self.gamemap {
                15 | 31 => {
                    if self.secretexit {
                        self.start_finale();
                    }
                }
                6 | 11 | 20 | 30 => self.start_finale(),
                _ => {}
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = GS_LEVEL;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GA_NOTHING;
        self.viewactive = true;
    }

    pub fn do_load_level(&mut self) {
        self.skyflatnum = self.flat_num_for_name(b"F_SKY1");
        if self.gameversion == EXE_FINAL2 || self.gameversion == EXE_CHEX {
            if self.gamemode == COMMERCIAL {
                let name: &[u8] = if self.gamemap < 12 {
                    b"SKY1"
                } else if self.gamemap < 21 {
                    b"SKY2"
                } else {
                    b"SKY3"
                };
                self.skytexture = self.texture_num_for_name(name);
            }
        }
        self.r.force_wipe = true;
        self.gamestate = GS_LEVEL;
        for i in 0..MAXPLAYERS {
            self.turbodetected[i] = false;
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD {
                self.players[i].playerstate = PST_REBORN;
            }
            self.players[i].frags = [0; MAXPLAYERS];
        }
        let (e, m) = (self.gameepisode, self.gamemap);
        if self.io.log_events {
            eprintln!("tic {}: load level E{}M{} skill {}", self.gametic, e, m, self.gameskill);
        }
        self.setup_level(e, m);
        if self.io.log_events {
            eprintln!("tic {}: level loaded, {} mobjs, {} thinkers", self.gametic, self.mobjs.len(), self.thinkers.len());
        }
        self.displayplayer = self.consoleplayer;
        self.gameaction = GA_NOTHING;
        self.clear_input();
        self.paused = false;
    }

    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        let mut skill = skill;
        let mut episode = episode;
        let mut map = map;
        if self.paused {
            self.paused = false;
            self.resume_sound();
        }
        if skill > SK_NIGHTMARE {
            skill = SK_NIGHTMARE;
        }
        if self.gameversion >= EXE_ULTIMATE {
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
        if episode > 1 && self.gamemode == SHAREWARE {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if map > 9 && self.gamemode != COMMERCIAL {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == SK_NIGHTMARE || self.respawnparm;
        if self.fastparm || (skill == SK_NIGHTMARE && self.gameskill != SK_NIGHTMARE) {
            for i in S_DEMON_CHASE_1..=S_DEMON_PAIN_2 {
                self.states[i as usize].tics >>= 1;
            }
            self.mobjinfo[MT_BARON_SHOT as usize].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_CACODEMON_SHOT as usize].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_IMP_SHOT as usize].speed = 20 * FRACUNIT;
        } else if skill != SK_NIGHTMARE && self.gameskill == SK_NIGHTMARE {
            for i in S_DEMON_CHASE_1..=S_DEMON_PAIN_2 {
                self.states[i as usize].tics <<= 1;
            }
            self.mobjinfo[MT_BARON_SHOT as usize].speed = 15 * FRACUNIT;
            self.mobjinfo[MT_CACODEMON_SHOT as usize].speed = 10 * FRACUNIT;
            self.mobjinfo[MT_IMP_SHOT as usize].speed = 10 * FRACUNIT;
        }
        for i in 0..MAXPLAYERS {
            self.players[i].playerstate = PST_REBORN;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.am_close(true);
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        let sky: &[u8] = if self.gamemode == COMMERCIAL {
            if map < 12 {
                b"SKY1"
            } else if map < 21 {
                b"SKY2"
            } else {
                b"SKY3"
            }
        } else {
            match episode {
                2 => b"SKY2",
                3 => b"SKY3",
                4 => b"SKY4",
                _ => b"SKY1",
            }
        };
        self.skytexture = self.texture_num_for_name(sky);
        self.do_load_level();
    }

    pub fn defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GA_NEWGAME;
    }

    fn do_new_game(&mut self) {
        self.demoplayback = false;
        self.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame[1] = false;
        self.playeringame[2] = false;
        self.playeringame[3] = false;
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        let (s, e, m) = (self.d_skill, self.d_episode, self.d_map);
        self.init_new(s, e, m);
        self.gameaction = GA_NOTHING;
    }

    // ---------------- demos ----------------

    pub fn defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GA_PLAYDEMO;
    }

    pub fn version_code(&self) -> u8 {
        match self.gameversion {
            EXE_1_666 => 106,
            EXE_1_7 => 107,
            EXE_1_8 => 108,
            _ => 109,
        }
    }

    fn do_play_demo(&mut self) {
        self.gameaction = GA_NOTHING;
        let lump = self.wad.get_num_for_name(&self.defdemoname);
        self.demobuffer = self.wad.lump(lump).to_vec();
        self.demo_p = 0;
        let b = |g: &Game, i: usize| -> u8 { if i < g.demobuffer.len() { g.demobuffer[i] } else { 0 } };
        let v = b(self, 0);
        if self.io.log_events {
            eprintln!("play demo {} len {} first {} {} {}", self.defdemoname, self.demobuffer.len(), v, b(self, 1), b(self, 3));
        }
        let skill;
        let episode;
        let map;
        if v <= 4 {
            if self.gameversion != EXE_1_2 {
                crate::fatal(&format!(
                    "Demo is from a different game version!\n(read {}, should be {})",
                    v,
                    self.version_code()
                ));
            }
            skill = v as i32;
            episode = b(self, 1) as i32;
            map = b(self, 2) as i32;
            self.deathmatch = 0;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            for i in 0..MAXPLAYERS {
                self.playeringame[i] = b(self, 3 + i) != 0;
            }
            self.demo_p = 7;
        } else {
            if v != self.version_code() || self.gameversion == EXE_1_2 && v != 109 {
                crate::fatal(&format!(
                    "Demo is from a different game version!\n(read {}, should be {})",
                    v,
                    self.version_code()
                ));
            }
            skill = b(self, 1) as i32;
            episode = b(self, 2) as i32;
            map = b(self, 3) as i32;
            self.deathmatch = b(self, 4) as i32;
            self.respawnparm = b(self, 5) != 0;
            self.fastparm = b(self, 6) != 0;
            self.nomonsters = b(self, 7) != 0;
            self.consoleplayer = (b(self, 8) & 3) as usize;
            for i in 0..MAXPLAYERS {
                self.playeringame[i] = b(self, 9 + i) != 0;
            }
            self.demo_p = 13;
        }
        if self.playeringame[1] || self.io.solo_net {
            self.netgame = true;
            self.netdemo = true;
        }
        self.init_new(skill, episode, map);
        self.starttime = crate::sys::now_ms();
        self.usergame = false;
        self.demoplayback = true;
    }

    fn read_demo_ticcmd(&mut self, p: usize) {
        if self.demo_p >= self.demobuffer.len() || self.demobuffer[self.demo_p] == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        let d = &self.demobuffer;
        let i = self.demo_p;
        let get = |k: usize| -> u8 { if i + k < d.len() { d[i + k] } else { 0 } };
        let fwd = get(0) as i8;
        let side = get(1) as i8;
        let turn = ((get(2) as u16) << 8) as i16;
        let buttons = get(3);
        self.players[p].cmd.forwardmove = fwd;
        self.players[p].cmd.sidemove = side;
        self.players[p].cmd.angleturn = turn;
        self.players[p].cmd.buttons = buttons;
        self.demo_p += 4;
    }

    fn write_demo_ticcmd(&mut self, p: usize) {
        let qk = self.inp.ctl.key_demo_quit;
        if qk >= 0 && qk < 256 && self.inp.gamekeydown[qk as usize] {
            self.check_demo_status();
            return;
        }
        let cmd = self.players[p].cmd;
        if cmd.forwardmove as i32 == -128 {
            self.check_demo_status();
            return;
        }
        if self.demobuffer.len() + 16 > self.demo_maxsize {
            self.check_demo_status();
            return;
        }
        self.demobuffer.push(cmd.forwardmove as u8);
        self.demobuffer.push(cmd.sidemove as u8);
        self.demobuffer.push(((cmd.angleturn as i32 + 128) >> 8) as u8);
        self.demobuffer.push(cmd.buttons);
        // read back so the game uses exactly what a playback would read
        let n = self.demobuffer.len();
        self.players[p].cmd.forwardmove = self.demobuffer[n - 4] as i8;
        self.players[p].cmd.sidemove = self.demobuffer[n - 3] as i8;
        self.players[p].cmd.angleturn = ((self.demobuffer[n - 2] as u16) << 8) as i16;
        self.players[p].cmd.buttons = self.demobuffer[n - 1];
        // keep the file complete on disk, so a fatal error leaves everything so far
        let mut f = self.demobuffer.clone();
        f.push(DEMOMARKER);
        let _ = std::fs::write(&self.demoname, &f);
    }

    pub fn record_demo(&mut self, name: &str) {
        self.usergame = false;
        self.demoname = format!("{}.lmp", name);
        self.demobuffer = Vec::new();
        self.demorecording = true;
    }

    pub fn begin_recording(&mut self) {
        self.demobuffer.clear();
        if self.gameversion == EXE_1_2 {
            self.demobuffer.push(self.gameskill as u8);
            self.demobuffer.push(self.gameepisode as u8);
            self.demobuffer.push(self.gamemap as u8);
        } else {
            let v = self.version_code();
            self.demobuffer.push(v);
            self.demobuffer.push(self.gameskill as u8);
            self.demobuffer.push(self.gameepisode as u8);
            self.demobuffer.push(self.gamemap as u8);
            self.demobuffer.push(self.deathmatch as u8);
            self.demobuffer.push(self.respawnparm as u8);
            self.demobuffer.push(self.fastparm as u8);
            self.demobuffer.push(self.nomonsters as u8);
            self.demobuffer.push(self.consoleplayer as u8);
        }
        for i in 0..MAXPLAYERS {
            self.demobuffer.push(self.playeringame[i] as u8);
        }
    }

    pub fn finish_recording(&mut self) {
        if self.demorecording {
            self.demobuffer.push(DEMOMARKER);
            let _ = std::fs::write(&self.demoname, &self.demobuffer);
            self.demorecording = false;
        }
    }

    pub fn log_players(&self) {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                let p = &self.players[i];
                let (x, y) = if p.mo >= 0 { (self.mobjs[p.mo as usize].x >> 16, self.mobjs[p.mo as usize].y >> 16) } else { (0, 0) };
                eprintln!(
                    "  leveltime {} player {}: health {} armor {} kills {}/{} items {}/{} secrets {}/{} pos ({},{}) state {}",
                    self.leveltime, i, p.health, p.armorpoints, p.killcount, self.totalkills, p.itemcount, self.totalitems, p.secretcount, self.totalsecret, x, y, p.playerstate
                );
            }
        }
    }

    pub fn check_demo_status(&mut self) -> bool {
        if self.timingdemo && self.io.log_events {
            self.log_players();
        }
        if self.timingdemo {
            let endtime = crate::sys::now_ms();
            let realtics = ((endtime - self.starttime) * 35 / 1000) as i64;
            crate::quit_with(&format!("timed {} gametics in {} realtics", self.gametic, realtics), 0);
        }
        if self.demoplayback {
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            for i in 1..MAXPLAYERS {
                self.playeringame[i] = false;
            }
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            if self.io.log_events {
                self.log_players();
                eprintln!("demo ended at gametic {} (gamestate {}, map E{}M{})", self.gametic, self.gamestate, self.gameepisode, self.gamemap);
            }
            if self.singledemo {
                crate::quit_with("", 0);
            } else {
                self.advance_demo();
            }
            return true;
        }
        if self.demorecording {
            let name = self.demoname.clone();
            self.finish_recording();
            crate::quit_with(&format!("Demo {} recorded", name), 0);
        }
        false
    }

    // ---------------- title loop ----------------

    pub fn advance_demo(&mut self) {
        self.advancedemo = true;
    }

    pub fn start_title(&mut self) {
        self.gameaction = GA_NOTHING;
        self.demosequence = -1;
        self.advance_demo();
    }

    fn do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PST_LIVE;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GA_NOTHING;
        if self.gameversion == EXE_ULTIMATE || self.gameversion == EXE_FINAL {
            self.demosequence = (self.demosequence + 1) % 7;
        } else {
            self.demosequence = (self.demosequence + 1) % 6;
        }
        match self.demosequence {
            0 => {
                if self.gamemode == COMMERCIAL {
                    self.pagetic = 35 * 11;
                } else {
                    self.pagetic = 170;
                }
                self.gamestate = GS_DEMOSCREEN;
                self.pagename = "TITLEPIC".to_string();
                if self.gamemode == COMMERCIAL {
                    self.start_music(MUS_DM2TTL, false);
                } else {
                    self.start_music(MUS_INTRO, false);
                }
            }
            1 => self.defered_play_demo("DEMO1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GS_DEMOSCREEN;
                self.pagename = "CREDIT".to_string();
            }
            3 => self.defered_play_demo("DEMO2"),
            4 => {
                self.gamestate = GS_DEMOSCREEN;
                if self.gamemode == COMMERCIAL {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".to_string();
                    self.start_music(MUS_DM2TTL, false);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.gameversion >= EXE_ULTIMATE { "CREDIT".to_string() } else { "HELP2".to_string() };
                }
            }
            5 => self.defered_play_demo("DEMO3"),
            _ => self.defered_play_demo("DEMO4"),
        }
    }

    fn page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 {
            self.advance_demo();
        }
    }

    // ---------------- one tic (chapter 01 §3) ----------------

    pub fn run_tic(&mut self) {

        if self.advancedemo {
            self.do_advance_demo();
        }
        self.menu_ticker();
        self.g_ticker();
        self.gametic += 1;
    }

    fn g_ticker(&mut self) {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_REBORN {
                self.do_reborn(i);
            }
        }
        while self.gameaction != GA_NOTHING {
            match self.gameaction {
                GA_LOADLEVEL => self.do_load_level(),
                GA_NEWGAME => self.do_new_game(),
                GA_LOADGAME => self.do_load_game(),
                GA_SAVEGAME => self.do_save_game(),
                GA_PLAYDEMO => self.do_play_demo(),
                GA_COMPLETED => self.do_completed(),
                GA_VICTORY => self.start_finale(),
                GA_WORLDDONE => self.do_world_done(),
                GA_SCREENSHOT => {
                    self.screenshot();
                    let cp = self.consoleplayer;
                    self.players[cp].message = T_SCREENSHOT as i32;
                    self.gameaction = GA_NOTHING;
                }
                _ => self.gameaction = GA_NOTHING,
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                let local = self.io.netcmds[i];
                self.players[i].cmd = local;
                if self.demoplayback {
                    self.read_demo_ticcmd(i);
                }
                if self.demorecording {
                    self.write_demo_ticcmd(i);
                }
                if self.players[i].cmd.forwardmove as i32 > 50 {
                    self.turbodetected[i] = true;
                }
                if self.gametic & 31 == 0 && ((self.gametic >> 5) % MAXPLAYERS as i32) as usize == i && self.turbodetected[i] {
                    let cp = self.consoleplayer;
                    let who = self.text(T_CHAT_PLAYER_0 + i);
                    self.players[cp].message = -2;
                    self.players[cp].message_str = self.text(T_TURBO).replace("%s", &who);
                    self.turbodetected[i] = false;
                }
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                let b = self.players[i].cmd.buttons;
                if b & BT_SPECIAL != 0 {
                    match b & 3 {
                        BTS_PAUSE => {
                            self.paused = !self.paused;
                            if self.paused {
                                self.pause_sound();
                            } else {
                                self.resume_sound();
                            }
                        }
                        BTS_SAVEGAME => {
                            if self.savedescription.is_empty() {
                                self.savedescription = "NET GAME".to_string();
                            }
                            self.savegameslot = ((b & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                            self.gameaction = GA_SAVEGAME;
                        }
                        _ => {}
                    }
                }
            }
        }
        self.oldgamestate = self.gamestate;
        match self.gamestate {
            GS_LEVEL => {
                self.p_ticker();
                self.st_ticker();
                self.am_ticker();
                self.hu_ticker();
            }
            GS_INTERMISSION => self.wi_ticker(),
            GS_FINALE => self.f_ticker(),
            _ => self.page_ticker(),
        }
    }

    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        let cp = self.consoleplayer;
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[cp].viewz != 1 {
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

    fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Think::Mobj(m) => self.mobj_thinker(m),
                Think::Ceiling(c) => self.t_move_ceiling(c as usize),
                Think::Door(d) => self.t_vertical_door(d as usize),
                Think::Floor(f) => self.t_move_floor(f as usize),
                Think::Plat(p) => self.t_plat_raise(p as usize),
                Think::Light(l) => self.t_light(l as usize),
                Think::Removed => {}
            }
            i += 1;
        }
        // drop removed entries, keeping the order
        let mut w = 0;
        for r in 0..self.thinkers.len() {
            let t = self.thinkers[r];
            if t == Think::Removed {
                continue;
            }
            self.thinkers[w] = t;
            match t {
                Think::Mobj(m) => self.mobjs[m as usize].thinker = w,
                Think::Ceiling(c) => self.ceilings[c as usize].thinker = w,
                Think::Door(d) => self.doors[d as usize].thinker = w,
                Think::Floor(f) => self.floors[f as usize].thinker = w,
                Think::Plat(p) => self.plats[p as usize].thinker = w,
                Think::Light(l) => self.lights[l as usize].thinker = w,
                Think::Removed => {}
            }
            w += 1;
        }
        self.thinkers.truncate(w);
    }
}
