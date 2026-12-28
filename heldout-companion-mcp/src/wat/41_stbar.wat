;; Status bar, face, colors of the picture (spec 10 §1)

(global $st_firsttime (mut i32) (i32.const 1))
(global $st_statusbaron (mut i32) (i32.const 1))
(global $st_stopped (mut i32) (i32.const 1))
(global $st_palette (mut i32) (i32.const -1))
(global $st_oldhealth (mut i32) (i32.const -1))
(global $st_faceindex (mut i32) (i32.const 0))
(global $st_facecount (mut i32) (i32.const 0))
(global $st_priority (mut i32) (i32.const 0))
(global $st_lastattackdown (mut i32) (i32.const -1))
(global $st_randomnumber (mut i32) (i32.const 0))
(global $st_painhealth (mut i32) (i32.const -1))
(global $st_lastcalc (mut i32) (i32.const 0))
(global $st_fragscount (mut i32) (i32.const 0))
(global $st_armsbg_old (mut i32) (i32.const 0))
(global $st_sbar (mut i32) (i32.const 0))
(global $st_sbarl (mut i32) (i32.const 0))
(global $st_sbarr (mut i32) (i32.const 0))
(global $st_faceback (mut i32) (i32.const 0))
(global $st_percent (mut i32) (i32.const 0))
(global $st_minus (mut i32) (i32.const 0))
(global $st_armsbg (mut i32) (i32.const 0))

(; str ST_STTNUM "STTNUM" ;)
(; str ST_STYSNUM "STYSNUM" ;)
(; str ST_STGNUM "STGNUM" ;)
(; str ST_STTPRCNT "STTPRCNT" ;)
(; str ST_STTMINUS "STTMINUS" ;)
(; str ST_STKEYS "STKEYS" ;)
(; str ST_STARMS "STARMS" ;)
(; str ST_STBAR "STBAR" ;)
(; str ST_STMBARL "STMBARL" ;)
(; str ST_STMBARR "STMBARR" ;)
(; str ST_STFB "STFB" ;)
(; str ST_STFST "STFST" ;)
(; str ST_STFTR "STFTR" ;)
(; str ST_STFTL "STFTL" ;)
(; str ST_STFOUCH "STFOUCH" ;)
(; str ST_STFEVL "STFEVL" ;)
(; str ST_STFKILL "STFKILL" ;)
(; str ST_STFGOD0 "STFGOD0" ;)
(; str ST_STFDEAD0 "STFDEAD0" ;)

;; glue
(func $st_plyr (result i32) (call $player (global.get $consoleplayer)))
;; glue
(func $st_ptr (param $base i32) (param $i i32) (result i32)
  (i32.load (i32.add (local.get $base) (i32.shl (local.get $i) (i32.const 2)))))
;; glue
(func $st_set (param $base i32) (param $i i32) (param $v i32)
  (i32.store (i32.add (local.get $base) (i32.shl (local.get $i) (i32.const 2))) (local.get $v)))

;; glue: the graphics of the bar, read once at the program start
(func $ST_Init
  (local $i i32) (local $j i32) (local $f i32)
  (loop $l
    (call $st_set (i32.const @ST_TALLNUM) (local.get $i) (call $pname (call $mkname (i32.const @STR_ST_STTNUM) (local.get $i) (i32.const 1) (i32.const 0))))
    (call $st_set (i32.const @ST_SHORTNUM) (local.get $i) (call $pname (call $mkname (i32.const @STR_ST_STYSNUM) (local.get $i) (i32.const 1) (i32.const 0))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 10))))
  (global.set $st_percent (call $pname (i32.const @STR_ST_STTPRCNT)))
  (global.set $st_minus (call $ptry (i32.const @STR_ST_STTMINUS)))
  (local.set $i (i32.const 0))
  (loop $l
    (call $st_set (i32.const @ST_KEYS) (local.get $i) (call $pname (call $mkname (i32.const @STR_ST_STKEYS) (local.get $i) (i32.const 1) (i32.const 0))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 6))))
  (global.set $st_armsbg (call $pname (i32.const @STR_ST_STARMS)))
  (local.set $i (i32.const 0))
  (loop $l
    (call $st_set (i32.const @ST_ARMS) (i32.shl (local.get $i) (i32.const 1))
      (call $pname (call $mkname (i32.const @STR_ST_STGNUM) (i32.add (local.get $i) (i32.const 2)) (i32.const 1) (i32.const 0))))
    (call $st_set (i32.const @ST_ARMS) (i32.add (i32.shl (local.get $i) (i32.const 1)) (i32.const 1))
      (call $st_ptr (i32.const @ST_SHORTNUM) (i32.add (local.get $i) (i32.const 2))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 6))))
  (global.set $st_faceback (call $pname (call $mkname (i32.const @STR_ST_STFB) (global.get $consoleplayer) (i32.const 1) (i32.const 0))))
  (global.set $st_sbar (call $ptry (i32.const @STR_ST_STBAR)))
  (if (i32.eqz (global.get $st_sbar))
    (then
      (global.set $st_sbarl (call $pname (i32.const @STR_ST_STMBARL)))
      (global.set $st_sbarr (call $pname (i32.const @STR_ST_STMBARR)))))
  ;; faces: per pain level 3 straight, turned A, turned B, ouch, grin, rage; then god and dead
  (local.set $i (i32.const 0))
  (loop $l
    (local.set $j (i32.const 0))
    (loop $m
      (call $st_set (i32.const @ST_FACES) (local.get $f)
        (call $pname (call $mkname (i32.const @STR_ST_STFST) (i32.add (i32.mul (local.get $i) (i32.const 10)) (local.get $j)) (i32.const 2) (i32.const 0))))
      (local.set $f (i32.add (local.get $f) (i32.const 1)))
      (local.set $j (i32.add (local.get $j) (i32.const 1)))
      (br_if $m (i32.lt_s (local.get $j) (i32.const 3))))
    (call $st_set (i32.const @ST_FACES) (local.get $f) (call $pname (call $mkname (i32.const @STR_ST_STFTR) (i32.mul (local.get $i) (i32.const 10)) (i32.const 2) (i32.const 0))))
    (call $st_set (i32.const @ST_FACES) (i32.add (local.get $f) (i32.const 1)) (call $pname (call $mkname (i32.const @STR_ST_STFTL) (i32.mul (local.get $i) (i32.const 10)) (i32.const 2) (i32.const 0))))
    (call $st_set (i32.const @ST_FACES) (i32.add (local.get $f) (i32.const 2)) (call $pname (call $mkname (i32.const @STR_ST_STFOUCH) (local.get $i) (i32.const 1) (i32.const 0))))
    (call $st_set (i32.const @ST_FACES) (i32.add (local.get $f) (i32.const 3)) (call $pname (call $mkname (i32.const @STR_ST_STFEVL) (local.get $i) (i32.const 1) (i32.const 0))))
    (call $st_set (i32.const @ST_FACES) (i32.add (local.get $f) (i32.const 4)) (call $pname (call $mkname (i32.const @STR_ST_STFKILL) (local.get $i) (i32.const 1) (i32.const 0))))
    (local.set $f (i32.add (local.get $f) (i32.const 5)))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 5))))
  (call $st_set (i32.const @ST_FACES) (i32.const 40) (call $pname (i32.const @STR_ST_STFGOD0)))
  (call $st_set (i32.const @ST_FACES) (i32.const 41) (call $pname (i32.const @STR_ST_STFDEAD0))))

;; spec 10 §1.5: palette 0 and forget the number
(func $ST_Stop
  (if (global.get $st_stopped) (then (return)))
  (call $V_SetPalette (i32.const 0))
  (global.set $st_stopped (i32.const 1)))

;; spec 10 §1.2, §1.4: the local player's body was created
(func $ST_Start
  (local $i i32) (local $p i32)
  (if (i32.eqz (global.get $st_stopped)) (then (call $ST_Stop)))
  (local.set $p (call $st_plyr))
  (global.set $st_firsttime (i32.const 1))
  (global.set $st_statusbaron (i32.const 1))
  (global.set $st_faceindex (i32.const 0))
  (global.set $st_palette (i32.const -1))
  (global.set $st_oldhealth (i32.const -1))
  (loop $l
    (call $st_set (i32.const @ST_OLDWEAPONS) (local.get $i) (call $st_ptr (i32.add (local.get $p) (i32.const @PL_WEAPONS)) (local.get $i)))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 9))))
  (local.set $i (i32.const 0))
  (loop $l
    (call $st_set (i32.const @ST_KEYBOXES) (local.get $i) (i32.const -1))
    (call $st_set (i32.const @ST_KEYS_OLD) (local.get $i) (i32.const -1))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 3))))
  (local.set $i (i32.const 0))
  (loop $l
    (call $st_set (i32.const @ST_ARMS_OLD) (local.get $i) (i32.const -1))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 6))))
  (i32.store (i32.const @ST_FACE_OLD) (i32.const -1))
  (global.set $st_armsbg_old (i32.const 0))
  (global.set $st_stopped (i32.const 0)))

;; spec 10 §1.2: the automap was opened
(func $ST_AutomapOpened (global.set $st_firsttime (i32.const 1)))

;; glue: the cheats of the bar are handled in 14_game.wat; nothing is used up here
(func $ST_Responder (param $ev i32) (result i32) (i32.const 0))

;; spec 10 §1.4: pain level × 8
(func $st_painoffset (result i32)
  (local $h i32)
  (local.set $h (i32.load offset=@PL_HEALTH (call $st_plyr)))
  (if (i32.gt_s (local.get $h) (i32.const 100)) (then (local.set $h (i32.const 100))))
  (if (i32.ne (local.get $h) (global.get $st_painhealth))
    (then
      (global.set $st_lastcalc (i32.mul (i32.const 8) (i32.div_s (i32.mul (i32.sub (i32.const 100) (local.get $h)) (i32.const 5)) (i32.const 101))))
      (global.set $st_painhealth (local.get $h))))
  (global.get $st_lastcalc))

;; spec 10 §1.4: the face of this tic
(func $st_updateface
  (local $p i32) (local $mo i32) (local $i i32) (local $grin i32) (local $att i32) (local $bad i32) (local $ang i32) (local $diff i32) (local $right i32)
  (local.set $p (call $st_plyr))
  (local.set $mo (i32.load offset=@PL_MO (local.get $p)))
  ;; 1. dead
  (if (i32.lt_s (global.get $st_priority) (i32.const 10))
    (then (if (i32.eqz (i32.load offset=@PL_HEALTH (local.get $p)))
      (then (global.set $st_priority (i32.const 9)) (global.set $st_faceindex (i32.const 41)) (global.set $st_facecount (i32.const 1))))))
  ;; 2. new weapon
  (if (i32.lt_s (global.get $st_priority) (i32.const 9))
    (then (if (i32.load offset=@PL_BONUSCOUNT (local.get $p))
      (then
        (local.set $i (i32.const 0))
        (loop $l
          (if (i32.ne (call $st_ptr (i32.const @ST_OLDWEAPONS) (local.get $i)) (call $st_ptr (i32.add (local.get $p) (i32.const @PL_WEAPONS)) (local.get $i)))
            (then
              (local.set $grin (i32.const 1))
              (call $st_set (i32.const @ST_OLDWEAPONS) (local.get $i) (call $st_ptr (i32.add (local.get $p) (i32.const @PL_WEAPONS)) (local.get $i)))))
          (local.set $i (i32.add (local.get $i) (i32.const 1)))
          (br_if $l (i32.lt_s (local.get $i) (i32.const 9))))
        (if (local.get $grin)
          (then (global.set $st_priority (i32.const 8)) (global.set $st_facecount (i32.const 70))
                (global.set $st_faceindex (i32.add (call $st_painoffset) (i32.const 6)))))))))
  ;; 3. attacked
  (if (i32.lt_s (global.get $st_priority) (i32.const 8))
    (then
      (local.set $att (i32.load offset=@PL_ATTACKER (local.get $p)))
      (if (i32.and (i32.ne (i32.load offset=@PL_DAMAGECOUNT (local.get $p)) (i32.const 0))
                   (i32.and (i32.ne (local.get $att) (i32.const 0)) (i32.ne (local.get $att) (local.get $mo))))
        (then
          (global.set $st_priority (i32.const 7))
          (if (i32.gt_s (i32.sub (i32.load offset=@PL_HEALTH (local.get $p)) (global.get $st_oldhealth)) (i32.const 20))
            (then (global.set $st_facecount (i32.const 35)) (global.set $st_faceindex (i32.add (call $st_painoffset) (i32.const 5))))
            (else
              (local.set $bad (call $PointToAngle2 (i32.load offset=@MO_X (local.get $mo)) (i32.load offset=@MO_Y (local.get $mo))
                                                  (i32.load offset=@MO_X (local.get $att)) (i32.load offset=@MO_Y (local.get $att))))
              (local.set $ang (i32.load offset=@MO_ANGLE (local.get $mo)))
              (if (i32.gt_u (local.get $bad) (local.get $ang))
                (then (local.set $diff (i32.sub (local.get $bad) (local.get $ang)))
                      (local.set $right (i32.gt_u (local.get $diff) (i32.const 0x80000000))))
                (else (local.set $diff (i32.sub (local.get $ang) (local.get $bad)))
                      (local.set $right (i32.le_u (local.get $diff) (i32.const 0x80000000)))))
              (global.set $st_facecount (i32.const 35))
              (global.set $st_faceindex (call $st_painoffset))
              (if (i32.lt_u (local.get $diff) (i32.const 0x20000000))
                (then (global.set $st_faceindex (i32.add (global.get $st_faceindex) (i32.const 7))))
                (else (global.set $st_faceindex (i32.add (global.get $st_faceindex)
                        (if (result i32) (local.get $right) (then (i32.const 3)) (else (i32.const 4)))))))))))))
  ;; 4. other damage
  (if (i32.lt_s (global.get $st_priority) (i32.const 7))
    (then (if (i32.load offset=@PL_DAMAGECOUNT (local.get $p))
      (then
        (if (i32.gt_s (i32.sub (i32.load offset=@PL_HEALTH (local.get $p)) (global.get $st_oldhealth)) (i32.const 20))
          (then (global.set $st_priority (i32.const 7)) (global.set $st_facecount (i32.const 35))
                (global.set $st_faceindex (i32.add (call $st_painoffset) (i32.const 5))))
          (else (global.set $st_priority (i32.const 6)) (global.set $st_facecount (i32.const 35))
                (global.set $st_faceindex (i32.add (call $st_painoffset) (i32.const 7)))))))))
  ;; 5. firing
  (if (i32.lt_s (global.get $st_priority) (i32.const 6))
    (then (if (i32.load offset=@PL_ATTACKDOWN (local.get $p))
      (then
        (if (i32.eq (global.get $st_lastattackdown) (i32.const -1))
          (then (global.set $st_lastattackdown (i32.const 70)))
          (else
            (global.set $st_lastattackdown (i32.sub (global.get $st_lastattackdown) (i32.const 1)))
            (if (i32.eqz (global.get $st_lastattackdown))
              (then (global.set $st_priority (i32.const 5)) (global.set $st_faceindex (i32.add (call $st_painoffset) (i32.const 7)))
                    (global.set $st_facecount (i32.const 1)) (global.set $st_lastattackdown (i32.const 1)))))))
      (else (global.set $st_lastattackdown (i32.const -1))))))
  ;; 6. god
  (if (i32.lt_s (global.get $st_priority) (i32.const 5))
    (then (if (i32.or (i32.and (i32.load offset=@PL_CHEATS (local.get $p)) (i32.const @CF_GODMODE))
                      (i32.load offset=@PL_POWERS (local.get $p)))
      (then (global.set $st_priority (i32.const 4)) (global.set $st_faceindex (i32.const 40)) (global.set $st_facecount (i32.const 1))))))
  ;; 7. straight
  (if (i32.eqz (global.get $st_facecount))
    (then (global.set $st_faceindex (i32.add (call $st_painoffset) (i32.rem_u (global.get $st_randomnumber) (i32.const 3))))
          (global.set $st_facecount (i32.const 17)) (global.set $st_priority (i32.const 0))))
  ;; 8.
  (global.set $st_facecount (i32.sub (global.get $st_facecount) (i32.const 1))))

;; spec 10 §1.4: once per tic of a level
(func $ST_Ticker
  (local $p i32) (local $i i32) (local $k i32) (local $f i32)
  (global.set $st_randomnumber (call $M_Random))
  (local.set $p (call $st_plyr))
  ;; keys
  (loop $l
    (local.set $k (if (result i32) (call $st_ptr (i32.add (local.get $p) (i32.const @PL_CARDS)) (local.get $i)) (then (local.get $i)) (else (i32.const -1))))
    (if (call $st_ptr (i32.add (local.get $p) (i32.const @PL_CARDS)) (i32.add (local.get $i) (i32.const 3)))
      (then (local.set $k (i32.add (local.get $i) (i32.const 3)))))
    (call $st_set (i32.const @ST_KEYBOXES) (local.get $i) (local.get $k))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 3))))
  (call $st_updateface)
  ;; frags
  (local.set $i (i32.const 0))
  (loop $l
    (local.set $k (call $st_ptr (i32.add (local.get $p) (i32.const @PL_FRAGS)) (local.get $i)))
    (local.set $f (if (result i32) (i32.eq (local.get $i) (global.get $consoleplayer))
      (then (i32.sub (local.get $f) (local.get $k))) (else (i32.add (local.get $f) (local.get $k)))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 4))))
  (global.set $st_fragscount (local.get $f))
  (global.set $st_oldhealth (i32.load offset=@PL_HEALTH (local.get $p))))

;; spec 10 §1.5: choose the palette
(func $st_dopalette
  (local $p i32) (local $cnt i32) (local $bz i32) (local $pal i32) (local $rad i32)
  (local.set $p (call $st_plyr))
  (local.set $cnt (i32.load offset=@PL_DAMAGECOUNT (local.get $p)))
  (if (i32.load offset=@PL_POWERS (i32.add (local.get $p) (i32.const 4)))
    (then
      (local.set $bz (i32.sub (i32.const 12) (i32.shr_s (i32.load offset=@PL_POWERS (i32.add (local.get $p) (i32.const 4))) (i32.const 6))))
      (if (i32.gt_s (local.get $bz) (local.get $cnt)) (then (local.set $cnt (local.get $bz))))))
  (local.set $rad (i32.load offset=@PL_POWERS (i32.add (local.get $p) (i32.const 12))))
  (if (local.get $cnt)
    (then
      (local.set $pal (i32.shr_s (i32.add (local.get $cnt) (i32.const 7)) (i32.const 3)))
      (if (i32.ge_s (local.get $pal) (i32.const 8)) (then (local.set $pal (i32.const 7))))
      (local.set $pal (i32.add (local.get $pal) (i32.const 1))))
    (else (if (i32.load offset=@PL_BONUSCOUNT (local.get $p))
      (then
        (local.set $pal (i32.shr_s (i32.add (i32.load offset=@PL_BONUSCOUNT (local.get $p)) (i32.const 7)) (i32.const 3)))
        (if (i32.ge_s (local.get $pal) (i32.const 4)) (then (local.set $pal (i32.const 3))))
        (local.set $pal (i32.add (local.get $pal) (i32.const 9))))
      (else (if (i32.or (i32.gt_s (local.get $rad) (i32.const 128)) (i32.ne (i32.and (local.get $rad) (i32.const 8)) (i32.const 0)))
        (then (local.set $pal (i32.const 13))))))))
  (if (i32.ne (local.get $pal) (global.get $st_palette))
    (then (global.set $st_palette (local.get $pal)) (call $V_SetPalette (local.get $pal)))))

;; spec 10 §1.2: restore the field of a graphic at (x, y) from the empty bar
(func $st_erase (param $x i32) (param $y i32) (param $p i32)
  (local.set $x (i32.sub (local.get $x) (call $plo (local.get $p))))
  (local.set $y (i32.sub (local.get $y) (call $pto (local.get $p))))
  (call $V_CopyRect (local.get $x) (i32.sub (local.get $y) (i32.const 168)) (i32.const @UI_SCR_STBG)
    (call $pw (local.get $p)) (call $ph (local.get $p)) (local.get $x) (local.get $y) (i32.const 0)))

;; spec 10 §1.3: a number ending at x
(func $st_num (param $x i32) (param $y i32) (param $n i32) (param $digits i32) (param $font i32)
  (local $w i32) (local $h i32) (local $neg i32)
  (local.set $w (call $pw (call $st_ptr (local.get $font) (i32.const 0))))
  (local.set $h (call $ph (call $st_ptr (local.get $font) (i32.const 0))))
  (local.set $neg (i32.lt_s (local.get $n) (i32.const 0)))
  (if (local.get $neg)
    (then
      (if (i32.and (i32.eq (local.get $digits) (i32.const 2)) (i32.lt_s (local.get $n) (i32.const -9))) (then (local.set $n (i32.const -9)))
        (else (if (i32.and (i32.eq (local.get $digits) (i32.const 3)) (i32.lt_s (local.get $n) (i32.const -99))) (then (local.set $n (i32.const -99))))))
      (local.set $n (i32.sub (i32.const 0) (local.get $n)))))
  (call $V_CopyRect (i32.sub (local.get $x) (i32.mul (local.get $digits) (local.get $w))) (i32.sub (local.get $y) (i32.const 168)) (i32.const @UI_SCR_STBG)
    (i32.mul (local.get $w) (local.get $digits)) (local.get $h) (i32.sub (local.get $x) (i32.mul (local.get $digits) (local.get $w))) (local.get $y) (i32.const 0))
  (if (i32.eq (local.get $n) (i32.const 1994)) (then (return)))
  (if (i32.eqz (local.get $n))
    (then (call $V_DrawPatch (i32.sub (local.get $x) (local.get $w)) (local.get $y) (i32.const 0) (call $st_ptr (local.get $font) (i32.const 0)))))
  (block $b (loop $l
    (br_if $b (i32.or (i32.eqz (local.get $n)) (i32.eqz (local.get $digits))))
    (local.set $digits (i32.sub (local.get $digits) (i32.const 1)))
    (local.set $x (i32.sub (local.get $x) (local.get $w)))
    (call $V_DrawPatch (local.get $x) (local.get $y) (i32.const 0) (call $st_ptr (local.get $font) (i32.rem_u (local.get $n) (i32.const 10))))
    (local.set $n (i32.div_u (local.get $n) (i32.const 10)))
    (br $l)))
  (if (i32.and (local.get $neg) (i32.ne (global.get $st_minus) (i32.const 0)))
    (then (call $V_DrawPatch (i32.sub (local.get $x) (i32.const 8)) (local.get $y) (i32.const 0) (global.get $st_minus)))))

;; spec 10 §1.2: a picture that changes (weapon numbers, face, keys)
(func $st_multicon (param $x i32) (param $y i32) (param $oldaddr i32) (param $inum i32) (param $pics i32) (param $refresh i32)
  (local $old i32)
  (local.set $old (i32.load (local.get $oldaddr)))
  (if (i32.and (i32.or (i32.ne (local.get $old) (local.get $inum)) (local.get $refresh)) (i32.ne (local.get $inum) (i32.const -1)))
    (then
      (if (i32.ne (local.get $old) (i32.const -1))
        (then (call $st_erase (local.get $x) (local.get $y) (call $st_ptr (local.get $pics) (local.get $old)))))
      (call $V_DrawPatch (local.get $x) (local.get $y) (i32.const 0) (call $st_ptr (local.get $pics) (local.get $inum)))
      (i32.store (local.get $oldaddr) (local.get $inum)))))

;; spec 10 §1.2: the parts of §1.1
(func $st_drawwidgets (param $refresh i32)
  (local $p i32) (local $on i32) (local $arms i32) (local $t i32) (local $i i32) (local $y i32) (local $v i32)
  (local.set $p (call $st_plyr))
  (local.set $on (global.get $st_statusbaron))
  (local.set $arms (i32.and (local.get $on) (i32.eqz (global.get $deathmatch))))
  (if (local.get $on)
    (then
      (local.set $t (call $wi_get (i32.load offset=@PL_READYW (local.get $p)) (i32.const @WI_AMMO)))
      (call $st_num (i32.const 44) (i32.const 171)
        (if (result i32) (i32.eq (local.get $t) (i32.const 5)) (then (i32.const 1994))
          (else (call $st_ptr (i32.add (local.get $p) (i32.const @PL_AMMO)) (local.get $t))))
        (i32.const 3) (i32.const @ST_TALLNUM))
      (loop $l
        (local.set $y (if (result i32) (i32.eq (local.get $i) (i32.const 2)) (then (i32.const 191))
          (else (if (result i32) (i32.eq (local.get $i) (i32.const 3)) (then (i32.const 185))
            (else (i32.add (i32.const 173) (i32.mul (local.get $i) (i32.const 6))))))))
        (call $st_num (i32.const 288) (local.get $y) (call $st_ptr (i32.add (local.get $p) (i32.const @PL_AMMO)) (local.get $i)) (i32.const 3) (i32.const @ST_SHORTNUM))
        (call $st_num (i32.const 314) (local.get $y) (call $st_ptr (i32.add (local.get $p) (i32.const @PL_MAXAMMO)) (local.get $i)) (i32.const 3) (i32.const @ST_SHORTNUM))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br_if $l (i32.lt_s (local.get $i) (i32.const 4))))
      (if (local.get $refresh) (then (call $V_DrawPatch (i32.const 90) (i32.const 171) (i32.const 0) (global.get $st_percent))))
      (call $st_num (i32.const 90) (i32.const 171) (i32.load offset=@PL_HEALTH (local.get $p)) (i32.const 3) (i32.const @ST_TALLNUM))
      (if (local.get $refresh) (then (call $V_DrawPatch (i32.const 221) (i32.const 171) (i32.const 0) (global.get $st_percent))))
      (call $st_num (i32.const 221) (i32.const 171) (i32.load offset=@PL_ARMOR (local.get $p)) (i32.const 3) (i32.const @ST_TALLNUM))
      ;; arms panel
      (local.set $v (i32.eqz (global.get $deathmatch)))
      (if (i32.or (i32.ne (global.get $st_armsbg_old) (local.get $v)) (local.get $refresh))
        (then
          (global.set $st_armsbg_old (local.get $v))
          (if (local.get $v)
            (then (call $V_DrawPatch (i32.const 104) (i32.const 168) (i32.const 0) (global.get $st_armsbg)))
            (else (call $st_erase (i32.const 104) (i32.const 168) (global.get $st_armsbg))))))))
  (if (local.get $arms)
    (then
      (local.set $i (i32.const 0))
      (loop $l
        (call $st_multicon (i32.add (i32.const 111) (i32.mul (i32.rem_u (local.get $i) (i32.const 3)) (i32.const 12)))
          (i32.add (i32.const 172) (i32.mul (i32.div_u (local.get $i) (i32.const 3)) (i32.const 10)))
          (i32.add (i32.const @ST_ARMS_OLD) (i32.shl (local.get $i) (i32.const 2)))
          (call $st_ptr (i32.add (local.get $p) (i32.const @PL_WEAPONS)) (i32.add (local.get $i) (i32.const 1)))
          (i32.add (i32.const @ST_ARMS) (i32.shl (local.get $i) (i32.const 3)))
          (local.get $refresh))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br_if $l (i32.lt_s (local.get $i) (i32.const 6))))))
  (if (local.get $on)
    (then
      (call $st_multicon (i32.const 143) (i32.const 168) (i32.const @ST_FACE_OLD) (global.get $st_faceindex) (i32.const @ST_FACES) (local.get $refresh))
      (local.set $i (i32.const 0))
      (loop $l
        (call $st_multicon (i32.const 239) (i32.add (i32.const 171) (i32.mul (local.get $i) (i32.const 10)))
          (i32.add (i32.const @ST_KEYS_OLD) (i32.shl (local.get $i) (i32.const 2)))
          (call $st_ptr (i32.const @ST_KEYBOXES) (local.get $i)) (i32.const @ST_KEYS) (local.get $refresh))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br_if $l (i32.lt_s (local.get $i) (i32.const 3))))
      (if (global.get $deathmatch)
        (then (call $st_num (i32.const 138) (i32.const 171) (global.get $st_fragscount) (i32.const 2) (i32.const @ST_TALLNUM)))))))

;; spec 10 §1.2: the empty bar into screen 4, shown in screen 0
(func $st_refreshbackground
  (if (i32.eqz (global.get $st_statusbaron)) (then (return)))
  (if (global.get $st_sbar)
    (then (call $V_DrawPatch (i32.const 0) (i32.const 0) (i32.const @UI_SCR_STBG) (global.get $st_sbar)))
    (else
      (call $V_DrawPatch (i32.const 0) (i32.const 0) (i32.const @UI_SCR_STBG) (global.get $st_sbarl))
      (call $V_DrawPatch (i32.const 104) (i32.const 0) (i32.const @UI_SCR_STBG) (global.get $st_sbarr))))
  (if (global.get $netgame)
    (then (call $V_DrawPatch (i32.const 143) (i32.const 0) (i32.const @UI_SCR_STBG) (global.get $st_faceback))))
  (call $V_CopyRect (i32.const 0) (i32.const 0) (i32.const @UI_SCR_STBG) (i32.const 320) (i32.const 32) (i32.const 0) (i32.const 168) (i32.const 0)))

;; spec 10 §1.2, §1.5: the bar in a picture of a level
(func $ST_Drawer (param $fullscreen i32) (param $refresh i32)
  (global.set $st_statusbaron (i32.or (i32.eqz (local.get $fullscreen)) (global.get $automapactive)))
  (global.set $st_firsttime (i32.or (global.get $st_firsttime) (local.get $refresh)))
  (call $st_dopalette)
  (if (global.get $st_firsttime)
    (then (global.set $st_firsttime (i32.const 0)) (call $st_refreshbackground) (call $st_drawwidgets (i32.const 1)))
    (else (call $st_drawwidgets (i32.const 0)))))

;; glue: switching to another kind of screen forgets the palette number (spec 10 §1.5)
(func $ST_ForgetPalette (global.set $st_palette (i32.const -1)))
