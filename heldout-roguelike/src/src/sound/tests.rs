use super::*;
use crate::info::GameMode;

/// the sfx setting is global
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn lis(x: i32, y: i32, angle: u32) -> Listener {
    Listener { id: 0, x: x << 16, y: y << 16, angle }
}

#[test]
fn distance_rule() {
    let l = lis(0, 0, 0);
    // below 200: full
    assert_eq!(adjust_sound_params(&l, 199 << 16, 0, 1, 64).unwrap().0, 64);
    // 200: n = 1000 → 64
    assert_eq!(adjust_sound_params(&l, 200 << 16, 0, 1, 64).unwrap().0, 64);
    // 700: n = 500 → 32
    assert_eq!(adjust_sound_params(&l, 700 << 16, 0, 1, 64).unwrap().0, 32);
    // n = 16 is the last audible with V 64
    assert_eq!(adjust_sound_params(&l, 1184 << 16, 0, 1, 64).unwrap().0, 1);
    assert!(adjust_sound_params(&l, (1184 << 16) + 1, 0, 1, 64).is_none());
    assert!(adjust_sound_params(&l, 1200 << 16, 0, 1, 64).is_none());
    assert!(adjust_sound_params(&l, 5000 << 16, 0, 1, 64).is_none());
    // map 8: far sounds stay at 15
    assert_eq!(adjust_sound_params(&l, 5000 << 16, 0, 8, 64).unwrap().0, 15);
    assert_eq!(adjust_sound_params(&l, 700 << 16, 0, 8, 64).unwrap().0, 15 + 49 * 500 / 1000);
    // V below 15 on map 8: far louder than near
    assert_eq!(adjust_sound_params(&l, 5000 << 16, 0, 8, 8).unwrap().0, 15);
    assert_eq!(adjust_sound_params(&l, 10 << 16, 0, 8, 8).unwrap().0, 8);
    // V 0: never audible from a distance
    assert!(adjust_sound_params(&l, 10 << 16, 0, 1, 0).is_none());
}

#[test]
fn direction() {
    // facing east; a source to the north (left) gives a direction below 128
    let l = lis(0, 0, 0);
    let (_, sep) = adjust_sound_params(&l, 0, 100 << 16, 1, 64).unwrap();
    assert_eq!(sep, 128 - 95);
    let (_, sep) = adjust_sound_params(&l, 0, -100 << 16, 1, 64).unwrap();
    assert!(sep > 200 && sep <= 224, "{}", sep);
    let (_, sep) = adjust_sound_params(&l, 100 << 16, 0, 1, 64).unwrap();
    // angle 0, not greater than 0: 1 taken off → 0xffffffff → sine of index 8191, slightly negative
    assert_eq!(sep, 128 - (fixed_mul(96 << 16, finesine(8191)) >> 16));
}

fn quiet_system(n: usize) -> SoundSystem {
    let mut s = SoundSystem::new(&Wad::default(), n);
    s.set_sfx_enabled(false);
    s
}

#[test]
fn channels_and_priority() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = quiet_system(2);
    let mut rng = Rng::default();
    // pistol (64) from object 1, then pistol from object 2: both channels
    s.start_sound(None, None, SoundOrigin::Mobj(1), 1, &mut rng);
    s.start_sound(None, None, SoundOrigin::Mobj(2), 1, &mut rng);
    assert_eq!(s.active_channels().len(), 2);
    assert_eq!(rng.rndindex, 2);
    // same source: the old one stops, the new one takes the lowest free channel
    s.start_sound(None, None, SoundOrigin::Mobj(2), 2, &mut rng);
    assert_eq!(s.active_channels(), vec![(0, 1, 64, 128), (1, 2, 64, 128)]);
    // sawidl (priority 118) can't steal from priority 64
    s.start_sound(None, None, SoundOrigin::Mobj(3), 11, &mut rng);
    assert_eq!(rng.rndindex, 4); // the draw happens anyway
    assert_eq!(s.active_channels(), vec![(0, 1, 64, 128), (1, 2, 64, 128)]);
    // a pistol steals the lowest channel with priority number >= 64
    s.start_sound(None, None, SoundOrigin::Mobj(3), 1, &mut rng);
    assert_eq!(s.active_channels()[0], (0, 1, 64, 128));
    // itemup and tink make no draw
    let before = rng.rndindex;
    s.start_ui_sound(SFX_ITEMUP, &mut rng);
    s.start_ui_sound(SFX_TINK, &mut rng);
    assert_eq!(rng.rndindex, before);
    // stopping an origin
    s.stop_sound(SoundOrigin::None);
    assert_eq!(s.active_channels().len(), 1);
}

#[test]
fn chgun_link() {
    let mut s = quiet_system(4);
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut rng = Rng::default();
    s.start_ui_sound(86, &mut rng); // chgun: volume change 0
    assert_eq!(s.active_channels(), vec![(0, 86, 64, 128)]);
    s.stop_all();
    s.set_sfx_volume(0);
    s.start_ui_sound(86, &mut rng); // volume 0 + 0 < 1: nothing happens
    assert!(s.active_channels().is_empty());
    s.start_ui_sound(1, &mut rng); // from nowhere: audible even at 0
    assert_eq!(s.active_channels().len(), 1);
    s.set_sfx_volume(8);
}

#[test]
fn decode_rules() {
    let mk = |c: u32, extra: usize| {
        let mut v = vec![3u8, 0, 0x11, 0x2b];
        v.extend_from_slice(&c.to_le_bytes());
        v.extend(std::iter::repeat(200u8).take(extra));
        v
    };
    assert!(sfx::SfxData::decode(&mk(48, 48)).samples.is_empty());
    assert_eq!(sfx::SfxData::decode(&mk(49, 49)).samples.len(), 17);
    assert!(sfx::SfxData::decode(&mk(60, 59)).samples.is_empty());
    assert_eq!(sfx::SfxData::decode(&mk(60, 70)).samples.len(), 28);
}

#[test]
fn level_music() {
    assert_eq!(music_for_level(GameMode::Retail, 1, 1), "e1m1");
    assert_eq!(music_for_level(GameMode::Retail, 3, 9), "e3m9");
    assert_eq!(music_for_level(GameMode::Retail, 4, 1), "e3m4");
    assert_eq!(music_for_level(GameMode::Retail, 4, 9), "e1m9");
    assert_eq!(music_for_level(GameMode::Commercial, 0 + 1, 1), "runnin");
    assert_eq!(music_for_level(GameMode::Commercial, 1, 32), "ultima");
    assert_eq!(music_for_level(GameMode::Commercial, 1, 33), "read_m");
    assert_eq!(music_for_level(GameMode::Commercial, 1, 35), "dm2int");
    assert_eq!(idmus_track(true, 1, 1), Some(1));
    assert_eq!(idmus_track(true, 4, 5), Some(32));
    assert_eq!(idmus_track(true, 4, 6), None);
    assert_eq!(idmus_track(false, 0, 1), Some(33));
    assert_eq!(idmus_track(false, 3, 6), None);
}

#[test]
fn mus_parse() {
    let mut d = b"MUS\x1a".to_vec();
    d.extend_from_slice(&[0, 0, 16, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
    // play note 60 vol 100 on channel 0 with delay 70; release; end
    d.extend_from_slice(&[0x90, 0x80 | 60, 100, 70, 0x00, 60, 0x60]);
    let s = music::parse_song(&d).unwrap();
    assert_eq!(s.events.len(), 4);
    assert_eq!(s.events[1].1, music::Ev::NoteOn { ch: 0, key: 60, vel: Some(100) });
    assert!((s.events[2].0 - 0.5).abs() < 1e-9);
    // type 5 is invalid
    let mut bad = d.clone();
    bad[16] = 0x50;
    assert!(music::parse_song(&bad).is_none());
    // missing end
    assert!(music::parse_song(&d[..d.len() - 1]).is_none());
}

/// Writes single notes of a few instruments to /tmp/sndchk/notes.wav (run with --ignored).
#[test]
#[ignore]
fn opl_notes() {
    let mut wad = Wad::default();
    wad.add_file("/home/doombuild29/spec/iwads/freedoom2.wad").unwrap();
    let mut o = opl::Opl::new(wad.lump_by_name("GENMIDI"));
    o.set_music_volume(127);
    let mut w = wav::WavWriter::create("/tmp/sndchk/notes.wav", 44100).unwrap();
    for (prog, key) in [(0u8, 60u8), (0, 69), (30, 57), (33, 45), (80, 72)] {
        o.event(music::Ev::Program { ch: 0, p: prog });
        o.event(music::Ev::NoteOn { ch: 0, key, vel: Some(127) });
        let mut acc = vec![0i32; 44100 * 2];
        o.render(&mut acc, 44100, 1.0);
        o.event(music::Ev::NoteOff { ch: 0, key });
        let mut acc2 = vec![0i32; 22050 * 2];
        o.render(&mut acc2, 44100, 1.0);
        acc.extend(acc2);
        let out: Vec<i16> = acc.iter().map(|&a| a.clamp(-32768, 32767) as i16).collect();
        w.write(&out);
    }
    for key in [36u8, 38, 42, 49] {
        o.event(music::Ev::NoteOn { ch: 9, key, vel: Some(127) });
        let mut acc = vec![0i32; 22050 * 2];
        o.render(&mut acc, 44100, 1.0);
        let out: Vec<i16> = acc.iter().map(|&a| a.clamp(-32768, 32767) as i16).collect();
        w.write(&out);
    }
    w.finish().unwrap();
}

/// Parses every music lump of both IWADs (run with --ignored --nocapture).
#[test]
#[ignore]
fn all_music_parses() {
    for f in ["freedoom1.wad", "freedoom2.wad"] {
        let mut wad = Wad::default();
        wad.add_file(&format!("/home/doombuild29/spec/iwads/{}", f)).unwrap();
        for i in 0..wad.lumps.len() {
            let n = wad.lump_name(i);
            if !n.starts_with("D_") {
                continue;
            }
            let s = music::parse_song(wad.lump(i)).expect(&n);
            let notes = s.events.iter().filter(|e| matches!(e.1, music::Ev::NoteOn { .. })).count();
            let chans: std::collections::BTreeSet<u8> = s
                .events
                .iter()
                .filter_map(|e| if let music::Ev::NoteOn { ch, .. } = e.1 { Some(ch) } else { None })
                .collect();
            println!("{} {} bytes: {:.1}s, {} notes, channels {:?}", n, wad.lump(i).len(), s.events.last().unwrap().0, notes, chans);
        }
    }
}

#[test]
fn world_sources() {
    use crate::info::{Info, Version};
    use crate::play::world::Mobj;
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut w = World::new(Info::new(), GameMode::Retail, Version::V19);
    w.gamemap = 1;
    let mut me = Mobj::default();
    me.x = 0;
    me.y = 0;
    me.angle = ANG90; // facing north
    let mut far = Mobj::default();
    far.x = 700 << 16; // east: to the right
    let mut gone = Mobj::default();
    gone.x = 5000 << 16;
    w.mobjs = vec![me, far, gone];
    w.players[0].mo = Some(0);
    let mut s = quiet_system(8);
    w.sounds.push(SoundEvent::Start(SoundOrigin::Mobj(0), 1)); // the listener itself: full, center
    w.sounds.push(SoundEvent::Start(SoundOrigin::Mobj(1), 2)); // half volume, right
    w.sounds.push(SoundEvent::Start(SoundOrigin::Mobj(2), 3)); // inaudible: no draw
    w.sounds.push(SoundEvent::Start(SoundOrigin::Button(15), 5)); // at (0,0): centered
    s.process_world_events(&mut w);
    assert!(w.sounds.is_empty());
    assert_eq!(w.rng.rndindex, 3);
    let a = s.active_channels();
    assert_eq!(a.len(), 3);
    assert_eq!(a[0], (0, 1, 64, 128));
    assert_eq!((a[1].1, a[1].2), (2, 32));
    assert!(a[1].3 > 200);
    assert_eq!(a[2], (2, 5, 64, 128));
    // the far object moves away: its sound stops at the update
    w.mobjs[1].x = 1300 << 16;
    s.update(&w, Some(0));
    // (sfx disabled: channels stay taken until stopped)
    let a = s.active_channels();
    assert_eq!(a.len(), 2);
    // button at the listener's position: not centered at the update (angle 0 - 1)
    assert_ne!(a[1].3, 128);
    // removed object's sound stops
    w.mobjs[0].removed = true;
    s.update(&w, Some(0));
    assert_eq!(s.active_channels().len(), 1);
}
