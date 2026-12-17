//! Test helper: draws UI screens of the Freedoom files into PNGs under /tmp/uidump (needs `convert`).
use super::*;
use crate::game::*;
use crate::info::Info;
use crate::ui::renderapi::StubRenderer;
use crate::wad::Wad;

fn opts(mode: GameMode) -> GameOptions {
    GameOptions {
        mode,
        mission: if mode == GameMode::Commercial { GameMission::Doom2 } else { GameMission::Doom },
        version: if mode == GameMode::Commercial { GameVersion::V1_9 } else { GameVersion::Ultimate },
        skill: 2,
        episode: 1,
        map: 1,
        netgame: false,
        deathmatch: 0,
        nomonsters: false,
        respawnparm: false,
        fastparm: false,
        respawnmonsters: false,
        consoleplayer: 0,
        displayplayer: 0,
        timelimit: 0,
    }
}

fn save(v: &Video, name: &str) {
    let rgb = v.palette_rgb(0);
    let mut out = b"P6\n320 200\n255\n".to_vec();
    for &p in &v.screens[0] {
        out.extend_from_slice(&rgb[p as usize * 3..p as usize * 3 + 3]);
    }
    std::fs::create_dir_all("/tmp/uidump").unwrap();
    let ppm = format!("/tmp/uidump/{name}.ppm");
    std::fs::write(&ppm, out).unwrap();
    std::process::Command::new("convert").args([&ppm, "-scale", "200%", &format!("/tmp/uidump/{name}.png")]).status().unwrap();
    std::fs::remove_file(ppm).ok();
}

struct T {
    wad: Wad,
    w: World,
    v: Video,
    r: StubRenderer,
    ui: Ui,
    s: Settings,
}

impl T {
    fn new(doom2: bool, map: &str) -> T {
        let mut wad = Wad::default();
        let home = std::env::var("HOME").unwrap();
        assert!(wad.add_file(&format!("{home}/spec/iwads/{}", if doom2 { "freedoom2.wad" } else { "freedoom1.wad" })));
        let mode = if doom2 { GameMode::Commercial } else { GameMode::Retail };
        let mut w = World::new(Info::load(), opts(mode));
        let assets = crate::assets::Assets::load(&wad);
        w.level = crate::level::load_level(&wad, &assets, map);
        w.playeringame[0] = true;
        let st = w.level.things.iter().find(|t| t.typ == 1).cloned().unwrap();
        w.mobjs.push(Mobj { x: (st.x as i32) << 16, y: (st.y as i32) << 16, angle: ((st.angle as u32) / 45) << 29, health: 100, ..Default::default() });
        // a monster as host / thing for the map
        w.mobjs.push(Mobj { x: ((st.x as i32) + 200) << 16, y: (st.y as i32) << 16, angle: 0x3000_0000, health: 37, ..Default::default() });
        let sec = w.level.point_in_sector(w.mobjs[0].x, w.mobjs[0].y);
        w.level.sectors[sec].thinglist = Some(0);
        w.mobjs[0].snext = Some(1);
        let p = &mut w.players[0];
        p.mo = Some(0);
        p.health = 100;
        p.armorpoints = 0;
        p.readyweapon = WP_PISTOL;
        p.weaponowned[WP_FIST] = true;
        p.weaponowned[WP_PISTOL] = true;
        p.ammo = [50, 0, 0, 0];
        p.maxammo = [200, 50, 300, 50];
        let playpal = wad.lump_by_name("PLAYPAL").to_vec();
        let colormap = wad.lump_by_name("COLORMAP").to_vec();
        let v = Video::new(playpal, colormap);
        let r = StubRenderer { win: Default::default(), wad: wad.clone(), commercial: doom2 };
        T { wad, w, v, r, ui: Ui::new(0), s: Settings::default() }
    }
    fn ctx<'a>(wad: &'a Wad, s: &'a mut Settings, phase: Phase, tic: i32) -> UiCtx<'a> {
        UiCtx { wad, settings: s, phase, gametic: tic, time: tic, paused: false, usergame: true, demoplayback: false, singledemo: false, devparm: false, save_dir: Path::new("/tmp/uidump"), page: None }
    }
    fn draw(&mut self, phase: Phase, tic: i32) {
        let mut c = Self::ctx(&self.wad, &mut self.s, phase, tic);
        self.ui.drawer(&mut self.w, &mut c, &mut self.r, &mut self.v);
    }
    fn key(&mut self, phase: Phase, k: i32) {
        let mut c = Self::ctx(&self.wad, &mut self.s, phase, 5);
        let ev = Event::KeyDown(k);
        if !self.ui.menu_responder(&mut self.w, &mut c, &ev) && phase == Phase::Level {
            if !self.ui.chat_responder(&mut self.w, &mut c, &ev) {
                self.ui.automap_responder(&mut self.w, &mut c, &ev);
            }
        }
        let ev = Event::KeyUp(k);
        self.ui.automap_responder(&mut self.w, &mut c, &ev);
    }
    fn tick(&mut self) {
        let mut c = Self::ctx(&self.wad, &mut self.s, Phase::Level, 5);
        self.ui.level_ticker(&mut self.w, &mut c);
        self.ui.menu_ticker();
    }
}

use crate::event::*;

#[test]
fn dump_level_and_menus() {
    let mut t = T::new(false, "E1M1");
    t.ui.player_spawned(&mut t.w);
    t.ui.level_started(&t.w);
    t.w.players[0].message = Some("Picked up a clip.".into());
    for _ in 0..3 {
        t.tick();
    }
    t.draw(Phase::Level, 5);
    save(&t.v, "level");
    // possession: host health and seconds
    t.w.players[0].host = Some(1);
    t.w.players[0].possess_time = 350;
    t.w.players[0].cards = [true, false, true, false, true, false];
    t.w.players[0].weaponowned[WP_SHOTGUN] = true;
    t.w.players[0].bonuscount = 6;
    t.tick();
    t.draw(Phase::Level, 6);
    save(&t.v, "level_possess");
    t.key(Phase::Level, KEY_ESCAPE);
    t.draw(Phase::Level, 7);
    save(&t.v, "menu_main");
    for k in [KEY_DOWNARROW, KEY_ENTER] {
        t.key(Phase::Level, k);
    }
    t.draw(Phase::Level, 8);
    save(&t.v, "menu_options");
    for k in [KEY_UPARROW, KEY_ENTER] {
        t.key(Phase::Level, k);
    }
    t.draw(Phase::Level, 9);
    save(&t.v, "menu_sound");
    t.key(Phase::Level, KEY_ESCAPE);
    t.key(Phase::Level, KEY_F2);
    t.key(Phase::Level, KEY_ENTER);
    for c in b"hello" {
        t.key(Phase::Level, *c as i32);
    }
    t.draw(Phase::Level, 10);
    save(&t.v, "menu_save");
    t.key(Phase::Level, KEY_ESCAPE);
    t.key(Phase::Level, KEY_ESCAPE);
    t.key(Phase::Level, KEY_F10);
    t.draw(Phase::Level, 11);
    save(&t.v, "menu_quit");
    t.key(Phase::Level, b'n' as i32);
    t.key(Phase::Level, KEY_ESCAPE);
    t.key(Phase::Level, KEY_ENTER); // episode
    t.draw(Phase::Level, 12);
    save(&t.v, "menu_episode");
    t.key(Phase::Level, KEY_ENTER); // skill
    t.draw(Phase::Level, 12);
    save(&t.v, "menu_skill");
    t.key(Phase::Level, KEY_ESCAPE);
    t.key(Phase::Level, KEY_F1);
    t.draw(Phase::Level, 13);
    save(&t.v, "menu_help");
    t.key(Phase::Level, KEY_ESCAPE);
    // automap
    t.key(Phase::Level, KEY_TAB);
    for k in [b'g', b'm', b'i', b'd', b'd', b't', b'i', b'd', b'd', b't'] {
        t.key(Phase::Level, k as i32);
    }
    t.tick();
    t.draw(Phase::Level, 14);
    save(&t.v, "automap");
    t.key(Phase::Level, b'0' as i32);
    t.tick();
    t.draw(Phase::Level, 15);
    save(&t.v, "automap_overview");
    t.key(Phase::Level, KEY_TAB);
    t.s.screenblocks = 5;
    t.s.detaillevel = 1;
    t.ui.set_view_size_needed();
    t.w.players[0].message = Some("A long message that will be shown over the border of the view".into());
    t.tick();
    t.draw(Phase::Level, 16);
    save(&t.v, "level_small");
}

fn wb(e: i32, last: i32, next: i32) -> IntermissionStart {
    let mut s = IntermissionStart { episode: e, last_map: last, next_map: next, maxkills: 20, maxitems: 10, maxsecret: 3, partime: 90 * 35, ..Default::default() };
    s.players[0] = WbPlayer { in_game: true, kills: 15, items: 9, secrets: 1, time: 125 * 35, frags: [0; 4] };
    s
}

#[test]
fn dump_intermission_finale() {
    let mut t = T::new(false, "E1M1");
    for (e, name) in [(1, "wi_e1"), (2, "wi_e2"), (3, "wi_e3"), (4, "wi_e4")] {
        t.ui.start_intermission(&mut t.w, &wb(e, 3, 4));
        for _ in 0..300 {
            let mut c = T::ctx(&t.wad, &mut t.s, Phase::Intermission, 5);
            t.ui.intermission_ticker(&mut t.w, &mut c);
        }
        t.draw(Phase::Intermission, 1);
        save(&t.v, &format!("{name}_stats"));
        for i in 0..4 {
            t.w.players[0].cmd.buttons = if i % 2 == 0 { BT_ATTACK } else { 0 };
            let mut c = T::ctx(&t.wad, &mut t.s, Phase::Intermission, 5);
            t.ui.intermission_ticker(&mut t.w, &mut c);
        }
        t.w.players[0].cmd.buttons = 0;
        for _ in 0..30 {
            let mut c = T::ctx(&t.wad, &mut t.s, Phase::Intermission, 5);
            t.ui.intermission_ticker(&mut t.w, &mut c);
        }
        t.draw(Phase::Intermission, 1);
        save(&t.v, &format!("{name}_map"));
    }
    // coop and deathmatch
    t.w.opts.netgame = true;
    t.w.playeringame = [true, true, true, false];
    let mut s = wb(1, 2, 3);
    s.players[1] = WbPlayer { in_game: true, kills: 3, items: 1, secrets: 2, time: 0, frags: [2, 0, 1, 0] };
    s.players[2] = WbPlayer { in_game: true, kills: 2, items: 0, secrets: 0, time: 0, frags: [0, 3, -1, 0] };
    t.ui.start_intermission(&mut t.w, &s);
    for _ in 0..400 {
        let mut c = T::ctx(&t.wad, &mut t.s, Phase::Intermission, 5);
        t.ui.intermission_ticker(&mut t.w, &mut c);
    }
    t.draw(Phase::Intermission, 1);
    save(&t.v, "wi_coop");
    t.w.opts.deathmatch = 1;
    t.ui.start_intermission(&mut t.w, &s);
    for _ in 0..200 {
        let mut c = T::ctx(&t.wad, &mut t.s, Phase::Intermission, 5);
        t.ui.intermission_ticker(&mut t.w, &mut c);
    }
    t.draw(Phase::Intermission, 1);
    save(&t.v, "wi_dm");
    t.w.opts.netgame = false;
    t.w.opts.deathmatch = 0;
    t.w.playeringame = [true, false, false, false];
    // finale
    for (e, n, name) in [(1, 200, "fin_text"), (3, 1200, "fin_bunny"), (1, 0, "fin_e1end")] {
        t.ui.start_finale(&mut t.w, FinaleStart { episode: e, map: 8 });
        if name != "fin_text" {
            t.ui.fin.stage = 1;
        }
        for _ in 0..n {
            let mut c = T::ctx(&t.wad, &mut t.s, Phase::Finale, 5);
            t.ui.finale_ticker(&mut t.w, &mut c);
        }
        t.draw(Phase::Finale, 1);
        save(&t.v, name);
    }
}

#[test]
fn dump_doom2() {
    let mut t = T::new(true, "MAP01");
    t.ui.player_spawned(&mut t.w);
    t.ui.level_started(&t.w);
    t.tick();
    t.key(Phase::Level, KEY_ESCAPE);
    t.draw(Phase::Level, 5);
    save(&t.v, "d2_menu");
    t.key(Phase::Level, KEY_ESCAPE);
    t.ui.start_intermission(&mut t.w, &wb(1, 5, 6));
    for _ in 0..30 {
        let mut c = T::ctx(&t.wad, &mut t.s, Phase::Intermission, 5);
        t.ui.intermission_ticker(&mut t.w, &mut c);
    }
    t.draw(Phase::Intermission, 1);
    save(&t.v, "d2_wi");
    t.ui.start_finale(&mut t.w, FinaleStart { episode: 1, map: 30 });
    for _ in 0..60 {
        let mut c = T::ctx(&t.wad, &mut t.s, Phase::Finale, 5);
        t.ui.finale_ticker(&mut t.w, &mut c);
    }
    t.draw(Phase::Finale, 1);
    save(&t.v, "d2_text");
    t.w.players[0].cmd.buttons = 1;
    for i in 0..300 {
        let mut c = T::ctx(&t.wad, &mut t.s, Phase::Finale, 5);
        t.ui.finale_ticker(&mut t.w, &mut c);
        t.w.players[0].cmd.buttons = 0;
        if i == 250 {
            t.ui.finale_responder(&mut t.w, &mut c, &Event::KeyDown(32));
        }
    }
    t.draw(Phase::Finale, 1);
    save(&t.v, "d2_cast");
}
