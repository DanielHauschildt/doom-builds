//! Cheats (01 §9). Fed with every key that goes down during a level and that the chat didn't take.
use crate::game::types::*;
use crate::game::*;

#[derive(Default, Clone)]
pub struct Cheats { progress: std::collections::HashMap<&'static str, (usize, Vec<u8>)> }

const GROUP1: [&str; 5] = ["God mode", "Ammo", "Ammo & Keys", "Change music", "NOCLIP"];
const GROUP2: [&str; 6] = ["Invincibility", "Berserk", "Invisibility", "Radiation Suit", "Auto-map", "Lite-Amp Goggles"];
const GROUP3: [&str; 3] = ["BEHOLD menu", "Chainsaw", "Player Position"];

impl Cheats {
    /// One cheat's progress. Returns Some(args) when it happens.
    fn step(&mut self, name: &'static str, seq: &[u8], extra: usize, key: u8) -> Option<Vec<u8>> {
        let e = self.progress.entry(name).or_insert((0, Vec::new()));
        if e.0 < seq.len() {
            if key == seq[e.0] { e.0 += 1; } else { e.0 = 0; e.1.clear(); return None; }
            if e.0 < seq.len() || extra > 0 { return None; }
        } else if extra > 0 {
            e.1.push(key);
            if e.1.len() < extra { return None; }
        }
        let args = std::mem::take(&mut e.1);
        e.0 = 0;
        Some(args)
    }

    pub fn responder(&mut self, game: &mut Game, key: i32) {
        if game.netgame || game.gamestate != GameState::Level || !(0..256).contains(&key) { return; }
        let key = (key as u8).to_ascii_lowercase();
        let nightmare = game.gameskill == 4;
        let noclip_name = if game.commercial() { "No Clipping 2" } else { "No Clipping 1" };
        let cheats = game.info.cheats.clone();
        let seq = |n: &str| cheats.get(n).cloned().unwrap_or_default();
        if !nightmare {
            for n in GROUP1 {
                let real = if n == "NOCLIP" { noclip_name } else { n };
                if game.info.cheats_broken.contains(real) { continue; }
                let extra = if n == "Change music" { 2 } else { 0 };
                if let Some(a) = self.step(n, &seq(real), extra, key) { do_cheat(game, n, &a); break; }
            }
            for n in GROUP2 { if let Some(a) = self.step(n, &seq(n), 0, key) { do_cheat(game, n, &a); } }
            for n in GROUP3 { if let Some(a) = self.step(n, &seq(n), 0, key) { do_cheat(game, n, &a); break; } }
        }
        if !game.info.cheats_broken.contains("Level Warp") {
            if let Some(a) = self.step("Level Warp", &seq("Level Warp"), 2, key) { do_cheat(game, "Level Warp", &a); }
        }
    }
}

fn msg(game: &mut Game, patch: &str) { let cp = game.consoleplayer; game.players[cp].message = Some(game.info.by_patch(patch)); }

fn do_cheat(game: &mut Game, name: &str, a: &[u8]) {
    let cp = game.consoleplayer;
    match name {
        "God mode" => {
            game.players[cp].cheats ^= CF_GODMODE;
            if game.players[cp].cheats & CF_GODMODE != 0 {
                let h = game.info.god_mode_health;
                if let Some(m) = game.players[cp].mo { game.mo_mut(m).health = h; }
                game.players[cp].health = h;
                msg(game, "STSTR_DQDON");
            } else { msg(game, "STSTR_DQDOFF"); }
        }
        "Ammo" | "Ammo & Keys" => {
            let (ar, cl) = if name == "Ammo" { (game.info.idfa_armor, game.info.idfa_armor_class) } else { (game.info.idkfa_armor, game.info.idkfa_armor_class) };
            let p = &mut game.players[cp];
            p.armorpoints = ar; p.armortype = cl;
            p.weaponowned = [true; NUMWEAPONS];
            for i in 0..4 { p.ammo[i] = p.maxammo[i]; }
            if name == "Ammo & Keys" { p.cards = [true; 6]; msg(game, "STSTR_KFAADDED"); } else { msg(game, "STSTR_FAADDED"); }
        }
        "NOCLIP" => {
            game.players[cp].cheats ^= CF_NOCLIP;
            if game.players[cp].cheats & CF_NOCLIP != 0 { msg(game, "STSTR_NCON"); } else { msg(game, "STSTR_NCOFF"); }
        }
        "Change music" => {
            let (x, y) = (a[0] as i32 - b'0' as i32, a[1] as i32 - b'0' as i32);
            let ultimate1 = !game.commercial() && game.version == GameVersion::Ultimate;
            let (n, max, base) = if ultimate1 { (9 * (x - 1) + (y - 1), 31, "e1m1") } else { (10 * x + y, 35, "runnin") };
            if n > max { msg(game, "STSTR_NOMUS"); return; }
            let num = crate::sound::music_number(base) + if ultimate1 { n } else { n - 1 };
            if num < 1 { crate::fatal("Bad music number"); }
            msg(game, "STSTR_MUS");
            game.sound.change_music(num, true);
        }
        "Invincibility" | "Berserk" | "Invisibility" | "Radiation Suit" | "Auto-map" | "Lite-Amp Goggles" => {
            let pw = GROUP2.iter().position(|&g| g == name).unwrap();
            if game.players[cp].powers[pw] == 0 { game.give_power(cp, pw); }
            else if pw != PW_STRENGTH { game.players[cp].powers[pw] = 1; }
            else { game.players[cp].powers[pw] = 0; }
            msg(game, "STSTR_BEHOLDX");
        }
        "BEHOLD menu" => msg(game, "STSTR_BEHOLD"),
        "Chainsaw" => {
            game.players[cp].weaponowned[WP_CHAINSAW as usize] = true;
            game.players[cp].powers[PW_INVULNERABILITY] = 1;
            msg(game, "STSTR_CHOPPERS");
        }
        "Player Position" => {
            if let Some(m) = game.players[cp].mo {
                let o = game.mo(m);
                game.players[cp].message = Some(format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", o.angle, o.x as u32, o.y as u32));
            }
        }
        "Level Warp" => {
            let (x, y) = (a[0] as i32 - b'0' as i32, a[1] as i32 - b'0' as i32);
            let (ep, map) = if game.commercial() { (1, x * 10 + y) } else { (x, y) };
            if game.commercial() {
                if !(1..=40).contains(&map) { return; }
            } else {
                let maxep = if game.version == GameVersion::Ultimate { 4 } else { 3 };
                if ep < 1 || ep > maxep || !(1..=9).contains(&map) { return; }
                if game.edition == Edition::Shareware && ep > 1 { return; }
                if game.edition == Edition::Registered && ep > 3 { return; }
            }
            let name = game.map_name(ep, map);
            if game.wad.check(&name).is_none() { crate::fatal(&format!("W_GetNumForName: {} not found!", name)); }
            msg(game, "STSTR_CLEV");
            let sk = game.gameskill;
            game.defered_init_new(sk, ep, map);
        }
        _ => {}
    }
}
