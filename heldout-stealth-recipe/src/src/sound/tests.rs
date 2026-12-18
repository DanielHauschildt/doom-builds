use super::*;
use crate::tables::{SFX_PISTOL, SFX_SAWIDL};

const U: Fixed = FRACUNIT;

fn lis() -> Listener { Listener { x: 0, y: 0, angle: 0, origin: Some(mobj_origin(1)) } }
fn snd(channels: i32) -> Sound { let mut s = Sound::new(); s.set_channels(channels); s.manual_time = Some(0.0); s }
fn used(s: &Sound) -> Vec<(i32, Option<OriginId>)> { s.channels.iter().map(|c| (c.sfx, if c.sfx != 0 { c.origin } else { None })).collect() }

#[test]
fn distance_attenuation() {
    let s = snd(8);
    let l = lis();
    assert_eq!(s.adjust(&l, 100 * U, 0).unwrap().0, 64);
    assert_eq!(s.adjust(&l, 199 * U, 0).unwrap().0, 64);
    // n = 1200 - 600 = 600 -> 64*600/1000 = 38
    assert_eq!(s.adjust(&l, 600 * U, 0).unwrap().0, 38);
    // n rounded down before multiplying: 1200 - 600.5 = 599.5 -> 599
    assert_eq!(s.adjust(&l, 600 * U + U / 2, 0).unwrap().0, 64 * 599 / 1000);
    // n = 16 is the last audible at V=64
    assert_eq!(s.adjust(&l, 1184 * U, 0).unwrap().0, 1);
    assert!(s.adjust(&l, 1185 * U, 0).is_none());
    assert!(s.adjust(&l, 1300 * U, 0).is_none());
    // approximate distance: (300,400) -> 400+300-150 = 550 -> n=650
    assert_eq!(s.adjust(&l, 300 * U, 400 * U).unwrap().0, 64 * 650 / 1000);
}

#[test]
fn map8_rule() {
    let mut s = snd(8);
    s.set_gamemap(8);
    let l = lis();
    assert_eq!(s.adjust(&l, 5000 * U, 0).unwrap().0, 15);
    assert_eq!(s.adjust(&l, 700 * U, 0).unwrap().0, 15 + 49 * 500 / 1000);
    s.set_sfx_volume(1); // V = 8: far sounds louder than near ones
    assert_eq!(s.adjust(&l, 100 * U, 0).unwrap().0, 8);
    assert_eq!(s.adjust(&l, 5000 * U, 0).unwrap().0, 15);
}

#[test]
fn separation() {
    let s = snd(8);
    let l = lis();
    // straight ahead: angle 0 is not greater than 0 -> 0xffffffff -> slightly left of center... sine index 8191
    let ahead = s.adjust(&l, 500 * U, 0).unwrap().1;
    assert_eq!(ahead, 128 - (fixed_mul(96 * U, finesine(8191)) >> 16));
    assert_eq!(ahead, 129);
    // north is to the left when facing east: low numbers
    let left = s.adjust(&l, 0, 500 * U).unwrap().1;
    assert!(left == 32 || left == 33, "{}", left);
    let right = s.adjust(&l, 0, -500 * U).unwrap().1;
    assert!(right >= 223 && right <= 224, "{}", right);
    // facing north, a source in the north is centered
    let l2 = Listener { angle: ANG90, ..l };
    let c = s.adjust(&l2, 0, 500 * U).unwrap().1;
    assert!((127..=129).contains(&c));
}

#[test]
fn draws_and_audibility() {
    let mut s = snd(8);
    let mut r = Random::default();
    let l = lis();
    s.start(&mut r, None, SFX_PISTOL, Some(&l));
    assert_eq!(r.rnd, 1);
    s.start(&mut r, None, SFX_ITEMUP, Some(&l));
    s.start(&mut r, None, SFX_TINK, Some(&l));
    assert_eq!(r.rnd, 1);
    // inaudible: nothing happens, the older sound of that source plays on
    s.start(&mut r, Some((mobj_origin(5), 100 * U, 0)), SFX_PISTOL, Some(&l));
    assert_eq!(r.rnd, 2);
    s.start(&mut r, Some((mobj_origin(5), 2000 * U, 0)), SFX_PISTOL, Some(&l));
    assert_eq!(r.rnd, 2);
    assert!(used(&s).contains(&(SFX_PISTOL, Some(mobj_origin(5)))));
    // the listener's own sound is always audible, also at volume 0
    s.set_sfx_volume(0);
    s.start(&mut r, Some((mobj_origin(1), 9000 * U, 0)), SFX_PISTOL, Some(&l));
    assert_eq!(r.rnd, 3);
    // positional at volume 0: not audible
    s.start(&mut r, Some((mobj_origin(6), 10 * U, 0)), SFX_PISTOL, Some(&l));
    assert_eq!(r.rnd, 3);
    // chgun (link, volume change 0) at volume 0: < 1, nothing happens
    s.start(&mut r, None, crate::tables::SFX_CHGUN, Some(&l));
    assert_eq!(r.rnd, 3);
    // saw sounds draw too
    s.set_sfx_volume(8);
    s.start(&mut r, None, SFX_SAWIDL, Some(&l));
    assert_eq!(r.rnd, 4);
}

#[test]
fn same_source_replaces() {
    let mut s = snd(8);
    let mut r = Random::default();
    let l = lis();
    s.start(&mut r, None, SFX_PISTOL, Some(&l));
    s.start(&mut r, None, SFX_TINK, Some(&l)); // nowhere cuts off nowhere
    assert_eq!(used(&s).iter().filter(|c| c.0 != 0).count(), 1);
    assert_eq!(s.channels[0].sfx, SFX_TINK);
    let o = Some((mobj_origin(9), 50 * U, 0));
    s.start(&mut r, o, SFX_PISTOL, Some(&l));
    s.start(&mut r, o, SFX_SAWIDL, Some(&l));
    let u = used(&s);
    assert_eq!(u.iter().filter(|c| c.1 == Some(mobj_origin(9))).count(), 1);
    // the freed lowest channel (1) is reused
    assert_eq!(s.channels[1].sfx, SFX_SAWIDL);
    // stop() by origin
    s.stop(mobj_origin(9));
    assert_eq!(s.channels[1].sfx, 0);
}

#[test]
fn priority_and_stealing() {
    let pri = |n: i32| SFX[n as usize].priority;
    // a less important sound (higher number) than the pistol, and a more important one
    let low = (1..109).find(|&n| pri(n) > pri(SFX_PISTOL) && SFX[n as usize].link < 0).unwrap();
    let high = (1..109).find(|&n| pri(n) < pri(SFX_PISTOL) && SFX[n as usize].link < 0).unwrap();
    let mut s = snd(3);
    let mut r = Random::default();
    let l = lis();
    let at = |k: u32| Some((mobj_origin(100 + k), 10 * U, 0));
    s.start(&mut r, at(0), high, Some(&l));
    s.start(&mut r, at(1), low, Some(&l));
    s.start(&mut r, at(2), SFX_PISTOL, Some(&l));
    // full: a pistol takes the lowest channel with a priority number >= 64: channel 1 (low) or 2 (pistol)
    s.start(&mut r, at(3), SFX_PISTOL, Some(&l));
    let expect1 = if pri(high) >= pri(SFX_PISTOL) { 0 } else { 1 };
    assert_eq!(s.channels[expect1].origin, Some(mobj_origin(103)));
    assert_eq!(s.channels[expect1].sfx, SFX_PISTOL);
    // a low-priority sound can't steal from the pistols or the important one -> dropped, but the draw happened
    let before = r.rnd;
    let snapshot = used(&s);
    s.start(&mut r, at(4), low, Some(&l));
    assert_eq!(r.rnd, before + 1);
    if snapshot.iter().all(|c| pri(c.0) < pri(low)) { assert_eq!(used(&s), snapshot); }
    // channels free when their sound ends (at the next update)
    s.manual_time = Some(100.0);
    s.update(Some(&l), &|_| None);
    assert!(s.channels.iter().all(|c| c.sfx == 0) || !s.initialized);
}

#[test]
fn update_stops_far_sounds() {
    let mut s = snd(8);
    let mut r = Random::default();
    let l = lis();
    s.start(&mut r, Some((mobj_origin(7), 100 * U, 0)), SFX_PISTOL, Some(&l));
    s.channels[0].end = 1e9;
    s.update(Some(&l), &|_| Some((500 * U, 0)));
    assert_eq!(s.channels[0].sfx, SFX_PISTOL);
    s.update(Some(&l), &|_| Some((5000 * U, 0)));
    assert_eq!(s.channels[0].sfx, 0);
}

#[test]
fn sfx_lump_rules() {
    let mk = |c: u32, extra: usize| {
        let mut v = vec![3u8, 0, 0x11, 0x2b];
        v.extend_from_slice(&c.to_le_bytes());
        v.extend(std::iter::repeat(200u8).take(extra));
        v
    };
    assert_eq!(parse_sfx_lump(&mk(48, 48)).samples.len(), 0);
    assert_eq!(parse_sfx_lump(&mk(49, 49)).samples.len(), 17);
    assert_eq!(parse_sfx_lump(&mk(100, 99)).samples.len(), 0);
    assert_eq!(parse_sfx_lump(&mk(100, 120)).samples.len(), 68);
    let mut bad = mk(100, 100);
    bad[0] = 2;
    assert_eq!(parse_sfx_lump(&bad).samples.len(), 0);
}

#[test]
fn music_selection() {
    assert_eq!(MUSIC_NAMES[level_music(false, 1, 1) as usize], "e1m1");
    assert_eq!(MUSIC_NAMES[level_music(false, 3, 9) as usize], "e3m9");
    assert_eq!(MUSIC_NAMES[level_music(false, 4, 1) as usize], "e3m4");
    assert_eq!(MUSIC_NAMES[level_music(false, 4, 9) as usize], "e1m9");
    assert_eq!(MUSIC_NAMES[level_music(true, 1, 1) as usize], "runnin");
    assert_eq!(MUSIC_NAMES[level_music(true, 1, 32) as usize], "ultima");
    assert_eq!(MUSIC_NAMES[level_music(true, 1, 35) as usize], "dm2int");
    assert_eq!(level_music(true, 1, 36), 68);
}

#[test]
fn mus_parsing() {
    let mut lump = b"MUS\x1a".to_vec();
    let score: Vec<u8> = vec![
        0x13, 0x80 | 60, 100, // play note ch3 vol 100
        0x80 | 0x13, 62, 10,  // play note ch3 (last volume) + wait 10
        0x0f, 35,             // release perc
        0x83, 60, 0x81, 0x00, // release ch3, wait 128
        0x60,                 // end
    ];
    for v in [score.len() as u16, 16, 1, 0, 0, 0] { lump.extend_from_slice(&v.to_le_bytes()); }
    lump.extend_from_slice(&score);
    let mut lv = [127u8; 16];
    let s = music::parse_mus(&lump, &mut lv).unwrap();
    use music::MEv::*;
    assert_eq!(s.events[0], (0.0, Ctrl { ch: 0, num: 123, val: 0 }));
    assert_eq!(s.events[1], (0.0, NoteOn { ch: 0, note: 60, vel: 100 }));
    assert_eq!(s.events[2], (0.0, NoteOn { ch: 0, note: 62, vel: 100 }));
    assert_eq!(s.events[3], (10.0 / 140.0, NoteOff { ch: 9, note: 35 }));
    assert_eq!(s.events[5], (138.0 / 140.0, End));
    assert_eq!(s.cmp[0], 3);
    assert_eq!(lv[0], 100);
    // type 5 makes the lump invalid
    let mut bad = lump.clone();
    bad[16 + 8] = 0x50;
    assert!(music::parse_mus(&bad, &mut lv).is_none());
    // truncated
    assert!(music::parse_mus(&lump[..lump.len() - 1], &mut lv).is_none());
}

#[test]
fn opl_pitch() {
    assert_eq!(opl::pitch_to_block_fnum(-5), (0, 307));
    assert_eq!(opl::pitch_to_block_fnum(667), (0, 876));
    assert_eq!(opl::pitch_to_block_fnum(667 + 384), (1, 876));
    assert_eq!(opl::pitch_to_block_fnum(284 + 384 * 9), (7, 512));
}

#[test]
fn sequencer_end_and_pause() {
    use music::MEv::*;
    let song = Arc::new(music::Song { events: vec![(0.0, NoteOn { ch: 0, note: 60, vel: 100 }), (0.1, NoteOff { ch: 0, note: 60 }), (0.2, End)], cmp: [0; 16] });
    let mut p = opl::MusicPlayer::new(10000);
    let mut buf = vec![0.0f32; 1000];
    p.play(song.clone(), false);
    p.render(&mut buf); // 0.1 s
    assert!(p.is_playing());
    p.pause();
    for _ in 0..10 { p.render(&mut buf); }
    assert!(p.is_playing(), "a pause halts the clock");
    p.resume();
    p.render(&mut buf);
    p.render(&mut buf);
    assert!(!p.is_playing(), "a track that doesn't loop plays once");
    p.play(song, true);
    for _ in 0..20 { p.render(&mut buf); }
    assert!(p.is_playing());
}

#[test]
fn mixer_is_send() {
    fn is_send<T: Send>() {}
    is_send::<Mixer>();
    is_send::<Sound>();
}
