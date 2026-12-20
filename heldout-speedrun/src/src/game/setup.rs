//! Level start (chapter 03 §3, chapter 04 §5.1).
use super::*;

impl Game {
    /// P_SetupLevel
    pub fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for p in self.players.iter_mut() {
            p.killcount = 0;
            p.secretcount = 0;
            p.itemcount = 0;
        }
        let cp = self.consoleplayer;
        self.players[cp].viewz = 1;
        // sounds stop, music of the level (chapter 11)
        self.stop_all_sounds();
        self.level_music();
        // everything of the previous level is gone
        self.mobjs.clear();
        self.thinkers.clear();
        for p in self.players.iter_mut() {
            p.mo = None;
            p.attacker = None;
        }
        let name = if self.mode == GameMode::Commercial {
            format!("MAP{:02}", self.gamemap)
        } else {
            format!("E{}M{}", self.gameepisode, self.gamemap)
        };
        let lumpnum = match self.wad.check_num(&name) {
            Some(n) => n,
            None => fatal(&format!("W_GetNumForName: {} not found!", name)),
        };
        self.leveltime = 0;
        let tex = &self.tex;
        let wad = &self.wad;
        let tnum = |n: &str| -> i32 {
            if n.starts_with('-') {
                0
            } else {
                match tex.check_texture(n) {
                    Some(t) => t,
                    None => fatal(&format!("R_TextureNumForName: {} not found", n)),
                }
            }
        };
        let fnum = |n: &str| -> i32 { tex.flat_num(wad, n) };
        self.lvl = Level::load(wad, lumpnum, &tnum, &fnum);
        self.bodyqueslot = 0;
        self.bodyque = [None; 32];
        self.deathmatchstarts.clear();
        self.starts_this_map = [false; MAXPLAYERS];
        self.braintargets.clear();
        self.braintargeton = 0;
        // things (chapter 04 §5)
        let things = self.lvl.things.clone();
        for mt in things {
            if self.mode != GameMode::Commercial && matches!(mt.ty, 64..=69 | 71 | 84 | 88 | 89) {
                break;
            }
            self.spawn_map_thing(mt);
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn_all();
        } else {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] && !self.starts_this_map[i] {
                    fatal(&format!("P_LoadThings: Player {} start missing", i + 1));
                }
            }
        }
        self.itemrespawnque.clear();
        self.spawn_specials();
    }
}
