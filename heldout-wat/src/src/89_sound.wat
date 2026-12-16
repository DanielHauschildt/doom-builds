;; ===================================================================
;; Sound effects (s_sound) and mixer
;; ===================================================================
(global $sfxvolume (mut i32) (i32.const 8))                      ;; menu scale 0..15; internal volume is 8 times that
(global $musicvolume (mut i32) (i32.const 8))
(global $numchannels (export "opt_channels") (mut i32) (i32.const @NUMCHANNELS))
(global $mus_playing (mut i32) (i32.const 0)) (global $mus_looping (mut i32) (i32.const 0))
(global $adjvol (mut i32) (i32.const 0)) (global $adjsep (mut i32) (i32.const 0))

(func $chan (param $i i32) (result i32) (i32.add (i32.const @channels) (i32.mul (local.get $i) (i32.const @ch.SIZE))))
(func $sfxrec (param $i i32) (result i32) (i32.add (i32.const @sfxinfo) (i32.mul (local.get $i) (i32.const @sfx.SIZE))))
(func $S_Init (memory.fill (i32.const @channels) (i32.const 0) (i32.mul (i32.const @MAXCHANNELS) (i32.const @ch.SIZE))))

(func $S_StopChannel (param $c i32) (i32.store offset=@ch.sfx (local.get $c) (i32.const 0)) (i32.store offset=@ch.playing (local.get $c) (i32.const 0)))
(func $S_StopSound (param $o i32) (local $i i32) (local $c i32)
  (loop $l (local.set $c (call $chan (local.get $i)))
    (if (i32.and (i32.ne (i32.load offset=@ch.sfx (local.get $c)) (i32.const 0)) (i32.eq (i32.load offset=@ch.origin (local.get $c)) (local.get $o)))
      (then (call $S_StopChannel (local.get $c)) (return)))
    (br_if $l (i32.lt_s (local.tee $i (i32.add (local.get $i) (i32.const 1))) (global.get $numchannels)))))

;; Ultimate Doom episode 4 track reuse, as music numbers of E1M1 + n
(data (i32.const @spmus) "\15\13\14\04\0f\0c\0e\0d\08")
(func $S_Start (local $i i32)
  (loop $l (call $S_StopChannel (call $chan (local.get $i)))
    (br_if $l (i32.lt_s (local.tee $i (i32.add (local.get $i) (i32.const 1))) (global.get $numchannels))))
  (call $S_ChangeMusic
    (if (result i32) (call $iscom) (then (i32.add (i32.const @mus_runnin) (i32.sub (global.get $gamemap) (i32.const 1))))
    (else (if (result i32) (i32.lt_s (global.get $gameepisode) (i32.const 4))
      (then (i32.add (i32.add (i32.const @mus_e1m1) (i32.mul (i32.sub (global.get $gameepisode) (i32.const 1)) (i32.const 9))) (i32.sub (global.get $gamemap) (i32.const 1))))
      (else (i32.add (i32.const @mus_e1m1) (i32.load8_u offset=@spmus (i32.sub (global.get $gamemap) (i32.const 1)))))))) (i32.const 1)))
;; track selection only; the score is not synthesised
(func $S_ChangeMusic (param $m i32) (param $loop i32)
  (if (i32.or (i32.le_s (local.get $m) (i32.const 0)) (i32.ge_s (local.get $m) (i32.const 68))) (then (call $I_Error (i64.const @'BADMUSIC') (local.get $m))))
  (if (i32.eq (local.get $m) (global.get $mus_playing)) (then (return)))
  (global.set $mus_playing (local.get $m)) (global.set $mus_looping (local.get $loop)))

;; sets adjvol/adjsep; returns audibility
(func $S_AdjustSoundParams (param $l i32) (param $s i32) (result i32) (local $d i32) (local $a i32) (local $la i32) (local $v i32)
  (local.set $d (call $P_AproxDistance (i32.sub (i32.load offset=@mo.x (local.get $l)) (i32.load offset=@mo.x (local.get $s))) (i32.sub (i32.load offset=@mo.y (local.get $l)) (i32.load offset=@mo.y (local.get $s)))))
  (if (i32.and (i32.ne (global.get $gamemap) (i32.const 8)) (i32.gt_s (local.get $d) (i32.const 78643200))) (then (return (i32.const 0))))
  (local.set $a (call $PointToAngle (i32.load offset=@mo.x (local.get $l)) (i32.load offset=@mo.y (local.get $l)) (i32.load offset=@mo.x (local.get $s)) (i32.load offset=@mo.y (local.get $s))))
  (local.set $la (i32.load offset=@mo.angle (local.get $l)))
  (local.set $a (i32.sub (i32.sub (local.get $a) (local.get $la)) (i32.le_u (local.get $a) (local.get $la))))
  (global.set $adjsep (i32.sub (i32.const 128) (i32.shr_s (call $FixedMul (i32.const 6291456) (call $sin (i32.shr_u (local.get $a) (i32.const 19)))) (i32.const 16))))
  (local.set $v (i32.shl (global.get $sfxvolume) (i32.const 3)))
  (if (i32.ge_s (local.get $d) (i32.const 13107200)) (then
    (if (i32.eq (global.get $gamemap) (i32.const 8)) (then
      (local.set $d (call $min (local.get $d) (i32.const 78643200)))
      (local.set $v (i32.add (i32.const 15) (i32.div_s (i32.mul (i32.sub (local.get $v) (i32.const 15)) (i32.shr_s (i32.sub (i32.const 78643200) (local.get $d)) (i32.const 16))) (i32.const 1000)))))
    (else (local.set $v (i32.div_s (i32.mul (local.get $v) (i32.shr_s (i32.sub (i32.const 78643200) (local.get $d)) (i32.const 16))) (i32.const 1000)))))))
  (global.set $adjvol (local.get $v))
  (i32.gt_s (local.get $v) (i32.const 0)))

(func $setpan (param $c i32) (param $vol i32) (param $sep i32) (local $s i32)
  (local.set $s (i32.add (local.get $sep) (i32.const 1)))
  (i32.store offset=@ch.left (local.get $c) (i32.sub (local.get $vol) (i32.shr_s (i32.mul (local.get $vol) (i32.mul (local.get $s) (local.get $s))) (i32.const 16))))
  (local.set $s (i32.sub (local.get $s) (i32.const 257)))
  (i32.store offset=@ch.right (local.get $c) (i32.sub (local.get $vol) (i32.shr_s (i32.mul (local.get $vol) (i32.mul (local.get $s) (local.get $s))) (i32.const 16)))))

(func $S_StartSound (param $o i32) (param $id i32) (local $s i32) (local $vol i32) (local $sep i32) (local $l i32) (local $i i32) (local $c i32) (local $n i32) (local $data i32)
  (if (i32.gt_u (i32.sub (local.get $id) (i32.const 1)) (i32.const 107)) (then (call $I_Error (i64.const @'BADSFX') (local.get $id))))
  (local.set $s (call $sfxrec (local.get $id)))
  (local.set $vol (i32.shl (global.get $sfxvolume) (i32.const 3)))
  (if (i32.load offset=@sfx.link (local.get $s)) (then
    (local.set $vol (call $min (local.get $vol) (i32.add (local.get $vol) (i32.load offset=@sfx.volume (local.get $s)))))
    (if (i32.lt_s (local.get $vol) (i32.const 1)) (then (return)))))
  (local.set $l (i32.load offset=@pl.mo (call $cplayer))) (local.set $sep (i32.const 128))
  (if (i32.and (i32.ne (local.get $o) (i32.const 0)) (i32.and (i32.ne (local.get $o) (local.get $l)) (i32.ne (local.get $l) (i32.const 0)))) (then
    (if (i32.eqz (call $S_AdjustSoundParams (local.get $l) (local.get $o))) (then (return)))
    (local.set $vol (global.get $adjvol))
    (if (i32.or (i32.ne (i32.load offset=@mo.x (local.get $o)) (i32.load offset=@mo.x (local.get $l))) (i32.ne (i32.load offset=@mo.y (local.get $o)) (i32.load offset=@mo.y (local.get $l))))
      (then (local.set $sep (global.get $adjsep))))))
  ;; pitch variation is not applied to the output (DMX), but its random number is always drawn
  (if (i32.and (i32.ne (local.get $id) (i32.const @sfx_itemup)) (i32.ne (local.get $id) (i32.const @sfx_tink))) (then (drop (call $M_Random))))
  (call $S_StopSound (local.get $o))
  ;; S_getChannel
  (block $found
    (loop $k (local.set $c (call $chan (local.get $i)))
      (br_if $found (i32.eqz (i32.load offset=@ch.sfx (local.get $c))))
      (br_if $found (i32.and (i32.ne (local.get $o) (i32.const 0)) (i32.eq (i32.load offset=@ch.origin (local.get $c)) (local.get $o))))
      (br_if $k (i32.lt_s (local.tee $i (i32.add (local.get $i) (i32.const 1))) (global.get $numchannels))))
    (local.set $i (i32.const 0))
    (loop $k (local.set $c (call $chan (local.get $i)))
      (br_if $found (i32.ge_s (i32.load offset=@sfx.priority (call $sfxrec (i32.load offset=@ch.sfx (local.get $c)))) (i32.load offset=@sfx.priority (local.get $s))))
      (br_if $k (i32.lt_s (local.tee $i (i32.add (local.get $i) (i32.const 1))) (global.get $numchannels))))
    (return))
  (call $S_StopChannel (local.get $c))
  ;; mixer-level singletons: saw sounds, stnmov, pistol
  (if (i32.or (i32.le_u (i32.sub (local.get $id) (i32.const @sfx_sawup)) (i32.const 3)) (i32.or (i32.eq (local.get $id) (i32.const @sfx_stnmov)) (i32.eq (local.get $id) (i32.const @sfx_pistol)))) (then
    (local.set $i (i32.const 0))
    (block $e (loop $k
      (if (i32.and (i32.eq (i32.load offset=@ch.sfx (call $chan (local.get $i))) (local.get $id)) (i32.load offset=@ch.playing (call $chan (local.get $i)))) (then (i32.store offset=@ch.playing (call $chan (local.get $i)) (i32.const 0)) (br $e)))
      (br_if $k (i32.lt_s (local.tee $i (i32.add (local.get $i) (i32.const 1))) (global.get $numchannels)))))))
  (i32.store offset=@ch.sfx (local.get $c) (local.get $id)) (i32.store offset=@ch.origin (local.get $c) (local.get $o))
  (if (global.get $nodraw) (then (return)))
  ;; sample data (DMX rules: format 3, skip 16 bytes of padding at both ends)
  (local.set $data (select (call $sfxrec (i32.load offset=@sfx.link (local.get $s))) (local.get $s) (i32.load offset=@sfx.link (local.get $s))))
  (if (i32.eqz (i32.load offset=@sfx.lump (local.get $data))) (then (i32.store offset=@sfx.lump (local.get $data) (i32.add (i32.const 2) (call $W_CheckNum (i64.load (local.get $data)))))))
  (local.set $i (i32.sub (i32.load offset=@sfx.lump (local.get $data)) (i32.const 2)))
  (if (i32.lt_s (local.get $i) (i32.const 0)) (then (return)))
  (local.set $data (call $W_Lump (local.get $i)))
  (if (i32.lt_u (call $W_Len (local.get $i)) (i32.const 8)) (then (return)))
  (local.set $n (i32.load offset=4 (local.get $data)))
  (if (i32.or (i32.ne (i32.load16_u (local.get $data)) (i32.const 3)) (i32.or (i32.gt_u (local.get $n) (i32.sub (call $W_Len (local.get $i)) (i32.const 8))) (i32.le_u (local.get $n) (i32.const 48)))) (then (return)))
  (i32.store offset=@ch.pos (local.get $c) (i32.add (local.get $data) (i32.const 24))) (i32.store offset=@ch.frac (local.get $c) (i32.const 0))
  (i32.store offset=@ch.end (local.get $c) (i32.add (local.get $data) (i32.sub (local.get $n) (i32.const 8))))
  (i32.store offset=@ch.step (local.get $c) (i32.div_u (i32.shl (i32.load16_u offset=2 (local.get $data)) (i32.const 16)) (i32.const 11025)))
  (i32.store offset=@ch.playing (local.get $c) (i32.const 1))
  (call $setpan (local.get $c) (local.get $vol) (local.get $sep)))

(func $S_UpdateSounds (local $i i32) (local $c i32) (local $o i32) (local $l i32)
  (local.set $l (i32.load offset=@pl.mo (call $cplayer)))
  (loop $k (local.set $c (call $chan (local.get $i)))
    (if (i32.load offset=@ch.sfx (local.get $c)) (then
      (local.set $o (i32.load offset=@ch.origin (local.get $c)))
      (if (i32.eqz (i32.load offset=@ch.playing (local.get $c))) (then (call $S_StopChannel (local.get $c)))
      (else (if (i32.and (i32.ne (local.get $l) (i32.const 0)) (i32.and (i32.ne (local.get $o) (i32.const 0)) (i32.ne (local.get $o) (local.get $l)))) (then
        (if (call $S_AdjustSoundParams (local.get $l) (local.get $o)) (then (call $setpan (local.get $c) (global.get $adjvol) (global.get $adjsep)))
          (else (call $S_StopChannel (local.get $c)))))))))) 
    (br_if $k (i32.lt_s (local.tee $i (i32.add (local.get $i) (i32.const 1))) (global.get $numchannels)))))

;; volume-scaled sample: (v * (s - 128) * 256) / 127
(func $volsample (param $v i32) (param $s i32) (result i32) (i32.div_s (i32.shl (i32.mul (local.get $v) (local.get $s)) (i32.const 8)) (i32.const 127)))
(func $clip16 (param $v i32) (result i32) (call $max (i32.const -32768) (call $min (i32.const 32767) (local.get $v))))

;; n stereo s16 sample frames at 11025 Hz (n <= 1024); also runs the per-frame channel update
(func (export "mix") (param $n i32) (result i32) (local $i i32) (local $c i32) (local $o i32) (local $end i32) (local $s i32) (local $f i32)
  (call $S_UpdateSounds)
  (local.set $n (i32.shl (local.get $n) (i32.const 3)))
  (memory.fill (i32.const @mixbuf) (i32.const 0) (local.get $n))
  (loop $k (local.set $c (call $chan (local.get $i)))
    (if (i32.load offset=@ch.playing (local.get $c)) (then
      (local.set $o (i32.const 0))
      (block $e (loop $l
        (br_if $e (i32.ge_u (local.get $o) (local.get $n)))
        (if (i32.ge_u (i32.load offset=@ch.pos (local.get $c)) (i32.load offset=@ch.end (local.get $c))) (then (i32.store offset=@ch.playing (local.get $c) (i32.const 0)) (br $e)))
        (local.set $s (i32.sub (i32.load8_u (i32.load offset=@ch.pos (local.get $c))) (i32.const 128)))
        (i32.store offset=@mixbuf (local.get $o) (i32.add (i32.load offset=@mixbuf (local.get $o)) (call $volsample (i32.load offset=@ch.left (local.get $c)) (local.get $s))))
        (i32.store offset=@mixbuf (i32.add (local.get $o) (i32.const 4)) (i32.add (i32.load offset=@mixbuf (i32.add (local.get $o) (i32.const 4))) (call $volsample (i32.load offset=@ch.right (local.get $c)) (local.get $s))))
        (local.set $f (i32.add (i32.load offset=@ch.frac (local.get $c)) (i32.load offset=@ch.step (local.get $c))))
        (i32.store offset=@ch.pos (local.get $c) (i32.add (i32.load offset=@ch.pos (local.get $c)) (i32.shr_u (local.get $f) (i32.const 16))))
        (i32.store offset=@ch.frac (local.get $c) (i32.and (local.get $f) (i32.const 0xffff)))
        (local.set $o (i32.add (local.get $o) (i32.const 8))) (br $l)))))
    (br_if $k (i32.lt_s (local.tee $i (i32.add (local.get $i) (i32.const 1))) (global.get $numchannels))))
  (local.set $o (i32.const 0))
  (loop $l
    (i32.store16 offset=@mixout (i32.shr_u (local.get $o) (i32.const 1)) (call $clip16 (i32.load offset=@mixbuf (local.get $o))))
    (br_if $l (i32.lt_u (local.tee $o (i32.add (local.get $o) (i32.const 4))) (local.get $n))))
  (i32.const @mixout))
