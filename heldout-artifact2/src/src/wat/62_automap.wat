;; ---- stbar: automap (chapter 10 §3) ----
;; 0x82000 marks 10×(x,y) (x = -1: not set)  0x82100 arrow (7 lines × 4 i32)  0x82200 cheat arrow (16 lines)
;; 0x82300 object triangle (3 lines)  0x82400 "marked spot n" message buffer
  (global $am_stopped (mut i32) (i32.const 1))
  (global $am_lastlevel (mut i32) (i32.const -1))
  (global $am_lastepisode (mut i32) (i32.const -1))
  (global $am_cheating (mut i32) (i32.const 0))
  (global $am_cheatkey (mut i32) (i32.const 0))
  (global $am_grid (mut i32) (i32.const 0))
  (global $am_follow (mut i32) (i32.const 1))
  (global $am_bigstate (mut i32) (i32.const 0))
  (global $am_plr (mut i32) (i32.const 0x30000))
  (global $am_m_x (mut i32) (i32.const 0)) (global $am_m_y (mut i32) (i32.const 0))
  (global $am_m_w (mut i32) (i32.const 0)) (global $am_m_h (mut i32) (i32.const 0))
  (global $am_m_x2 (mut i32) (i32.const 0)) (global $am_m_y2 (mut i32) (i32.const 0))
  (global $am_old_x (mut i32) (i32.const 0)) (global $am_old_y (mut i32) (i32.const 0))
  (global $am_old_w (mut i32) (i32.const 0)) (global $am_old_h (mut i32) (i32.const 0))
  (global $am_min_x (mut i32) (i32.const 0)) (global $am_min_y (mut i32) (i32.const 0))
  (global $am_max_x (mut i32) (i32.const 0)) (global $am_max_y (mut i32) (i32.const 0))
  (global $am_min_scale (mut i32) (i32.const 0)) (global $am_max_scale (mut i32) (i32.const 0))
  (global $am_mtof (mut i32) (i32.const 0x2000)) (global $am_ftom (mut i32) (i32.const 0x80000))
  (global $am_pan_x (mut i32) (i32.const 0)) (global $am_pan_y (mut i32) (i32.const 0))
  (global $am_mtof_zoom (mut i32) (i32.const 0x10000)) (global $am_ftom_zoom (mut i32) (i32.const 0x10000))
  (global $am_oldloc_x (mut i32) (i32.const 0x7fffffff)) (global $am_oldloc_y (mut i32) (i32.const 0))
  (global $am_markpointnum (mut i32) (i32.const 0))
  (global $am_clock (mut i32) (i32.const 0))
  ;; clipped line in pixels
  (global $am_fax (mut i32) (i32.const 0)) (global $am_fay (mut i32) (i32.const 0))
  (global $am_fbx (mut i32) (i32.const 0)) (global $am_fby (mut i32) (i32.const 0))

  (func $am_ftom1 (param $x i32) (result i32) (call $FixedMul (i32.shl (local.get $x) (i32.const 16)) (global.get $am_ftom)))
  (func $am_mtof1 (param $x i32) (result i32) (i32.shr_s (call $FixedMul (local.get $x) (global.get $am_mtof)) (i32.const 16)))
  (func $am_cx (param $x i32) (result i32) (call $am_mtof1 (i32.sub (local.get $x) (global.get $am_m_x))))
  (func $am_cy (param $y i32) (result i32) (i32.sub (i32.const 168) (call $am_mtof1 (i32.sub (local.get $y) (global.get $am_m_y)))))
  (func $am_half (param $v i32) (result i32) (i32.div_s (local.get $v) (i32.const 2)))

  (func $am_setline (param $a i32) (param $ax i32) (param $ay i32) (param $bx i32) (param $by i32)
    (i32.store (local.get $a) (local.get $ax)) (i32.store offset=4 (local.get $a) (local.get $ay))
    (i32.store offset=8 (local.get $a) (local.get $bx)) (i32.store offset=12 (local.get $a) (local.get $by)))
  (func $am_initshapes
    (call $am_setline (i32.const 0x82100) (i32.const -1048576) (i32.const 0) (i32.const 1198372) (i32.const 0))
    (call $am_setline (i32.const 0x82110) (i32.const 1198372) (i32.const 0) (i32.const 599186) (i32.const 299593))
    (call $am_setline (i32.const 0x82120) (i32.const 1198372) (i32.const 0) (i32.const 599186) (i32.const -299593))
    (call $am_setline (i32.const 0x82130) (i32.const -1048576) (i32.const 0) (i32.const -1348168) (i32.const 299593))
    (call $am_setline (i32.const 0x82140) (i32.const -1048576) (i32.const 0) (i32.const -1348168) (i32.const -299593))
    (call $am_setline (i32.const 0x82150) (i32.const -748983) (i32.const 0) (i32.const -1048576) (i32.const 299593))
    (call $am_setline (i32.const 0x82160) (i32.const -748983) (i32.const 0) (i32.const -1048576) (i32.const -299593))
    (call $am_setline (i32.const 0x82200) (i32.const -1048576) (i32.const 0) (i32.const 1198372) (i32.const 0))
    (call $am_setline (i32.const 0x82210) (i32.const 1198372) (i32.const 0) (i32.const 599186) (i32.const 199728))
    (call $am_setline (i32.const 0x82220) (i32.const 1198372) (i32.const 0) (i32.const 599186) (i32.const -199728))
    (call $am_setline (i32.const 0x82230) (i32.const -1048576) (i32.const 0) (i32.const -1348168) (i32.const 199728))
    (call $am_setline (i32.const 0x82240) (i32.const -1048576) (i32.const 0) (i32.const -1348168) (i32.const -199728))
    (call $am_setline (i32.const 0x82250) (i32.const -748983) (i32.const 0) (i32.const -1048576) (i32.const 199728))
    (call $am_setline (i32.const 0x82260) (i32.const -748983) (i32.const 0) (i32.const -1048576) (i32.const -199728))
    (call $am_setline (i32.const 0x82270) (i32.const -599186) (i32.const 0) (i32.const -599186) (i32.const -199728))
    (call $am_setline (i32.const 0x82280) (i32.const -599186) (i32.const -199728) (i32.const -399458) (i32.const -199728))
    (call $am_setline (i32.const 0x82290) (i32.const -399458) (i32.const -199728) (i32.const -399458) (i32.const 299593))
    (call $am_setline (i32.const 0x822A0) (i32.const -199728) (i32.const 0) (i32.const -199728) (i32.const -199728))
    (call $am_setline (i32.const 0x822B0) (i32.const -199728) (i32.const -199728) (i32.const 0) (i32.const -199728))
    (call $am_setline (i32.const 0x822C0) (i32.const 0) (i32.const -199728) (i32.const 0) (i32.const 299593))
    (call $am_setline (i32.const 0x822D0) (i32.const 199728) (i32.const 299593) (i32.const 199728) (i32.const -171196))
    (call $am_setline (i32.const 0x822E0) (i32.const 199728) (i32.const -171196) (i32.const 237177) (i32.const -208645))
    (call $am_setline (i32.const 0x822F0) (i32.const 237177) (i32.const -208645) (i32.const 319565) (i32.const -171196))
    (call $am_setline (i32.const 0x82300) (i32.const -524288) (i32.const -734000) (i32.const 1048576) (i32.const 0))
    (call $am_setline (i32.const 0x82310) (i32.const 1048576) (i32.const 0) (i32.const -524288) (i32.const 734000))
    (call $am_setline (i32.const 0x82320) (i32.const -524288) (i32.const 734000) (i32.const -524288) (i32.const -734000)))

  ;; ---- window ----
  (func $am_activateNewScale
    (global.set $am_m_x (i32.add (global.get $am_m_x) (call $am_half (global.get $am_m_w))))
    (global.set $am_m_y (i32.add (global.get $am_m_y) (call $am_half (global.get $am_m_h))))
    (global.set $am_m_w (call $am_ftom1 (i32.const 320)))
    (global.set $am_m_h (call $am_ftom1 (i32.const 168)))
    (global.set $am_m_x (i32.sub (global.get $am_m_x) (call $am_half (global.get $am_m_w))))
    (global.set $am_m_y (i32.sub (global.get $am_m_y) (call $am_half (global.get $am_m_h))))
    (global.set $am_m_x2 (i32.add (global.get $am_m_x) (global.get $am_m_w)))
    (global.set $am_m_y2 (i32.add (global.get $am_m_y) (global.get $am_m_h))))
  (func $am_setscale (param $s i32)
    (global.set $am_mtof (local.get $s))
    (global.set $am_ftom (call $FixedDiv (i32.const 0x10000) (local.get $s))))
  (func $am_minOutWindowScale
    (call $am_setscale (global.get $am_min_scale)) (call $am_activateNewScale))
  (func $am_maxOutWindowScale
    (call $am_setscale (global.get $am_max_scale)) (call $am_activateNewScale))
  (func $am_saveScaleAndLoc
    (global.set $am_old_x (global.get $am_m_x)) (global.set $am_old_y (global.get $am_m_y))
    (global.set $am_old_w (global.get $am_m_w)) (global.set $am_old_h (global.get $am_m_h)))
  (func $am_restoreScaleAndLoc
    (local $mo i32)
    (global.set $am_m_w (global.get $am_old_w)) (global.set $am_m_h (global.get $am_old_h))
    (if (i32.eqz (global.get $am_follow))
      (then (global.set $am_m_x (global.get $am_old_x)) (global.set $am_m_y (global.get $am_old_y)))
      (else
        (local.set $mo (i32.load (global.get $am_plr)))
        (global.set $am_m_x (i32.sub (i32.load offset=12 (local.get $mo)) (call $am_half (global.get $am_m_w))))
        (global.set $am_m_y (i32.sub (i32.load offset=16 (local.get $mo)) (call $am_half (global.get $am_m_h))))))
    (global.set $am_m_x2 (i32.add (global.get $am_m_x) (global.get $am_m_w)))
    (global.set $am_m_y2 (i32.add (global.get $am_m_y) (global.get $am_m_h)))
    (call $am_setscale (call $FixedDiv (i32.const 0x1400000) (global.get $am_m_w))))
  (func $am_changeWindowLoc
    (if (i32.or (global.get $am_pan_x) (global.get $am_pan_y))
      (then (global.set $am_follow (i32.const 0)) (global.set $am_oldloc_x (i32.const 0x7fffffff))))
    (global.set $am_m_x (i32.add (global.get $am_m_x) (global.get $am_pan_x)))
    (global.set $am_m_y (i32.add (global.get $am_m_y) (global.get $am_pan_y)))
    (if (i32.gt_s (i32.add (global.get $am_m_x) (call $am_half (global.get $am_m_w))) (global.get $am_max_x))
      (then (global.set $am_m_x (i32.sub (global.get $am_max_x) (call $am_half (global.get $am_m_w)))))
      (else (if (i32.lt_s (i32.add (global.get $am_m_x) (call $am_half (global.get $am_m_w))) (global.get $am_min_x))
        (then (global.set $am_m_x (i32.sub (global.get $am_min_x) (call $am_half (global.get $am_m_w))))))))
    (if (i32.gt_s (i32.add (global.get $am_m_y) (call $am_half (global.get $am_m_h))) (global.get $am_max_y))
      (then (global.set $am_m_y (i32.sub (global.get $am_max_y) (call $am_half (global.get $am_m_h)))))
      (else (if (i32.lt_s (i32.add (global.get $am_m_y) (call $am_half (global.get $am_m_h))) (global.get $am_min_y))
        (then (global.set $am_m_y (i32.sub (global.get $am_min_y) (call $am_half (global.get $am_m_h))))))))
    (global.set $am_m_x2 (i32.add (global.get $am_m_x) (global.get $am_m_w)))
    (global.set $am_m_y2 (i32.add (global.get $am_m_y) (global.get $am_m_h))))

  (func $am_clearMarks
    (local $i i32)
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (i32.const 10)))
      (i32.store (i32.add (i32.const 0x82000) (i32.shl (local.get $i) (i32.const 3))) (i32.const -1))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l)))
    (global.set $am_markpointnum (i32.const 0)))

  (func $am_findMinMax
    (local $i i32) (local $v i32) (local $x i32) (local $y i32) (local $a i32) (local $b i32)
    (global.set $am_min_x (i32.const 0x7fffffff)) (global.set $am_min_y (i32.const 0x7fffffff))
    (global.set $am_max_x (i32.const -0x7fffffff)) (global.set $am_max_y (i32.const -0x7fffffff))
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (global.get $numvertexes)))
      (local.set $v (i32.add (global.get $vertexes) (i32.shl (local.get $i) (i32.const 3))))
      (local.set $x (i32.load (local.get $v)))
      (local.set $y (i32.load offset=4 (local.get $v)))
      (if (i32.lt_s (local.get $x) (global.get $am_min_x)) (then (global.set $am_min_x (local.get $x)))
        (else (if (i32.gt_s (local.get $x) (global.get $am_max_x)) (then (global.set $am_max_x (local.get $x))))))
      (if (i32.lt_s (local.get $y) (global.get $am_min_y)) (then (global.set $am_min_y (local.get $y)))
        (else (if (i32.gt_s (local.get $y) (global.get $am_max_y)) (then (global.set $am_max_y (local.get $y))))))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l)))
    (local.set $a (call $FixedDiv (i32.const 0x1400000) (i32.sub (global.get $am_max_x) (global.get $am_min_x))))
    (local.set $b (call $FixedDiv (i32.const 0xA80000) (i32.sub (global.get $am_max_y) (global.get $am_min_y))))
    (global.set $am_min_scale (select (local.get $a) (local.get $b) (i32.lt_s (local.get $a) (local.get $b))))
    (global.set $am_max_scale (call $FixedDiv (i32.const 0xA80000) (i32.const 0x200000))))

  (func $am_levelInit
    (call $am_clearMarks)
    (call $am_findMinMax)
    (global.set $am_mtof (call $FixedDiv (global.get $am_min_scale) (i32.const 45875)))
    (if (i32.gt_s (global.get $am_mtof) (global.get $am_max_scale))
      (then (global.set $am_mtof (global.get $am_min_scale))))
    (global.set $am_ftom (call $FixedDiv (i32.const 0x10000) (global.get $am_mtof))))

  (func $am_initVariables
    (local $pn i32) (local $mo i32)
    (global.set $automapactive (i32.const 1))
    (global.set $am_oldloc_x (i32.const 0x7fffffff))
    (global.set $am_clock (i32.const 0))
    (global.set $am_pan_x (i32.const 0)) (global.set $am_pan_y (i32.const 0))
    (global.set $am_ftom_zoom (i32.const 0x10000)) (global.set $am_mtof_zoom (i32.const 0x10000))
    (global.set $am_m_w (call $am_ftom1 (i32.const 320)))
    (global.set $am_m_h (call $am_ftom1 (i32.const 168)))
    (local.set $pn (global.get $consoleplayer))
    (if (i32.eqz (i32.load (i32.add (global.get $playeringame) (i32.shl (local.get $pn) (i32.const 2)))))
      (then
        (local.set $pn (i32.const 0))
        (block $d (loop $l
          (br_if $d (i32.ge_s (local.get $pn) (i32.const 4)))
          (br_if $d (i32.load (i32.add (global.get $playeringame) (i32.shl (local.get $pn) (i32.const 2)))))
          (local.set $pn (i32.add (local.get $pn) (i32.const 1)))
          (br $l)))))
    (global.set $am_plr (i32.add (global.get $players) (i32.shl (i32.and (local.get $pn) (i32.const 3)) (i32.const 9))))
    (local.set $mo (i32.load (global.get $am_plr)))
    (global.set $am_m_x (i32.sub (i32.load offset=12 (local.get $mo)) (call $am_half (global.get $am_m_w))))
    (global.set $am_m_y (i32.sub (i32.load offset=16 (local.get $mo)) (call $am_half (global.get $am_m_h))))
    (call $am_changeWindowLoc)
    (call $am_saveScaleAndLoc)
    ;; the status bar is drawn completely
    (global.set $st_firsttime (i32.const 1)))

  (func $AM_Stop
    (global.set $automapactive (i32.const 0))
    ;; closing feeds the cheats a key with code 0 (chapter 10 §3.2)
    (call $G_CheatFeedKey (i32.const 0))
    (global.set $am_stopped (i32.const 1)))

  (func $AM_Start
    (local $i i32)
    (if (i32.eqz (global.get $am_stopped)) (then (call $AM_Stop)))
    (global.set $am_stopped (i32.const 0))
    (if (i32.or (i32.ne (global.get $am_lastlevel) (global.get $gamemap)) (i32.ne (global.get $am_lastepisode) (global.get $gameepisode)))
      (then
        (call $am_levelInit)
        (global.set $am_lastlevel (global.get $gamemap))
        (global.set $am_lastepisode (global.get $gameepisode))))
    (call $am_initshapes)
    (call $am_initVariables)
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (i32.const 10)))
      (i32.store (i32.add (i32.const 0x80180) (i32.shl (local.get $i) (i32.const 2)))
        (call $st_load (i32.const 20) (i32.add (i32.const 48) (local.get $i)) (i32.const 0) (i32.const 0)))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l))))

  ;; the game's cheat code calls this when "iddt" is complete; the key that completed it is passed on
  (func $AM_CheatToggle
    (global.set $am_cheating (i32.rem_u (i32.add (global.get $am_cheating) (i32.const 1)) (i32.const 3)))
    (global.set $am_cheatkey (i32.const 1)))

  (func $AM_Responder (param $ev i32) (result i32)
    (local $rc i32) (local $type i32) (local $key i32) (local $n i32) (local $b i32)
    (local.set $type (i32.load (local.get $ev)))
    (local.set $key (i32.load offset=4 (local.get $ev)))
    (if (i32.eqz (global.get $automapactive))
      (then
        (if (i32.and (i32.eqz (local.get $type)) (i32.eq (local.get $key) (i32.const 9)))
          (then
            (call $AM_Start)
            (global.set $viewactive (i32.const 0))
            (local.set $rc (i32.const 1)))))
      (else (if (i32.eqz (local.get $type))
        (then
          (local.set $rc (i32.const 1))
          (block $sw
            (if (i32.eq (local.get $key) (i32.const 0xae))   ;; right
              (then (if (global.get $am_follow) (then (local.set $rc (i32.const 0)))
                (else (global.set $am_pan_x (call $am_ftom1 (i32.const 4))))) (br $sw)))
            (if (i32.eq (local.get $key) (i32.const 0xac))   ;; left
              (then (if (global.get $am_follow) (then (local.set $rc (i32.const 0)))
                (else (global.set $am_pan_x (i32.sub (i32.const 0) (call $am_ftom1 (i32.const 4)))))) (br $sw)))
            (if (i32.eq (local.get $key) (i32.const 0xad))   ;; up
              (then (if (global.get $am_follow) (then (local.set $rc (i32.const 0)))
                (else (global.set $am_pan_y (call $am_ftom1 (i32.const 4))))) (br $sw)))
            (if (i32.eq (local.get $key) (i32.const 0xaf))   ;; down
              (then (if (global.get $am_follow) (then (local.set $rc (i32.const 0)))
                (else (global.set $am_pan_y (i32.sub (i32.const 0) (call $am_ftom1 (i32.const 4)))))) (br $sw)))
            (if (i32.eq (local.get $key) (i32.const 0x2d))   ;; '-' zoom out
              (then (global.set $am_mtof_zoom (i32.const 64250)) (global.set $am_ftom_zoom (i32.const 66846)) (br $sw)))
            (if (i32.eq (local.get $key) (i32.const 0x3d))   ;; '=' zoom in
              (then (global.set $am_mtof_zoom (i32.const 66846)) (global.set $am_ftom_zoom (i32.const 64250)) (br $sw)))
            (if (i32.eq (local.get $key) (i32.const 9))      ;; Tab
              (then
                (global.set $am_bigstate (i32.const 0))
                (global.set $viewactive (i32.const 1))
                (call $AM_Stop)
                (br $sw)))
            (if (i32.eq (local.get $key) (i32.const 0x30))   ;; '0'
              (then
                (global.set $am_bigstate (i32.eqz (global.get $am_bigstate)))
                (if (global.get $am_bigstate)
                  (then (call $am_saveScaleAndLoc) (call $am_minOutWindowScale))
                  (else (call $am_restoreScaleAndLoc)))
                (br $sw)))
            (if (i32.eq (local.get $key) (i32.const 0x66))   ;; 'f'
              (then
                (global.set $am_follow (i32.eqz (global.get $am_follow)))
                (global.set $am_oldloc_x (i32.const 0x7fffffff))
                (i32.store offset=232 (global.get $am_plr) (call $txt (select (i32.const 48) (i32.const 49) (global.get $am_follow))))
                (br $sw)))
            (if (i32.eq (local.get $key) (i32.const 0x67))   ;; 'g'
              (then
                (global.set $am_grid (i32.eqz (global.get $am_grid)))
                (i32.store offset=232 (global.get $am_plr) (call $txt (select (i32.const 50) (i32.const 51) (global.get $am_grid))))
                (br $sw)))
            (if (i32.eq (local.get $key) (i32.const 0x6d))   ;; 'm'
              (then
                (local.set $n (call $strlen (call $txt (i32.const 52))))
                (if (i32.gt_u (local.get $n) (i32.const 200)) (then (local.set $n (i32.const 200))))
                (memory.copy (i32.const 0x82420) (call $txt (i32.const 52)) (local.get $n))
                (local.set $b (i32.add (i32.const 0x82420) (local.get $n)))
                (i32.store8 (local.get $b) (i32.const 32))
                (i32.store8 offset=1 (local.get $b) (i32.add (i32.const 48) (global.get $am_markpointnum)))
                (i32.store8 offset=2 (local.get $b) (i32.const 0))
                (i32.store offset=232 (global.get $am_plr) (i32.const 0x82420))
                (local.set $b (i32.add (i32.const 0x82000) (i32.shl (global.get $am_markpointnum) (i32.const 3))))
                (i32.store (local.get $b) (i32.add (global.get $am_m_x) (call $am_half (global.get $am_m_w))))
                (i32.store offset=4 (local.get $b) (i32.add (global.get $am_m_y) (call $am_half (global.get $am_m_h))))
                (global.set $am_markpointnum (i32.rem_u (i32.add (global.get $am_markpointnum) (i32.const 1)) (i32.const 10)))
                (br $sw)))
            (if (i32.eq (local.get $key) (i32.const 0x63))   ;; 'c'
              (then
                (call $am_clearMarks)
                (i32.store offset=232 (global.get $am_plr) (call $txt (i32.const 53)))
                (br $sw)))
            (local.set $rc (i32.const 0)))
          (if (global.get $am_cheatkey) (then (local.set $rc (i32.const 0)))))
        (else (if (i32.eq (local.get $type) (i32.const 1))
          (then
            (if (i32.or (i32.eq (local.get $key) (i32.const 0xae)) (i32.eq (local.get $key) (i32.const 0xac)))
              (then (if (i32.eqz (global.get $am_follow)) (then (global.set $am_pan_x (i32.const 0))))))
            (if (i32.or (i32.eq (local.get $key) (i32.const 0xad)) (i32.eq (local.get $key) (i32.const 0xaf)))
              (then (if (i32.eqz (global.get $am_follow)) (then (global.set $am_pan_y (i32.const 0))))))
            (if (i32.or (i32.eq (local.get $key) (i32.const 0x2d)) (i32.eq (local.get $key) (i32.const 0x3d)))
              (then (global.set $am_mtof_zoom (i32.const 0x10000)) (global.set $am_ftom_zoom (i32.const 0x10000))))))))))
    (global.set $am_cheatkey (i32.const 0))
    (local.get $rc))

  (func $AM_Ticker
    (local $mo i32) (local $s i32)
    (global.set $am_cheatkey (i32.const 0))
    (if (i32.eqz (global.get $automapactive)) (then (return)))
    (global.set $am_clock (i32.add (global.get $am_clock) (i32.const 1)))
    (if (global.get $am_follow)
      (then
        (local.set $mo (i32.load (global.get $am_plr)))
        (if (i32.or (i32.ne (global.get $am_oldloc_x) (i32.load offset=12 (local.get $mo)))
                    (i32.ne (global.get $am_oldloc_y) (i32.load offset=16 (local.get $mo))))
          (then
            (global.set $am_m_x (i32.sub (call $am_ftom1 (call $am_mtof1 (i32.load offset=12 (local.get $mo)))) (call $am_half (global.get $am_m_w))))
            (global.set $am_m_y (i32.sub (call $am_ftom1 (call $am_mtof1 (i32.load offset=16 (local.get $mo)))) (call $am_half (global.get $am_m_h))))
            (global.set $am_m_x2 (i32.add (global.get $am_m_x) (global.get $am_m_w)))
            (global.set $am_m_y2 (i32.add (global.get $am_m_y) (global.get $am_m_h)))
            (global.set $am_oldloc_x (i32.load offset=12 (local.get $mo)))
            (global.set $am_oldloc_y (i32.load offset=16 (local.get $mo)))))))
    (if (i32.ne (global.get $am_ftom_zoom) (i32.const 0x10000))
      (then
        (call $am_setscale (call $FixedMul (global.get $am_mtof) (global.get $am_mtof_zoom)))
        (if (i32.lt_s (global.get $am_mtof) (global.get $am_min_scale))
          (then (call $am_minOutWindowScale))
          (else (if (i32.gt_s (global.get $am_mtof) (global.get $am_max_scale))
            (then (call $am_maxOutWindowScale))
            (else (call $am_activateNewScale)))))))
    (if (i32.or (global.get $am_pan_x) (global.get $am_pan_y)) (then (call $am_changeWindowLoc))))

  ;; ---- lines ----
  (func $am_outcode (param $x i32) (param $y i32) (result i32)
    (local $oc i32)
    (if (i32.lt_s (local.get $y) (i32.const 0)) (then (local.set $oc (i32.const 8)))
      (else (if (i32.ge_s (local.get $y) (i32.const 168)) (then (local.set $oc (i32.const 4))))))
    (if (i32.lt_s (local.get $x) (i32.const 0)) (then (local.set $oc (i32.or (local.get $oc) (i32.const 1))))
      (else (if (i32.ge_s (local.get $x) (i32.const 320)) (then (local.set $oc (i32.or (local.get $oc) (i32.const 2)))))))
    (local.get $oc))
  ;; division cut toward zero that never traps
  (func $am_div (param $a i32) (param $b i32) (result i32)
    (if (i32.eqz (local.get $b)) (then (return (i32.const 0))))
    (if (i32.and (i32.eq (local.get $a) (i32.const 0x80000000)) (i32.eq (local.get $b) (i32.const -1))) (then (return (local.get $a))))
    (i32.div_s (local.get $a) (local.get $b)))

  ;; map line -> clipped pixel line in $am_fax.. ; returns whether visible
  (func $am_clip (param $ax i32) (param $ay i32) (param $bx i32) (param $by i32) (result i32)
    (local $o1 i32) (local $o2 i32) (local $out i32) (local $tx i32) (local $ty i32)
    (if (i32.gt_s (local.get $ay) (global.get $am_m_y2)) (then (local.set $o1 (i32.const 8)))
      (else (if (i32.lt_s (local.get $ay) (global.get $am_m_y)) (then (local.set $o1 (i32.const 4))))))
    (if (i32.gt_s (local.get $by) (global.get $am_m_y2)) (then (local.set $o2 (i32.const 8)))
      (else (if (i32.lt_s (local.get $by) (global.get $am_m_y)) (then (local.set $o2 (i32.const 4))))))
    (if (i32.and (local.get $o1) (local.get $o2)) (then (return (i32.const 0))))
    (if (i32.lt_s (local.get $ax) (global.get $am_m_x)) (then (local.set $o1 (i32.or (local.get $o1) (i32.const 1))))
      (else (if (i32.gt_s (local.get $ax) (global.get $am_m_x2)) (then (local.set $o1 (i32.or (local.get $o1) (i32.const 2)))))))
    (if (i32.lt_s (local.get $bx) (global.get $am_m_x)) (then (local.set $o2 (i32.or (local.get $o2) (i32.const 1))))
      (else (if (i32.gt_s (local.get $bx) (global.get $am_m_x2)) (then (local.set $o2 (i32.or (local.get $o2) (i32.const 2)))))))
    (if (i32.and (local.get $o1) (local.get $o2)) (then (return (i32.const 0))))
    (global.set $am_fax (call $am_cx (local.get $ax)))
    (global.set $am_fay (call $am_cy (local.get $ay)))
    (global.set $am_fbx (call $am_cx (local.get $bx)))
    (global.set $am_fby (call $am_cy (local.get $by)))
    (local.set $o1 (call $am_outcode (global.get $am_fax) (global.get $am_fay)))
    (local.set $o2 (call $am_outcode (global.get $am_fbx) (global.get $am_fby)))
    (if (i32.and (local.get $o1) (local.get $o2)) (then (return (i32.const 0))))
    (block $d (loop $l
      (br_if $d (i32.eqz (i32.or (local.get $o1) (local.get $o2))))
      (local.set $out (select (local.get $o1) (local.get $o2) (local.get $o1)))
      (if (i32.and (local.get $out) (i32.const 8))
        (then
          (local.set $tx (i32.add (global.get $am_fax) (call $am_div
            (i32.mul (i32.sub (global.get $am_fbx) (global.get $am_fax)) (global.get $am_fay))
            (i32.sub (global.get $am_fay) (global.get $am_fby)))))
          (local.set $ty (i32.const 0)))
        (else (if (i32.and (local.get $out) (i32.const 4))
          (then
            (local.set $tx (i32.add (global.get $am_fax) (call $am_div
              (i32.mul (i32.sub (global.get $am_fbx) (global.get $am_fax)) (i32.sub (global.get $am_fay) (i32.const 168)))
              (i32.sub (global.get $am_fay) (global.get $am_fby)))))
            (local.set $ty (i32.const 167)))
          (else (if (i32.and (local.get $out) (i32.const 2))
            (then
              (local.set $ty (i32.add (global.get $am_fay) (call $am_div
                (i32.mul (i32.sub (global.get $am_fby) (global.get $am_fay)) (i32.sub (i32.const 319) (global.get $am_fax)))
                (i32.sub (global.get $am_fbx) (global.get $am_fax)))))
              (local.set $tx (i32.const 319)))
            (else
              (local.set $ty (i32.add (global.get $am_fay) (call $am_div
                (i32.mul (i32.sub (global.get $am_fby) (global.get $am_fay)) (i32.sub (i32.const 0) (global.get $am_fax)))
                (i32.sub (global.get $am_fbx) (global.get $am_fax)))))
              (local.set $tx (i32.const 0))))))))
      (if (i32.eq (local.get $out) (local.get $o1))
        (then (global.set $am_fax (local.get $tx)) (global.set $am_fay (local.get $ty))
          (local.set $o1 (call $am_outcode (local.get $tx) (local.get $ty))))
        (else (global.set $am_fbx (local.get $tx)) (global.set $am_fby (local.get $ty))
          (local.set $o2 (call $am_outcode (local.get $tx) (local.get $ty)))))
      (if (i32.and (local.get $o1) (local.get $o2)) (then (return (i32.const 0))))
      (br $l)))
    (i32.const 1))

  (func $am_drawFline (param $color i32)
    (local $x i32) (local $y i32) (local $dx i32) (local $dy i32) (local $ax i32) (local $ay i32)
    (local $sx i32) (local $sy i32) (local $d i32) (local $bx i32) (local $by i32)
    (if (i32.or (i32.or (i32.ge_u (global.get $am_fax) (i32.const 320)) (i32.ge_u (global.get $am_fbx) (i32.const 320)))
                (i32.or (i32.ge_u (global.get $am_fay) (i32.const 168)) (i32.ge_u (global.get $am_fby) (i32.const 168))))
      (then (return)))
    (local.set $x (global.get $am_fax)) (local.set $y (global.get $am_fay))
    (local.set $bx (global.get $am_fbx)) (local.set $by (global.get $am_fby))
    (local.set $dx (i32.sub (local.get $bx) (local.get $x)))
    (local.set $dy (i32.sub (local.get $by) (local.get $y)))
    (local.set $ax (i32.shl (call $iabs (local.get $dx)) (i32.const 1)))
    (local.set $ay (i32.shl (call $iabs (local.get $dy)) (i32.const 1)))
    (local.set $sx (select (i32.const -1) (i32.const 1) (i32.lt_s (local.get $dx) (i32.const 0))))
    (local.set $sy (select (i32.const -1) (i32.const 1) (i32.lt_s (local.get $dy) (i32.const 0))))
    (if (i32.gt_s (local.get $ax) (local.get $ay))
      (then
        (local.set $d (i32.sub (local.get $ay) (i32.div_s (local.get $ax) (i32.const 2))))
        (loop $l
          (i32.store8 (i32.add (i32.const 0x400000) (i32.add (i32.mul (local.get $y) (i32.const 320)) (local.get $x))) (local.get $color))
          (if (i32.eq (local.get $x) (local.get $bx)) (then (return)))
          (if (i32.ge_s (local.get $d) (i32.const 0))
            (then (local.set $y (i32.add (local.get $y) (local.get $sy))) (local.set $d (i32.sub (local.get $d) (local.get $ax)))))
          (local.set $x (i32.add (local.get $x) (local.get $sx)))
          (local.set $d (i32.add (local.get $d) (local.get $ay)))
          (br $l)))
      (else
        (local.set $d (i32.sub (local.get $ax) (i32.div_s (local.get $ay) (i32.const 2))))
        (loop $l
          (i32.store8 (i32.add (i32.const 0x400000) (i32.add (i32.mul (local.get $y) (i32.const 320)) (local.get $x))) (local.get $color))
          (if (i32.eq (local.get $y) (local.get $by)) (then (return)))
          (if (i32.ge_s (local.get $d) (i32.const 0))
            (then (local.set $x (i32.add (local.get $x) (local.get $sx))) (local.set $d (i32.sub (local.get $d) (local.get $ay)))))
          (local.set $y (i32.add (local.get $y) (local.get $sy)))
          (local.set $d (i32.add (local.get $d) (local.get $ax)))
          (br $l)))))

  (func $am_drawMline (param $ax i32) (param $ay i32) (param $bx i32) (param $by i32) (param $color i32)
    (if (call $am_clip (local.get $ax) (local.get $ay) (local.get $bx) (local.get $by))
      (then (call $am_drawFline (local.get $color)))))

  ;; shape of n lines at $tbl, turned by angle, moved to (x,y)
  (func $am_drawShape (param $tbl i32) (param $n i32) (param $angle i32) (param $color i32) (param $x i32) (param $y i32)
    (local $i i32) (local $ax i32) (local $ay i32) (local $bx i32) (local $by i32) (local $c i32) (local $s i32) (local $t i32) (local $f i32)
    (local.set $f (i32.shr_u (local.get $angle) (i32.const 19)))
    (local.set $c (call $finecosine (local.get $f)))
    (local.set $s (call $finesine (local.get $f)))
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (local.get $n)))
      (local.set $ax (i32.load (local.get $tbl))) (local.set $ay (i32.load offset=4 (local.get $tbl)))
      (local.set $bx (i32.load offset=8 (local.get $tbl))) (local.set $by (i32.load offset=12 (local.get $tbl)))
      (if (local.get $angle)
        (then
          (local.set $t (i32.sub (call $FixedMul (local.get $ax) (local.get $c)) (call $FixedMul (local.get $ay) (local.get $s))))
          (local.set $ay (i32.add (call $FixedMul (local.get $ax) (local.get $s)) (call $FixedMul (local.get $ay) (local.get $c))))
          (local.set $ax (local.get $t))
          (local.set $t (i32.sub (call $FixedMul (local.get $bx) (local.get $c)) (call $FixedMul (local.get $by) (local.get $s))))
          (local.set $by (i32.add (call $FixedMul (local.get $bx) (local.get $s)) (call $FixedMul (local.get $by) (local.get $c))))
          (local.set $bx (local.get $t))))
      (call $am_drawMline (i32.add (local.get $ax) (local.get $x)) (i32.add (local.get $ay) (local.get $y))
        (i32.add (local.get $bx) (local.get $x)) (i32.add (local.get $by) (local.get $y)) (local.get $color))
      (local.set $tbl (i32.add (local.get $tbl) (i32.const 16)))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l))))

  (func $am_drawGrid
    (local $start i32) (local $end i32) (local $r i32) (local $v i32)
    (local.set $start (global.get $am_m_x))
    (local.set $r (i32.rem_s (i32.sub (local.get $start) (global.get $bmaporgx)) (i32.const 0x800000)))
    (if (local.get $r) (then (local.set $start (i32.add (local.get $start) (i32.sub (i32.const 0x800000) (local.get $r))))))
    (local.set $end (i32.add (global.get $am_m_x) (global.get $am_m_w)))
    (local.set $v (local.get $start))
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $v) (local.get $end)))
      (call $am_drawMline (local.get $v) (global.get $am_m_y) (local.get $v) (i32.add (global.get $am_m_y) (global.get $am_m_h)) (i32.const 104))
      (local.set $v (i32.add (local.get $v) (i32.const 0x800000)))
      (br $l)))
    (local.set $start (global.get $am_m_y))
    (local.set $r (i32.rem_s (i32.sub (local.get $start) (global.get $bmaporgy)) (i32.const 0x800000)))
    (if (local.get $r) (then (local.set $start (i32.add (local.get $start) (i32.sub (i32.const 0x800000) (local.get $r))))))
    (local.set $end (i32.add (global.get $am_m_y) (global.get $am_m_h)))
    (local.set $v (local.get $start))
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $v) (local.get $end)))
      (call $am_drawMline (global.get $am_m_x) (local.get $v) (i32.add (global.get $am_m_x) (global.get $am_m_w)) (local.get $v) (i32.const 104))
      (local.set $v (i32.add (local.get $v) (i32.const 0x800000)))
      (br $l))))

  (func $am_drawWalls
    (local $i i32) (local $l i32) (local $fl i32) (local $back i32) (local $front i32) (local $col i32)
    (local $v1 i32) (local $v2 i32)
    (block $d (loop $lp
      (br_if $d (i32.ge_s (local.get $i) (global.get $numlines)))
      (local.set $l (i32.add (global.get $lines) (i32.mul (local.get $i) (i32.const 96))))
      (local.set $fl (i32.load offset=16 (local.get $l)))
      (local.set $back (i32.load offset=60 (local.get $l)))
      (local.set $front (i32.load offset=56 (local.get $l)))
      (local.set $col (i32.const -1))
      (if (i32.or (global.get $am_cheating) (i32.and (local.get $fl) (i32.const 256)))
        (then
          (if (i32.eqz (i32.and (i32.ne (i32.and (local.get $fl) (i32.const 128)) (i32.const 0)) (i32.eqz (global.get $am_cheating))))
            (then
              (if (i32.eqz (local.get $back))
                (then (local.set $col (i32.const 176)))
                (else
                  (if (i32.eq (i32.load offset=20 (local.get $l)) (i32.const 39))
                    (then (local.set $col (i32.const 184)))
                    (else (if (i32.and (local.get $fl) (i32.const 32))
                      (then (local.set $col (i32.const 176)))
                      (else (if (i32.ne (i32.load (local.get $back)) (i32.load (local.get $front)))
                        (then (local.set $col (i32.const 64)))
                        (else (if (i32.ne (i32.load offset=4 (local.get $back)) (i32.load offset=4 (local.get $front)))
                          (then (local.set $col (i32.const 231)))
                          (else (if (global.get $am_cheating) (then (local.set $col (i32.const 96)))))))))))))))))
        (else
          (if (i32.and (i32.ne (i32.load offset=76 (global.get $am_plr)) (i32.const 0)) (i32.eqz (i32.and (local.get $fl) (i32.const 128))))
            (then (local.set $col (i32.const 99))))))
      (if (i32.ge_s (local.get $col) (i32.const 0))
        (then
          (local.set $v1 (i32.load (local.get $l)))
          (local.set $v2 (i32.load offset=4 (local.get $l)))
          (call $am_drawMline (i32.load (local.get $v1)) (i32.load offset=4 (local.get $v1))
            (i32.load (local.get $v2)) (i32.load offset=4 (local.get $v2)) (local.get $col))))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $lp))))

  (func $am_drawPlayers
    (local $i i32) (local $p i32) (local $mo i32) (local $col i32)
    (if (i32.eqz (global.get $netgame))
      (then
        (local.set $mo (i32.load (global.get $am_plr)))
        (if (global.get $am_cheating)
          (then (call $am_drawShape (i32.const 0x82200) (i32.const 16) (i32.load offset=32 (local.get $mo)) (i32.const 209)
            (i32.load offset=12 (local.get $mo)) (i32.load offset=16 (local.get $mo))))
          (else (call $am_drawShape (i32.const 0x82100) (i32.const 7) (i32.load offset=32 (local.get $mo)) (i32.const 209)
            (i32.load offset=12 (local.get $mo)) (i32.load offset=16 (local.get $mo)))))
        (return)))
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (i32.const 4)))
      (local.set $p (i32.add (global.get $players) (i32.shl (local.get $i) (i32.const 9))))
      (block $skip
        (br_if $skip (i32.and (i32.and (i32.ne (global.get $deathmatch) (i32.const 0)) (i32.eqz (global.get $singledemo)))
          (i32.ne (local.get $p) (global.get $am_plr))))
        (br_if $skip (i32.eqz (i32.load (i32.add (global.get $playeringame) (i32.shl (local.get $i) (i32.const 2))))))
        (local.set $col (if (result i32) (i32.load offset=68 (local.get $p)) (then (i32.const 246))
          (else (i32.load8_u (i32.add (i32.const 0x82404) (local.get $i))))))
        (local.set $mo (i32.load (local.get $p)))
        (call $am_drawShape (i32.const 0x82100) (i32.const 7) (i32.load offset=32 (local.get $mo)) (local.get $col)
          (i32.load offset=12 (local.get $mo)) (i32.load offset=16 (local.get $mo))))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l))))
  ;; player colors 112 96 64 176
  (data (i32.const 0x82404) "\70\60\40\b0")

  (func $am_drawThings
    (local $i i32) (local $t i32)
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (global.get $numsectors)))
      (local.set $t (i32.load offset=68 (i32.add (global.get $sectors) (i32.shl (local.get $i) (i32.const 7)))))
      (block $d2 (loop $l2
        (br_if $d2 (i32.eqz (local.get $t)))
        (call $am_drawShape (i32.const 0x82300) (i32.const 3) (i32.load offset=32 (local.get $t)) (i32.const 112)
          (i32.load offset=12 (local.get $t)) (i32.load offset=16 (local.get $t)))
        (local.set $t (i32.load offset=24 (local.get $t)))
        (br $l2)))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l))))

  (func $am_drawMarks
    (local $i i32) (local $m i32) (local $fx i32) (local $fy i32)
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (i32.const 10)))
      (local.set $m (i32.add (i32.const 0x82000) (i32.shl (local.get $i) (i32.const 3))))
      (if (i32.ne (i32.load (local.get $m)) (i32.const -1))
        (then
          (local.set $fx (call $am_cx (i32.load (local.get $m))))
          (local.set $fy (call $am_cy (i32.load offset=4 (local.get $m))))
          (if (i32.and (i32.and (i32.ge_s (local.get $fx) (i32.const 0)) (i32.le_s (local.get $fx) (i32.const 315)))
                       (i32.and (i32.ge_s (local.get $fy) (i32.const 0)) (i32.le_s (local.get $fy) (i32.const 162))))
            (then (call $V_DrawPatch (local.get $fx) (local.get $fy) (i32.const 0)
              (i32.load (i32.add (i32.const 0x80180) (i32.shl (local.get $i) (i32.const 2)))))))))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l))))

  (func $AM_Drawer
    (if (i32.eqz (global.get $automapactive)) (then (return)))
    (memory.fill (i32.const 0x400000) (i32.const 0) (i32.const 53760))
    (if (global.get $am_grid) (then (call $am_drawGrid)))
    (call $am_drawWalls)
    (call $am_drawPlayers)
    (if (i32.eq (global.get $am_cheating) (i32.const 2)) (then (call $am_drawThings)))
    (i32.store8 (i32.const 0x4069A0) (i32.const 96))
    (call $am_drawMarks))
