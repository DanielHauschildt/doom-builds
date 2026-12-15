;; ===================================================================
;; Intermission and finale logic (wi_stuff, f_finale); drawing is in 93_screens.wat
;; ===================================================================
;; animation rows: type period frames x y data1 (episode 1: 10, episode 2: 9, episode 3: 6)
(data (i32.const @wianimdefs)
  "\00\0b\03\e0\68\00\00\00"
  "\00\0b\03\b8\a0\00\00\00"
  "\00\0b\03\70\88\00\00\00"
  "\00\0b\03\48\70\00\00\00"
  "\00\0b\03\58\60\00\00\00"
  "\00\0b\03\40\30\00\00\00"
  "\00\0b\03\c0\28\00\00\00"
  "\00\0b\03\88\10\00\00\00"
  "\00\0b\03\50\10\00\00\00"
  "\00\0b\03\40\18\00\00\00"
  "\02\0b\01\80\88\01\00\00"
  "\02\0b\01\80\88\02\00\00"
  "\02\0b\01\80\88\03\00\00"
  "\02\0b\01\80\88\04\00\00"
  "\02\0b\01\80\88\05\00\00"
  "\02\0b\01\80\88\06\00\00"
  "\02\0b\01\80\88\07\00\00"
  "\02\0b\03\c0\90\08\00\00"
  "\02\0b\01\80\88\08\00\00"
  "\00\0b\03\68\a8\00\00\00"
  "\00\0b\03\28\88\00\00\00"
  "\00\0b\03\a0\60\00\00\00"
  "\00\0b\03\68\50\00\00\00"
  "\00\0b\03\78\20\00\00\00"
  "\00\08\03\28\00\00\00\00")
;; cast order (mobj types)
(data (i32.const @castorder) "\01\00\00\00\02\00\00\00\0a\00\00\00\0b\00\00\00\0c\00\00\00\12\00\00\00\0e\00\00\00\11\00\00\00\0f\00\00\00\14\00\00\00\16\00\00\00\05\00\00\00\08\00\00\00\03\00\00\00\13\00\00\00\15\00\00\00\00\00\00\00")
;; cast sounds: state, sound
(data (i32.const @castsounds)
  "\9a\00\00\00\04\00\00\00" ;; PLAY_ATK1 dshtgn
  "\b9\00\00\00\01\00\00\00" ;; POSS_ATK2 pistol
  "\da\00\00\00\02\00\00\00" ;; SPOS_ATK2 shotgn
  "\00\01\00\00\36\00\00\00" ;; VILE_ATK2 vilatk
  "\50\01\00\00\38\00\00\00" ;; SKEL_FIST2 skeswg
  "\52\01\00\00\35\00\00\00" ;; SKEL_FIST4 skepch
  "\54\01\00\00\6b\00\00\00" ;; SKEL_MISS2 skeatk
  "\7f\01\00\00\10\00\00\00" ;; FATT_ATK8 firsht
  "\7c\01\00\00\10\00\00\00" ;; FATT_ATK5 firsht
  "\79\01\00\00\10\00\00\00" ;; FATT_ATK2 firsht
  "\a1\01\00\00\02\00\00\00" ;; CPOS_ATK2 shotgn
  "\a2\01\00\00\02\00\00\00" ;; CPOS_ATK3 shotgn
  "\a3\01\00\00\02\00\00\00" ;; CPOS_ATK4 shotgn
  "\c6\01\00\00\37\00\00\00" ;; TROO_ATK3 claw
  "\e6\01\00\00\34\00\00\00" ;; SARG_ATK2 sgtatk
  "\1a\02\00\00\10\00\00\00" ;; BOSS_ATK2 firsht
  "\37\02\00\00\10\00\00\00" ;; BOS2_ATK2 firsht
  "\f9\01\00\00\10\00\00\00" ;; HEAD_ATK2 firsht
  "\4e\02\00\00\33\00\00\00" ;; SKULL_ATK2 sklatk
  "\68\02\00\00\02\00\00\00" ;; SPID_ATK2 shotgn
  "\69\02\00\00\02\00\00\00" ;; SPID_ATK3 shotgn
  "\88\02\00\00\08\00\00\00" ;; BSPI_ATK2 plasma
  "\ad\02\00\00\0e\00\00\00" ;; CYBER_ATK2 rlaunc
  "\af\02\00\00\0e\00\00\00" ;; CYBER_ATK4 rlaunc
  "\b1\02\00\00\0e\00\00\00" ;; CYBER_ATK6 rlaunc
  "\c6\02\00\00\33\00\00\00" ;; PAIN_ATK3 sklatk
)
(global $wistate (mut i32) (i32.const 0)) (global $accelerate (mut i32) (i32.const 0)) (global $wicount (mut i32) (i32.const 0)) (global $bcnt (mut i32) (i32.const 0))
(global $stepstate (mut i32) (i32.const 0)) (global $cntpause (mut i32) (i32.const 0)) (global $cnttime (mut i32) (i32.const 0)) (global $cntpar (mut i32) (i32.const 0))
(global $dofrags (mut i32) (i32.const 0)) (global $pointeron (mut i32) (i32.const 0))
(global $finalestage (mut i32) (i32.const 0)) (global $finalecount (mut i32) (i32.const 0)) (global $finaletext (mut i32) (i32.const 0)) (global $finaleflat (mut i64) (i64.const 0))
(global $castnum (mut i32) (i32.const 0)) (global $caststate (mut i32) (i32.const 0)) (global $casttics (mut i32) (i32.const 0)) (global $castdeath (mut i32) (i32.const 0))
(global $castframes (mut i32) (i32.const 0)) (global $castonmelee (mut i32) (i32.const 0)) (global $castattacking (mut i32) (i32.const 0))

(func $cnt (param $k i32) (param $i i32) (result i32) (i32.add (i32.const @wicnt) (i32.add (i32.shl (local.get $k) (i32.const 4)) (i32.shl (local.get $i) (i32.const 2)))))
(func $fragof (param $i i32) (param $j i32) (result i32) (i32.load offset=@pl.frags (i32.add (call $player (local.get $i)) (i32.shl (local.get $j) (i32.const 2)))))
(func $WI_fragSum (param $i i32) (result i32) (local $j i32) (local $s i32)
  (loop $l (if (i32.and (i32.ne (call $ingame (local.get $j)) (i32.const 0)) (i32.ne (local.get $i) (local.get $j))) (then (local.set $s (i32.add (local.get $s) (call $fragof (local.get $i) (local.get $j))))))
    (br_if $l (i32.lt_u (local.tee $j (i32.add (local.get $j) (i32.const 1))) (i32.const 4))))
  (i32.sub (local.get $s) (call $fragof (local.get $i) (local.get $i))))
;; final value of counter kind k (0 kills, 1 items, 2 secrets, 3 frags) for player i
(func $witarget (param $k i32) (param $i i32) (result i32) (local $p i32)
  (local.set $p (call $player (local.get $i)))
  (if (i32.eqz (local.get $k)) (then (return (i32.div_s (i32.mul (i32.load offset=@pl.killcount (local.get $p)) (i32.const 100)) (global.get $wbmaxkills)))))
  (if (i32.eq (local.get $k) (i32.const 1)) (then (return (i32.div_s (i32.mul (i32.load offset=@pl.itemcount (local.get $p)) (i32.const 100)) (global.get $wbmaxitems)))))
  (if (i32.eq (local.get $k) (i32.const 2)) (then (return (i32.div_s (i32.mul (i32.load offset=@pl.secretcount (local.get $p)) (i32.const 100)) (global.get $wbmaxsecret)))))
  (call $WI_fragSum (local.get $i)))

(func $wianimcount (result i32)
  (if (i32.or (i32.eq (global.get $gamemode) (i32.const @commercial)) (i32.gt_s (global.get $wbepsd) (i32.const 2))) (then (return (i32.const 0))))
  (select (i32.const 10) (select (i32.const 9) (i32.const 6) (i32.eq (global.get $wbepsd) (i32.const 1))) (i32.eqz (global.get $wbepsd))))
(func $wianimdef (param $i i32) (result i32)
  (i32.add (i32.const @wianimdefs) (i32.shl (i32.add (local.get $i) (select (i32.const 0) (select (i32.const 10) (i32.const 19) (i32.eq (global.get $wbepsd) (i32.const 1))) (i32.eqz (global.get $wbepsd)))) (i32.const 3))))
;; per-animation state {ctr, nexttic}
(func $WI_initAnimatedBack (local $i i32) (local $n i32) (local $d i32) (local $a i32)
  (local.set $n (call $wianimcount))
  (block $e (loop $l (br_if $e (i32.ge_s (local.get $i) (local.get $n)))
    (local.set $d (call $wianimdef (local.get $i))) (local.set $a (i32.add (i32.const @wianim) (i32.shl (local.get $i) (i32.const 3))))
    (i32.store (local.get $a) (i32.const -1))
    (i32.store offset=4 (local.get $a) (i32.add (i32.add (global.get $bcnt) (i32.const 1)) (if (result i32) (i32.load8_u (local.get $d)) (then (i32.const 0)) (else (i32.rem_u (call $M_Random) (i32.load8_u offset=1 (local.get $d)))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l))))
(func $WI_updateAnimatedBack (local $i i32) (local $n i32) (local $d i32) (local $a i32) (local $c i32)
  (local.set $n (call $wianimcount))
  (block $e (loop $l (br_if $e (i32.ge_s (local.get $i) (local.get $n)))
    (local.set $d (call $wianimdef (local.get $i))) (local.set $a (i32.add (i32.const @wianim) (i32.shl (local.get $i) (i32.const 3))))
    (if (i32.eq (i32.load offset=4 (local.get $a)) (global.get $bcnt)) (then
      (local.set $c (i32.add (i32.load (local.get $a)) (i32.const 1)))
      (if (i32.load8_u (local.get $d))
        (then
          (if (i32.and (i32.eqz (i32.and (i32.eq (global.get $wistate) (i32.const @WI_StatCount)) (i32.eq (local.get $i) (i32.const 7)))) (i32.eq (global.get $wbnext) (i32.load8_u offset=5 (local.get $d)))) (then
            (i32.store (local.get $a) (call $min (local.get $c) (i32.sub (i32.load8_u offset=2 (local.get $d)) (i32.const 1))))
            (i32.store offset=4 (local.get $a) (i32.add (global.get $bcnt) (i32.load8_u offset=1 (local.get $d)))))))
        (else
          (i32.store (local.get $a) (i32.rem_u (local.get $c) (i32.load8_u offset=2 (local.get $d))))
          (i32.store offset=4 (local.get $a) (i32.add (global.get $bcnt) (i32.load8_u offset=1 (local.get $d))))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l))))

(func $WI_Start (local $i i32)
  (global.set $accelerate (i32.const 0)) (global.set $wicount (i32.const 0)) (global.set $bcnt (i32.const 0))
  (if (i32.and (i32.ne (global.get $gamemode) (i32.const @retail)) (i32.gt_s (global.get $wbepsd) (i32.const 2))) (then (global.set $wbepsd (i32.sub (global.get $wbepsd) (i32.const 3)))))
  (global.set $wistate (i32.const @WI_StatCount)) (global.set $stepstate (i32.const 1)) (global.set $cntpause (i32.const 35))
  (global.set $cnttime (i32.const -1)) (global.set $cntpar (i32.const -1))
  (memory.fill (i32.const @wicnt) (select (i32.const 0) (i32.const 255) (global.get $netgame)) (i32.const 64))
  (if (i32.and (i32.ne (global.get $netgame) (i32.const 0)) (i32.eqz (global.get $deathmatch))) (then
    (loop $l (if (call $ingame (local.get $i)) (then (global.set $dofrags (i32.add (global.get $dofrags) (call $WI_fragSum (local.get $i))))))
      (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))
    (global.set $dofrags (i32.ne (global.get $dofrags) (i32.const 0)))))
  (call $WI_initAnimatedBack))

(func $uisound (param $s i32) (call $S_StartSound (i32.const 0) (local.get $s)))
(func $tickpistol (if (i32.eqz (i32.and (global.get $bcnt) (i32.const 3))) (then (call $uisound (i32.const @sfx_pistol)))))
(func $WI_initNoState (global.set $wistate (i32.const @WI_NoState)) (global.set $accelerate (i32.const 0)) (global.set $wicount (i32.const 10)))
(func $afterstats
  (if (i32.eq (global.get $gamemode) (i32.const @commercial)) (then (call $WI_initNoState) (return)))
  (global.set $wistate (i32.const @WI_ShowNextLoc)) (global.set $accelerate (i32.const 0)) (global.set $wicount (i32.const 140)) (call $WI_initAnimatedBack))
(func $wipause
  (global.set $cntpause (i32.sub (global.get $cntpause) (i32.const 1)))
  (if (i32.eqz (global.get $cntpause)) (then (global.set $stepstate (i32.add (global.get $stepstate) (i32.const 1))) (global.set $cntpause (i32.const 35)))))
;; counts kind k up by 'step' for one player; returns 1 while below the target
(func $countup (param $k i32) (param $i i32) (param $step i32) (result i32) (local $a i32) (local $t i32)
  (local.set $a (call $cnt (local.get $k) (local.get $i))) (local.set $t (call $witarget (local.get $k) (local.get $i)))
  (i32.store (local.get $a) (i32.add (i32.load (local.get $a)) (local.get $step)))
  (if (i32.ge_s (i32.load (local.get $a)) (local.get $t)) (then (i32.store (local.get $a) (local.get $t)) (return (i32.const 0))))
  (i32.const 1))
(func $settargets (local $i i32) (local $k i32)
  (loop $l
    (if (call $ingame (local.get $i)) (then
      (local.set $k (i32.const 0))
      (loop $m (i32.store (call $cnt (local.get $k) (local.get $i)) (call $witarget (local.get $k) (local.get $i))) (br_if $m (i32.lt_u (local.tee $k (i32.add (local.get $k) (i32.const 1))) (i32.const 4))))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4)))))

(func $WI_updateStats (local $t i32) (local $p i32)
  (call $WI_updateAnimatedBack)
  (local.set $t (i32.div_s (global.get $leveltime) (i32.const 35))) (local.set $p (i32.div_s (global.get $wbpartime) (i32.const 35)))
  (if (i32.and (global.get $accelerate) (i32.ne (global.get $stepstate) (i32.const 10))) (then
    (global.set $accelerate (i32.const 0)) (call $settargets) (global.set $cnttime (local.get $t)) (global.set $cntpar (local.get $p))
    (call $uisound (i32.const @sfx_barexp)) (global.set $stepstate (i32.const 10))))
  (if (i32.and (global.get $stepstate) (i32.const 1)) (then (call $wipause) (return)))
  (if (i32.eq (global.get $stepstate) (i32.const 10)) (then (if (global.get $accelerate) (then (call $uisound (i32.const @sfx_sgcock)) (call $afterstats))) (return)))
  (call $tickpistol)
  (if (i32.eq (global.get $stepstate) (i32.const 8))
    (then
      (global.set $cnttime (call $min (local.get $t) (i32.add (global.get $cnttime) (i32.const 3))))
      (global.set $cntpar (call $min (local.get $p) (i32.add (global.get $cntpar) (i32.const 3))))
      (if (i32.and (i32.ge_s (global.get $cntpar) (local.get $p)) (i32.ge_s (global.get $cnttime) (local.get $t))) (then (call $uisound (i32.const @sfx_barexp)) (global.set $stepstate (i32.const 9)))))
    (else (if (i32.eqz (call $countup (i32.sub (i32.shr_u (global.get $stepstate) (i32.const 1)) (i32.const 1)) (global.get $consoleplayer) (i32.const 2))) (then
      (call $uisound (i32.const @sfx_barexp)) (global.set $stepstate (i32.add (global.get $stepstate) (i32.const 1))))))))

(func $WI_updateNetgameStats (local $i i32) (local $k i32) (local $more i32)
  (call $WI_updateAnimatedBack)
  (if (i32.and (global.get $accelerate) (i32.ne (global.get $stepstate) (i32.const 10))) (then
    (global.set $accelerate (i32.const 0)) (call $settargets) (call $uisound (i32.const @sfx_barexp)) (global.set $stepstate (i32.const 10))))
  (if (i32.and (global.get $stepstate) (i32.const 1)) (then (call $wipause) (return)))
  (if (i32.eq (global.get $stepstate) (i32.const 10)) (then (if (global.get $accelerate) (then (call $uisound (i32.const @sfx_sgcock)) (call $afterstats))) (return)))
  (call $tickpistol)
  (local.set $k (i32.sub (i32.shr_u (global.get $stepstate) (i32.const 1)) (i32.const 1)))
  (loop $l (if (call $ingame (local.get $i)) (then (local.set $more (i32.or (local.get $more) (call $countup (local.get $k) (local.get $i) (select (i32.const 1) (i32.const 2) (i32.eq (local.get $k) (i32.const 3))))))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))
  (if (i32.eqz (local.get $more)) (then
    (call $uisound (select (i32.const @sfx_pldeth) (i32.const @sfx_barexp) (i32.eq (local.get $k) (i32.const 3))))
    (global.set $stepstate (i32.add (global.get $stepstate) (select (i32.const 3) (i32.const 1) (i32.and (i32.eq (local.get $k) (i32.const 2)) (i32.eqz (global.get $dofrags)))))))))

;; deathmatch: the 4x4 frag matrix counts up in wicnt (row i, column j)
(func $WI_updateDeathmatchStats (local $i i32) (local $j i32) (local $a i32) (local $f i32) (local $more i32)
  (call $WI_updateAnimatedBack)
  (if (i32.and (global.get $stepstate) (i32.const 1)) (then
    (if (i32.eqz (global.get $accelerate)) (then (call $wipause) (return)))))
  (if (i32.and (i32.eq (global.get $stepstate) (i32.const 4)) (i32.ne (global.get $accelerate) (i32.const 0))) (then (call $uisound (i32.const @sfx_slop)) (call $afterstats) (return)))
  (if (i32.eq (global.get $stepstate) (i32.const 4)) (then (return)))
  (if (i32.eqz (global.get $accelerate)) (then (call $tickpistol)))
  (loop $l
    (local.set $a (call $cnt (i32.shr_u (local.get $i) (i32.const 2)) (i32.and (local.get $i) (i32.const 3)))) (local.set $f (call $fragof (i32.shr_u (local.get $i) (i32.const 2)) (i32.and (local.get $i) (i32.const 3))))
    (if (global.get $accelerate) (then (i32.store (local.get $a) (local.get $f)))
      (else (if (i32.ne (i32.load (local.get $a)) (call $max (i32.const -99) (call $min (i32.const 99) (local.get $f)))) (then
        (i32.store (local.get $a) (i32.add (i32.load (local.get $a)) (select (i32.const -1) (i32.const 1) (i32.lt_s (local.get $f) (i32.const 0))))) (local.set $more (i32.const 1))))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 16))))
  (if (i32.eqz (local.get $more)) (then
    (call $uisound (i32.const @sfx_barexp))
    (global.set $stepstate (select (i32.const 4) (i32.add (global.get $stepstate) (i32.const 1)) (global.get $accelerate))) (global.set $accelerate (i32.const 0)))))

(func $accelbutton (param $p i32) (param $bit i32) (param $fld i32)
  (local.set $fld (i32.add (local.get $p) (local.get $fld)))
  (if (i32.and (i32.load offset=@pl.buttons (local.get $p)) (local.get $bit))
    (then (if (i32.eqz (i32.load (local.get $fld))) (then (global.set $accelerate (i32.const 1)))) (i32.store (local.get $fld) (i32.const 1)))
    (else (i32.store (local.get $fld) (i32.const 0)))))
(func $WI_Ticker (local $i i32)
  (global.set $bcnt (i32.add (global.get $bcnt) (i32.const 1)))
  (if (i32.eq (global.get $bcnt) (i32.const 1)) (then (call $S_ChangeMusic (select (i32.const @mus_dm2int) (i32.const @mus_inter) (i32.eq (global.get $gamemode) (i32.const @commercial))) (i32.const 1))))
  (loop $l
    (if (call $ingame (local.get $i)) (then
      (call $accelbutton (call $player (local.get $i)) (i32.const 1) (i32.const @pl.attackdown)) (call $accelbutton (call $player (local.get $i)) (i32.const 2) (i32.const @pl.usedown))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))
  (if (i32.eq (global.get $wistate) (i32.const @WI_StatCount)) (then
    (if (global.get $deathmatch) (then (call $WI_updateDeathmatchStats)) (else (if (global.get $netgame) (then (call $WI_updateNetgameStats)) (else (call $WI_updateStats)))))
    (return)))
  (call $WI_updateAnimatedBack)
  (global.set $wicount (i32.sub (global.get $wicount) (i32.const 1)))
  (if (i32.eq (global.get $wistate) (i32.const @WI_ShowNextLoc))
    (then (if (i32.or (i32.eqz (global.get $wicount)) (global.get $accelerate)) (then (call $WI_initNoState)) (else (global.set $pointeron (i32.lt_u (i32.and (global.get $wicount) (i32.const 31)) (i32.const 20))))))
    (else (if (i32.eqz (global.get $wicount)) (then (call $G_WorldDone))))))

;; ------------------------------------------------------------- finale
(func $fintext (param $flat i64) (param $s i32) (global.set $finaleflat (local.get $flat)) (global.set $finaletext (call $str (local.get $s))))
(func $F_StartFinale (local $m i32)
  (global.set $gameaction (i32.const 0)) (global.set $gamestate (i32.const @GS_FINALE)) (global.set $viewactive (i32.const 0)) (global.set $automapactive (i32.const 0))
  (global.set $finalestage (i32.const 0)) (global.set $finalecount (i32.const 0))
  (if (i32.ne (global.get $gamemode) (i32.const @commercial)) (then
    (call $S_ChangeMusic (i32.const @mus_victor) (i32.const 1)) (local.set $m (global.get $gameepisode))
    (call $fintext (i64.const @'FLOOR4_8') (i32.const @STR_E1TEXT))
    (if (i32.eq (local.get $m) (i32.const 2)) (then (call $fintext (i64.const @'SFLR6_1') (i32.const @STR_E2TEXT))))
    (if (i32.eq (local.get $m) (i32.const 3)) (then (call $fintext (i64.const @'MFLR8_4') (i32.const @STR_E3TEXT))))
    (if (i32.eq (local.get $m) (i32.const 4)) (then (call $fintext (i64.const @'MFLR8_3') (i32.const @STR_E4TEXT))))
    (return)))
  (call $S_ChangeMusic (i32.const @mus_read_m) (i32.const 1)) (local.set $m (global.get $gamemap))
  (call $fintext (i64.const @'SLIME16') (i32.const @STR_C1TEXT))
  (if (i32.eq (local.get $m) (i32.const 11)) (then (call $fintext (i64.const @'RROCK14') (i32.const @STR_C2TEXT))))
  (if (i32.eq (local.get $m) (i32.const 20)) (then (call $fintext (i64.const @'RROCK07') (i32.const @STR_C3TEXT))))
  (if (i32.eq (local.get $m) (i32.const 30)) (then (call $fintext (i64.const @'RROCK17') (i32.const @STR_C4TEXT))))
  (if (i32.eq (local.get $m) (i32.const 15)) (then (call $fintext (i64.const @'RROCK13') (i32.const @STR_C5TEXT))))
  (if (i32.eq (local.get $m) (i32.const 31)) (then (call $fintext (i64.const @'RROCK19') (i32.const @STR_C6TEXT)))))

(func $strlen (param $s i32) (result i32) (local $n i32)
  (block $e (loop $l (br_if $e (i32.eqz (i32.load8_u (i32.add (local.get $s) (local.get $n))))) (local.set $n (i32.add (local.get $n) (i32.const 1))) (br $l))) (local.get $n))
(func $F_Ticker (local $i i32)
  (if (i32.and (i32.eq (global.get $gamemode) (i32.const @commercial)) (i32.gt_s (global.get $finalecount) (i32.const 50))) (then
    (block $e (loop $l
      (if (i32.load offset=@pl.buttons (call $player (local.get $i))) (then
        (if (i32.eq (global.get $gamemap) (i32.const 30)) (then (call $F_StartCast)) (else (global.set $gameaction (i32.const @ga_worlddone)))) (br $e)))
      (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4)))))))
  (global.set $finalecount (i32.add (global.get $finalecount) (i32.const 1)))
  (if (i32.eq (global.get $finalestage) (i32.const 2)) (then (call $F_CastTicker) (return)))
  (if (i32.eq (global.get $gamemode) (i32.const @commercial)) (then (return)))
  (if (i32.and (i32.eqz (global.get $finalestage)) (i32.gt_s (global.get $finalecount) (i32.add (i32.mul (call $strlen (global.get $finaletext)) (i32.const 3)) (i32.const 250)))) (then
    (global.set $finalecount (i32.const 0)) (global.set $finalestage (i32.const 1)) (global.set $wipegamestate (i32.const -1))
    (if (i32.eq (global.get $gameepisode) (i32.const 3)) (then (call $S_ChangeMusic (i32.const @mus_bunny) (i32.const 0)))))))

(func $castinfo (result i32) (i32.add (i32.const @mobjinfo) (i32.mul (i32.load offset=@castorder (i32.shl (global.get $castnum) (i32.const 2))) (i32.const @mi.SIZE))))
(func $casttic (global.set $casttics (i32.load offset=@st.tics (call $state (global.get $caststate)))))
(func $F_StartCast
  (global.set $wipegamestate (i32.const -1)) (global.set $castnum (i32.const 0)) (global.set $caststate (i32.load offset=@mi.seestate (call $castinfo))) (call $casttic)
  (global.set $castdeath (i32.const 0)) (global.set $finalestage (i32.const 2)) (global.set $castframes (i32.const 0)) (global.set $castonmelee (i32.const 0)) (global.set $castattacking (i32.const 0))
  (call $S_ChangeMusic (i32.const @mus_evil) (i32.const 1)))
(func $castattack (result i32) (if (result i32) (global.get $castonmelee) (then (i32.load offset=@mi.meleestate (call $castinfo))) (else (i32.load offset=@mi.missilestate (call $castinfo)))))
(func $F_CastTicker (local $st i32) (local $i i32) (local $stop i32)
  (global.set $casttics (i32.sub (global.get $casttics) (i32.const 1)))
  (if (i32.gt_s (global.get $casttics) (i32.const 0)) (then (return)))
  (local.set $st (call $state (global.get $caststate)))
  (if (i32.or (i32.eq (i32.load offset=@st.tics (local.get $st)) (i32.const -1)) (i32.eqz (i32.load offset=@st.next (local.get $st))))
    (then
      (global.set $castnum (i32.rem_u (i32.add (global.get $castnum) (i32.const 1)) (i32.const 17))) (global.set $castdeath (i32.const 0))
      (if (i32.load offset=@mi.seesound (call $castinfo)) (then (call $uisound (i32.load offset=@mi.seesound (call $castinfo)))))
      (global.set $caststate (i32.load offset=@mi.seestate (call $castinfo))) (global.set $castframes (i32.const 0)))
    (else
      (if (i32.eq (global.get $caststate) (i32.const @S_PLAY_ATK1)) (then (local.set $stop (i32.const 1)))
      (else
        (global.set $caststate (i32.load offset=@st.next (local.get $st))) (global.set $castframes (i32.add (global.get $castframes) (i32.const 1)))
        (loop $l
          (if (i32.eq (i32.load offset=@castsounds (i32.shl (local.get $i) (i32.const 3))) (global.get $caststate)) (then (call $uisound (i32.load offset=@castsounds.sfx (i32.shl (local.get $i) (i32.const 3))))))
          (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 26))))))))
  (if (i32.eqz (local.get $stop)) (then
    (if (i32.eq (global.get $castframes) (i32.const 12)) (then
      (global.set $castattacking (i32.const 1)) (global.set $caststate (call $castattack)) (global.set $castonmelee (i32.xor (global.get $castonmelee) (i32.const 1)))
      (if (i32.eqz (global.get $caststate)) (then (global.set $caststate (call $castattack))))))
    (if (global.get $castattacking) (then (local.set $stop (i32.or (i32.eq (global.get $castframes) (i32.const 24)) (i32.eq (global.get $caststate) (i32.load offset=@mi.seestate (call $castinfo)))))))))
  (if (local.get $stop) (then (global.set $castattacking (i32.const 0)) (global.set $castframes (i32.const 0)) (global.set $caststate (i32.load offset=@mi.seestate (call $castinfo)))))
  (call $casttic)
  (if (i32.eq (global.get $casttics) (i32.const -1)) (then (global.set $casttics (i32.const 15)))))
(func $F_CastResponder (result i32)
  (if (i32.ne (global.get $finalestage) (i32.const 2)) (then (return (i32.const 0))))
  (if (global.get $castdeath) (then (return (i32.const 1))))
  (global.set $castdeath (i32.const 1)) (global.set $caststate (i32.load offset=@mi.deathstate (call $castinfo))) (call $casttic) (global.set $castframes (i32.const 0)) (global.set $castattacking (i32.const 0))
  (if (i32.load offset=@mi.deathsound (call $castinfo)) (then (call $uisound (i32.load offset=@mi.deathsound (call $castinfo)))))
  (i32.const 1))
