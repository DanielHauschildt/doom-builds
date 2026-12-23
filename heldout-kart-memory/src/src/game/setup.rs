//! P_SetupLevel and the start of a level.
use super::*;

impl Game {
    pub fn map_name(&self) -> String {
        match self.gamemode {
            GameMode::Commercial => format!("MAP{:02}", self.gamemap),
            GameMode::Retail => format!("E{}M{}", self.gameepisode, self.gamemap),
        }
    }

    /// G_DoLoadLevel + P_SetupLevel with the kart rules.
    pub fn setup_level(&mut self) -> Result<(), String> {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        for p in 0..MAXPLAYERS {
            self.players[p].killcount = 0;
            self.players[p].secretcount = 0;
            self.players[p].itemcount = 0;
            self.players[p].mo = None;
            // each level starts fresh
            if self.playeringame[p] {
                self.players[p].playerstate = PlayerState::Reborn;
            }
            self.players[p].cmd = TicCmd::default();
        }
        self.thinkers.clear();
        self.leveltime = 0;
        self.exit_level = false;
        self.secret_exit = false;
        self.sounds.clear();
        self.snapped.clear();
        let name = self.map_name();
        self.level = Level::load(&self.wad, &self.assets, &name)?;
        self.playerstarts = [None; MAXPLAYERS];
        self.deathmatchstarts.clear();
        let nr = self.kart.num_rivals;
        self.kart = kart::Kart { num_rivals: nr, ..Default::default() };
        self.kart.pack_type = self.mobjinfo.iter().position(|i| i.doomednum == 8).unwrap_or(MT_MISC24);
        self.kart.slick_type = self.mobjinfo.iter().position(|i| i.doomednum == 24).unwrap_or(MT_MISC71);
        self.spec.init(&self.assets.clone(), self.gamemode == GameMode::Commercial);
        let things = self.level.things.clone();
        for mt in things {
            self.spawn_map_thing(mt);
        }
        if self.playerstarts[0].is_none() {
            return Err("P_SpawnMapThing: missing player 1 start".into());
        }
        self.kart_level_start();
        self.spawn_specials();
        Ok(())
    }
}
