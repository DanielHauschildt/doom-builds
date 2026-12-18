;; ---- sound (chapter 11): sound channels, MUS / MIDI music player, output queues for JS ----
;;
;; VOLUMES: S_Init(sfx,mus), S_SetSfxVolume(v), S_SetMusicVolume(v) take the INTERNAL volume 0..127 as in
;; the original, i.e. the menu setting x 8 (callers pass $snd_SfxVolume*8 / $snd_MusicVolume*8). Outside
;; 0..127 is fatal (11 §1).
;;
;; SFX COMMAND QUEUE at 0x4B0000 (JS drains after each frame, then sets count to 0):
;;   +0 count (i32), +4..15 reserved. Commands from +16, 32 bytes each:
;;   +0 op: 1 start, 2 update, 3 stop   +4 channel (0..7)
;;   start:  +8 ptr of first played sample (u8 unsigned PCM, 128 = silence; the first/last 16 of the lump's
;;           samples are already skipped) +12 sample count +16 sample rate +20 volume 0..127
;;           +24 separation 0..254 (128 centre) +28 lump number (cache key)
;;   update: +20 volume +24 separation.     stop: channel only.
;;   A start on a busy channel replaces what played there. Gains (11 §6.2): left = floor((254-sep)*vol/127)/255,
;;   right = floor(sep*vol/127)/255 of full scale.
;;
;; MUSIC EVENT QUEUE at 0x4C0000:
;;   +0 count (i32) +4 music clock ms of the last $S_MusicTicker call +8 music volume 0..127 +12 paused (0/1).
;;   Events from +16, 8 bytes each: +0 u8 MIDI status (0x80|ch note off, 0x90|ch note on (vel 0 = off),
;;   0xA0 poly pressure, 0xB0|ch controller, 0xC0|ch program, 0xD0 channel pressure, 0xE0|ch pitch wheel
;;   (d1 = low 7 bits, d2 = high 7 bits), 0xFF = reset: all notes off on all channels, programs 0,
;;   controllers default, no bend) +1 u8 d1 +2 u8 d2 +3 0 +4 i32 time in ms on the music clock.
;;   MUS lumps are translated as 11 §7.3 (percussion = MIDI channel 9); MIDI lumps pass their events through.
;;
;; MUSIC CLOCK: the game module calls $S_MusicTicker(ms) every frame with its time in ms (same clock as
;; frame(ms)); also exported as "s_music_ticker" (call it from exactly one place). Pause halts the clock.
;;
;; Music numbers (music.json): e1m1 = 1 (+ (episode-1)*9 + map-1), inter 28, intro 29, bunny 30,
;; victor 31, introa 32, runnin 33 (MAPnn = 32+nn), evil 63, read_m 65, dm2ttl 66, dm2int 67.
;; S_Start picks the level music (11 §5.2); title/intermission/finale callers use S_StartMusic/S_ChangeMusic.
;;
;; Static memory: 0xA0000 channels (32 B each: +0 sfx (0 free) +4 origin +8 end tic +12 last vol
;; +16 last sep), 0xA0400 sfx lump cache (lump+1 per sfx), 0xA0600 MUS->MIDI channel map (16 u8),
;; 0xA0610 last note volume per MIDI channel (16 u8), 0xA0800 MIDI tracks (64 x 32 B: +0 pos +4 end
;; +8 next tick +12 running status +16 start), 0xAF000 name scratch, 0xAF100.. strings and tables.

  (global $s_sfxvol (mut i32) (i32.const 64))
  (global $s_musvol (mut i32) (i32.const 64))
  (global $s_numchannels (mut i32) (i32.const 8))
  (global $s_vol (mut i32) (i32.const 0))
  (global $s_sep (mut i32) (i32.const 128))
  ;; music
  (global $s_mus_playing (mut i32) (i32.const 0))
  (global $s_mus_looping (mut i32) (i32.const 0))
  (global $s_mus_paused (mut i32) (i32.const 0))
  (global $s_kind (mut i32) (i32.const 0))       ;; 0 silent/ended, 1 MUS, 2 MIDI
  (global $s_lump (mut i32) (i32.const 0))
  (global $s_lend (mut i32) (i32.const 0))
  (global $s_score (mut i32) (i32.const 0))
  (global $s_pos (mut i32) (i32.const 0))
  (global $s_wait (mut i32) (i32.const 0))
  (global $s_acc (mut i32) (i32.const 0))
  (global $s_nextch (mut i32) (i32.const 0))
  (global $s_lastms (mut i32) (i32.const 0))
  (global $s_clockset (mut i32) (i32.const 0))
  (global $s_evms (mut i32) (i32.const 0))
  (global $s_rp (mut i32) (i32.const 0))
  (global $s_rend (mut i32) (i32.const 0))
  (global $s_mid_ntracks (mut i32) (i32.const 0))
  (global $s_mid_div (mut i32) (i32.const 96))
  (global $s_mid_tempo (mut i32) (i32.const 500000))
  (global $s_mid_tempo0 (mut i32) (i32.const 500000))
  (global $s_mid_cur (mut i32) (i32.const 0))
  (global $s_mid_avail (mut i64) (i64.const 0))

  (data (i32.const 0xA0610) "\7f\7f\7f\7f\7f\7f\7f\7f\7f\7f\7f\7f\7f\7f\7f\7f")
  (data (i32.const 0xAF100) "S_StartSound: bad sfx number\00")
  (data (i32.const 0xAF140) "S_ChangeMusic: bad music number\00")
  (data (i32.const 0xAF180) "Attempt to set sfx volume at\00")
  (data (i32.const 0xAF1C0) "Attempt to set music volume at\00")
  ;; system events 10..14 -> controllers; MUS controllers 0..9 -> MIDI controllers
  (data (i32.const 0xAF200) "\78\7b\7e\7f\79")
  (data (i32.const 0xAF208) "\00\20\01\07\0a\0b\5b\5d\40\43")
  ;; episode 4 music
  (data (i32.const 0xAF220) "\16\14\15\05\10\0d\0f\0e\09")

  ;; ================= queues =================
  (func $s_cmd (param $op i32) (param $ch i32) (param $ptr i32) (param $n i32) (param $rate i32)
                (param $vol i32) (param $sep i32) (param $lump i32)
    (local $c i32) (local $a i32)
    (local.set $c (i32.load (i32.const 0x4B0000)))
    (if (i32.ge_u (local.get $c) (i32.const 2047)) (then (return)))
    (local.set $a (i32.add (i32.const 0x4B0010) (i32.shl (local.get $c) (i32.const 5))))
    (i32.store (local.get $a) (local.get $op))
    (i32.store offset=4 (local.get $a) (local.get $ch))
    (i32.store offset=8 (local.get $a) (local.get $ptr))
    (i32.store offset=12 (local.get $a) (local.get $n))
    (i32.store offset=16 (local.get $a) (local.get $rate))
    (i32.store offset=20 (local.get $a) (local.get $vol))
    (i32.store offset=24 (local.get $a) (local.get $sep))
    (i32.store offset=28 (local.get $a) (local.get $lump))
    (i32.store (i32.const 0x4B0000) (i32.add (local.get $c) (i32.const 1))))

  (func $s_ev (param $st i32) (param $d1 i32) (param $d2 i32)
    (local $c i32) (local $a i32)
    (local.set $c (i32.load (i32.const 0x4C0000)))
    (if (i32.ge_u (local.get $c) (i32.const 8190)) (then (return)))
    (local.set $a (i32.add (i32.const 0x4C0010) (i32.shl (local.get $c) (i32.const 3))))
    (i32.store8 (local.get $a) (local.get $st))
    (i32.store8 offset=1 (local.get $a) (local.get $d1))
    (i32.store8 offset=2 (local.get $a) (local.get $d2))
    (i32.store8 offset=3 (local.get $a) (i32.const 0))
    (i32.store offset=4 (local.get $a) (global.get $s_evms))
    (i32.store (i32.const 0x4C0000) (i32.add (local.get $c) (i32.const 1))))

  (func $s_mus_header
    (i32.store offset=4 (i32.const 0x4C0000) (global.get $s_lastms))
    (i32.store offset=8 (i32.const 0x4C0000) (global.get $s_musvol))
    (i32.store offset=12 (i32.const 0x4C0000) (global.get $s_mus_paused)))

  (func (export "s_sfx_queue") (result i32) (i32.const 0x4B0000))
  (func (export "s_mus_queue") (result i32) (i32.const 0x4C0000))
  (func (export "s_queue_clear")
    (i32.store (i32.const 0x4B0000) (i32.const 0))
    (i32.store (i32.const 0x4C0000) (i32.const 0)))

  ;; ================= sound effects =================
  (func $s_chan (param $c i32) (result i32)
    (i32.add (i32.const 0xA0000) (i32.shl (local.get $c) (i32.const 5))))

  (func $s_stopchannel (param $c i32)
    (local $a i32)
    (local.set $a (call $s_chan (local.get $c)))
    (if (i32.load (local.get $a))
      (then
        (call $s_cmd (i32.const 3) (local.get $c) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0))
        (i32.store (local.get $a) (i32.const 0))
        (i32.store offset=4 (local.get $a) (i32.const 0)))))

  ;; 11 §2: sets $s_vol and $s_sep; returns audible
  (func $s_adjust (param $l i32) (param $o i32) (result i32)
    (local $dist i32) (local $ang i32) (local $la i32)
    (local.set $dist (call $P_AproxDistance
      (i32.sub (i32.load offset=12 (local.get $l)) (i32.load offset=12 (local.get $o)))
      (i32.sub (i32.load offset=16 (local.get $l)) (i32.load offset=16 (local.get $o)))))
    (if (i32.and (i32.ne (global.get $gamemap) (i32.const 8))
                 (i32.gt_s (local.get $dist) (i32.const 0x4B00000)))
      (then (return (i32.const 0))))
    (local.set $ang (call $R_PointToAngle2
      (i32.load offset=12 (local.get $l)) (i32.load offset=16 (local.get $l))
      (i32.load offset=12 (local.get $o)) (i32.load offset=16 (local.get $o))))
    (local.set $la (i32.load offset=32 (local.get $l)))
    (if (i32.gt_u (local.get $ang) (local.get $la))
      (then (local.set $ang (i32.sub (local.get $ang) (local.get $la))))
      (else (local.set $ang (i32.add (local.get $ang) (i32.sub (i32.const -1) (local.get $la))))))
    (global.set $s_sep (i32.sub (i32.const 128)
      (i32.shr_s (call $FixedMul (i32.const 0x600000)
        (i32.load offset=0x6000 (i32.shl (i32.shr_u (local.get $ang) (i32.const 19)) (i32.const 2))))
        (i32.const 16))))
    (if (i32.lt_s (local.get $dist) (i32.const 0xC80000))
      (then (global.set $s_vol (global.get $s_sfxvol)))
      (else
        (if (i32.eq (global.get $gamemap) (i32.const 8))
          (then
            (if (i32.gt_s (local.get $dist) (i32.const 0x4B00000)) (then (local.set $dist (i32.const 0x4B00000))))
            (global.set $s_vol (i32.add (i32.const 15)
              (i32.div_s (i32.mul (i32.sub (global.get $s_sfxvol) (i32.const 15))
                                  (i32.shr_s (i32.sub (i32.const 0x4B00000) (local.get $dist)) (i32.const 16)))
                         (i32.const 1000)))))
          (else
            (global.set $s_vol
              (i32.div_s (i32.mul (global.get $s_sfxvol)
                                  (i32.shr_s (i32.sub (i32.const 0x4B00000) (local.get $dist)) (i32.const 16)))
                         (i32.const 1000)))))))
    (i32.gt_s (global.get $s_vol) (i32.const 0)))

  ;; lump of a sound (the linked one's lump if it plays another), -1 none
  (func $s_sfxlump (param $sfx i32) (result i32)
    (local $l i32) (local $info i32)
    (if (i32.load offset=12 (i32.add (i32.const 0x20800) (i32.mul (local.get $sfx) (i32.const 24))))
      (then (local.set $sfx (i32.load offset=12 (i32.add (i32.const 0x20800) (i32.mul (local.get $sfx) (i32.const 24)))))))
    (if (i32.or (i32.lt_s (local.get $sfx) (i32.const 1)) (i32.gt_s (local.get $sfx) (i32.const 108)))
      (then (return (i32.const -1))))
    (local.set $l (i32.load offset=0xA0400 (i32.shl (local.get $sfx) (i32.const 2))))
    (if (local.get $l) (then (return (i32.sub (local.get $l) (i32.const 1)))))
    (local.set $info (i32.add (i32.const 0x20800) (i32.mul (local.get $sfx) (i32.const 24))))
    (i32.store8 (i32.const 0xAF000) (i32.const 68))
    (i32.store8 (i32.const 0xAF001) (i32.const 83))
    (i64.store (i32.const 0xAF002) (i64.load (local.get $info)))
    (i32.store8 (i32.const 0xAF00A) (i32.const 0))
    (local.set $l (call $W_GetNumForName (i32.const 0xAF000)))
    (i32.store offset=0xA0400 (i32.shl (local.get $sfx) (i32.const 2)) (i32.add (local.get $l) (i32.const 1)))
    (local.get $l))

  (func $s_getchannel (param $origin i32) (param $prio i32) (result i32)
    (local $c i32)
    (block $found (loop $l
      (br_if $found (i32.ge_s (local.get $c) (global.get $s_numchannels)))
      (br_if $found (i32.eqz (i32.load (call $s_chan (local.get $c)))))
      (if (i32.and (i32.ne (local.get $origin) (i32.const 0))
                   (i32.eq (i32.load offset=4 (call $s_chan (local.get $c))) (local.get $origin)))
        (then (call $s_stopchannel (local.get $c)) (br $found)))
      (local.set $c (i32.add (local.get $c) (i32.const 1)))
      (br $l)))
    (if (i32.lt_s (local.get $c) (global.get $s_numchannels)) (then (return (local.get $c))))
    (local.set $c (i32.const 0))
    (block $f2 (loop $l2
      (br_if $f2 (i32.ge_s (local.get $c) (global.get $s_numchannels)))
      (br_if $f2 (i32.ge_s
        (i32.load offset=8 (i32.add (i32.const 0x20800) (i32.mul (i32.load (call $s_chan (local.get $c))) (i32.const 24))))
        (local.get $prio)))
      (local.set $c (i32.add (local.get $c) (i32.const 1)))
      (br $l2)))
    (if (i32.ge_s (local.get $c) (global.get $s_numchannels)) (then (return (i32.const -1))))
    (call $s_stopchannel (local.get $c))
    (local.get $c))

  (func $S_StartSound (param $origin i32) (param $sfx i32)
    (local $info i32) (local $vol i32) (local $sep i32) (local $l i32) (local $rc i32) (local $c i32)
    (local $lump i32) (local $p i32) (local $len i32) (local $n i32) (local $rate i32) (local $a i32)
    (if (i32.or (i32.lt_s (local.get $sfx) (i32.const 1)) (i32.gt_s (local.get $sfx) (i32.const 109)))
      (then (call $I_ErrorNum (i32.const 0xAF100) (local.get $sfx))))
    (local.set $info (i32.add (i32.const 0x20800) (i32.mul (local.get $sfx) (i32.const 24))))
    (local.set $vol (global.get $s_sfxvol))
    (if (i32.load offset=12 (local.get $info))
      (then
        (local.set $vol (i32.add (local.get $vol) (i32.load offset=20 (local.get $info))))
        (if (i32.lt_s (local.get $vol) (i32.const 1)) (then (return)))
        (if (i32.gt_s (local.get $vol) (global.get $s_sfxvol)) (then (local.set $vol (global.get $s_sfxvol))))))
    (local.set $sep (i32.const 128))
    (local.set $l (i32.load (i32.add (global.get $players) (i32.shl (global.get $consoleplayer) (i32.const 9)))))
    (if (i32.and (i32.and (i32.ne (local.get $origin) (i32.const 0)) (i32.ne (local.get $l) (i32.const 0)))
                 (i32.ne (local.get $origin) (local.get $l)))
      (then
        (local.set $rc (call $s_adjust (local.get $l) (local.get $origin)))
        (local.set $vol (global.get $s_vol))
        (local.set $sep (global.get $s_sep))
        (if (i32.and (i32.eq (i32.load offset=12 (local.get $origin)) (i32.load offset=12 (local.get $l)))
                     (i32.eq (i32.load offset=16 (local.get $origin)) (i32.load offset=16 (local.get $l))))
          (then (local.set $sep (i32.const 128))))
        (if (i32.eqz (local.get $rc)) (then (return)))))
    ;; pitch variation draw (decision 13: the pitch itself is never varied)
    (if (i32.and (i32.ne (local.get $sfx) (i32.const 32)) (i32.ne (local.get $sfx) (i32.const 87)))
      (then (drop (call $M_Random))))
    (call $S_StopSound (local.get $origin))
    (local.set $c (call $s_getchannel (local.get $origin) (i32.load offset=8 (local.get $info))))
    (if (i32.lt_s (local.get $c) (i32.const 0)) (then (return)))
    (local.set $a (call $s_chan (local.get $c)))
    (i32.store (local.get $a) (local.get $sfx))
    (i32.store offset=4 (local.get $a) (local.get $origin))
    (i32.store offset=8 (local.get $a) (global.get $gametic))   ;; invalid: freed by the next update
    (i32.store offset=12 (local.get $a) (local.get $vol))
    (i32.store offset=16 (local.get $a) (local.get $sep))
    (local.set $lump (call $s_sfxlump (local.get $sfx)))
    (if (i32.lt_s (local.get $lump) (i32.const 0)) (then (return)))
    (local.set $p (call $W_LumpPtr (local.get $lump)))
    (local.set $len (call $W_LumpLength (local.get $lump)))
    (if (i32.lt_s (local.get $len) (i32.const 8)) (then (return)))
    (if (i32.ne (i32.load16_u (local.get $p)) (i32.const 3)) (then (return)))
    (local.set $rate (i32.load16_u offset=2 (local.get $p)))
    (local.set $n (i32.load offset=4 (local.get $p)))
    (if (i32.gt_u (local.get $n) (i32.sub (local.get $len) (i32.const 8))) (then (return)))
    (if (i32.le_u (local.get $n) (i32.const 48)) (then (return)))
    (if (i32.eqz (local.get $rate)) (then (return)))
    (local.set $n (i32.sub (local.get $n) (i32.const 32)))
    (i32.store offset=8 (local.get $a) (i32.add (global.get $gametic)
      (i32.wrap_i64 (i64.div_u (i64.add (i64.mul (i64.extend_i32_u (local.get $n)) (i64.const 35))
                                        (i64.extend_i32_u (i32.sub (local.get $rate) (i32.const 1))))
                               (i64.extend_i32_u (local.get $rate))))))
    (call $s_cmd (i32.const 1) (local.get $c) (i32.add (local.get $p) (i32.const 24)) (local.get $n)
      (local.get $rate) (local.get $vol) (local.get $sep) (local.get $lump)))

  (func $S_StopSound (param $origin i32)
    (local $c i32) (local $a i32)
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $c) (global.get $s_numchannels)))
      (local.set $a (call $s_chan (local.get $c)))
      (if (i32.and (i32.ne (i32.load (local.get $a)) (i32.const 0))
                   (i32.eq (i32.load offset=4 (local.get $a)) (local.get $origin)))
        (then (call $s_stopchannel (local.get $c)) (br $d)))
      (local.set $c (i32.add (local.get $c) (i32.const 1)))
      (br $l))))

  (func $s_stopall
    (local $c i32)
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $c) (global.get $s_numchannels)))
      (call $s_stopchannel (local.get $c))
      (local.set $c (i32.add (local.get $c) (i32.const 1)))
      (br $l))))

  (func $S_UpdateSounds (param $listener i32)
    (local $c i32) (local $a i32) (local $info i32) (local $vol i32) (local $o i32)
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $c) (global.get $s_numchannels)))
      (local.set $a (call $s_chan (local.get $c)))
      (block $next
        (br_if $next (i32.eqz (i32.load (local.get $a))))
        (if (i32.ge_s (i32.sub (global.get $gametic) (i32.load offset=8 (local.get $a))) (i32.const 0))
          (then (call $s_stopchannel (local.get $c)) (br $next)))
        (local.set $info (i32.add (i32.const 0x20800) (i32.mul (i32.load (local.get $a)) (i32.const 24))))
        (local.set $vol (global.get $s_sfxvol))
        (if (i32.load offset=12 (local.get $info))
          (then
            (local.set $vol (i32.add (local.get $vol) (i32.load offset=20 (local.get $info))))
            (if (i32.lt_s (local.get $vol) (i32.const 1))
              (then (call $s_stopchannel (local.get $c)) (br $next)))))
        (local.set $o (i32.load offset=4 (local.get $a)))
        (br_if $next (i32.eqz (local.get $o)))
        (br_if $next (i32.eqz (local.get $listener)))
        (br_if $next (i32.eq (local.get $o) (local.get $listener)))
        (if (i32.eqz (call $s_adjust (local.get $listener) (local.get $o)))
          (then (call $s_stopchannel (local.get $c)) (br $next)))
        (if (i32.or (i32.ne (global.get $s_vol) (i32.load offset=12 (local.get $a)))
                    (i32.ne (global.get $s_sep) (i32.load offset=16 (local.get $a))))
          (then
            (i32.store offset=12 (local.get $a) (global.get $s_vol))
            (i32.store offset=16 (local.get $a) (global.get $s_sep))
            (call $s_cmd (i32.const 2) (local.get $c) (i32.const 0) (i32.const 0) (i32.const 0)
              (global.get $s_vol) (global.get $s_sep) (i32.const 0)))))
      (local.set $c (i32.add (local.get $c) (i32.const 1)))
      (br $l))))

  (func $S_SetSfxVolume (param $v i32)
    (if (i32.gt_u (local.get $v) (i32.const 127)) (then (call $I_ErrorNum (i32.const 0xAF180) (local.get $v))))
    (global.set $s_sfxvol (local.get $v)))

  (func $S_SetMusicVolume (param $v i32)
    (if (i32.gt_u (local.get $v) (i32.const 127)) (then (call $I_ErrorNum (i32.const 0xAF1C0) (local.get $v))))
    (global.set $s_musvol (local.get $v))
    (call $s_mus_header))

  (func $S_Init (param $sfxvol i32) (param $musvol i32)
    (call $S_SetSfxVolume (local.get $sfxvol))
    (call $S_SetMusicVolume (local.get $musvol))
    (memory.fill (i32.const 0xA0000) (i32.const 0) (i32.const 0x400))
    (global.set $s_mus_paused (i32.const 0))
    (call $s_mus_header))

  ;; level start: stop all sounds, end a pause, start the level's music (11 §4, §5.2)
  (func $S_Start
    (local $m i32)
    (call $s_stopall)
    (if (global.get $s_mus_paused) (then (call $S_ResumeSound)))
    (if (i32.eq (global.get $gamemode) (i32.const 2))
      (then (local.set $m (i32.add (i32.const 32) (global.get $gamemap))))
      (else
        (if (i32.lt_s (global.get $gameepisode) (i32.const 4))
          (then (local.set $m (i32.add (i32.mul (i32.sub (global.get $gameepisode) (i32.const 1)) (i32.const 9))
                                       (global.get $gamemap))))
          (else (local.set $m (i32.load8_u offset=0xAF21F (i32.and (global.get $gamemap) (i32.const 15))))))))
    (call $S_ChangeMusic (local.get $m) (i32.const 1)))

  ;; ================= music =================
  (func $s_byte (result i32)
    (local $b i32)
    (if (i32.ge_u (global.get $s_rp) (global.get $s_rend)) (then (return (i32.const 0))))
    (local.set $b (i32.load8_u (global.get $s_rp)))
    (global.set $s_rp (i32.add (global.get $s_rp) (i32.const 1)))
    (local.get $b))

  (func $s_varlen (result i32)
    (local $v i32) (local $b i32) (local $n i32)
    (loop $l
      (if (i32.ge_u (global.get $s_rp) (global.get $s_rend)) (then (return (local.get $v))))
      (local.set $b (call $s_byte))
      (local.set $v (i32.or (i32.shl (local.get $v) (i32.const 7)) (i32.and (local.get $b) (i32.const 127))))
      (local.set $n (i32.add (local.get $n) (i32.const 1)))
      (br_if $l (i32.and (i32.ne (i32.and (local.get $b) (i32.const 128)) (i32.const 0))
                         (i32.lt_s (local.get $n) (i32.const 5)))))
    (local.get $v))

  (func $s_be32 (param $p i32) (result i32)
    (i32.or (i32.or (i32.shl (i32.load8_u (local.get $p)) (i32.const 24))
                    (i32.shl (i32.load8_u offset=1 (local.get $p)) (i32.const 16)))
            (i32.or (i32.shl (i32.load8_u offset=2 (local.get $p)) (i32.const 8))
                    (i32.load8_u offset=3 (local.get $p)))))

  ;; MUS (11 §7.2): whole score valid?
  (func $s_mus_valid (result i32)
    (local $b i32) (local $t i32) (local $v i32)
    (if (i32.lt_u (i32.sub (global.get $s_lend) (global.get $s_lump)) (i32.const 16)) (then (return (i32.const 0))))
    (global.set $s_rp (global.get $s_score))
    (global.set $s_rend (global.get $s_lend))
    (loop $l
      (if (i32.ge_u (global.get $s_rp) (global.get $s_rend)) (then (return (i32.const 0))))
      (local.set $b (call $s_byte))
      (local.set $t (i32.and (i32.shr_u (local.get $b) (i32.const 4)) (i32.const 7)))
      (if (i32.eq (local.get $t) (i32.const 6)) (then (return (i32.const 1))))
      (if (i32.or (i32.eq (local.get $t) (i32.const 5)) (i32.eq (local.get $t) (i32.const 7)))
        (then (return (i32.const 0))))
      (if (i32.ge_u (global.get $s_rp) (global.get $s_rend)) (then (return (i32.const 0))))
      (local.set $v (call $s_byte))
      (if (i32.eq (local.get $t) (i32.const 1))
        (then (if (i32.and (local.get $v) (i32.const 128))
          (then
            (if (i32.ge_u (global.get $s_rp) (global.get $s_rend)) (then (return (i32.const 0))))
            (drop (call $s_byte))))))
      (if (i32.eq (local.get $t) (i32.const 3))
        (then (if (i32.or (i32.lt_u (local.get $v) (i32.const 10)) (i32.gt_u (local.get $v) (i32.const 14)))
          (then (return (i32.const 0))))))
      (if (i32.eq (local.get $t) (i32.const 4))
        (then
          (if (i32.gt_u (local.get $v) (i32.const 9)) (then (return (i32.const 0))))
          (if (i32.ge_u (global.get $s_rp) (global.get $s_rend)) (then (return (i32.const 0))))
          (drop (call $s_byte))))
      (if (i32.and (local.get $b) (i32.const 128))
        (then
          (loop $vl
            (if (i32.ge_u (global.get $s_rp) (global.get $s_rend)) (then (return (i32.const 0))))
            (br_if $vl (i32.and (call $s_byte) (i32.const 128))))))
      (br $l))
    (i32.const 0))

  (func $s_mus_midich (param $ch i32) (result i32)
    (local $m i32)
    (if (i32.eq (local.get $ch) (i32.const 15)) (then (return (i32.const 9))))
    (local.set $m (i32.load8_u offset=0xA0600 (local.get $ch)))
    (if (i32.ne (local.get $m) (i32.const 255)) (then (return (local.get $m))))
    (local.set $m (global.get $s_nextch))
    (if (i32.eq (local.get $m) (i32.const 9)) (then (local.set $m (i32.const 10))))
    (global.set $s_nextch (i32.add (local.get $m) (i32.const 1)))
    (i32.store8 offset=0xA0600 (local.get $ch) (local.get $m))
    (call $s_ev (i32.or (i32.const 0xB0) (local.get $m)) (i32.const 123) (i32.const 0))
    (local.get $m))

  ;; one MUS tick of 1/140 s
  (func $s_mus_tick
    (local $b i32) (local $t i32) (local $mc i32) (local $v i32) (local $w i32) (local $guard i32)
    (global.set $s_rend (global.get $s_lend))
    (block $done (loop $l
      (br_if $done (i32.ne (global.get $s_kind) (i32.const 1)))
      (br_if $done (i32.ne (global.get $s_wait) (i32.const 0)))
      (local.set $guard (i32.add (local.get $guard) (i32.const 1)))
      (if (i32.gt_s (local.get $guard) (i32.const 4096))
        (then (global.set $s_kind (i32.const 0)) (call $s_ev (i32.const 0xFF) (i32.const 0) (i32.const 0)) (br $done)))
      (global.set $s_rp (global.get $s_pos))
      (local.set $b (call $s_byte))
      (local.set $t (i32.and (i32.shr_u (local.get $b) (i32.const 4)) (i32.const 7)))
      (if (i32.eq (local.get $t) (i32.const 6))
        (then
          (if (global.get $s_mus_looping)
            (then (global.set $s_pos (global.get $s_score))
                  (call $s_ev (i32.const 0xFF) (i32.const 0) (i32.const 0)))
            (else (global.set $s_kind (i32.const 0))
                  (call $s_ev (i32.const 0xFF) (i32.const 0) (i32.const 0))))
          (br $l)))
      (local.set $mc (call $s_mus_midich (i32.and (local.get $b) (i32.const 15))))
      (block $ev
        (if (i32.eqz (local.get $t)) (then
          (call $s_ev (i32.or (i32.const 0x80) (local.get $mc)) (i32.and (call $s_byte) (i32.const 127)) (i32.const 0))
          (br $ev)))
        (if (i32.eq (local.get $t) (i32.const 1)) (then
          (local.set $v (call $s_byte))
          (if (i32.and (local.get $v) (i32.const 128))
            (then (i32.store8 offset=0xA0610 (local.get $mc) (i32.and (call $s_byte) (i32.const 127)))))
          (call $s_ev (i32.or (i32.const 0x90) (local.get $mc)) (i32.and (local.get $v) (i32.const 127))
            (i32.load8_u offset=0xA0610 (local.get $mc)))
          (br $ev)))
        (if (i32.eq (local.get $t) (i32.const 2)) (then
          (local.set $w (i32.shl (call $s_byte) (i32.const 6)))
          (call $s_ev (i32.or (i32.const 0xE0) (local.get $mc)) (i32.and (local.get $w) (i32.const 127))
            (i32.shr_u (local.get $w) (i32.const 7)))
          (br $ev)))
        (if (i32.eq (local.get $t) (i32.const 3)) (then
          (local.set $v (call $s_byte))
          (call $s_ev (i32.or (i32.const 0xB0) (local.get $mc))
            (i32.load8_u offset=0xAF200 (i32.sub (local.get $v) (i32.const 10))) (i32.const 0))
          (br $ev)))
        (if (i32.eq (local.get $t) (i32.const 4)) (then
          (local.set $w (call $s_byte))
          (local.set $v (call $s_byte))
          (if (i32.gt_u (local.get $v) (i32.const 127)) (then (local.set $v (i32.const 127))))
          (if (i32.eqz (local.get $w))
            (then (call $s_ev (i32.or (i32.const 0xC0) (local.get $mc)) (i32.and (local.get $v) (i32.const 127)) (i32.const 0)))
            (else (call $s_ev (i32.or (i32.const 0xB0) (local.get $mc))
                    (i32.load8_u offset=0xAF208 (local.get $w)) (local.get $v)))))))
      (if (i32.and (local.get $b) (i32.const 128))
        (then (global.set $s_wait (call $s_varlen))))
      (global.set $s_pos (global.get $s_rp))
      (br $l)))
    (if (i32.gt_s (global.get $s_wait) (i32.const 0))
      (then (global.set $s_wait (i32.sub (global.get $s_wait) (i32.const 1))))))

  ;; ---- MIDI files ----
  (func $s_mid_restart
    (local $i i32) (local $a i32)
    (global.set $s_mid_cur (i32.const 0))
    (global.set $s_mid_tempo (global.get $s_mid_tempo0))
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (global.get $s_mid_ntracks)))
      (local.set $a (i32.add (i32.const 0xA0800) (i32.shl (local.get $i) (i32.const 5))))
      (global.set $s_rp (i32.load offset=16 (local.get $a)))
      (global.set $s_rend (i32.load offset=4 (local.get $a)))
      (i32.store offset=12 (local.get $a) (i32.const 0))
      (if (i32.lt_u (global.get $s_rp) (global.get $s_rend))
        (then (i32.store offset=8 (local.get $a) (call $s_varlen)))
        (else (i32.store offset=8 (local.get $a) (i32.const 0x7FFFFFFF))))
      (i32.store (local.get $a) (global.get $s_rp))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l))))

  (func $s_mid_load
    (local $p i32) (local $q i32) (local $div i32) (local $clen i32) (local $a i32)
    (local.set $p (global.get $s_lump))
    (global.set $s_mid_ntracks (i32.const 0))
    (if (i32.lt_u (i32.sub (global.get $s_lend) (local.get $p)) (i32.const 14)) (then (return)))
    (local.set $div (i32.or (i32.shl (i32.load8_u offset=12 (local.get $p)) (i32.const 8))
                            (i32.load8_u offset=13 (local.get $p))))
    (global.set $s_mid_tempo0 (i32.const 500000))
    (if (i32.and (local.get $div) (i32.const 0x8000))
      (then
        (local.set $div (i32.mul (i32.sub (i32.const 256) (i32.shr_u (local.get $div) (i32.const 8)))
                                 (i32.and (local.get $div) (i32.const 255))))
        (global.set $s_mid_tempo0 (i32.const 1000000))))
    (if (i32.eqz (local.get $div)) (then (local.set $div (i32.const 96))))
    (global.set $s_mid_div (local.get $div))
    (local.set $clen (call $s_be32 (i32.add (local.get $p) (i32.const 4))))
    (if (i32.gt_u (local.get $clen) (i32.sub (global.get $s_lend) (local.get $p))) (then (return)))
    (local.set $q (i32.add (i32.add (local.get $p) (i32.const 8)) (local.get $clen)))
    (block $d (loop $l
      (br_if $d (i32.gt_u (i32.add (local.get $q) (i32.const 8)) (global.get $s_lend)))
      (br_if $d (i32.ge_s (global.get $s_mid_ntracks) (i32.const 64)))
      (local.set $clen (call $s_be32 (i32.add (local.get $q) (i32.const 4))))
      (local.set $q (i32.add (local.get $q) (i32.const 8)))
      (if (i32.gt_u (local.get $clen) (i32.sub (global.get $s_lend) (local.get $q)))
        (then (local.set $clen (i32.sub (global.get $s_lend) (local.get $q)))))
      (if (i32.eq (i32.load (i32.sub (local.get $q) (i32.const 8))) (i32.const 0x6B72544D))
        (then
          (local.set $a (i32.add (i32.const 0xA0800) (i32.shl (global.get $s_mid_ntracks) (i32.const 5))))
          (i32.store offset=16 (local.get $a) (local.get $q))
          (i32.store offset=4 (local.get $a) (i32.add (local.get $q) (local.get $clen)))
          (global.set $s_mid_ntracks (i32.add (global.get $s_mid_ntracks) (i32.const 1)))))
      (local.set $q (i32.add (local.get $q) (local.get $clen)))
      (br $l)))
    (call $s_mid_restart)
    (if (global.get $s_mid_ntracks) (then (global.set $s_kind (i32.const 2)))))

  ;; process the next event of track record a
  (func $s_mid_event (param $a i32)
    (local $b i32) (local $hi i32) (local $d1 i32) (local $d2 i32) (local $t i32) (local $len i32) (local $end i32)
    (global.set $s_rp (i32.load (local.get $a)))
    (global.set $s_rend (i32.load offset=4 (local.get $a)))
    (block $ev
      (if (i32.ge_u (global.get $s_rp) (global.get $s_rend)) (then (local.set $end (i32.const 1)) (br $ev)))
      (local.set $b (i32.load8_u (global.get $s_rp)))
      (if (i32.lt_u (local.get $b) (i32.const 0x80))
        (then (local.set $b (i32.load offset=12 (local.get $a)))
              (if (i32.eqz (local.get $b)) (then (local.set $end (i32.const 1)) (br $ev))))
        (else (global.set $s_rp (i32.add (global.get $s_rp) (i32.const 1)))))
      (if (i32.lt_u (local.get $b) (i32.const 0xF0))
        (then
          (i32.store offset=12 (local.get $a) (local.get $b))
          (local.set $hi (i32.and (local.get $b) (i32.const 0xF0)))
          (local.set $d1 (i32.and (call $s_byte) (i32.const 127)))
          (if (i32.and (i32.ne (local.get $hi) (i32.const 0xC0)) (i32.ne (local.get $hi) (i32.const 0xD0)))
            (then (local.set $d2 (i32.and (call $s_byte) (i32.const 127)))))
          (call $s_ev (local.get $b) (local.get $d1) (local.get $d2))
          (br $ev)))
      (if (i32.or (i32.eq (local.get $b) (i32.const 0xF0)) (i32.eq (local.get $b) (i32.const 0xF7)))
        (then
          (local.set $len (call $s_varlen))
          (global.set $s_rp (i32.add (global.get $s_rp) (local.get $len)))
          (br $ev)))
      (if (i32.eq (local.get $b) (i32.const 0xFF))
        (then
          (local.set $t (call $s_byte))
          (local.set $len (call $s_varlen))
          (if (i32.eq (local.get $t) (i32.const 0x2F)) (then (local.set $end (i32.const 1))))
          (if (i32.and (i32.eq (local.get $t) (i32.const 0x51)) (i32.ge_u (local.get $len) (i32.const 3)))
            (then (if (i32.le_u (i32.add (global.get $s_rp) (i32.const 3)) (global.get $s_rend))
              (then
                (global.set $s_mid_tempo (i32.or (i32.or
                  (i32.shl (i32.load8_u (global.get $s_rp)) (i32.const 16))
                  (i32.shl (i32.load8_u offset=1 (global.get $s_rp)) (i32.const 8)))
                  (i32.load8_u offset=2 (global.get $s_rp))))
                (if (i32.eqz (global.get $s_mid_tempo)) (then (global.set $s_mid_tempo (i32.const 500000))))))))
          (global.set $s_rp (i32.add (global.get $s_rp) (local.get $len)))
          (br $ev)))
      (local.set $end (i32.const 1)))
    (if (i32.ge_u (global.get $s_rp) (global.get $s_rend)) (then (local.set $end (i32.const 1))))
    (if (local.get $end)
      (then (i32.store offset=8 (local.get $a) (i32.const 0x7FFFFFFF)))
      (else (i32.store offset=8 (local.get $a) (i32.add (i32.load offset=8 (local.get $a)) (call $s_varlen)))))
    (i32.store (local.get $a) (global.get $s_rp)))

  (func $s_mid_run
    (local $i i32) (local $a i32) (local $best i32) (local $bt i32) (local $need i64) (local $guard i32)
    (local $restarted i32)
    (block $done (loop $l
      (br_if $done (i32.ne (global.get $s_kind) (i32.const 2)))
      (local.set $guard (i32.add (local.get $guard) (i32.const 1)))
      (br_if $done (i32.gt_s (local.get $guard) (i32.const 50000)))
      (local.set $best (i32.const 0))
      (local.set $bt (i32.const 0x7FFFFFFF))
      (local.set $i (i32.const 0))
      (block $sd (loop $sl
        (br_if $sd (i32.ge_s (local.get $i) (global.get $s_mid_ntracks)))
        (local.set $a (i32.add (i32.const 0xA0800) (i32.shl (local.get $i) (i32.const 5))))
        (if (i32.lt_s (i32.load offset=8 (local.get $a)) (local.get $bt))
          (then (local.set $bt (i32.load offset=8 (local.get $a))) (local.set $best (local.get $a))))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br $sl)))
      (if (i32.eqz (local.get $best))
        (then
          (call $s_ev (i32.const 0xFF) (i32.const 0) (i32.const 0))
          (if (i32.and (global.get $s_mus_looping) (i32.eqz (local.get $restarted)))
            (then (local.set $restarted (i32.const 1)) (call $s_mid_restart))
            (else (global.set $s_kind (i32.const 0))))
          (br $l)))
      (local.set $need (i64.mul (i64.extend_i32_s (i32.sub (local.get $bt) (global.get $s_mid_cur)))
                                (i64.extend_i32_u (global.get $s_mid_tempo))))
      (br_if $done (i64.lt_s (global.get $s_mid_avail) (local.get $need)))
      (global.set $s_mid_avail (i64.sub (global.get $s_mid_avail) (local.get $need)))
      (global.set $s_mid_cur (local.get $bt))
      (global.set $s_evms (i32.sub (global.get $s_lastms)
        (i32.wrap_i64 (i64.div_s (global.get $s_mid_avail) (i64.mul (i64.const 1000) (i64.extend_i32_u (global.get $s_mid_div)))))))
      (call $s_mid_event (local.get $best))
      (br $l))))

  ;; advance the music to time ms (game's clock, called each frame)
  (func $S_MusicTicker (export "s_music_ticker") (param $ms i32)
    (local $d i32)
    (if (i32.eqz (global.get $s_clockset))
      (then (global.set $s_clockset (i32.const 1)) (global.set $s_lastms (local.get $ms))))
    (local.set $d (i32.sub (local.get $ms) (global.get $s_lastms)))
    (if (i32.lt_s (local.get $d) (i32.const 0)) (then (local.set $d (i32.const 0))))
    (if (i32.gt_s (local.get $d) (i32.const 200)) (then (local.set $d (i32.const 200))))
    (global.set $s_lastms (local.get $ms))
    (call $s_mus_header)
    (global.set $s_evms (local.get $ms))
    (if (global.get $s_mus_paused) (then (return)))
    (if (i32.eq (global.get $s_kind) (i32.const 1))
      (then
        (global.set $s_acc (i32.add (global.get $s_acc) (i32.mul (local.get $d) (i32.const 140))))
        (block $d1 (loop $l
          (br_if $d1 (i32.lt_s (global.get $s_acc) (i32.const 1000)))
          (br_if $d1 (i32.ne (global.get $s_kind) (i32.const 1)))
          (global.set $s_acc (i32.sub (global.get $s_acc) (i32.const 1000)))
          (global.set $s_evms (i32.sub (local.get $ms) (i32.div_s (global.get $s_acc) (i32.const 140))))
          (call $s_mus_tick)
          (br $l)))))
    (if (i32.eq (global.get $s_kind) (i32.const 2))
      (then
        (global.set $s_mid_avail (i64.add (global.get $s_mid_avail)
          (i64.mul (i64.extend_i32_s (local.get $d)) (i64.mul (i64.const 1000) (i64.extend_i32_u (global.get $s_mid_div))))))
        (call $s_mid_run)))
    (global.set $s_evms (local.get $ms)))

  (func $S_StopMusic
    (if (global.get $s_mus_playing)
      (then
        (global.set $s_evms (global.get $s_lastms))
        (global.set $s_mus_paused (i32.const 0))
        (global.set $s_kind (i32.const 0))
        (global.set $s_mus_playing (i32.const 0))
        (call $s_ev (i32.const 0xFF) (i32.const 0) (i32.const 0))
        (call $s_mus_header))))

  (func $S_ChangeMusic (param $m i32) (param $looping i32)
    (local $lump i32) (local $p i32)
    (if (i32.or (i32.lt_s (local.get $m) (i32.const 1)) (i32.gt_s (local.get $m) (i32.const 67)))
      (then (call $I_ErrorNum (i32.const 0xAF140) (local.get $m))))
    (if (i32.eq (local.get $m) (global.get $s_mus_playing)) (then (return)))
    (call $S_StopMusic)
    (i32.store8 (i32.const 0xAF000) (i32.const 68))
    (i32.store8 (i32.const 0xAF001) (i32.const 95))
    (i64.store (i32.const 0xAF002) (i64.load (i32.add (i32.const 0x21400) (i32.shl (local.get $m) (i32.const 3)))))
    (i32.store8 (i32.const 0xAF00A) (i32.const 0))
    (local.set $lump (call $W_GetNumForName (i32.const 0xAF000)))
    (local.set $p (call $W_LumpPtr (local.get $lump)))
    (global.set $s_lump (local.get $p))
    (global.set $s_lend (i32.add (local.get $p) (call $W_LumpLength (local.get $lump))))
    (global.set $s_mus_playing (local.get $m))
    (global.set $s_mus_looping (local.get $looping))
    (global.set $s_mus_paused (i32.const 0))
    (global.set $s_kind (i32.const 0))
    (global.set $s_evms (global.get $s_lastms))
    (call $s_ev (i32.const 0xFF) (i32.const 0) (i32.const 0))
    (memory.fill (i32.const 0xA0600) (i32.const 255) (i32.const 16))
    (global.set $s_nextch (i32.const 0))
    (global.set $s_acc (i32.const 0))
    (global.set $s_wait (i32.const 0))
    (global.set $s_mid_avail (i64.const 0))
    (if (i32.and (i32.ge_u (call $W_LumpLength (local.get $lump)) (i32.const 14))
                 (i32.and (i32.eq (i32.load (local.get $p)) (i32.const 0x6468544D))
                          (i32.lt_u (call $W_LumpLength (local.get $lump)) (i32.const 98304))))
      (then (call $s_mid_load))
      (else
        (if (i32.ge_u (call $W_LumpLength (local.get $lump)) (i32.const 16))
          (then
            (global.set $s_score (i32.add (local.get $p) (i32.load16_u offset=6 (local.get $p))))
            (global.set $s_pos (global.get $s_score))
            (if (call $s_mus_valid) (then (global.set $s_kind (i32.const 1))))))))
    (call $s_mus_header))

  (func $S_StartMusic (param $m i32)
    (call $S_ChangeMusic (local.get $m) (i32.const 0)))

  (func $S_PauseSound
    (if (i32.and (i32.ne (global.get $s_mus_playing) (i32.const 0)) (i32.eqz (global.get $s_mus_paused)))
      (then (global.set $s_mus_paused (i32.const 1)) (call $s_mus_header))))

  (func $S_ResumeSound
    (if (i32.and (i32.ne (global.get $s_mus_playing) (i32.const 0)) (i32.ne (global.get $s_mus_paused) (i32.const 0)))
      (then (global.set $s_mus_paused (i32.const 0)) (call $s_mus_header))))
