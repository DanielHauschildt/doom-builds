;; Sound effects and music state (spec 11). Music is chosen and tracked but not played.
;; Channel record (@SND_CH_SIZE bytes) at @SND_CHANNELS:
;;   sfx@0 (0 = free), origin@4, data@8 (0 = silent), len@12 (playable bytes),
;;   pos@16 (i64, samples × 65536), step@24 (fixed 16.16 per output frame), left@28, right@32 (0..254 each, ÷255 of full scale)
(global $snd_sfxvolume (mut i32) (i32.const 64))   ;; setting × 8
(global $snd_musvolume (mut i32) (i32.const 64))
(global $snd_channels (mut i32) (i32.const 8))     ;; snd_channels setting
(global $snd_pitchshift (mut i32) (i32.const 0))   ;; snd_pitchshift setting
(global $snd_off (mut i32) (i32.const 0))          ;; -nosound / -nosfx: no lump is needed
(global $mus_playing (mut i32) (i32.const 0))      ;; track number, 0 = none
(global $mus_looping (mut i32) (i32.const 0))
(global $mus_paused (mut i32) (i32.const 0))

(; str SFXBAD "Bad sfx number" ;)
(; str SFXVOL "Attempt to set sfx volume out of range" ;)
(; str MUSVOL "Attempt to set music volume out of range" ;)
(; str MUSBAD "Bad music number" ;)
(; str SFXLUMP "Sound lump missing: DS" ;)
(; str MUSLUMP "Music lump missing: D_" ;)

;; glue: channel record address
(func $snd_ch (param $c i32) (result i32)
  (i32.add (i32.const @SND_CHANNELS) (i32.mul (local.get $c) (i32.const @SND_CH_SIZE))))

;; glue: T_SFX record address
(func $sfx_rec (param $s i32) (result i32)
  (i32.add (i32.const @T_SFX) (i32.mul (local.get $s) (i32.const @SFX_SIZE))))

;; glue: listener = local player's body (0 when there is none)
(func $snd_listener (result i32)
  (i32.load offset=@PL_MO (call $player (global.get $consoleplayer))))

;; spec 11 §6.1: read a sound lump; invalid ones are silent (data 0)
(func $S_LoadLump (param $rec i32)
  (local $lump i32) (local $p i32) (local $len i32) (local $c i32)
  (local.set $lump (i32.load offset=@SX_LUMP (local.get $rec)))
  (i32.store offset=@SX_DATA (local.get $rec) (i32.const 0))
  (i32.store offset=@SX_LEN (local.get $rec) (i32.const 0))
  (if (i32.lt_s (local.get $lump) (i32.const 0)) (then (return)))
  (local.set $len (call $W_LumpLength (local.get $lump)))
  (if (i32.lt_s (local.get $len) (i32.const 8)) (then (return)))
  (local.set $p (call $W_LumpPtr (local.get $lump)))
  (if (i32.ne (call $rd16u (local.get $p)) (i32.const 3)) (then (return)))
  (local.set $c (i32.load offset=4 (local.get $p)))
  (if (i32.gt_u (local.get $c) (i32.sub (local.get $len) (i32.const 8))) (then (return)))
  (if (i32.le_s (local.get $c) (i32.const 48)) (then (return)))
  ;; the first 16 and last 16 sample bytes are not played
  (i32.store offset=@SX_DATA (local.get $rec) (i32.add (local.get $p) (i32.const 24)))
  (i32.store offset=@SX_LEN (local.get $rec) (i32.sub (local.get $c) (i32.const 32)))
  (i32.store offset=@SX_RATE (local.get $rec) (call $rd16u (i32.add (local.get $p) (i32.const 2)))))

;; spec 11 §1, §6.1: find the lumps DS<name> of all sounds; settings are 0..15
(func $S_Init (param $sfxvol i32) (param $musvol i32)
  (local $i i32) (local $rec i32)
  (call $S_SetSfxVolume (local.get $sfxvol))
  (call $S_SetMusicVolume (local.get $musvol))
  (local.set $i (i32.const 1))
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $i) (i32.const @NUM_SFX)))
    (local.set $rec (call $sfx_rec (local.get $i)))
    (i64.store (i32.const @SND_NAMEBUF) (i64.const 0))
    (i32.store8 (i32.const @SND_NAMEBUF) (i32.const 68))           ;; D
    (i32.store8 (i32.const @SND_NAMEBUF_1) (i32.const 83))         ;; S
    (call $memcpy (i32.const @SND_NAMEBUF_2) (i32.add (local.get $rec) (i32.const @SX_NAME)) (i32.const 6))
    (i32.store offset=@SX_LUMP (local.get $rec) (call $W_CheckNumForName (i32.const @SND_NAMEBUF)))
    (call $S_LoadLump (local.get $rec))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br $l)))
  (call $memset (i32.const @SND_CHANNELS) (i32.const 0) (i32.mul (i32.const @SND_MAXCH) (i32.const @SND_CH_SIZE))))

;; spec 11 §1: sound volume setting (0..15) gives volume setting × 8, which must lie in 0..127
(func $S_SetSfxVolume (param $v i32)
  (local.set $v (i32.mul (local.get $v) (i32.const 8)))
  (if (i32.gt_u (local.get $v) (i32.const 127)) (then (call $I_Error (i32.const @STR_SFXVOL))))
  (global.set $snd_sfxvolume (local.get $v)))
;; spec 11 §1, §7.3: music volume setting, kept only
(func $S_SetMusicVolume (param $v i32)
  (local.set $v (i32.mul (local.get $v) (i32.const 8)))
  (if (i32.gt_u (local.get $v) (i32.const 127)) (then (call $I_Error (i32.const @STR_MUSVOL))))
  (global.set $snd_musvolume (local.get $v)))
;; glue: settings
(func $S_SetChannels (param $n i32)
  (if (i32.lt_s (local.get $n) (i32.const 1)) (then (local.set $n (i32.const 1))))
  (if (i32.gt_s (local.get $n) (i32.const @SND_MAXCH)) (then (local.set $n (i32.const @SND_MAXCH))))
  (global.set $snd_channels (local.get $n)))
;; spec 11 §1, §7.3
(func $S_SetPitchShift (param $on i32) (global.set $snd_pitchshift (local.get $on)))
;; spec 11 §1, §7.3
(func $S_SetOff (param $off i32) (global.set $snd_off (local.get $off)))

;; spec 11 §4: a channel stops and becomes free
(func $S_StopChannel (param $c i32)
  (call $memset (call $snd_ch (local.get $c)) (i32.const 0) (i32.const @SND_CH_SIZE)))

;; spec 11 §2.2, §2.3: volume (0 = not audible) and direction of a source; direction in $snd_sep
(global $snd_sep (mut i32) (i32.const 128))
(func $S_AdjustSoundParams (param $listener i32) (param $src i32) (result i32)
  (local $dist i32) (local $angle i32) (local $la i32) (local $vol i32) (local $n i32)
  (local.set $dist (call $AproxDistance
    (call $abs (i32.sub (i32.load offset=@MO_X (local.get $listener)) (i32.load offset=@MO_X (local.get $src))))
    (call $abs (i32.sub (i32.load offset=@MO_Y (local.get $listener)) (i32.load offset=@MO_Y (local.get $src))))))
  (if (i32.and (i32.ne (global.get $gamemap) (i32.const 8)) (i32.gt_s (local.get $dist) (i32.const @SND_CLIPDIST)))
    (then (return (i32.const 0))))
  ;; direction
  (local.set $angle (call $PointToAngle2 (i32.load offset=@MO_X (local.get $listener)) (i32.load offset=@MO_Y (local.get $listener))
                                         (i32.load offset=@MO_X (local.get $src)) (i32.load offset=@MO_Y (local.get $src))))
  (local.set $la (i32.load offset=@MO_ANGLE (local.get $listener)))
  (if (i32.gt_u (local.get $angle) (local.get $la))
    (then (local.set $angle (i32.sub (local.get $angle) (local.get $la))))
    (else (local.set $angle (i32.add (local.get $angle) (i32.sub (i32.const -1) (local.get $la))))))
  (global.set $snd_sep (i32.sub (i32.const 128)
    (i32.shr_s (call $FixedMul (i32.const 6291456) (call $finesine (call $fineidx (local.get $angle)))) (i32.const 16))))
  ;; volume
  (if (i32.lt_s (local.get $dist) (i32.const @SND_CLOSEDIST))
    (then (local.set $vol (global.get $snd_sfxvolume)))
    (else
      (if (i32.eq (global.get $gamemap) (i32.const 8))
        (then
          (if (i32.gt_s (local.get $dist) (i32.const @SND_CLIPDIST)) (then (local.set $dist (i32.const @SND_CLIPDIST))))
          (local.set $n (i32.shr_s (i32.sub (i32.const @SND_CLIPDIST) (local.get $dist)) (i32.const 16)))
          (local.set $vol (i32.add (i32.const 15)
            (i32.div_s (i32.mul (i32.sub (global.get $snd_sfxvolume) (i32.const 15)) (local.get $n)) (i32.const 1000)))))
        (else
          (local.set $n (i32.shr_s (i32.sub (i32.const @SND_CLIPDIST) (local.get $dist)) (i32.const 16)))
          (local.set $vol (i32.div_s (i32.mul (global.get $snd_sfxvolume) (local.get $n)) (i32.const 1000)))))))
  (if (i32.le_s (local.get $vol) (i32.const 0)) (then (return (i32.const 0))))
  (local.get $vol))

;; spec 11 §3 step 5: the sound on the lowest channel from the same source stops
(func $S_StopSound (param $origin i32)
  (local $c i32) (local $ch i32)
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $c) (global.get $snd_channels)))
    (local.set $ch (call $snd_ch (local.get $c)))
    (if (i32.and (i32.ne (i32.load (local.get $ch)) (i32.const 0)) (i32.eq (i32.load offset=4 (local.get $ch)) (local.get $origin)))
      (then (call $S_StopChannel (local.get $c)) (return)))
    (local.set $c (i32.add (local.get $c) (i32.const 1)))
    (br $l))))

;; spec 11 §3 step 6: lowest free channel, else lowest with an equal or higher priority number; -1 = none
(func $S_GetChannel (param $prio i32) (result i32)
  (local $c i32)
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $c) (global.get $snd_channels)))
    (if (i32.eqz (i32.load (call $snd_ch (local.get $c)))) (then (return (local.get $c))))
    (local.set $c (i32.add (local.get $c) (i32.const 1)))
    (br $l)))
  (local.set $c (i32.const 0))
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $c) (global.get $snd_channels)))
    (if (i32.ge_s (i32.load offset=@SX_PRIO (call $sfx_rec (i32.load (call $snd_ch (local.get $c))))) (local.get $prio))
      (then (call $S_StopChannel (local.get $c)) (return (local.get $c))))
    (local.set $c (i32.add (local.get $c) (i32.const 1)))
    (br $l)))
  (i32.const -1))

;; spec 6.2: loudness of both sides from volume and direction
;; spec 11 §3 step 6
(func $S_SetChannelVolume (param $ch i32) (param $vol i32) (param $sep i32)
  (i32.store offset=28 (local.get $ch) (i32.div_s (i32.mul (i32.sub (i32.const 254) (local.get $sep)) (local.get $vol)) (i32.const 127)))
  (i32.store offset=32 (local.get $ch) (i32.div_s (i32.mul (local.get $sep) (local.get $vol)) (i32.const 127))))

;; spec 11 §3: starting a sound
(func $S_StartSound (param $origin i32) (param $sfx i32)
  (local $rec i32) (local $vol i32) (local $sep i32) (local $pitch i32) (local $listener i32)
  (local $play i32) (local $c i32) (local $ch i32) (local $r i32)
  (if (i32.or (i32.lt_s (local.get $sfx) (i32.const 1)) (i32.gt_s (local.get $sfx) (i32.const 109)))
    (then (call $I_ErrorNum (i32.const @STR_SFXBAD) (local.get $sfx))))
  ;; number 109 is accepted by the original but names no sound: nothing happens
  (if (i32.ge_s (local.get $sfx) (i32.const @NUM_SFX)) (then (return)))
  (local.set $rec (call $sfx_rec (local.get $sfx)))
  (local.set $vol (global.get $snd_sfxvolume))
  (local.set $pitch (i32.const 128))
  (local.set $play (local.get $sfx))
  ;; step 1
  (if (i32.load offset=@SX_LINK (local.get $rec))
    (then
      (local.set $play (i32.load offset=@SX_LINK (local.get $rec)))
      (local.set $pitch (i32.load offset=@SX_PITCH (local.get $rec)))
      (local.set $vol (i32.add (local.get $vol) (i32.load offset=@SX_VOL (local.get $rec))))
      (if (i32.lt_s (local.get $vol) (i32.const 1)) (then (return)))
      (if (i32.gt_s (local.get $vol) (global.get $snd_sfxvolume)) (then (local.set $vol (global.get $snd_sfxvolume))))))
  ;; step 2, 3
  (local.set $sep (i32.const 128))
  (local.set $listener (call $snd_listener))
  (if (i32.and (i32.ne (local.get $origin) (i32.const 0))
        (i32.and (i32.ne (local.get $origin) (local.get $listener)) (i32.ne (local.get $listener) (i32.const 0))))
    (then
      (local.set $vol (call $S_AdjustSoundParams (local.get $listener) (local.get $origin)))
      (if (i32.eqz (local.get $vol)) (then (return)))
      (local.set $sep (global.get $snd_sep))
      (if (i32.and (i32.eq (i32.load offset=@MO_X (local.get $origin)) (i32.load offset=@MO_X (local.get $listener)))
                   (i32.eq (i32.load offset=@MO_Y (local.get $origin)) (i32.load offset=@MO_Y (local.get $listener))))
        (then (local.set $sep (i32.const 128))))))
  ;; step 4 and §3.1: the display draw and the pitch
  (if (i32.and (i32.ne (local.get $sfx) (i32.const @SFX_ITEMUP)) (i32.ne (local.get $sfx) (i32.const @SFX_TINK)))
    (then
      (local.set $r (call $M_Random))
      (if (i32.and (i32.ge_s (local.get $sfx) (i32.const @SFX_SAWUP)) (i32.le_s (local.get $sfx) (i32.const @SFX_SAWHIT)))
        (then (local.set $pitch (i32.sub (i32.add (local.get $pitch) (i32.const 8)) (i32.and (local.get $r) (i32.const 15)))))
        (else (local.set $pitch (i32.sub (i32.add (local.get $pitch) (i32.const 16)) (i32.and (local.get $r) (i32.const 31))))))
      (if (i32.lt_s (local.get $pitch) (i32.const 0)) (then (local.set $pitch (i32.const 0))))
      (if (i32.gt_s (local.get $pitch) (i32.const 255)) (then (local.set $pitch (i32.const 255))))))
  (if (i32.eqz (global.get $snd_pitchshift)) (then (local.set $pitch (i32.const 128))))
  ;; step 5, 6
  (call $S_StopSound (local.get $origin))
  (local.set $c (call $S_GetChannel (i32.load offset=@SX_PRIO (local.get $rec))))
  (if (i32.lt_s (local.get $c) (i32.const 0)) (then (return)))
  ;; step 7 (§6.1: a missing lump is a fatal error unless sound is off)
  (local.set $r (call $sfx_rec (local.get $play)))
  (if (i32.and (i32.lt_s (i32.load offset=@SX_LUMP (local.get $r)) (i32.const 0)) (i32.eqz (global.get $snd_off)))
    (then
      (call $strcpy (i32.const @SND_MSGBUF) (i32.const @STR_SFXLUMP))
      (call $memcpy (call $str_end (i32.const @SND_MSGBUF)) (i32.add (local.get $r) (i32.const @SX_NAME)) (i32.const 8))
      (call $I_Error (i32.const @SND_MSGBUF))))
  (local.set $ch (call $snd_ch (local.get $c)))
  (i32.store (local.get $ch) (local.get $sfx))
  (i32.store offset=4 (local.get $ch) (local.get $origin))
  (if (global.get $snd_off)
    (then (i32.store offset=8 (local.get $ch) (i32.const 0)))
    (else (i32.store offset=8 (local.get $ch) (i32.load offset=@SX_DATA (local.get $r)))))
  (i32.store offset=12 (local.get $ch) (i32.load offset=@SX_LEN (local.get $r)))
  (i64.store offset=16 (local.get $ch) (i64.const 0))
  ;; step per output frame: rate / output rate, stretched by (2 − pitch ÷ 128) for the duration
  (i32.store offset=24 (local.get $ch)
    (i32.wrap_i64 (i64.div_u
      (i64.mul (i64.shl (i64.extend_i32_u (i32.load offset=@SX_RATE (local.get $r))) (i64.const 16)) (i64.const 128))
      (i64.mul (i64.const @SND_RATE) (i64.extend_i32_u (i32.sub (i32.const 256) (local.get $pitch)))))))
  (call $S_SetChannelVolume (local.get $ch) (local.get $vol) (local.get $sep)))

;; glue: end of a zero-terminated string
(func $str_end (param $p i32) (result i32)
  (i32.add (local.get $p) (call $strlen (local.get $p))))

;; glue: has the channel's sound reached its end (silent ones count as ended)
(func $S_ChannelDone (param $ch i32) (result i32)
  (if (i32.eqz (i32.load offset=8 (local.get $ch))) (then (return (i32.const 1))))
  (i64.ge_u (i64.shr_u (i64.load offset=16 (local.get $ch)) (i64.const 16)) (i64.extend_i32_u (i32.load offset=12 (local.get $ch)))))

;; spec 11 §4: once per displayed picture, after its tics and before drawing (not during a screen melt)
(func $S_UpdateSounds (param $listener i32)
  (local $c i32) (local $ch i32) (local $rec i32) (local $vol i32) (local $o i32)
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $c) (global.get $snd_channels)))
    (local.set $ch (call $snd_ch (local.get $c)))
    (block $next
      (br_if $next (i32.eqz (i32.load (local.get $ch))))
      (if (call $S_ChannelDone (local.get $ch)) (then (call $S_StopChannel (local.get $c)) (br $next)))
      (local.set $o (i32.load offset=4 (local.get $ch)))
      (br_if $next (i32.or (i32.eqz (local.get $o)) (i32.or (i32.eq (local.get $o) (local.get $listener)) (i32.eqz (local.get $listener)))))
      (local.set $rec (call $sfx_rec (i32.load (local.get $ch))))
      (if (i32.load offset=@SX_LINK (local.get $rec))
        (then
          (local.set $vol (i32.add (global.get $snd_sfxvolume) (i32.load offset=@SX_VOL (local.get $rec))))
          (if (i32.lt_s (local.get $vol) (i32.const 1)) (then (call $S_StopChannel (local.get $c)) (br $next)))))
      (local.set $vol (call $S_AdjustSoundParams (local.get $listener) (local.get $o)))
      (if (i32.eqz (local.get $vol)) (then (call $S_StopChannel (local.get $c)) (br $next)))
      (call $S_SetChannelVolume (local.get $ch) (local.get $vol) (global.get $snd_sep)))
    (local.set $c (i32.add (local.get $c) (i32.const 1)))
    (br $l))))

;; spec 11 §4, §5.2: a level is loaded: all sounds stop, the pause ends, the level's music is chosen
(func $S_Start
  (local $c i32) (local $mus i32)
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $c) (i32.const @SND_MAXCH)))
    (call $S_StopChannel (local.get $c))
    (local.set $c (i32.add (local.get $c) (i32.const 1)))
    (br $l)))
  (global.set $mus_paused (i32.const 0))
  (if (global.get $commercial)
    (then (local.set $mus (i32.add (i32.const @MUS_RUNNIN) (i32.sub (global.get $gamemap) (i32.const 1)))))
    (else
      (if (i32.lt_s (global.get $gameepisode) (i32.const 4))
        (then (local.set $mus (i32.add (i32.const @MUS_E1M1)
          (i32.add (i32.mul (i32.sub (global.get $gameepisode) (i32.const 1)) (i32.const 9)) (i32.sub (global.get $gamemap) (i32.const 1))))))
        (else (local.set $mus (call $S_E4Music (global.get $gamemap)))))))
  (call $S_ChangeMusic (local.get $mus) (i32.const 1)))

;; spec 11 §5.2: episode 4 plays older tracks
(func $S_E4Music (param $map i32) (result i32)
  (if (i32.eq (local.get $map) (i32.const 1)) (then (return (i32.const @MUS_E3M4))))
  (if (i32.eq (local.get $map) (i32.const 2)) (then (return (i32.const @MUS_E3M2))))
  (if (i32.eq (local.get $map) (i32.const 3)) (then (return (i32.const @MUS_E3M3))))
  (if (i32.eq (local.get $map) (i32.const 4)) (then (return (i32.const @MUS_E1M5))))
  (if (i32.eq (local.get $map) (i32.const 5)) (then (return (i32.const @MUS_E2M7))))
  (if (i32.eq (local.get $map) (i32.const 6)) (then (return (i32.const @MUS_E2M4))))
  (if (i32.eq (local.get $map) (i32.const 7)) (then (return (i32.const @MUS_E2M6))))
  (if (i32.eq (local.get $map) (i32.const 8)) (then (return (i32.const @MUS_E2M5))))
  (if (i32.eq (local.get $map) (i32.const 9)) (then (return (i32.const @MUS_E1M9))))
  (i32.const @MUS_E1M1))

;; spec 11 §5.1: changing the music (state only, nothing is played)
(func $S_ChangeMusic (param $mus i32) (param $loop i32)
  (if (i32.or (i32.lt_s (local.get $mus) (i32.const 1)) (i32.gt_s (local.get $mus) (i32.const 67)))
    (then (call $I_ErrorNum (i32.const @STR_MUSBAD) (local.get $mus))))
  (if (i32.eq (local.get $mus) (global.get $mus_playing)) (then (return)))
  (i64.store (i32.const @SND_NAMEBUF) (i64.const 0))
  (i32.store8 (i32.const @SND_NAMEBUF) (i32.const 68))    ;; D
  (i32.store8 (i32.const @SND_NAMEBUF_1) (i32.const 95))  ;; _
  (call $memcpy (i32.const @SND_NAMEBUF_2) (i32.add (i32.const @T_MUSNAMES) (i32.shl (local.get $mus) (i32.const 3))) (i32.const 6))
  (if (i32.lt_s (call $W_CheckNumForName (i32.const @SND_NAMEBUF)) (i32.const 0))
    (then
      (call $strcpy (i32.const @SND_MSGBUF) (i32.const @STR_MUSLUMP))
      (call $memcpy (call $str_end (i32.const @SND_MSGBUF)) (i32.const @SND_NAMEBUF_2) (i32.const 6))
      (i32.store8 (i32.add (call $str_end (i32.const @SND_MSGBUF)) (i32.const 6)) (i32.const 0))
      (call $I_Error (i32.const @SND_MSGBUF))))
  (global.set $mus_playing (local.get $mus))
  (global.set $mus_paused (i32.const 0))   ;; a new track is never paused
  (global.set $mus_looping (local.get $loop)))
;; glue: music state (nothing is played)
(func $S_StartMusic (param $mus i32) (call $S_ChangeMusic (local.get $mus) (i32.const 0)))
(func $S_StopMusic (global.set $mus_playing (i32.const 0)) (global.set $mus_paused (i32.const 0)))
;; spec 11 §4, §5.1: pausing halts only the music
(func $S_PauseSound (if (global.get $mus_playing) (then (global.set $mus_paused (i32.const 1)))))
(func $S_ResumeSound (global.set $mus_paused (i32.const 0)))

;; spec 11 §6.2: add all audible channels (the first 16) into interleaved stereo f32 at @SND_RATE
(func $snd_mix (export "snd_mix") (param $frames i32) (result i32)
  (local $c i32) (local $ch i32) (local $i i32) (local $p i32) (local $data i32) (local $len i32)
  (local $pos i64) (local $step i64) (local $idx i32) (local $frac f32) (local $s0 f32) (local $s1 f32) (local $s f32)
  (local $lv f32) (local $rv f32) (local $n i32) (local $out i32)
  (if (i32.gt_s (local.get $frames) (i32.const @SND_MAXFRAMES)) (then (local.set $frames (i32.const @SND_MAXFRAMES))))
  (if (i32.lt_s (local.get $frames) (i32.const 0)) (then (local.set $frames (i32.const 0))))
  (call $memset (i32.const @SOUNDMIX) (i32.const 0) (i32.shl (local.get $frames) (i32.const 3)))
  (local.set $n (global.get $snd_channels))
  (if (i32.gt_s (local.get $n) (i32.const 16)) (then (local.set $n (i32.const 16))))
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $c) (local.get $n)))
    (local.set $ch (call $snd_ch (local.get $c)))
    (local.set $data (i32.load offset=8 (local.get $ch)))
    (if (i32.and (i32.ne (i32.load (local.get $ch)) (i32.const 0)) (i32.ne (local.get $data) (i32.const 0)))
      (then
        (local.set $len (i32.load offset=12 (local.get $ch)))
        (local.set $pos (i64.load offset=16 (local.get $ch)))
        (local.set $step (i64.extend_i32_u (i32.load offset=24 (local.get $ch))))
        (local.set $lv (f32.div (f32.convert_i32_s (i32.load offset=28 (local.get $ch))) (f32.const 32640)))  ;; ÷255 ÷128
        (local.set $rv (f32.div (f32.convert_i32_s (i32.load offset=32 (local.get $ch))) (f32.const 32640)))
        (local.set $i (i32.const 0))
        (local.set $out (i32.const @SOUNDMIX))
        (block $b2 (loop $l2
          (br_if $b2 (i32.ge_s (local.get $i) (local.get $frames)))
          (local.set $idx (i32.wrap_i64 (i64.shr_u (local.get $pos) (i64.const 16))))
          (br_if $b2 (i32.ge_u (local.get $idx) (local.get $len)))
          ;; linear smoothing between neighbouring samples
          (local.set $frac (f32.div (f32.convert_i32_u (i32.and (i32.wrap_i64 (local.get $pos)) (i32.const 0xffff))) (f32.const 65536)))
          (local.set $s0 (f32.convert_i32_s (i32.sub (i32.load8_u (i32.add (local.get $data) (local.get $idx))) (i32.const 128))))
          (local.set $s1 (local.get $s0))
          (if (i32.lt_u (i32.add (local.get $idx) (i32.const 1)) (local.get $len))
            (then (local.set $s1 (f32.convert_i32_s (i32.sub (i32.load8_u (i32.add (local.get $data) (i32.add (local.get $idx) (i32.const 1)))) (i32.const 128))))))
          (local.set $s (f32.add (local.get $s0) (f32.mul (f32.sub (local.get $s1) (local.get $s0)) (local.get $frac))))
          (f32.store (local.get $out) (f32.add (f32.load (local.get $out)) (f32.mul (local.get $s) (local.get $lv))))
          (f32.store offset=4 (local.get $out) (f32.add (f32.load offset=4 (local.get $out)) (f32.mul (local.get $s) (local.get $rv))))
          (local.set $out (i32.add (local.get $out) (i32.const 8)))
          (local.set $pos (i64.add (local.get $pos) (local.get $step)))
          (local.set $i (i32.add (local.get $i) (i32.const 1)))
          (br $l2)))
        (i64.store offset=16 (local.get $ch) (local.get $pos))))
    (local.set $c (i32.add (local.get $c) (i32.const 1)))
    (br $l)))
  ;; sums beyond the output range are cut off
  (local.set $i (i32.const 0))
  (local.set $p (i32.const @SOUNDMIX))
  (local.set $n (i32.shl (local.get $frames) (i32.const 1)))
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $i) (local.get $n)))
    (f32.store (local.get $p) (f32.max (f32.const -1) (f32.min (f32.const 1) (f32.load (local.get $p)))))
    (local.set $p (i32.add (local.get $p) (i32.const 4)))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br $l)))
  (i32.const @SOUNDMIX))

;; glue: output rate and channel count for the page and tests
(func (export "snd_rate") (result i32) (i32.const @SND_RATE))
(func (export "snd_active") (result i32)
  (local $c i32) (local $n i32)
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $c) (global.get $snd_channels)))
    (if (i32.load (call $snd_ch (local.get $c)))
      (then (if (i32.eqz (call $S_ChannelDone (call $snd_ch (local.get $c)))) (then (local.set $n (i32.add (local.get $n) (i32.const 1)))))))
    (local.set $c (i32.add (local.get $c) (i32.const 1)))
    (br $l)))
  (local.get $n))
