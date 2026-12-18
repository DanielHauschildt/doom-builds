// The game: state, tics, levels, recordings (spec chapters 01, 03 §3, 12).
use crate::data::{sfx, Action};
use crate::defs::*;
use crate::fixed::*;
use crate::info::*;
use crate::level::*;
use crate::maputl::*;
use crate::rdata::GfxData;
use crate::sound::SoundOrigin;
use crate::spec::{Anim, Button, MAXBUTTONS, MAXCEILINGS, MAXPLATS};
use crate::wad::Wad;
use std::sync::Mutex;

pub const SK_NIGHTMARE: i32 = 4;

pub const EXE_DOOM_1_2: i32 = 1;
pub const EXE_DOOM_1_5: i32 = 2;
pub const EXE_DOOM_1_666: i32 = 3;
pub const EXE_DOOM_1_7: i32 = 4;
pub const EXE_DOOM_1_8: i32 = 5;
pub const EXE_DOOM_1_9: i32 = 6;
pub const EXE_HACX: i32 = 7;
pub const EXE_ULTIMATE: i32 = 8;
pub const EXE_FINAL: i32 = 9;
pub const EXE_FINAL2: i32 = 10;
pub const EXE_CHEX: i32 = 11;

pub const S_PLAY: i32 = 149;
pub const S_PLAY_RUN1: i32 = 150;
pub const S_PLAY_ATK1: i32 = 154;
pub const S_PLAY_ATK2: i32 = 155;
pub const S_GIBS: i32 = 895;
pub const S_PUFF3: i32 = 95;
pub const S_BLOOD2: i32 = 91;
pub const S_BLOOD3: i32 = 92;
pub const S_VILE_HEAL1: i32 = 266;
pub const S_BRAINEXPLODE1: i32 = 799;
pub const S_SARG_FIRST: usize = 477;
pub const S_SARG_LAST: usize = 489;

pub const DEMOMARKER: u8 = 0x80;
pub const BODYQUESIZE: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode {
    Shareware,
    Registered,
    Retail,
    Commercial,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMission {
    Doom,
    Doom2,
    Tnt,
    Plutonia,
    Chex,
    Hacx,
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
    LoadGame,
    SaveGame,
    PlayDemo,
    Completed,
    Victory,
    WorldDone,
    Screenshot,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct WbPlayer {
    pub ingame: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
}

#[derive(Clone, Copy, Default, Debug)]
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

/// Recording in progress, kept globally so that a fatal error can still write it.
pub static RECORDING: Mutex<Option<(String, Vec<u8>)>> = Mutex::new(None);

pub fn fatal_error(msg: &str) -> ! {
    if let Ok(mut r) = RECORDING.lock() {
        if let Some((name, mut buf)) = r.take() {
            buf.push(DEMOMARKER);
            let _ = std::fs::write(&name, &buf);
        }
    }
    eprintln!("Error: {}", msg);
    std::process::exit(1);
}

const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30,
];

pub struct Game {
    pub wad: Wad,
    pub gfx: GfxData,
    pub level: Level,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: Vec<WeaponInfo>,
    pub texts: Vec<String>,
    pub rng: Rng,

    // game identity
    pub gamemode: GameMode,
    pub gamemission: GameMission,
    pub gameversion: i32,
    pub superhot: bool,

    // objects
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub movers: Vec<Mover>,
    pub mover_thinker: Vec<usize>,

    // players
    pub players: [Player; 4],
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub turbodetected: [bool; 4],

    // game settings
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub deathmatch: i32,
    pub netgame: bool,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub timelimit: i32,
    pub startskill: i32,
    pub startepisode: i32,
    pub startmap: i32,
    pub skytexture: i32,

    // flow
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub gametic: i32,
    pub leveltime: i32,
    pub paused: bool,
    pub menuactive: bool,
    pub automapactive: bool,
    pub viewactive: bool,
    pub usergame: bool,
    pub secretexit: bool,
    pub wminfo: WbStart,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadgameslot: i32,
    pub wipe_pending: bool,
    pub quit_requested: bool,
    pub frozen_tic: bool,

    // title loop
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,

    // recordings
    pub demoplayback: bool,
    pub demorecording: bool,
    pub netdemo: bool,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub defdemoname: String,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demoname: String,
    pub demo_out: Vec<u8>,
    pub demo_maxsize: usize,
    pub starttime: u64,
    pub demo_ended_msg: Option<String>,
    pub key_q_down: bool,
    pub localcmds: [TicCmd; 4],

    // level totals
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,

    // map/collision globals (chapter 05)
    pub tmthing: Option<MobjId>,
    pub tmflags: i32,
    pub tmx: Fixed,
    pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub tmfloorz: Fixed,
    pub tmceilingz: Fixed,
    pub tmdropoffz: Fixed,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub floatok: bool,
    pub crushchange: bool,
    pub nofit: bool,
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub lowfloor: Fixed,
    pub openrange: Fixed,
    pub validcount: i32,
    pub intercepts: Vec<Intercept>,
    pub trace: DivLine,
    pub linetarget: Option<MobjId>,
    pub attackrange: Fixed,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub shootthing: Option<MobjId>,
    pub shootz: Fixed,
    pub la_damage: i32,
    pub bulletslope: Fixed,
    pub usething: Option<MobjId>,
    pub slidemo: Option<MobjId>,
    pub bestslidefrac: Fixed,
    pub secondslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub secondslideline: Option<usize>,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub bombspot: Option<MobjId>,
    pub bombsource: Option<MobjId>,
    pub bombdamage: i32,
    pub strace: DivLine,
    pub t2x: Fixed,
    pub t2y: Fixed,
    pub sightzstart: Fixed,
    pub stopslope: Fixed,
    pub sbottomslope: Fixed,
    pub onground: bool,
    pub soundtarget: Option<MobjId>,

    // spawning
    pub playerstarts: [MapThing; 4],
    pub playerstart_seen: [bool; 4],
    pub mapstart_seen: [bool; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub itemrespawnque: [MapThing; 128],
    pub itemrespawntime: [i32; 128],
    pub iquehead: usize,
    pub iquetail: usize,
    pub bodyque: [MobjId; BODYQUESIZE],
    pub bodyqueslot: usize,
    pub loading_level: bool,

    // monsters
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub corpsehit: Option<MobjId>,
    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,
    pub brain_easy: i32,

    // specials
    pub activeceilings: [Option<u32>; MAXCEILINGS],
    pub activeplats: [Option<u32>; MAXPLATS],
    pub buttonlist: [Button; MAXBUTTONS],
    pub switchlist: Vec<i32>,
    pub anims: Vec<Anim>,
    pub linespeciallist: Vec<usize>,
    pub level_timer: bool,
    pub level_time_count: i32,

    pub dumpfile: Option<std::io::BufWriter<std::fs::File>>,
    pub watch: Vec<u32>,

    // presentation (chapters 09-11)
    pub snd: crate::sound::SoundState,
    pub ui: crate::ui::UiState,
    pub rend: crate::render::Renderer,
    pub video: crate::video::Video,
    pub backscreen: Vec<u8>,
    pub disp: crate::display::DisplayState,
    pub debug_exit_at: Vec<i32>,
    pub cheats: crate::cheats::CheatState,
    pub input: crate::input::InputState,
}

impl Game {
    pub fn new(wad: Wad, gamemode: GameMode, gamemission: GameMission, gameversion: i32) -> Game {
        let gfx = GfxData::new(&wad, &crate::data::SPRNAMES);
        let texts = crate::data::TEXTS.iter().map(|t| t.1.to_string()).collect();
        Game {
            wad,
            gfx,
            level: Level::default(),
            states: crate::data::STATES_INIT.to_vec(),
            mobjinfo: crate::data::MOBJINFO_INIT.to_vec(),
            weaponinfo: crate::data::WEAPONINFO_INIT.to_vec(),
            texts,
            rng: Rng::default(),
            gamemode,
            gamemission,
            gameversion,
            superhot: true,
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            movers: Vec::new(),
            mover_thinker: Vec::new(),
            players: Default::default(),
            playeringame: [false; 4],
            consoleplayer: 0,
            displayplayer: 0,
            turbodetected: [false; 4],
            gameskill: 0,
            gameepisode: 1,
            gamemap: 1,
            deathmatch: 0,
            netgame: false,
            respawnmonsters: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            timelimit: 0,
            startskill: 2,
            startepisode: 1,
            startmap: 1,
            skytexture: 0,
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            gametic: 0,
            leveltime: 0,
            paused: false,
            menuactive: false,
            automapactive: false,
            viewactive: true,
            usergame: false,
            secretexit: false,
            wminfo: WbStart::default(),
            d_skill: 0,
            d_episode: 0,
            d_map: 0,
            savegameslot: 0,
            savedescription: String::new(),
            loadgameslot: 0,
            wipe_pending: false,
            quit_requested: false,
            frozen_tic: false,
            advancedemo: false,
            demosequence: -1,
            pagetic: 0,
            pagename: String::new(),
            demoplayback: false,
            demorecording: false,
            netdemo: false,
            singledemo: false,
            timingdemo: false,
            defdemoname: String::new(),
            demobuffer: Vec::new(),
            demo_p: 0,
            demoname: String::new(),
            demo_out: Vec::new(),
            demo_maxsize: 0x20000,
            starttime: 0,
            demo_ended_msg: None,
            key_q_down: false,
            localcmds: [TicCmd::default(); 4],
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            tmthing: None,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: None,
            spechit: Vec::new(),
            numspechit: 0,
            floatok: false,
            crushchange: false,
            nofit: false,
            opentop: 0,
            openbottom: 0,
            lowfloor: 0,
            openrange: 0,
            validcount: 1,
            intercepts: Vec::new(),
            trace: DivLine::default(),
            linetarget: None,
            attackrange: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            shootthing: None,
            shootz: 0,
            la_damage: 0,
            bulletslope: 0,
            usething: None,
            slidemo: None,
            bestslidefrac: 0,
            secondslidefrac: 0,
            bestslideline: None,
            secondslideline: None,
            tmxmove: 0,
            tmymove: 0,
            bombspot: None,
            bombsource: None,
            bombdamage: 0,
            strace: DivLine::default(),
            t2x: 0,
            t2y: 0,
            sightzstart: 0,
            stopslope: 0,
            sbottomslope: 0,
            onground: false,
            soundtarget: None,
            playerstarts: [MapThing::default(); 4],
            playerstart_seen: [false; 4],
            mapstart_seen: [false; 4],
            deathmatchstarts: Vec::new(),
            itemrespawnque: [MapThing::default(); 128],
            itemrespawntime: [0; 128],
            iquehead: 0,
            iquetail: 0,
            bodyque: [0; BODYQUESIZE],
            bodyqueslot: 0,
            loading_level: false,
            viletryx: 0,
            viletryy: 0,
            corpsehit: None,
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: 0,
            activeceilings: [None; MAXCEILINGS],
            activeplats: [None; MAXPLATS],
            buttonlist: [Button::default(); MAXBUTTONS],
            switchlist: Vec::new(),
            anims: Vec::new(),
            linespeciallist: Vec::new(),
            level_timer: false,
            level_time_count: 0,
            dumpfile: None,
            watch: Vec::new(),
            snd: crate::sound::SoundState::default(),
            ui: crate::ui::UiState::default(),
            rend: Default::default(),
            video: Default::default(),
            backscreen: vec![0; 320 * 200],
            disp: Default::default(),
            debug_exit_at: Vec::new(),
            cheats: Default::default(),
            input: Default::default(),
        }
    }

    /// Called once after patches are applied.
    pub fn init(&mut self) {
        self.init_switch_list();
        self.init_pic_anims();
        self.snd_init();
        self.ui_init();
    }

    pub fn text(&self, name: &str) -> String {
        for (i, t) in crate::data::TEXTS.iter().enumerate() {
            if t.2 == name {
                return self.texts[i].clone();
            }
        }
        name.to_string()
    }

    pub fn text_by_key(&self, key: &str) -> String {
        for (i, t) in crate::data::TEXTS.iter().enumerate() {
            if t.0 == key {
                return self.texts[i].clone();
            }
        }
        key.to_string()
    }

    pub fn start_sound_mobj(&mut self, mo: Option<MobjId>, s: i32) {
        match mo {
            Some(m) => self.start_sound(SoundOrigin::Mobj(m), s),
            None => self.start_sound(SoundOrigin::None, s),
        }
    }

    pub fn stop_sound_mobj(&mut self, mo: MobjId) {
        self.stop_sound(SoundOrigin::Mobj(mo));
    }

    // ---------------------------------------------------------------
    // Object actions
    pub fn mobj_action(&mut self, id: MobjId, a: Action) {
        use Action::*;
        match a {
            None => {}
            LookForATarget => self.a_look(id),
            Chase => self.a_chase(id),
            ChaseWithHoofStep => {
                self.start_sound_mobj(Some(id), sfx::HOOF);
                self.a_chase(id);
            }
            ChaseWithMetalStep => {
                self.start_sound_mobj(Some(id), sfx::METAL);
                self.a_chase(id);
            }
            ChaseWithArachnotronStep => {
                self.start_sound_mobj(Some(id), sfx::BSPWLK);
                self.a_chase(id);
            }
            FaceTarget => self.a_face_target(id),
            ZombiemanShot => self.a_pos_attack(id),
            ShotgunGuyShot => self.a_spos_attack(id, 3),
            ChaingunnerShot => self.a_spos_attack(id, 1),
            ChaingunnerKeepsFiring => self.a_refire(id, 40),
            MastermindKeepsFiring => self.a_refire(id, 10),
            ImpAttack => self.a_missile_attack(id, 0),
            DemonBite => self.a_missile_attack(id, 1),
            CacodemonAttack => self.a_missile_attack(id, 2),
            BaronAttack => self.a_missile_attack(id, 3),
            CyberdemonRocket => self.a_missile_attack(id, 4),
            ArachnotronShot => self.a_missile_attack(id, 5),
            RevenantSwing => self.a_skel_whoosh(id),
            RevenantPunch => self.a_skel_fist(id),
            RevenantLaunch => self.a_skel_missile(id),
            Homing => self.a_tracer(id),
            MancubusReady => {
                self.a_face_target(id);
                self.start_sound_mobj(Some(id), sfx::MANATK);
            }
            MancubusVolley1 => self.a_fat_attack(id, 1),
            MancubusVolley2 => self.a_fat_attack(id, 2),
            MancubusVolley3 => self.a_fat_attack(id, 3),
            ArchVileChase => self.a_vile_chase(id),
            ArchVileStart => self.start_sound_mobj(Some(id), sfx::VILATK),
            ArchVileMark => self.a_vile_target(id),
            ArchVileBlast => self.a_vile_attack(id),
            FireFollows => self.a_fire(id),
            FireFollowsWithCrackle => {
                self.start_sound_mobj(Some(id), sfx::FLAME);
                self.a_fire(id);
            }
            FireStarts => {
                self.start_sound_mobj(Some(id), sfx::FLAMST);
                self.a_fire(id);
            }
            LostSoulCharge => self.a_skull_attack(id),
            PainElementalAttack => self.a_pain_attack(id),
            PainElementalDeath => self.a_pain_die(id),
            PainSound => {
                let ps = self.mobjinfo[self.mobjs[id as usize].typ as usize].painsound;
                if ps != 0 {
                    self.start_sound_mobj(Some(id), ps);
                }
            }
            BecomePassable => self.mobjs[id as usize].flags &= !MF_SOLID,
            DeathCry => self.a_scream(id),
            GibSound => self.start_sound_mobj(Some(id), sfx::SLOP),
            PlayerDeathCry => self.a_player_scream(id),
            Explode => {
                let t = self.mobjs[id as usize].target;
                self.radius_attack(id, t, 128);
            }
            LastBoss => self.a_boss_death(id),
            LastKeen => self.a_keen_die(id),
            IconWakes => self.a_brain_awake(),
            IconPain => self.start_sound_mobj(Option::None, sfx::BOSPN),
            IconDeathExplosions => self.a_brain_scream(id),
            IconEndsLevel => self.exit_level(),
            IconExplosionAgain => self.a_brain_explode(id),
            SpitCube => self.a_brain_spit(id),
            CubeFlies => self.a_spawn_fly(id),
            CubeFliesWithSound => {
                self.start_sound_mobj(Some(id), sfx::BOSCUB);
                self.a_spawn_fly(id);
            }
            BfgRays => self.a_bfg_spray(id),
            _ => {} // weapon actions on an object do nothing
        }
    }

    // ---------------------------------------------------------------
    // Exits
    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.gamemode == GameMode::Commercial && self.wad.check_num_for_name("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    // ---------------------------------------------------------------
    // Players
    pub fn player_reborn(&mut self, p: usize) {
        let old = &self.players[p];
        let (frags, k, i, s) = (old.frags, old.killcount, old.itemcount, old.secretcount);
        let mut pl = Player::default();
        pl.frags = frags;
        pl.killcount = k;
        pl.itemcount = i;
        pl.secretcount = s;
        pl.usedown = true;
        pl.attackdown = true;
        pl.playerstate = PlayerState::Live;
        pl.health = 100;
        pl.readyweapon = WP_PISTOL;
        pl.pendingweapon = WP_PISTOL;
        pl.weaponowned[WP_FIST as usize] = true;
        pl.weaponowned[WP_PISTOL as usize] = true;
        pl.ammo[AM_CLIP] = 50;
        pl.maxammo = crate::inter::MAXAMMO;
        self.players[p] = pl;
    }

    fn player_finish_level(&mut self, p: usize) {
        let pl = &mut self.players[p];
        pl.powers = [0; NUMPOWERS];
        pl.cards = [false; 6];
        if let Some(mo) = pl.mo {
            self.mobjs[mo as usize].flags &= !MF_SHADOW;
        }
        let pl = &mut self.players[p];
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.damagecount = 0;
        pl.bonuscount = 0;
    }

    fn check_spot(&mut self, p: usize, mthing: MapThing) -> bool {
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let pmo = match self.players[p].mo {
            None => {
                for i in 0..p {
                    if !self.playeringame[i] {
                        continue;
                    }
                    if let Some(m) = self.players[i].mo {
                        if self.mobjs[m as usize].x == x && self.mobjs[m as usize].y == y {
                            return false;
                        }
                    }
                }
                return true;
            }
            Some(m) => m,
        };
        if !self.check_position(pmo, x, y) {
            return false;
        }
        if self.bodyqueslot >= BODYQUESIZE {
            let old = self.bodyque[self.bodyqueslot % BODYQUESIZE];
            self.remove_mobj(old);
        }
        self.bodyque[self.bodyqueslot % BODYQUESIZE] = pmo;
        self.bodyqueslot += 1;
        let ss = point_in_subsector(&self.level, x, y);
        let fh = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let an = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32) >> ANGLETOFINESHIFT;
        let (xa, ya): (i32, i32) = match an {
            4096 => (500, 876761216),
            5120 => (1311720, -1309700),
            6144 => (500, 500),
            7168 => (927160, 1311720),
            0 => (1310700, 500),
            1024 => (926460, 927160),
            2048 => (-500, 1310700),
            3072 => (-927160, 926460),
            _ => fatal_error(&format!("G_CheckSpot: unexpected angle {}", an)),
        };
        let mo = self.spawn_mobj(x.wrapping_add(xa), y.wrapping_add(ya), fh, mt::TFOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound_mobj(Some(mo), sfx::TELEPT);
        }
        true
    }

    fn deathmatch_spawn_player(&mut self, p: usize) {
        let selections = self.deathmatchstarts.len();
        if selections < 4 {
            fatal_error(&format!("Only {} deathmatch spots, 4 required", selections));
        }
        for _ in 0..20 {
            let i = (self.rng.p_random() as usize) % selections;
            let ds = self.deathmatchstarts[i];
            if self.check_spot(p, ds) {
                let mut t = ds;
                t.typ = (p + 1) as i16;
                self.spawn_player(t);
                return;
            }
        }
        if !self.playerstart_seen[p] {
            if self.loading_level {
                fatal_error(&format!("Player {} start missing", p + 1));
            }
            return;
        }
        let ps = self.playerstarts[p];
        self.spawn_player(ps);
    }

    fn do_reborn(&mut self, p: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        let oldmo = self.players[p].mo;
        if let Some(m) = oldmo {
            self.mobjs[m as usize].player = Option::None;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(p);
            if self.players[p].playerstate == PlayerState::Reborn {
                // no body could be created: keep the old one
                if let Some(m) = oldmo {
                    self.mobjs[m as usize].player = Some(p);
                }
            }
            return;
        }
        let own = self.playerstarts[p];
        if self.check_spot(p, own) {
            self.spawn_player(own);
            return;
        }
        for i in 0..4 {
            let st = self.playerstarts[i];
            if self.check_spot(p, st) {
                let mut t = st;
                t.typ = (p + 1) as i16;
                self.spawn_player(t);
                return;
            }
        }
        self.spawn_player(own);
    }

    // ---------------------------------------------------------------
    // Starting games and levels
    pub fn init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused {
            self.paused = false;
            self.resume_music();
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
        if episode > 1 && self.gamemode == GameMode::Shareware {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if map > 9 && self.gamemode != GameMode::Commercial {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == SK_NIGHTMARE || self.respawnparm;
        if self.fastparm || (skill == SK_NIGHTMARE && self.gameskill != SK_NIGHTMARE) {
            for i in S_SARG_FIRST..=S_SARG_LAST {
                self.states[i].tics >>= 1;
            }
            self.mobjinfo[mt::BRUISERSHOT as usize].speed = 20 * FRACUNIT;
            self.mobjinfo[mt::HEADSHOT as usize].speed = 20 * FRACUNIT;
            self.mobjinfo[mt::TROOPSHOT as usize].speed = 20 * FRACUNIT;
        } else if skill != SK_NIGHTMARE && self.gameskill == SK_NIGHTMARE {
            for i in S_SARG_FIRST..=S_SARG_LAST {
                self.states[i].tics <<= 1;
            }
            self.mobjinfo[mt::BRUISERSHOT as usize].speed = 15 * FRACUNIT;
            self.mobjinfo[mt::HEADSHOT as usize].speed = 10 * FRACUNIT;
            self.mobjinfo[mt::TROOPSHOT as usize].speed = 10 * FRACUNIT;
        }
        for i in 0..4 {
            self.players[i].playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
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
        self.skytexture = self.gfx.texture_num(skyname.as_bytes());
        self.do_load_level();
    }

    pub fn do_load_level(&mut self) {
        self.wipe_pending = true;
        self.gamestate = GameState::Level;
        for i in 0..4 {
            self.turbodetected[i] = false;
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; 4];
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.clear_input();
        self.paused = false;
    }

    fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for i in 0..4 {
            self.players[i].killcount = 0;
            self.players[i].secretcount = 0;
            self.players[i].itemcount = 0;
            self.players[i].mo = None;
            self.players[i].attacker = None;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.snd_level_start();
        self.mobjs.clear();
        self.thinkers.clear();
        self.movers.clear();
        self.mover_thinker.clear();
        self.braintargets.clear();
        self.braintargeton = 0;
        let name = if self.gamemode == GameMode::Commercial {
            format!("MAP{:02}", self.gamemap)
        } else {
            format!("E{}M{}", self.gameepisode, self.gamemap)
        };
        let lumpnum = self.wad.get_num_for_name(&name);
        self.leveltime = 0;
        let gfx = &self.gfx;
        let wad = &self.wad;
        let texnum = |n: &[u8]| -> i32 { gfx.texture_num(n) };
        let flatnum = |n: &[u8]| -> i32 { gfx.flat_num_for_name(wad, n) };
        self.level = Level::load(&self.wad, lumpnum, &texnum, &flatnum);
        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        self.mapstart_seen = [false; 4];
        self.loading_level = true;
        let things = self.level.things.clone();
        for mt in things {
            if self.gamemode != GameMode::Commercial {
                match mt.typ {
                    68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84 => break,
                    _ => {}
                }
            }
            if (1..=4).contains(&mt.typ) {
                self.mapstart_seen[(mt.typ - 1) as usize] = true;
            }
            self.spawn_map_thing(mt);
        }
        if self.deathmatch == 0 {
            for i in 0..4 {
                if self.playeringame[i] && !self.mapstart_seen[i] {
                    fatal_error(&format!("P_LoadThings: Player {} start missing", i + 1));
                }
            }
        }
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.deathmatch_spawn_player(i);
                }
            }
        }
        self.loading_level = false;
        self.iquehead = 0;
        self.iquetail = 0;
        self.spawn_specials();
    }

    pub fn defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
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
        self.playeringame[0] = true;
        self.init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = GameAction::Nothing;
    }

    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..4 {
            if self.playeringame[i] {
                self.player_finish_level(i);
            }
        }
        if self.automapactive {
            self.am_stop();
        }
        if self.gamemode != GameMode::Commercial {
            if self.gamemap == 8 {
                self.gameaction = GameAction::Victory;
                return;
            }
            if self.gamemap == 9 {
                for i in 0..4 {
                    self.players[i].didsecret = true;
                }
            }
        }
        self.wminfo.didsecret = self.players[self.consoleplayer].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.gamemode == GameMode::Commercial {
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
        self.wminfo.partime = if self.gamemode == GameMode::Commercial {
            if self.gamemap >= 1 && self.gamemap <= 32 {
                35 * CPARS[(self.gamemap - 1) as usize]
            } else if self.gamemap == 33 {
                -168538955
            } else {
                0
            }
        } else if self.gameepisode < 4 && self.gameepisode >= 1 && self.gamemap <= 9 {
            35 * PARS[self.gameepisode as usize][self.gamemap as usize]
        } else if self.gamemap >= 0 && (self.gamemap as usize) < 32 {
            35 * CPARS[self.gamemap as usize]
        } else {
            0
        };
        self.wminfo.pnum = self.consoleplayer;
        for i in 0..4 {
            self.wminfo.plyr[i] = WbPlayer {
                ingame: self.playeringame[i],
                skills: self.players[i].killcount,
                sitems: self.players[i].itemcount,
                ssecret: self.players[i].secretcount,
                stime: self.leveltime,
                frags: self.players[i].frags,
            };
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        let wm = self.wminfo;
        self.wi_start(wm);
    }

    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.gamemode == GameMode::Commercial {
            match self.gamemap {
                15 | 31 => {
                    if self.secretexit {
                        self.f_start_finale();
                    }
                }
                6 | 11 | 20 | 30 => self.f_start_finale(),
                _ => {}
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ---------------------------------------------------------------
    // Title loop
    pub fn start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.advancedemo = true;
    }

    pub fn do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PlayerState::Live;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let n = if self.gameversion == EXE_ULTIMATE || self.gameversion == EXE_FINAL { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % n;
        let commercial = self.gamemode == GameMode::Commercial;
        match self.demosequence {
            0 => {
                self.pagetic = if commercial { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
                if commercial {
                    self.start_music_name("dm2ttl", false);
                } else {
                    self.start_music_name("intro", false);
                }
            }
            1 => self.defered_play_demo("DEMO1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.pagename = "CREDIT".into();
            }
            3 => self.defered_play_demo("DEMO2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if commercial {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    self.start_music_name("dm2ttl", false);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.gameversion >= EXE_ULTIMATE { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.defered_play_demo("DEMO3"),
            _ => self.defered_play_demo("DEMO4"),
        }
    }

    fn page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 {
            self.advancedemo = true;
        }
    }

    // ---------------------------------------------------------------
    // Recordings
    pub fn defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let lump = match self.wad.check_num_for_name(&self.defdemoname) {
            Some(l) => l,
            None => fatal_error(&format!("W_GetNumForName: {} not found!", self.defdemoname)),
        };
        self.demobuffer = self.wad.lump(lump).to_vec();
        self.demo_p = 0;
        let b = |g: &mut Game| -> i32 {
            let v = *g.demobuffer.get(g.demo_p).unwrap_or(&0) as i32;
            g.demo_p += 1;
            v
        };
        let version = b(self);
        if version != 109 {
            fatal_error(&format!("Demo is from a different game version!\n(read {}, should be 109)", version));
        }
        let skill = b(self);
        let episode = b(self);
        let map = b(self);
        self.deathmatch = b(self);
        self.respawnparm = b(self) != 0;
        self.fastparm = b(self) != 0;
        self.nomonsters = b(self) != 0;
        self.consoleplayer = (b(self) & 3) as usize;
        for i in 0..4 {
            self.playeringame[i] = b(self) != 0;
        }
        if self.playeringame[1] || self.netdemo {
            self.netgame = true;
            self.netdemo = true;
        }
        self.init_new(skill, episode, map);
        self.starttime = now_ms();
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
        let get = |k: usize| -> u8 { *d.get(i + k).unwrap_or(&0) };
        let cmd = &mut self.players[p].cmd;
        cmd.forwardmove = get(0) as i8;
        cmd.sidemove = get(1) as i8;
        cmd.angleturn = ((get(2) as u16) << 8) as i16;
        cmd.buttons = get(3);
        self.demo_p += 4;
    }

    pub fn record_demo(&mut self, name: &str, maxdemo: Option<usize>) {
        self.usergame = false;
        self.demoname = if name.to_lowercase().ends_with(".lmp") { name.to_string() } else { format!("{}.lmp", name) };
        self.demo_maxsize = maxdemo.unwrap_or(0x20000);
        self.demorecording = true;
    }

    pub fn begin_recording(&mut self) {
        self.demo_out.clear();
        self.demo_out.push(109);
        self.demo_out.push(self.gameskill as u8);
        self.demo_out.push(self.gameepisode as u8);
        self.demo_out.push(self.gamemap as u8);
        self.demo_out.push(self.deathmatch as u8);
        self.demo_out.push(self.respawnparm as u8);
        self.demo_out.push(self.fastparm as u8);
        self.demo_out.push(self.nomonsters as u8);
        self.demo_out.push(self.consoleplayer as u8);
        for i in 0..4 {
            self.demo_out.push(self.playeringame[i] as u8);
        }
        self.sync_recording();
    }

    fn sync_recording(&self) {
        if let Ok(mut r) = RECORDING.lock() {
            *r = Some((self.demoname.clone(), self.demo_out.clone()));
        }
    }

    fn write_demo_ticcmd(&mut self, p: usize) {
        if self.key_q_down {
            self.check_demo_status();
            return;
        }
        let cmd = self.players[p].cmd;
        if cmd.forwardmove == -128 {
            self.check_demo_status();
            return;
        }
        if self.demo_out.len() + 4 > self.demo_maxsize.saturating_sub(16) {
            self.check_demo_status();
            return;
        }
        self.demo_out.push(cmd.forwardmove as u8);
        self.demo_out.push(cmd.sidemove as u8);
        self.demo_out.push(((cmd.angleturn as i32 + 128) >> 8) as u8);
        self.demo_out.push(cmd.buttons);
        // The game uses what a playback would read.
        let n = self.demo_out.len();
        let c = &mut self.players[p].cmd;
        c.angleturn = ((self.demo_out[n - 2] as u16) << 8) as i16;
        self.sync_recording();
    }

    /// Ends a playback or recording. Returns true if the program should end.
    pub fn check_demo_status(&mut self) {
        if self.timingdemo {
            let realtics = ((now_ms() - self.starttime) * 35 / 1000) as i64;
            self.demo_ended_msg = Some(format!("timed {} gametics in {} realtics", self.gametic, realtics));
            self.quit_requested = true;
            self.demoplayback = false;
            return;
        }
        if self.demoplayback {
            if self.singledemo {
                self.demo_ended_msg = Some(String::new());
                self.quit_requested = true;
            }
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
            if !self.singledemo {
                self.advancedemo = true;
            }
            return;
        }
        if self.demorecording {
            self.demo_out.push(DEMOMARKER);
            let _ = std::fs::write(&self.demoname, &self.demo_out);
            if let Ok(mut r) = RECORDING.lock() {
                *r = None;
            }
            self.demorecording = false;
            self.demo_ended_msg = Some(format!("Demo {} recorded", self.demoname));
            self.quit_requested = true;
        }
    }

    // ---------------------------------------------------------------
    // One tic (chapter 01 §3)
    pub fn ticker(&mut self) {
        if self.advancedemo {
            self.do_advance_demo();
        }
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn {
                self.do_reborn(i);
            }
        }
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::LoadGame => self.do_load_game(),
                GameAction::SaveGame => self.do_save_game(),
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => self.f_start_finale(),
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Screenshot => {
                    self.gameaction = GameAction::Nothing;
                    self.ui.screenshot_wanted = true;
                    let cp = self.consoleplayer;
                    self.players[cp].message = Some(self.text("GGSAVED").replace("game saved.", "screen shot"));
                    self.players[cp].message = Some("screen shot".into());
                }
                GameAction::Nothing => {}
            }
        }
        // commands
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            self.players[i].cmd = self.localcmds[i];
            if self.demoplayback {
                self.read_demo_ticcmd(i);
            }
            if self.demorecording {
                self.write_demo_ticcmd(i);
            }
            if self.quit_requested {
                return;
            }
            let cmd = self.players[i].cmd;
            if cmd.forwardmove as i32 > 50 {
                self.turbodetected[i] = true;
            }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i && self.turbodetected[i] {
                let names = ["Green", "Indigo", "Brown", "Red"];
                let cp = self.consoleplayer;
                self.players[cp].message = Some(format!("{}:  is turbo!", names[i]));
                self.turbodetected[i] = false;
            }
        }
        // special buttons
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].cmd.buttons & BT_SPECIAL != 0 {
                match self.players[i].cmd.buttons & BT_SPECIALMASK {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        if self.paused {
                            self.pause_music();
                        } else {
                            self.resume_music();
                        }
                    }
                    BTS_SAVEGAME => {
                        if self.savedescription.is_empty() {
                            self.savedescription = "NET GAME".into();
                        }
                        self.savegameslot = ((self.players[i].cmd.buttons & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            GameState::Level => {
                self.p_ticker();
                self.st_ticker();
                self.am_ticker();
                self.hu_ticker();
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => self.page_ticker(),
        }
    }

    /// The level's part of a tic, with the Superhot rule (VARIANT §1-2).
    fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        let moving = !self.superhot || self.world_moves();
        self.frozen_tic = !moving;
        for i in 0..4 {
            if self.playeringame[i] {
                self.player_think(i);
            }
        }
        if moving {
            self.run_thinkers();
            self.update_specials();
            self.respawn_specials();
        } else {
            self.run_frozen_thinkers();
        }
        self.leveltime += 1;
    }

    /// VARIANT §1: decided before any player takes a turn.
    pub fn world_moves(&self) -> bool {
        if self.leveltime % 8 == 0 {
            return true;
        }
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let p = &self.players[i];
            if p.playerstate != PlayerState::Live {
                return true;
            }
            let c = &p.cmd;
            if c.forwardmove != 0 || c.sidemove != 0 {
                return true;
            }
            if c.buttons & BT_SPECIAL == 0 && c.buttons & (BT_ATTACK | BT_USE | BT_CHANGE) != 0 {
                return true;
            }
        }
        false
    }

    fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(id) => self.mobj_thinker(id),
                Thinker::Mover(m) => self.run_mover(m),
                Thinker::Removed => {}
            }
            i += 1;
        }
    }

    /// VARIANT §2: only bodies of players (voodoo dolls included) take their turn.
    fn run_frozen_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            if let Thinker::Mobj(id) = self.thinkers[i] {
                if self.mobjs[id as usize].player.is_some() {
                    self.mobj_thinker(id);
                }
            }
            i += 1;
        }
    }
}

pub fn now_ms() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}
