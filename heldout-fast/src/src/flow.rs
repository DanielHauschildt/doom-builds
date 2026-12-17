// Game flow: tics, levels, demo playback (spec 01, 12), sound audibility (spec 11)
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::tables::*;

const PARS: [[i32; 10]; 4] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90,
    210, 150, 150, 150, 210, 150, 420, 150, 210, 150,
    240, 150, 180, 150, 150, 300, 330, 420, 300, 180,
    120, 30,
];

impl Game {
    // ---------- sound (only audibility matters: display draws) ----------
    fn sound_draw(&mut self, sfx: i32) {
        if sfx != sfx::ITEMUP && sfx != sfx::TINK { self.m_random(); }
    }
    pub fn start_sound_global(&mut self, sfx: i32) { self.sound_draw(sfx); }
    pub fn start_sound_mobj(&mut self, mo: u32, sfx: i32) {
        if mo == NIL { self.sound_draw(sfx); return; }
        let listener = self.players[self.consoleplayer].mo;
        if mo == listener { self.sound_draw(sfx); return; }
        let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
        self.start_sound_xy(x, y, sfx);
    }
    pub fn start_sound_sector(&mut self, sec: u32, sfx: i32) {
        let (x, y) = (self.sectors[sec as usize].soundorg_x, self.sectors[sec as usize].soundorg_y);
        self.start_sound_xy(x, y, sfx);
    }
    pub fn start_sound_xy(&mut self, x: Fixed, y: Fixed, sfx: i32) {
        let listener = self.players[self.consoleplayer].mo;
        if listener == NIL { self.sound_draw(sfx); return; }
        let l = &self.mobjs[listener as usize];
        let dist = approx_distance(l.x.wrapping_sub(x), l.y.wrapping_sub(y));
        const CLIP: i32 = 1200 * FRACUNIT;
        if self.gamemap != 8 && dist > CLIP { return; }
        if dist < 200 * FRACUNIT { self.sound_draw(sfx); return; }
        let vol = if self.gamemap == 8 {
            let d = if dist > CLIP { CLIP } else { dist };
            15 + (64 - 15) * ((CLIP - d) >> FRACBITS) / 1000
        } else {
            64 * ((CLIP - dist) >> FRACBITS) / 1000
        };
        if vol > 0 { self.sound_draw(sfx); }
    }

    // ---------- text ----------
    pub fn text(&self, key: &str) -> String { self.texts.get(key) }

    // ---------- exits ----------
    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }
    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.commercial && self.wad.check_num("MAP31") < 0);
        self.gameaction = GameAction::Completed;
    }

    // ---------- starting games and levels ----------
    pub fn init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        self.paused = false;
        if skill > 4 { skill = 4; }
        if self.ultimate_version { if episode == 0 { episode = 4; } }
        else { if episode < 1 { episode = 1; } if episode > 3 { episode = 3; } }
        if self.shareware && episode > 1 { episode = 1; }
        if map < 1 { map = 1; }
        if map > 9 && !self.commercial { map = 9; }
        self.clear_random();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for i in 477..=489 { self.states[i].tics >>= 1; }
            self.mobjinfo[mt::MT_BARON_SHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[mt::MT_CACODEMON_SHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[mt::MT_IMP_SHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.gameskill == 4 {
            for i in 477..=489 { self.states[i].tics <<= 1; }
            self.mobjinfo[mt::MT_BARON_SHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[mt::MT_CACODEMON_SHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[mt::MT_IMP_SHOT].speed = 10 * FRACUNIT;
        }
        for p in self.players.iter_mut() { p.playerstate = PST_REBORN; }
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        let skyname = if self.commercial {
            if map < 12 { "SKY1" } else if map < 21 { "SKY2" } else { "SKY3" }
        } else {
            match episode { 2 => "SKY2", 3 => "SKY3", 4 => "SKY4", _ => "SKY1" }
        };
        self.skytexture = self.tex.texture_num(skyname.as_bytes());
        self.do_load_level();
    }

    pub fn do_load_level(&mut self) {
        self.levelstarttic = self.gametic;
        self.wipe_pending = true;
        self.gamestate = GameState::Level;
        for i in 0..4 {
            self.turbodetected[i] = false;
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD {
                self.players[i].playerstate = PST_REBORN;
            }
            self.players[i].frags = [0; 4];
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.paused = false;
        self.level_started_hook();
    }

    fn player_finish_level(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.powers = [0; 6];
        p.cards = [false; 6];
        let mo = p.mo;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.damagecount = 0;
        p.bonuscount = 0;
        if mo != NIL { self.mobjs[mo as usize].flags &= !MF_SHADOW; }
    }

    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..4 { if self.playeringame[i] { self.player_finish_level(i); } }
        if self.automapactive { self.automapactive = false; }
        self.automap_hides_view = true;
        if !self.commercial {
            if self.gamemap == 8 { self.gameaction = GameAction::Victory; return; }
            if self.gamemap == 9 { for p in self.players.iter_mut() { p.didsecret = true; } }
        }
        self.wminfo.didsecret = self.players[self.consoleplayer].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.commercial {
            if self.secretexit {
                match self.gamemap { 15 => self.wminfo.next = 30, 31 => self.wminfo.next = 31, _ => {} }
            } else {
                match self.gamemap { 31 | 32 => self.wminfo.next = 15, _ => self.wminfo.next = self.gamemap }
            }
        } else if self.secretexit {
            self.wminfo.next = 8;
        } else if self.gamemap == 9 {
            match self.gameepisode { 1 => self.wminfo.next = 3, 2 => self.wminfo.next = 5, 3 => self.wminfo.next = 6, 4 => self.wminfo.next = 2, _ => {} }
        } else {
            self.wminfo.next = self.gamemap;
        }
        self.wminfo.maxkills = self.totalkills;
        self.wminfo.maxitems = self.totalitems;
        self.wminfo.maxsecret = self.totalsecret;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = if self.commercial {
            if self.gamemap >= 1 && self.gamemap <= 32 { 35 * CPARS[(self.gamemap - 1) as usize] } else if self.gamemap == 33 { -168538955 } else { 0 }
        } else if self.gameepisode >= 1 && self.gameepisode <= 3 {
            35 * PARS[self.gameepisode as usize][self.gamemap as usize]
        } else {
            35 * CPARS[self.gamemap as usize]
        };
        self.wminfo.pnum = self.consoleplayer;
        for i in 0..4 {
            let p = &self.players[i];
            self.wminfo.plyr[i] = crate::game::WbPlayer { inn: self.playeringame[i], skills: p.killcount, sitems: p.itemcount, ssecret: p.secretcount, stime: self.leveltime, frags: p.frags };
        }
        self.gamestate = GameState::Intermission;
        self.automapactive = false;
        self.wi_start();
    }

    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit { let cp = self.consoleplayer; self.players[cp].didsecret = true; }
        if self.commercial {
            match self.gamemap {
                15 | 31 => if self.secretexit { self.start_finale(); },
                6 | 11 | 20 | 30 => self.start_finale(),
                _ => {}
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.automap_hides_view = false;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
    }

    // ---------- demo ----------
    pub fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let d = &self.demo;
        if d.is_empty() || d[0] != 109 {
            let v = if d.is_empty() { 0 } else { d[0] };
            crate::fatal(&format!("Demo is from a different game version!\n(read {}, should be 109)", v));
        }
        if d.len() < 13 { crate::fatal("demo too short"); }
        let skill = d[1] as i32;
        let episode = d[2] as i32;
        let map = d[3] as i32;
        self.deathmatch = d[4] as i32;
        self.respawnparm = d[5] != 0;
        self.fastparm = d[6] != 0;
        self.nomonsters = d[7] != 0;
        self.consoleplayer = d[8] as usize & 3;
        for i in 0..4 { self.playeringame[i] = d[9 + i] != 0; }
        self.demo_p = 13;
        if self.playeringame[1] { self.netgame = true; }
        self.init_new(skill, episode, map);
        self.demoplayback = true;
    }

    /// returns false if the end marker was read
    fn read_demo_cmd(&mut self, pn: usize) -> bool {
        let p = self.demo_p;
        if p >= self.demo.len() || self.demo[p] == 0x80 { return false; }
        if p + 4 > self.demo.len() { return false; }
        let c = &mut self.players[pn].cmd;
        c.forwardmove = self.demo[p] as i8;
        c.sidemove = self.demo[p + 1] as i8;
        c.angleturn = ((self.demo[p + 2] as u16) << 8) as i16;
        c.buttons = self.demo[p + 3];
        self.demo_p = p + 4;
        true
    }

    /// One full tic (G_Ticker). Returns false when the demo has ended.
    #[inline(never)]
    pub fn ticker(&mut self) -> bool {
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PST_REBORN {
                self.do_reborn(i);
            }
        }
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => { self.gameaction = GameAction::Nothing; }
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => self.start_finale(),
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Nothing => {}
            }
        }
        for i in 0..4 {
            if self.playeringame[i] {
                if self.demoplayback && !self.read_demo_cmd(i) {
                    return false;
                }
                if self.players[i].cmd.forwardmove as i32 > 50 { self.turbodetected[i] = true; }
                if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i && self.turbodetected[i] {
                    let names = ["Green", "Indigo", "Brown", "Red"];
                    let cp = self.consoleplayer;
                    self.players[cp].message = Some(format!("{}:  is turbo!", names[i]));
                    self.turbodetected[i] = false;
                }
            }
        }
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].cmd.buttons & BT_SPECIAL != 0 {
                let b = self.players[i].cmd.buttons;
                match b & 3 {
                    1 => self.paused = !self.paused,
                    2 => { /* saving is not supported during playback here */ }
                    _ => {}
                }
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
        true
    }

    fn p_ticker(&mut self) {
        if self.paused { return; }
        // menu is never open here
        for i in 0..4 {
            if self.playeringame[i] { self.player_think(i); }
        }
        self.run_thinkers();
        self.update_specials();
        if self.deathmatch == 2 { self.respawn_specials(); }
        self.leveltime += 1;
    }

    fn respawn_specials(&mut self) {
        if self.iquehead == self.iquetail { return; }
        if self.leveltime - self.itemrespawntime[self.iquetail] < 30 * 35 { return; }
        let mthing = self.itemrespawnque[self.iquetail];
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let ss = self.point_in_subsector(x, y);
        let fl = self.sectors[self.subsectors[ss as usize].sector as usize].floorheight;
        let mo = self.spawn_mobj(x, y, fl, mt::MT_ITEM_FOG);
        self.start_sound_mobj(mo, sfx::ITMBK);
        let mut i = 0;
        while i < NUMMOBJTYPES { if self.mobjinfo[i].doomednum == mthing.typ as i32 { break; } i += 1; }
        if i == NUMMOBJTYPES { crate::fatal("P_RespawnSpecials: Failed to find mobj type"); }
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo as usize].spawnpoint = mthing;
        self.mobjs[mo as usize].angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        self.iquetail = (self.iquetail + 1) & 127;
    }
}
