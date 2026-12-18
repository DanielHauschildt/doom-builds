;; ---- stbar: status bar (chapter 10 §1). HUD/messages in 61_hud.wat, automap in 62_automap.wat ----
;; Static memory 0x80000-0x8FFFF:
;;  0x80000 tallnum[10]  0x80028 shortnum[10]  0x80050 tallpercent  0x80054 sttminus (0 = missing)
;;  0x80058 keys[6]  0x80070 starms  0x80080 arms[6][2] ([i][0] stgnum, [i][1] stysnum)
;;  0x800B0 faces[42]  0x80160 faceback  0x80164 stbar (0 = missing)  0x80168 stmbarl  0x8016C stmbarr
;;  0x80180 ammnum[10] (automap marks)
;;  0x80200 old arms inum[6]  0x80218 old face inum  0x8021C old keys inum[3]  0x80230 keyboxes[3]
;;  0x80240 remembered weaponowned[9]   0x80300 lump name scratch   0x80400 name strings (16 B slots)
;;  0x81000.. HUD (61_hud.wat)  0x82000.. automap (62_automap.wat)  0x8F000 HUD font (63 ptrs)
;; Screen 4 (0x440000) rows 0..31 hold the empty bar (BG); screen 0 is the picture (FG).
  (global $st_firsttime (mut i32) (i32.const 1))
  (global $st_statusbaron (mut i32) (i32.const 1))
  (global $st_stopped (mut i32) (i32.const 1))
  (global $st_palette (mut i32) (i32.const -1))
  (global $st_oldhealth (mut i32) (i32.const -1))
  (global $st_facecount (mut i32) (i32.const 0))
  (global $st_faceindex (mut i32) (i32.const 0))
  (global $st_priority (mut i32) (i32.const 0))
  (global $st_lastattackdown (mut i32) (i32.const -1))
  (global $st_randomnumber (mut i32) (i32.const 0))
  (global $st_fragscount (mut i32) (i32.const 0))
  (global $st_armsbg_old (mut i32) (i32.const 0))
  (global $st_plyr (mut i32) (i32.const 0x30000))

  (data (i32.const 0x80400) "STTNUM\00")
  (data (i32.const 0x80410) "STYSNUM\00")
  (data (i32.const 0x80420) "STTPRCNT\00")
  (data (i32.const 0x80430) "STTMINUS\00")
  (data (i32.const 0x80440) "STKEYS\00")
  (data (i32.const 0x80450) "STARMS\00")
  (data (i32.const 0x80460) "STGNUM\00")
  (data (i32.const 0x80470) "STFST\00")
  (data (i32.const 0x80480) "STFTR\00")
  (data (i32.const 0x80490) "STFTL\00")
  (data (i32.const 0x804A0) "STFOUCH\00")
  (data (i32.const 0x804B0) "STFEVL\00")
  (data (i32.const 0x804C0) "STFKILL\00")
  (data (i32.const 0x804D0) "STFGOD0\00")
  (data (i32.const 0x804E0) "STFDEAD0\00")
  (data (i32.const 0x804F0) "STFB\00")
  (data (i32.const 0x80500) "STBAR\00")
  (data (i32.const 0x80510) "STMBARL\00")
  (data (i32.const 0x80520) "STMBARR\00")
  (data (i32.const 0x80530) "STCFN\00")
  (data (i32.const 0x80540) "AMMNUM\00")

  ;; build a lump name: string of slot + up to 3 extra chars (0 = none) into 0x80300
  (func $st_name (param $slot i32) (param $c1 i32) (param $c2 i32) (param $c3 i32) (result i32)
    (local $s i32) (local $n i32)
    (local.set $s (i32.add (i32.const 0x80400) (i32.shl (local.get $slot) (i32.const 4))))
    (local.set $n (call $strlen (local.get $s)))
    (memory.copy (i32.const 0x80300) (local.get $s) (local.get $n))
    (if (local.get $c1) (then (i32.store8 (i32.add (i32.const 0x80300) (local.get $n)) (local.get $c1))
      (local.set $n (i32.add (local.get $n) (i32.const 1)))))
    (if (local.get $c2) (then (i32.store8 (i32.add (i32.const 0x80300) (local.get $n)) (local.get $c2))
      (local.set $n (i32.add (local.get $n) (i32.const 1)))))
    (if (local.get $c3) (then (i32.store8 (i32.add (i32.const 0x80300) (local.get $n)) (local.get $c3))
      (local.set $n (i32.add (local.get $n) (i32.const 1)))))
    (i32.store8 (i32.add (i32.const 0x80300) (local.get $n)) (i32.const 0))
    (i32.const 0x80300))
  (func $st_load (param $slot i32) (param $c1 i32) (param $c2 i32) (param $c3 i32) (result i32)
    (call $W_CacheLumpName (call $st_name (local.get $slot) (local.get $c1) (local.get $c2) (local.get $c3))))
  ;; optional graphic: 0 when missing
  (func $st_loadopt (param $slot i32) (param $c1 i32) (result i32)
    (local $l i32)
    (local.set $l (call $W_CheckNumForName (call $st_name (local.get $slot) (local.get $c1) (i32.const 0) (i32.const 0))))
    (if (result i32) (i32.lt_s (local.get $l) (i32.const 0)) (then (i32.const 0)) (else (call $W_LumpPtr (local.get $l)))))

  (func $ST_Init
    (local $i i32) (local $j i32) (local $f i32)
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (i32.const 10)))
      (i32.store (i32.add (i32.const 0x80000) (i32.shl (local.get $i) (i32.const 2)))
        (call $st_load (i32.const 0) (i32.add (i32.const 48) (local.get $i)) (i32.const 0) (i32.const 0)))
      (i32.store (i32.add (i32.const 0x80028) (i32.shl (local.get $i) (i32.const 2)))
        (call $st_load (i32.const 1) (i32.add (i32.const 48) (local.get $i)) (i32.const 0) (i32.const 0)))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l)))
    (i32.store (i32.const 0x80050) (call $st_load (i32.const 2) (i32.const 0) (i32.const 0) (i32.const 0)))
    (i32.store (i32.const 0x80054) (call $st_loadopt (i32.const 3) (i32.const 0)))
    (local.set $i (i32.const 0))
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (i32.const 6)))
      (i32.store (i32.add (i32.const 0x80058) (i32.shl (local.get $i) (i32.const 2)))
        (call $st_load (i32.const 4) (i32.add (i32.const 48) (local.get $i)) (i32.const 0) (i32.const 0)))
      (i32.store (i32.add (i32.const 0x80080) (i32.shl (local.get $i) (i32.const 3)))
        (call $st_load (i32.const 6) (i32.add (i32.const 50) (local.get $i)) (i32.const 0) (i32.const 0)))
      (i32.store (i32.add (i32.const 0x80084) (i32.shl (local.get $i) (i32.const 3)))
        (call $st_load (i32.const 1) (i32.add (i32.const 50) (local.get $i)) (i32.const 0) (i32.const 0)))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l)))
    (i32.store (i32.const 0x80070) (call $st_load (i32.const 5) (i32.const 0) (i32.const 0) (i32.const 0)))
    ;; face background of the local player at program start
    (i32.store (i32.const 0x80160) (call $st_loadopt (i32.const 15) (i32.add (i32.const 48) (i32.and (global.get $consoleplayer) (i32.const 3)))))
    (i32.store (i32.const 0x80164) (call $st_loadopt (i32.const 16) (i32.const 0)))
    (if (i32.eqz (i32.load (i32.const 0x80164)))
      (then
        (i32.store (i32.const 0x80168) (call $st_load (i32.const 17) (i32.const 0) (i32.const 0) (i32.const 0)))
        (i32.store (i32.const 0x8016C) (call $st_load (i32.const 18) (i32.const 0) (i32.const 0) (i32.const 0)))))
    ;; faces: per pain level 3 straight, turn A (tr), turn B (tl), ouch, grin, rage; then god, dead
    (local.set $f (i32.const 0x800B0))
    (local.set $i (i32.const 0))
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (i32.const 5)))
      (local.set $j (i32.const 0))
      (block $d2 (loop $l2
        (br_if $d2 (i32.ge_s (local.get $j) (i32.const 3)))
        (i32.store (local.get $f) (call $st_load (i32.const 7) (i32.add (i32.const 48) (local.get $i)) (i32.add (i32.const 48) (local.get $j)) (i32.const 0)))
        (local.set $f (i32.add (local.get $f) (i32.const 4)))
        (local.set $j (i32.add (local.get $j) (i32.const 1)))
        (br $l2)))
      (i32.store (local.get $f) (call $st_load (i32.const 8) (i32.add (i32.const 48) (local.get $i)) (i32.const 48) (i32.const 0)))
      (i32.store offset=4 (local.get $f) (call $st_load (i32.const 9) (i32.add (i32.const 48) (local.get $i)) (i32.const 48) (i32.const 0)))
      (i32.store offset=8 (local.get $f) (call $st_load (i32.const 10) (i32.add (i32.const 48) (local.get $i)) (i32.const 0) (i32.const 0)))
      (i32.store offset=12 (local.get $f) (call $st_load (i32.const 11) (i32.add (i32.const 48) (local.get $i)) (i32.const 0) (i32.const 0)))
      (i32.store offset=16 (local.get $f) (call $st_load (i32.const 12) (i32.add (i32.const 48) (local.get $i)) (i32.const 0) (i32.const 0)))
      (local.set $f (i32.add (local.get $f) (i32.const 20)))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l)))
    (i32.store (local.get $f) (call $st_load (i32.const 13) (i32.const 0) (i32.const 0) (i32.const 0)))
    (i32.store offset=4 (local.get $f) (call $st_load (i32.const 14) (i32.const 0) (i32.const 0) (i32.const 0))))

  (func $st_Stop
    (if (global.get $st_stopped) (then (return)))
    (call $I_SetPalette (i32.const 0))
    (global.set $st_stopped (i32.const 1)))

  ;; the local player's body was created
  (func $ST_Start
    (local $i i32)
    (if (i32.eqz (global.get $st_stopped)) (then (call $st_Stop)))
    (global.set $st_plyr (i32.add (global.get $players) (i32.shl (global.get $consoleplayer) (i32.const 9))))
    (global.set $st_firsttime (i32.const 1))
    (global.set $st_statusbaron (i32.const 1))
    (global.set $st_faceindex (i32.const 0))
    (global.set $st_palette (i32.const -1))
    (global.set $st_oldhealth (i32.const -1))
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (i32.const 9)))
      (i32.store (i32.add (i32.const 0x80240) (i32.shl (local.get $i) (i32.const 2)))
        (i32.load offset=136 (i32.add (global.get $st_plyr) (i32.shl (local.get $i) (i32.const 2)))))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l)))
    ;; keyboxes, old graphic indices: none
    (memory.fill (i32.const 0x80200) (i32.const 0xff) (i32.const 0x3C))
    (global.set $st_armsbg_old (i32.const 0))
    (global.set $st_stopped (i32.const 0)))

  (func $ST_Responder (param $ev i32) (result i32) (i32.const 0))

  ;; pain offset: 8 × pain level
  (func $st_painoffset (result i32)
    (local $h i32)
    (local.set $h (i32.load offset=48 (global.get $st_plyr)))
    (if (i32.gt_s (local.get $h) (i32.const 100)) (then (local.set $h (i32.const 100))))
    (i32.shl (i32.div_s (i32.mul (i32.sub (i32.const 100) (local.get $h)) (i32.const 5)) (i32.const 101)) (i32.const 3)))

  (func $st_updateFace
    (local $p i32) (local $mo i32) (local $att i32) (local $i i32) (local $grin i32)
    (local $bad i32) (local $ang i32) (local $diff i32) (local $turn i32) (local $a i32)
    (local.set $p (global.get $st_plyr))
    (local.set $mo (i32.load (local.get $p)))
    ;; 1. dead
    (if (i32.lt_s (global.get $st_priority) (i32.const 10))
      (then (if (i32.eqz (i32.load offset=48 (local.get $p)))
        (then (global.set $st_priority (i32.const 9)) (global.set $st_faceindex (i32.const 41))
          (global.set $st_facecount (i32.const 1))))))
    ;; 2. new weapon
    (if (i32.lt_s (global.get $st_priority) (i32.const 9))
      (then (if (i32.load offset=240 (local.get $p))
        (then
          (local.set $grin (i32.const 0))
          (local.set $i (i32.const 0))
          (block $d (loop $l
            (br_if $d (i32.ge_s (local.get $i) (i32.const 9)))
            (local.set $a (i32.add (i32.const 0x80240) (i32.shl (local.get $i) (i32.const 2))))
            (if (i32.ne (i32.load (local.get $a)) (i32.load offset=136 (i32.add (local.get $p) (i32.shl (local.get $i) (i32.const 2)))))
              (then (local.set $grin (i32.const 1))
                (i32.store (local.get $a) (i32.load offset=136 (i32.add (local.get $p) (i32.shl (local.get $i) (i32.const 2)))))))
            (local.set $i (i32.add (local.get $i) (i32.const 1)))
            (br $l)))
          (if (local.get $grin)
            (then (global.set $st_priority (i32.const 8)) (global.set $st_facecount (i32.const 70))
              (global.set $st_faceindex (i32.add (call $st_painoffset) (i32.const 6)))))))))
    ;; 3. attacked
    (if (i32.lt_s (global.get $st_priority) (i32.const 8))
      (then
        (local.set $att (i32.load offset=244 (local.get $p)))
        (if (i32.and (i32.ne (i32.load offset=236 (local.get $p)) (i32.const 0))
              (i32.and (i32.ne (local.get $att) (i32.const 0)) (i32.ne (local.get $att) (local.get $mo))))
          (then
            (global.set $st_priority (i32.const 7))
            (if (i32.gt_s (i32.sub (i32.load offset=48 (local.get $p)) (global.get $st_oldhealth)) (i32.const 20))
              (then (global.set $st_facecount (i32.const 35))
                (global.set $st_faceindex (i32.add (call $st_painoffset) (i32.const 5))))
              (else
                (local.set $bad (call $R_PointToAngle2 (i32.load offset=12 (local.get $mo)) (i32.load offset=16 (local.get $mo))
                  (i32.load offset=12 (local.get $att)) (i32.load offset=16 (local.get $att))))
                (local.set $ang (i32.load offset=32 (local.get $mo)))
                (if (i32.gt_u (local.get $bad) (local.get $ang))
                  (then (local.set $diff (i32.sub (local.get $bad) (local.get $ang)))
                    (local.set $turn (i32.gt_u (local.get $diff) (i32.const 0x80000000))))
                  (else (local.set $diff (i32.sub (local.get $ang) (local.get $bad)))
                    (local.set $turn (i32.le_u (local.get $diff) (i32.const 0x80000000)))))
                (global.set $st_facecount (i32.const 35))
                (global.set $st_faceindex (call $st_painoffset))
                (if (i32.lt_u (local.get $diff) (i32.const 0x20000000))
                  (then (global.set $st_faceindex (i32.add (global.get $st_faceindex) (i32.const 7))))
                  (else (global.set $st_faceindex (i32.add (global.get $st_faceindex)
                    (select (i32.const 3) (i32.const 4) (local.get $turn))))))))))))
    ;; 4. other damage
    (if (i32.lt_s (global.get $st_priority) (i32.const 7))
      (then (if (i32.load offset=236 (local.get $p))
        (then
          (global.set $st_facecount (i32.const 35))
          (if (i32.gt_s (i32.sub (i32.load offset=48 (local.get $p)) (global.get $st_oldhealth)) (i32.const 20))
            (then (global.set $st_priority (i32.const 7))
              (global.set $st_faceindex (i32.add (call $st_painoffset) (i32.const 5))))
            (else (global.set $st_priority (i32.const 6))
              (global.set $st_faceindex (i32.add (call $st_painoffset) (i32.const 7)))))))))
    ;; 5. firing
    (if (i32.lt_s (global.get $st_priority) (i32.const 6))
      (then
        (if (i32.load offset=204 (local.get $p))
          (then
            (if (i32.eq (global.get $st_lastattackdown) (i32.const -1))
              (then (global.set $st_lastattackdown (i32.const 70)))
              (else
                (global.set $st_lastattackdown (i32.sub (global.get $st_lastattackdown) (i32.const 1)))
                (if (i32.eqz (global.get $st_lastattackdown))
                  (then (global.set $st_priority (i32.const 5))
                    (global.set $st_faceindex (i32.add (call $st_painoffset) (i32.const 7)))
                    (global.set $st_facecount (i32.const 1))
                    (global.set $st_lastattackdown (i32.const 1)))))))
          (else (global.set $st_lastattackdown (i32.const -1))))))
    ;; 6. god
    (if (i32.lt_s (global.get $st_priority) (i32.const 5))
      (then (if (i32.or (i32.and (i32.load offset=212 (local.get $p)) (i32.const 2)) (i32.load offset=60 (local.get $p)))
        (then (global.set $st_priority (i32.const 4)) (global.set $st_faceindex (i32.const 40))
          (global.set $st_facecount (i32.const 1))))))
    ;; 7. straight
    (if (i32.eqz (global.get $st_facecount))
      (then
        (global.set $st_faceindex (i32.add (call $st_painoffset) (i32.rem_u (global.get $st_randomnumber) (i32.const 3))))
        (global.set $st_facecount (i32.const 17))
        (global.set $st_priority (i32.const 0))))
    (global.set $st_facecount (i32.sub (global.get $st_facecount) (i32.const 1))))

  (func $ST_Ticker
    (local $p i32) (local $i i32) (local $k i32)
    (local.set $p (global.get $st_plyr))
    (global.set $st_randomnumber (call $M_Random))
    ;; keys: skull key wins over card
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (i32.const 3)))
      (local.set $k (select (local.get $i) (i32.const -1) (i32.load offset=84 (i32.add (local.get $p) (i32.shl (local.get $i) (i32.const 2))))))
      (if (i32.load offset=96 (i32.add (local.get $p) (i32.shl (local.get $i) (i32.const 2))))
        (then (local.set $k (i32.add (local.get $i) (i32.const 3)))))
      (i32.store (i32.add (i32.const 0x80230) (i32.shl (local.get $i) (i32.const 2))) (local.get $k))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l)))
    (call $st_updateFace)
    ;; frags
    (global.set $st_fragscount (i32.const 0))
    (local.set $i (i32.const 0))
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (i32.const 4)))
      (local.set $k (i32.load offset=112 (i32.add (local.get $p) (i32.shl (local.get $i) (i32.const 2)))))
      (global.set $st_fragscount
        (if (result i32) (i32.ne (local.get $i) (global.get $consoleplayer))
          (then (i32.add (global.get $st_fragscount) (local.get $k)))
          (else (i32.sub (global.get $st_fragscount) (local.get $k)))))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l)))
    (global.set $st_oldhealth (i32.load offset=48 (local.get $p))))

  ;; §1.5 palette
  (func $st_doPaletteStuff
    (local $p i32) (local $cnt i32) (local $bzc i32) (local $pal i32) (local $s i32)
    (local.set $p (global.get $st_plyr))
    (local.set $cnt (i32.load offset=236 (local.get $p)))
    (local.set $s (i32.load offset=64 (local.get $p)))
    (if (local.get $s)
      (then (local.set $bzc (i32.sub (i32.const 12) (i32.shr_s (local.get $s) (i32.const 6))))
        (if (i32.gt_s (local.get $bzc) (local.get $cnt)) (then (local.set $cnt (local.get $bzc))))))
    (if (local.get $cnt)
      (then
        (local.set $pal (i32.shr_s (i32.add (local.get $cnt) (i32.const 7)) (i32.const 3)))
        (if (i32.ge_s (local.get $pal) (i32.const 8)) (then (local.set $pal (i32.const 7))))
        (local.set $pal (i32.add (local.get $pal) (i32.const 1))))
      (else
        (local.set $s (i32.load offset=240 (local.get $p)))
        (if (local.get $s)
          (then
            (local.set $pal (i32.shr_s (i32.add (local.get $s) (i32.const 7)) (i32.const 3)))
            (if (i32.ge_s (local.get $pal) (i32.const 4)) (then (local.set $pal (i32.const 3))))
            (local.set $pal (i32.add (local.get $pal) (i32.const 9))))
          (else
            (local.set $s (i32.load offset=72 (local.get $p)))
            (local.set $pal (select (i32.const 13) (i32.const 0)
              (i32.or (i32.gt_s (local.get $s) (i32.const 128)) (i32.ne (i32.and (local.get $s) (i32.const 8)) (i32.const 0)))))))))
    (if (i32.ne (local.get $pal) (global.get $st_palette))
      (then (global.set $st_palette (local.get $pal)) (call $I_SetPalette (local.get $pal)))))

  ;; §1.3 number, right-aligned at x; tbl = 10 digit patches
  (func $st_drawnum (param $x i32) (param $y i32) (param $tbl i32) (param $nd i32) (param $num i32)
    (local $w i32) (local $h i32) (local $neg i32) (local $cx i32) (local $p0 i32)
    (local.set $p0 (i32.load (local.get $tbl)))
    (local.set $w (i32.load16_s (local.get $p0)))
    (local.set $h (i32.load16_s offset=2 (local.get $p0)))
    (local.set $neg (i32.lt_s (local.get $num) (i32.const 0)))
    (if (local.get $neg)
      (then
        (if (i32.and (i32.eq (local.get $nd) (i32.const 2)) (i32.lt_s (local.get $num) (i32.const -9)))
          (then (local.set $num (i32.const -9)))
          (else (if (i32.and (i32.eq (local.get $nd) (i32.const 3)) (i32.lt_s (local.get $num) (i32.const -99)))
            (then (local.set $num (i32.const -99))))))
        (local.set $num (i32.sub (i32.const 0) (local.get $num)))))
    (local.set $cx (i32.sub (local.get $x) (i32.mul (local.get $nd) (local.get $w))))
    (call $V_CopyRect (local.get $cx) (i32.sub (local.get $y) (i32.const 168)) (i32.const 4)
      (i32.mul (local.get $w) (local.get $nd)) (local.get $h) (local.get $cx) (local.get $y) (i32.const 0))
    (if (i32.eq (local.get $num) (i32.const 1994)) (then (return)))
    (if (i32.eqz (local.get $num))
      (then (call $V_DrawPatch (i32.sub (local.get $x) (local.get $w)) (local.get $y) (i32.const 0) (local.get $p0))))
    (block $d (loop $l
      (br_if $d (i32.eqz (local.get $num)))
      (br_if $d (i32.eqz (local.get $nd)))
      (local.set $nd (i32.sub (local.get $nd) (i32.const 1)))
      (local.set $x (i32.sub (local.get $x) (local.get $w)))
      (call $V_DrawPatch (local.get $x) (local.get $y) (i32.const 0)
        (i32.load (i32.add (local.get $tbl) (i32.shl (i32.rem_u (local.get $num) (i32.const 10)) (i32.const 2)))))
      (local.set $num (i32.div_u (local.get $num) (i32.const 10)))
      (br $l)))
    (if (i32.and (local.get $neg) (i32.ne (i32.load (i32.const 0x80054)) (i32.const 0)))
      (then (call $V_DrawPatch (i32.sub (local.get $x) (i32.const 8)) (local.get $y) (i32.const 0) (i32.load (i32.const 0x80054))))))

  ;; restore the field of patch p drawn at (x,y) from the empty bar
  (func $st_erasepatch (param $x i32) (param $y i32) (param $p i32)
    (local.set $x (i32.sub (local.get $x) (i32.load16_s offset=4 (local.get $p))))
    (local.set $y (i32.sub (local.get $y) (i32.load16_s offset=6 (local.get $p))))
    (call $V_CopyRect (local.get $x) (i32.sub (local.get $y) (i32.const 168)) (i32.const 4)
      (i32.load16_s (local.get $p)) (i32.load16_s offset=2 (local.get $p)) (local.get $x) (local.get $y) (i32.const 0)))

  ;; multi-graphic part: old index at $old, new index $inum, patch table $tbl
  (func $st_multicon (param $x i32) (param $y i32) (param $old i32) (param $inum i32) (param $tbl i32) (param $refresh i32)
    (local $o i32)
    (local.set $o (i32.load (local.get $old)))
    (if (i32.and (i32.or (i32.ne (local.get $o) (local.get $inum)) (local.get $refresh)) (i32.ne (local.get $inum) (i32.const -1)))
      (then
        (if (i32.ne (local.get $o) (i32.const -1))
          (then (call $st_erasepatch (local.get $x) (local.get $y) (i32.load (i32.add (local.get $tbl) (i32.shl (local.get $o) (i32.const 2)))))))
        (call $V_DrawPatch (local.get $x) (local.get $y) (i32.const 0) (i32.load (i32.add (local.get $tbl) (i32.shl (local.get $inum) (i32.const 2)))))
        (i32.store (local.get $old) (local.get $inum)))))

  (func $st_drawWidgets (param $refresh i32)
    (local $p i32) (local $i i32) (local $t i32) (local $armson i32) (local $nd i32)
    (local.set $p (global.get $st_plyr))
    (local.set $armson (i32.and (global.get $st_statusbaron) (i32.eqz (global.get $deathmatch))))
    (local.set $nd (i32.eqz (global.get $deathmatch)))
    (if (global.get $st_statusbaron)
      (then
        ;; ammo of the carried weapon
        (local.set $t (i32.load (i32.add (i32.const 0x20000) (i32.mul (i32.load offset=128 (local.get $p)) (i32.const 24)))))
        (call $st_drawnum (i32.const 44) (i32.const 171) (i32.const 0x80000) (i32.const 3)
          (if (result i32) (i32.eq (local.get $t) (i32.const 5)) (then (i32.const 1994))
            (else (i32.load offset=172 (i32.add (local.get $p) (i32.shl (local.get $t) (i32.const 2)))))))
        ;; ammo list: clip 173, shell 179, cell 191, misl 185
        (block $d (loop $l
          (br_if $d (i32.ge_s (local.get $i) (i32.const 4)))
          (local.set $t (i32.load8_u (i32.add (i32.const 0x80548) (local.get $i))))
          (call $st_drawnum (i32.const 288) (local.get $t) (i32.const 0x80028) (i32.const 3)
            (i32.load offset=172 (i32.add (local.get $p) (i32.shl (local.get $i) (i32.const 2)))))
          (call $st_drawnum (i32.const 314) (local.get $t) (i32.const 0x80028) (i32.const 3)
            (i32.load offset=188 (i32.add (local.get $p) (i32.shl (local.get $i) (i32.const 2)))))
          (local.set $i (i32.add (local.get $i) (i32.const 1)))
          (br $l)))
        (if (local.get $refresh) (then (call $V_DrawPatch (i32.const 90) (i32.const 171) (i32.const 0) (i32.load (i32.const 0x80050)))))
        (call $st_drawnum (i32.const 90) (i32.const 171) (i32.const 0x80000) (i32.const 3) (i32.load offset=48 (local.get $p)))
        (if (local.get $refresh) (then (call $V_DrawPatch (i32.const 221) (i32.const 171) (i32.const 0) (i32.load (i32.const 0x80050)))))
        (call $st_drawnum (i32.const 221) (i32.const 171) (i32.const 0x80000) (i32.const 3) (i32.load offset=52 (local.get $p)))
        ;; arms panel
        (if (i32.or (local.get $refresh) (i32.ne (global.get $st_armsbg_old) (local.get $nd)))
          (then
            (if (local.get $nd)
              (then (call $V_DrawPatch (i32.const 104) (i32.const 168) (i32.const 0) (i32.load (i32.const 0x80070))))
              (else (call $st_erasepatch (i32.const 104) (i32.const 168) (i32.load (i32.const 0x80070)))))
            (global.set $st_armsbg_old (local.get $nd))))))
    (if (local.get $armson)
      (then
        (local.set $i (i32.const 0))
        (block $d (loop $l
          (br_if $d (i32.ge_s (local.get $i) (i32.const 6)))
          (call $st_multicon
            (i32.add (i32.const 111) (i32.mul (i32.rem_u (local.get $i) (i32.const 3)) (i32.const 12)))
            (i32.add (i32.const 172) (i32.mul (i32.div_u (local.get $i) (i32.const 3)) (i32.const 10)))
            (i32.add (i32.const 0x80200) (i32.shl (local.get $i) (i32.const 2)))
            (i32.ne (i32.load offset=140 (i32.add (local.get $p) (i32.shl (local.get $i) (i32.const 2)))) (i32.const 0))
            (i32.add (i32.const 0x80080) (i32.shl (local.get $i) (i32.const 3)))
            (local.get $refresh))
          (local.set $i (i32.add (local.get $i) (i32.const 1)))
          (br $l)))))
    (if (global.get $st_statusbaron)
      (then
        (call $st_multicon (i32.const 143) (i32.const 168) (i32.const 0x80218) (global.get $st_faceindex) (i32.const 0x800B0) (local.get $refresh))
        (local.set $i (i32.const 0))
        (block $d (loop $l
          (br_if $d (i32.ge_s (local.get $i) (i32.const 3)))
          (call $st_multicon (i32.const 239) (i32.add (i32.const 171) (i32.mul (local.get $i) (i32.const 10)))
            (i32.add (i32.const 0x8021C) (i32.shl (local.get $i) (i32.const 2)))
            (i32.load (i32.add (i32.const 0x80230) (i32.shl (local.get $i) (i32.const 2))))
            (i32.const 0x80058) (local.get $refresh))
          (local.set $i (i32.add (local.get $i) (i32.const 1)))
          (br $l)))))
    (if (i32.and (global.get $deathmatch) (global.get $st_statusbaron))
      (then (call $st_drawnum (i32.const 138) (i32.const 171) (i32.const 0x80000) (i32.const 2) (global.get $st_fragscount)))))
  (data (i32.const 0x80548) "\ad\b3\bf\b9")

  (func $st_refreshBackground
    (if (i32.eqz (global.get $st_statusbaron)) (then (return)))
    (if (i32.load (i32.const 0x80164))
      (then (call $V_DrawPatch (i32.const 0) (i32.const 0) (i32.const 4) (i32.load (i32.const 0x80164))))
      (else
        (call $V_DrawPatch (i32.const 0) (i32.const 0) (i32.const 4) (i32.load (i32.const 0x80168)))
        (call $V_DrawPatch (i32.const 104) (i32.const 0) (i32.const 4) (i32.load (i32.const 0x8016C)))))
    (if (i32.and (global.get $netgame) (i32.ne (i32.load (i32.const 0x80160)) (i32.const 0)))
      (then (call $V_DrawPatch (i32.const 143) (i32.const 0) (i32.const 4) (i32.load (i32.const 0x80160)))))
    (call $V_CopyRect (i32.const 0) (i32.const 0) (i32.const 4) (i32.const 320) (i32.const 32) (i32.const 0) (i32.const 168) (i32.const 0)))

  (func $ST_Drawer (param $fullscreen i32) (param $refresh i32)
    (global.set $st_statusbaron (i32.or (i32.eqz (local.get $fullscreen)) (global.get $automapactive)))
    (global.set $st_firsttime (i32.or (global.get $st_firsttime) (local.get $refresh)))
    (call $st_doPaletteStuff)
    (if (global.get $st_firsttime)
      (then
        (global.set $st_firsttime (i32.const 0))
        (call $st_refreshBackground)
        (call $st_drawWidgets (i32.const 1)))
      (else (call $st_drawWidgets (i32.const 0)))))
