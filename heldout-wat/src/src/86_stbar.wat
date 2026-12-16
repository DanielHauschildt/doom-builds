;; ===================================================================
;; Status bar (st_stuff, st_lib): incremental drawing over the screen4 background
;; ===================================================================
(global $st_firsttime (mut i32) (i32.const 1)) (global $st_faceindex (mut i32) (i32.const 0)) (global $st_palette (mut i32) (i32.const -1))
(global $st_oldhealth (mut i32) (i32.const -1)) (global $st_facecount (mut i32) (i32.const 0)) (global $st_random (mut i32) (i32.const 0))
(global $st_priority (mut i32) (i32.const 0)) (global $st_lastattack (mut i32) (i32.const -1))
(global $st_lastcalc (mut i32) (i32.const 0)) (global $st_calchealth (mut i32) (i32.const -1))
(global $st_on (mut i32) (i32.const 1)) (global $curpal (mut i32) (i32.const 0)) (global $usegamma (mut i32) (i32.const 0))

(func $pic (param $i i32) (result i32) (i32.load offset=@pics (i32.shl (local.get $i) (i32.const 2))))
(func $setpic (param $i i32) (param $n i64) (i32.store offset=@pics (i32.shl (local.get $i) (i32.const 2)) (call $W_LumpName (local.get $n))))
(func $cplayer (result i32) (call $player (global.get $consoleplayer)))
;; name with value v added to character at position pos
(func $nname (param $n i64) (param $pos i32) (param $v i32) (result i64)
  (i64.add (local.get $n) (i64.shl (i64.extend_i32_u (local.get $v)) (i64.extend_i32_u (i32.shl (local.get $pos) (i32.const 3))))))

(func $ST_Init (local $i i32) (local $f i32)
  (loop $l (call $setpic (local.get $i) (call $nname (i64.const @'STTNUM0') (i32.const 6) (local.get $i)))
    (call $setpic (i32.add (local.get $i) (i32.const @P_SHORT)) (call $nname (i64.const @'STYSNUM0') (i32.const 7) (local.get $i)))
    (if (i32.lt_u (local.get $i) (i32.const 6)) (then
      (call $setpic (i32.add (local.get $i) (i32.const @P_KEYS)) (call $nname (i64.const @'STKEYS0') (i32.const 6) (local.get $i)))
      (call $setpic (i32.add (local.get $i) (i32.const @P_GREY)) (call $nname (i64.const @'STGNUM2') (i32.const 6) (local.get $i)))))
    (if (i32.lt_u (local.get $i) (i32.const 5)) (then
      (local.set $f (i32.add (i32.const @P_FACES) (i32.shl (local.get $i) (i32.const 3))))
      (call $setpic (local.get $f) (call $nname (i64.const @'STFST00') (i32.const 5) (local.get $i)))
      (call $setpic (i32.add (local.get $f) (i32.const 1)) (call $nname (i64.const @'STFST01') (i32.const 5) (local.get $i)))
      (call $setpic (i32.add (local.get $f) (i32.const 2)) (call $nname (i64.const @'STFST02') (i32.const 5) (local.get $i)))
      (call $setpic (i32.add (local.get $f) (i32.const 3)) (call $nname (i64.const @'STFTR00') (i32.const 5) (local.get $i)))
      (call $setpic (i32.add (local.get $f) (i32.const 4)) (call $nname (i64.const @'STFTL00') (i32.const 5) (local.get $i)))
      (call $setpic (i32.add (local.get $f) (i32.const 5)) (call $nname (i64.const @'STFOUCH0') (i32.const 7) (local.get $i)))
      (call $setpic (i32.add (local.get $f) (i32.const 6)) (call $nname (i64.const @'STFEVL0') (i32.const 6) (local.get $i)))
      (call $setpic (i32.add (local.get $f) (i32.const 7)) (call $nname (i64.const @'STFKILL0') (i32.const 7) (local.get $i)))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 10))))
  (call $setpic (i32.const 72) (i64.const @'STFGOD0')) (call $setpic (i32.const 73) (i64.const @'STFDEAD0'))
  (call $setpic (i32.const @P_PRCNT) (i64.const @'STTPRCNT')) (call $setpic (i32.const @P_MINUS) (i64.const @'STTMINUS'))
  (call $setpic (i32.const @P_ARMS) (i64.const @'STARMS')) (call $setpic (i32.const @P_BAR) (i64.const @'STBAR')) (call $setpic (i32.const @P_FB) (i64.const @'STFB0'))
  (local.set $i (i32.const 33))
  (loop $l (call $setpic (i32.add (local.get $i) (i32.const 47))       ;; STCFN033..095
      (call $nname (call $nname (call $nname (i64.const @'STCFN000') (i32.const 7) (i32.rem_u (local.get $i) (i32.const 10))) (i32.const 6) (i32.rem_u (i32.div_u (local.get $i) (i32.const 10)) (i32.const 10))) (i32.const 5) (i32.div_u (local.get $i) (i32.const 100))))
    (br_if $l (i32.le_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 95)))))

(func $ST_Start (local $p i32)
  (local.set $p (call $cplayer))
  (global.set $curpal (i32.const 0)) (global.set $st_firsttime (i32.const 1)) (global.set $st_on (i32.const 1)) (global.set $st_faceindex (i32.const 0))
  (global.set $st_palette (i32.const -1)) (global.set $st_oldhealth (i32.const -1))
  (memory.copy (i32.const @oldweapons) (i32.add (local.get $p) (i32.const @pl.weaponowned)) (i32.const 36))
  (memory.fill (i32.const @keyboxes) (i32.const 255) (i32.const 12)) (memory.fill (i32.const @oldicon) (i32.const 255) (i32.const 40)))

(func $painoffset (result i32) (local $h i32)
  (local.set $h (call $min (i32.load offset=@pl.health (call $cplayer)) (i32.const 100)))
  (if (i32.ne (local.get $h) (global.get $st_calchealth)) (then
    (global.set $st_lastcalc (i32.shl (i32.div_s (i32.mul (i32.sub (i32.const 100) (local.get $h)) (i32.const 5)) (i32.const 101)) (i32.const 3)))
    (global.set $st_calchealth (local.get $h))))
  (global.get $st_lastcalc))
(func $face (param $prio i32) (param $count i32) (param $idx i32)
  (global.set $st_priority (local.get $prio)) (global.set $st_facecount (local.get $count)) (global.set $st_faceindex (local.get $idx)))

(func $ST_Ticker (local $p i32) (local $i i32) (local $o i32) (local $grin i32) (local $m i32) (local $a i32) (local $bad i32) (local $ang i32) (local $d i32)
  (global.set $st_random (call $M_Random))
  (local.set $p (call $cplayer))
  (loop $l (local.set $o (i32.shl (local.get $i) (i32.const 2)))
    (i32.store offset=@keyboxes (local.get $o) (if (result i32) (i32.load offset=@pl.skulls (i32.add (local.get $p) (local.get $o))) (then (i32.add (local.get $i) (i32.const 3)))
      (else (select (local.get $i) (i32.const -1) (i32.load offset=@pl.cards (i32.add (local.get $p) (local.get $o)))))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 3))))
  ;; face
  (if (i32.and (i32.lt_s (global.get $st_priority) (i32.const 10)) (i32.eqz (i32.load offset=@pl.health (local.get $p))))
    (then (call $face (i32.const 9) (i32.const 1) (i32.const 41))))
  (if (i32.and (i32.lt_s (global.get $st_priority) (i32.const 9)) (i32.ne (i32.load offset=@pl.bonuscount (local.get $p)) (i32.const 0))) (then
    (local.set $o (i32.const 0))
    (loop $l
      (local.set $i (i32.load offset=@pl.weaponowned (i32.add (local.get $p) (local.get $o))))
      (if (i32.ne (i32.load offset=@oldweapons (local.get $o)) (local.get $i)) (then
        (local.set $grin (i32.const 1)) (i32.store offset=@oldweapons (local.get $o) (local.get $i))))
      (br_if $l (i32.lt_u (local.tee $o (i32.add (local.get $o) (i32.const 4))) (i32.const 36))))
    (if (local.get $grin) (then (call $face (i32.const 8) (i32.const 70) (i32.add (call $painoffset) (i32.const 6)))))))
  (local.set $a (i32.load offset=@pl.attacker (local.get $p))) (local.set $m (i32.load offset=@pl.mo (local.get $p)))
  (if (i32.and (i32.lt_s (global.get $st_priority) (i32.const 8)) (i32.and (i32.ne (i32.load offset=@pl.damagecount (local.get $p)) (i32.const 0))
      (i32.and (i32.ne (local.get $a) (i32.const 0)) (i32.ne (local.get $a) (local.get $m))))) (then
    (if (i32.gt_s (i32.sub (i32.load offset=@pl.health (local.get $p)) (global.get $st_oldhealth)) (i32.const 20))
      (then (call $face (i32.const 7) (i32.const 35) (i32.add (call $painoffset) (i32.const 5))))
    (else
      (local.set $bad (call $PointToAngle (i32.load offset=@mo.x (local.get $m)) (i32.load offset=@mo.y (local.get $m)) (i32.load offset=@mo.x (local.get $a)) (i32.load offset=@mo.y (local.get $a))))
      (local.set $ang (i32.load offset=@mo.angle (local.get $m)))
      (if (i32.gt_u (local.get $bad) (local.get $ang))
        (then (local.set $d (i32.sub (local.get $bad) (local.get $ang))) (local.set $i (i32.gt_u (local.get $d) (i32.const @ANG180))))
        (else (local.set $d (i32.sub (local.get $ang) (local.get $bad))) (local.set $i (i32.le_u (local.get $d) (i32.const @ANG180)))))
      (call $face (i32.const 7) (i32.const 35) (i32.add (call $painoffset)
        (select (i32.const 7) (select (i32.const 3) (i32.const 4) (local.get $i)) (i32.lt_u (local.get $d) (i32.const @ANG45)))))))))
  (if (i32.and (i32.lt_s (global.get $st_priority) (i32.const 7)) (i32.ne (i32.load offset=@pl.damagecount (local.get $p)) (i32.const 0))) (then
    (if (i32.gt_s (i32.sub (i32.load offset=@pl.health (local.get $p)) (global.get $st_oldhealth)) (i32.const 20))
      (then (call $face (i32.const 7) (i32.const 35) (i32.add (call $painoffset) (i32.const 5))))
      (else (call $face (i32.const 6) (i32.const 35) (i32.add (call $painoffset) (i32.const 7)))))))
  (if (i32.lt_s (global.get $st_priority) (i32.const 6)) (then
    (if (i32.load offset=@pl.attackdown (local.get $p)) (then
      (if (i32.eq (global.get $st_lastattack) (i32.const -1)) (then (global.set $st_lastattack (i32.const 70)))
      (else (global.set $st_lastattack (i32.sub (global.get $st_lastattack) (i32.const 1)))
        (if (i32.eqz (global.get $st_lastattack)) (then
          (call $face (i32.const 5) (i32.const 1) (i32.add (call $painoffset) (i32.const 7))) (global.set $st_lastattack (i32.const 1)))))))
    (else (global.set $st_lastattack (i32.const -1))))))
  (if (i32.and (i32.lt_s (global.get $st_priority) (i32.const 5)) (i32.or (i32.and (i32.load offset=@pl.cheats (local.get $p)) (i32.const 2)) (i32.ne (i32.load offset=@pl.powers (local.get $p)) (i32.const 0))))
    (then (call $face (i32.const 4) (i32.const 1) (i32.const 40))))
  (if (i32.eqz (global.get $st_facecount))
    (then (call $face (i32.const 0) (i32.const 17) (i32.add (call $painoffset) (i32.rem_u (global.get $st_random) (i32.const 3))))))
  (global.set $st_facecount (i32.sub (global.get $st_facecount) (i32.const 1)))
  (global.set $st_oldhealth (i32.load offset=@pl.health (local.get $p))))

;; restore a rectangle from the bar background
(func $sterase (param $x i32) (param $y i32) (param $w i32) (param $h i32) (local $o i32)
  (local.set $o (i32.add (i32.mul (i32.sub (local.get $y) (i32.const 168)) (i32.const 320)) (local.get $x)))
  (call $copyrect (i32.add (i32.const @screens.bar) (local.get $o)) (i32.add (i32.const @screen4) (local.get $o)) (local.get $w) (local.get $h)))
(func $stpatch (param $x i32) (param $y i32) (param $p i32) (call $V_DrawPatch (local.get $x) (local.get $y) (i32.const @screens) (local.get $p)))

(func $stnum (param $x i32) (param $y i32) (param $w i32) (param $set i32) (param $n i32) (local $pw i32) (local $neg i32)
  (local.set $neg (i32.lt_s (local.get $n) (i32.const 0)))
  (if (local.get $neg) (then (local.set $n (i32.sub (i32.const 0) (call $max (local.get $n) (select (i32.const -9) (i32.const -99) (i32.eq (local.get $w) (i32.const 2))))))))
  (local.set $pw (call $pw (call $pic (local.get $set))))
  (call $sterase (i32.sub (local.get $x) (i32.mul (local.get $w) (local.get $pw))) (local.get $y) (i32.mul (local.get $w) (local.get $pw)) (call $ph (call $pic (local.get $set))))
  (if (i32.eq (local.get $n) (i32.const 1994)) (then (return)))
  (if (i32.eqz (local.get $n)) (then (call $stpatch (i32.sub (local.get $x) (local.get $pw)) (local.get $y) (call $pic (local.get $set)))))
  (block $e (loop $l
    (br_if $e (i32.eqz (local.get $n))) (br_if $e (i32.eqz (local.get $w)))
    (local.set $w (i32.sub (local.get $w) (i32.const 1))) (local.set $x (i32.sub (local.get $x) (local.get $pw)))
    (call $stpatch (local.get $x) (local.get $y) (call $pic (i32.add (local.get $set) (i32.rem_s (local.get $n) (i32.const 10)))))
    (local.set $n (i32.div_s (local.get $n) (i32.const 10))) (br $l)))
  (if (local.get $neg) (then (call $stpatch (i32.sub (local.get $x) (i32.const 8)) (local.get $y) (call $pic (i32.const @P_MINUS))))))
(func $stpercent (param $x i32) (param $n i32) (param $refresh i32)
  (if (local.get $refresh) (then (call $stpatch (local.get $x) (i32.const 171) (call $pic (i32.const @P_PRCNT)))))
  (call $stnum (local.get $x) (i32.const 171) (i32.const 3) (i32.const @P_TALL) (local.get $n)))

;; multi icon: slot remembers the drawn index; pic0/pic1 address the patch list as base + index*step
(func $sticon (param $slot i32) (param $x i32) (param $y i32) (param $idx i32) (param $base i32) (param $step i32) (param $refresh i32) (local $o i32) (local $p i32)
  (local.set $o (i32.add (i32.const @oldicon) (i32.shl (local.get $slot) (i32.const 2))))
  (if (i32.eq (local.get $idx) (i32.const -1)) (then (return)))
  (if (i32.eqz (i32.or (local.get $refresh) (i32.ne (i32.load (local.get $o)) (local.get $idx)))) (then (return)))
  (if (i32.ne (i32.load (local.get $o)) (i32.const -1)) (then
    (local.set $p (call $pic (i32.add (local.get $base) (i32.mul (i32.load (local.get $o)) (local.get $step)))))
    (call $sterase (i32.sub (local.get $x) (call $pleft (local.get $p))) (i32.sub (local.get $y) (call $ptop (local.get $p))) (call $pw (local.get $p)) (call $ph (local.get $p)))))
  (call $stpatch (local.get $x) (local.get $y) (call $pic (i32.add (local.get $base) (i32.mul (local.get $idx) (local.get $step)))))
  (i32.store (local.get $o) (local.get $idx)))

(func $ammorow (param $y i32) (param $o i32) (local $p i32)
  (local.set $p (i32.add (call $cplayer) (i32.shl (local.get $o) (i32.const 2))))
  (call $stnum (i32.const 288) (local.get $y) (i32.const 3) (i32.const @P_SHORT) (i32.load offset=@pl.ammo (local.get $p)))
  (call $stnum (i32.const 314) (local.get $y) (i32.const 3) (i32.const @P_SHORT) (i32.load offset=@pl.maxammo (local.get $p))))

(func $ST_drawWidgets (param $r i32) (local $p i32) (local $a i32) (local $i i32)
  (local.set $p (call $cplayer))
  (local.set $a (i32.load offset=@weaponinfo (i32.mul (i32.load offset=@pl.readyweapon (local.get $p)) (i32.const 24))))
  (call $stnum (i32.const 44) (i32.const 171) (i32.const 3) (i32.const @P_TALL)
    (if (result i32) (i32.ge_u (local.get $a) (i32.const 4)) (then (i32.const 1994)) (else (i32.load offset=@pl.ammo (i32.add (local.get $p) (i32.shl (local.get $a) (i32.const 2)))))))
  (call $ammorow (i32.const 173) (i32.const 0)) (call $ammorow (i32.const 179) (i32.const 1)) (call $ammorow (i32.const 191) (i32.const 2)) (call $ammorow (i32.const 185) (i32.const 3))
  (call $stpercent (i32.const 90) (i32.load offset=@pl.health (local.get $p)) (local.get $r))
  (call $stpercent (i32.const 221) (i32.load offset=@pl.armorpoints (local.get $p)) (local.get $r))
  (if (i32.eqz (global.get $deathmatch)) (then
    (if (local.get $r) (then (call $stpatch (i32.const 104) (i32.const 168) (call $pic (i32.const @P_ARMS)))))
    (loop $l
      (call $sticon (local.get $i) (i32.add (i32.const 111) (i32.mul (i32.rem_u (local.get $i) (i32.const 3)) (i32.const 12))) (i32.add (i32.const 172) (i32.mul (i32.div_u (local.get $i) (i32.const 3)) (i32.const 10)))
        (i32.ne (call $owned (local.get $p) (i32.add (local.get $i) (i32.const 1))) (i32.const 0)) (i32.add (i32.const @P_GREY) (local.get $i)) (i32.const -14) (local.get $r)) ;; grey 26+i, yellow 12+i
      (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 6))))))
  (call $sticon (i32.const 6) (i32.const 143) (i32.const 168) (global.get $st_faceindex) (i32.const @P_FACES) (i32.const 1) (local.get $r))
  (local.set $i (i32.const 0))
  (loop $l
    (call $sticon (i32.add (local.get $i) (i32.const 7)) (i32.const 239) (i32.add (i32.const 171) (i32.mul (local.get $i) (i32.const 10)))
      (i32.load offset=@keyboxes (i32.shl (local.get $i) (i32.const 2))) (i32.const @P_KEYS) (i32.const 1) (local.get $r))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 3))))
  (if (global.get $deathmatch) (then
    (call $stnum (i32.const 138) (i32.const 171) (i32.const 2) (i32.const @P_TALL) (call $stfrags)))))
(func $stfrags (result i32) (local $i i32) (local $f i32) (local $s i32)
  (loop $l
    (local.set $f (call $fragof (global.get $consoleplayer) (local.get $i)))
    (local.set $s (i32.add (local.get $s) (select (i32.sub (i32.const 0) (local.get $f)) (local.get $f) (i32.eq (local.get $i) (global.get $consoleplayer)))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))
  (local.get $s))

(func $ST_doPalette (local $p i32) (local $c i32) (local $b i32) (local $pal i32)
  (local.set $p (call $cplayer)) (local.set $c (i32.load offset=@pl.damagecount (local.get $p)))
  (if (i32.load offset=@pl.power_strength (local.get $p)) (then
    (local.set $c (call $max (local.get $c) (i32.sub (i32.const 12) (i32.shr_s (i32.load offset=@pl.power_strength (local.get $p)) (i32.const 6)))))))
  (local.set $b (i32.load offset=@pl.bonuscount (local.get $p)))
  (if (local.get $c) (then (local.set $pal (i32.add (i32.const 1) (call $min (i32.const 7) (i32.shr_s (i32.add (local.get $c) (i32.const 7)) (i32.const 3))))))
  (else (if (local.get $b) (then (local.set $pal (i32.add (i32.const 9) (call $min (i32.const 3) (i32.shr_s (i32.add (local.get $b) (i32.const 7)) (i32.const 3))))))
  (else
    (local.set $c (i32.load offset=@pl.power_ironfeet (local.get $p)))
    (if (i32.or (i32.gt_s (local.get $c) (i32.const 128)) (i32.and (local.get $c) (i32.const 8))) (then (local.set $pal (i32.const 13))))))))
  (if (i32.ne (local.get $pal) (global.get $st_palette)) (then (global.set $st_palette (local.get $pal)) (global.set $curpal (local.get $pal)))))

(func $ST_Drawer (param $fullscreen i32) (param $refresh i32)
  (global.set $st_on (i32.or (i32.eqz (local.get $fullscreen)) (global.get $automapactive)))
  (global.set $st_firsttime (i32.or (global.get $st_firsttime) (local.get $refresh)))
  (call $ST_doPalette)
  (local.set $refresh (global.get $st_firsttime)) (global.set $st_firsttime (i32.const 0))
  (if (i32.eqz (global.get $st_on)) (then (return)))
  (if (local.get $refresh) (then
    (call $V_DrawPatch (i32.const 0) (i32.const 0) (i32.const @screen4) (call $pic (i32.const @P_BAR)))
    (if (global.get $netgame) (then (call $V_DrawPatch (i32.const 143) (i32.const 0) (i32.const @screen4) (call $pic (i32.const @P_FB)))))
    (memory.copy (i32.const @screens.bar) (i32.const @screen4) (i32.const 10240))))
  (call $ST_drawWidgets (local.get $refresh)))
