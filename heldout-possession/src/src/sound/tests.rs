use super::*;
use crate::defs::*;
use crate::game::{GameMission, GameMode, GameOptions, GameVersion, Mobj};

fn iwad(n: &str) -> Wad {
    let mut w = Wad::default();
    let home = std::env::var("HOME").unwrap();
    assert!(w.add_file(&format!("{home}/spec/iwads/{n}")));
    w
}

fn world(map: i32) -> World {
    let opts = GameOptions {
        mode: GameMode::Retail,
        mission: GameMission::Doom,
        version: GameVersion::Ultimate,
        skill: 2,
        episode: 1,
        map,
        netgame: false,
        deathmatch: 0,
        nomonsters: false,
        respawnparm: false,
        fastparm: false,
        respawnmonsters: false,
        consoleplayer: 0,
        displayplayer: 0,
        timelimit: 0,
    };
    let mut w = World::new(Info::load(), opts);
    w.mobjs.push(Mobj::default()); // listener at 0,0 angle 0 (east)
    w.players[0].mo = Some(0);
    w
}

fn add_mobj(w: &mut World, x: i32, y: i32) -> usize {
    let mut m = Mobj::default();
    m.x = x * FRACUNIT;
    m.y = y * FRACUNIT;
    w.mobjs.push(m);
    w.mobjs.len() - 1
}

fn rms(s: &[i16]) -> f64 {
    (s.iter().map(|&x| (x as f64) * (x as f64)).sum::<f64>() / s.len().max(1) as f64).sqrt()
}

#[test]
fn decode_lumps() {
    let wad = iwad("freedoom1.wad");
    let d = decode_sfx(wad.lump_by_name("DSPISTOL"));
    let raw = wad.lump_by_name("DSPISTOL");
    let c = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]) as usize;
    assert_eq!(d.samples.as_ref().unwrap().len(), c - 32);
    // invalid lumps
    let mut bad = vec![3, 0, 0x11, 0x2b, 48, 0, 0, 0];
    bad.extend(vec![128u8; 48]);
    assert!(decode_sfx(&bad).samples.is_none());
    bad[4] = 49;
    assert!(decode_sfx(&bad).samples.is_none()); // c > len - 8
    bad.push(128);
    assert_eq!(decode_sfx(&bad).samples.unwrap().len(), 17);
    bad[0] = 2;
    assert!(decode_sfx(&bad).samples.is_none());
}

#[test]
fn distance_direction_and_draws() {
    let wad = iwad("freedoom1.wad");
    let mut w = world(1);
    let mut s = SoundSystem::new(&wad, &w.info, 8);
    let near = add_mobj(&mut w, 100, 0);
    let mid = add_mobj(&mut w, 1000, 0);
    let far = add_mobj(&mut w, 1190, 0);
    let north = add_mobj(&mut w, 0, 500);
    let r0 = w.rng.rndindex;
    w.start_sound(Some(near), SFX_PISTOL);
    w.start_sound(Some(mid), SFX_PISTOL);
    w.start_sound(Some(far), SFX_PISTOL); // n = 10 -> volume 0, inaudible, no draw
    w.start_sound(Some(north), SFX_PISTOL);
    w.start_sound(None, SFX_ITEMUP); // no draw
    w.start_sound(Some(0), SFX_OOF); // from the listener: full, centered
    s.handle_events(&mut w);
    assert_eq!(w.rng.rndindex - r0, 4);
    let p = s.channel_params();
    assert_eq!(p[0], Some((64, 129))); // straight ahead: the off-by-one angle gives 129
    assert_eq!(p[1], Some((12, 129)));
    assert_eq!(p[2], Some((44, 33)));
    assert_eq!(p[3], Some((64, 128)));
    assert_eq!(p[4], Some((64, 128)));
    assert_eq!(p[5], None);
    // map 8: far sounds stay at 15
    let mut w8 = world(8);
    let far8 = add_mobj(&mut w8, 5000, 0);
    w8.start_sound(Some(far8), SFX_PISTOL);
    s.stop_all();
    s.handle_events(&mut w8);
    assert_eq!(s.channel_params()[0], Some((15, 129)));
    // update: move the listener away from `near` -> stops; volume of mid recomputed
    s.stop_all();
    w.start_sound(Some(near), SFX_PISTOL);
    w.start_sound(Some(mid), SFX_PISTOL);
    s.handle_events(&mut w);
    w.mobjs[0].x = -1500 * FRACUNIT;
    s.update(&w);
    assert_eq!(s.channel_sfx(), vec![None; 8]);
}

#[test]
fn channels_and_priority() {
    let wad = iwad("freedoom1.wad");
    let mut w = world(1);
    let mut s = SoundSystem::new(&wad, &w.info, 3);
    let a = add_mobj(&mut w, 10, 0);
    let b = add_mobj(&mut w, 20, 0);
    let c = add_mobj(&mut w, 30, 0);
    let d = add_mobj(&mut w, 40, 0);
    // same source replaces
    w.start_sound(Some(a), SFX_PISTOL);
    w.start_sound(Some(a), SFX_SHOTGN);
    s.handle_events(&mut w);
    assert_eq!(s.channel_sfx(), vec![Some(SFX_SHOTGN), None, None]);
    // nowhere sounds share one source
    w.start_sound(None, SFX_PISTOL);
    w.start_sound(None, SFX_SWTCHN);
    s.handle_events(&mut w);
    assert_eq!(s.channel_sfx(), vec![Some(SFX_SHOTGN), Some(SFX_SWTCHN), None]);
    w.start_sound(Some(b), SFX_PISTOL);
    s.handle_events(&mut w);
    // full: lowest channel whose priority number >= new one's
    let prios: Vec<i32> = w.info.sfx.iter().map(|s| s.priority).collect();
    let pr = |x: usize| prios[x];
    assert!(pr(SFX_SWTCHN) >= pr(SFX_PISTOL));
    // pistol (64) can replace shotgun (64) on channel 0
    w.start_sound(Some(c), SFX_PISTOL);
    s.handle_events(&mut w);
    assert_eq!(s.channel_sfx(), vec![Some(SFX_PISTOL), Some(SFX_SWTCHN), Some(SFX_PISTOL)]);
    // a more important number can't be replaced by a less important sound
    let low = (1..w.info.sfx.len()).max_by_key(|&i| w.info.sfx[i].priority).unwrap();
    let before = s.channel_sfx();
    let r = w.rng.rndindex;
    w.start_sound(Some(d), low);
    s.handle_events(&mut w);
    if pr(low) > pr(SFX_SWTCHN).max(pr(SFX_PISTOL)) {
        assert_eq!(s.channel_sfx(), before);
    }
    assert_eq!(w.rng.rndindex, r + 1); // the draw happens anyway
    // stop by origin
    w.stop_sound(SoundOrigin::Mobj(b));
    s.handle_events(&mut w);
    assert_eq!(s.channel_sfx()[2], None);
}

#[test]
fn sfx_and_music_wav() {
    let wad = iwad("freedoom1.wad");
    let mut w = world(1);
    let mut s = SoundSystem::new(&wad, &w.info, 8);
    s.music_enabled = false;
    let left = add_mobj(&mut w, 0, 300);
    let right = add_mobj(&mut w, 0, -300);
    let far = add_mobj(&mut w, 900, 0);
    let mut out = Vec::new();
    let mut buf = vec![0i16; 630];
    let plan: [(usize, Option<usize>, usize); 5] =
        [(0, None, SFX_PISTOL), (20, Some(left), SFX_SHOTGN), (50, Some(right), SFX_POPAIN), (80, Some(far), SFX_BAREXP), (110, Some(0), SFX_OOF)];
    for frame in 0..140 {
        for &(t, o, sfx) in &plan {
            if t == frame {
                w.start_sound(o, sfx);
            }
        }
        s.handle_events(&mut w);
        s.update(&w);
        s.mix(&mut buf);
        out.extend_from_slice(&buf);
    }
    let dir = std::env::temp_dir();
    wav::write_wav(dir.join("doom_sfx_test.wav").to_str().unwrap(), &out).unwrap();
    // left source louder on the left
    let lseg: Vec<i16> = out[20 * 630..45 * 630].to_vec();
    let (l, r): (Vec<i16>, Vec<i16>) = (lseg.iter().step_by(2).copied().collect(), lseg.iter().skip(1).step_by(2).copied().collect());
    assert!(rms(&l) > 2.0 * rms(&r), "{} {}", rms(&l), rms(&r));
    assert!(rms(&out) > 100.0);

    // music
    for (iw, name) in [("freedoom1.wad", "e1m1"), ("freedoom2.wad", "runnin")] {
        let wad = iwad(iw);
        let mut s = SoundSystem::new(&wad, &w.info, 8);
        s.start_music(name, true);
        let mut m = vec![0i16; 2 * 11025 * 30];
        s.mix(&mut m);
        let path = dir.join(format!("doom_music_{name}.wav"));
        wav::write_wav(path.to_str().unwrap(), &m).unwrap();
        let r = rms(&m);
        eprintln!("{name}: rms {r}");
        assert!(r > 300.0, "{name} too quiet: {r}");
        assert!(s.music_playing());
    }
}

#[test]
fn mus_parse() {
    // header + score: play note 60 vol 100 on ch0, wait 140, release, end
    let mut d = b"MUS\x1a".to_vec();
    d.extend_from_slice(&[0, 0, 16, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
    d.extend_from_slice(&[0x90, 0x80 | 60, 100, 0x81, 0x0c, 0x00, 60, 0x60]);
    let sc = music::parse_mus(&d).unwrap();
    assert_eq!(sc.events[1].1, music::MEv::NoteOn { ch: 0, note: 60, vol: Some(100), midi_ch: 0 });
    assert_eq!(sc.events[2], (1.0, music::MEv::NoteOff { ch: 0, note: 60 }));
    assert_eq!(sc.end, 1.0);
    let mut bad = d.clone();
    bad[16 + 5] = 0x50; // type 5
    assert!(music::parse_mus(&bad).is_none());
    let trunc = &d[..d.len() - 1];
    assert!(music::parse_mus(trunc).is_none());
}

#[test]
fn music_loop_pause() {
    let wad = iwad("freedoom1.wad");
    let mut d = b"MUS\x1a".to_vec();
    d.extend_from_slice(&[0, 0, 16, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
    d.extend_from_slice(&[0x90, 0x80 | 60, 100, 0x81, 0x0c, 0x00, 60, 0x60]);
    let gm = wad.lump_by_name("GENMIDI");
    let mut p = music::MusicPlayer::new(Some(gm), OUTPUT_RATE);
    p.start(music::parse_mus(&d), false);
    let e: f64 = (0..11025).map(|_| p.next_sample().abs()).sum();
    assert!(e > 10.0);
    for _ in 0..11025 {
        p.next_sample();
    }
    assert!(!p.is_playing());
    p.start(music::parse_mus(&d), true);
    p.pause();
    for _ in 0..30000 {
        p.next_sample();
    }
    assert!(p.is_playing());
    p.resume();
    let e: f64 = (0..22050).map(|_| p.next_sample().abs()).sum();
    assert!(e > 10.0 && p.is_playing());
}
