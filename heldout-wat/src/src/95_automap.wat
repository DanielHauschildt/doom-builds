;; ===================================================================
;; Automap (am_map)
;; ===================================================================
(global $automapactive (mut i32) (i32.const 0)) (global $followplayer (mut i32) (i32.const 1)) (global $grid (mut i32) (i32.const 0)) (global $amcheating (mut i32) (i32.const 0)) (global $bigstate (mut i32) (i32.const 0))
(global $m_x (mut i32) (i32.const 0)) (global $m_y (mut i32) (i32.const 0)) (global $m_w (mut i32) (i32.const 0)) (global $m_h (mut i32) (i32.const 0)) (global $m_x2 (mut i32) (i32.const 0)) (global $m_y2 (mut i32) (i32.const 0))
(global $min_x (mut i32) (i32.const 0)) (global $min_y (mut i32) (i32.const 0)) (global $max_x (mut i32) (i32.const 0)) (global $max_y (mut i32) (i32.const 0))
(global $minscale (mut i32) (i32.const 0)) (global $maxscale (mut i32) (i32.const 0)) (global $mtof (mut i32) (i32.const 13107)) (global $ftom (mut i32) (i32.const 0))
(global $panx (mut i32) (i32.const 0)) (global $pany (mut i32) (i32.const 0)) (global $mtofmul (mut i32) (i32.const 65536)) (global $ftommul (mut i32) (i32.const 65536))
(global $oldlocx (mut i32) (i32.const 0)) (global $oldlocy (mut i32) (i32.const 0)) (global $lastlevel (mut i32) (i32.const -1)) (global $marknum (mut i32) (i32.const 0)) (global $amstopped (mut i32) (i32.const 1))
(data (i32.const @arrow_player) "\00\00\f0\ff\00\00\00\00\24\49\12\00\00\00\00\00\24\49\12\00\00\00\00\00\92\24\09\00\49\92\04\00\24\49\12\00\00\00\00\00\92\24\09\00\b7\6d\fb\ff\00\00\f0\ff\00\00\00\00\b8\6d\eb\ff\49\92\04\00\00\00\f0\ff\00\00\00\00\b8\6d\eb\ff\b7\6d\fb\ff\49\92\f4\ff\00\00\00\00\00\00\f0\ff\49\92\04\00\49\92\f4\ff\00\00\00\00\00\00\f0\ff\b7\6d\fb\ff")
(data (i32.const @arrow_cheat) "\00\00\f0\ff\00\00\00\00\24\49\12\00\00\00\00\00\24\49\12\00\00\00\00\00\92\24\09\00\30\0c\03\00\24\49\12\00\00\00\00\00\92\24\09\00\d0\f3\fc\ff\00\00\f0\ff\00\00\00\00\b8\6d\eb\ff\30\0c\03\00\00\00\f0\ff\00\00\00\00\b8\6d\eb\ff\d0\f3\fc\ff\49\92\f4\ff\00\00\00\00\00\00\f0\ff\30\0c\03\00\49\92\f4\ff\00\00\00\00\00\00\f0\ff\d0\f3\fc\ff\6e\db\f6\ff\00\00\00\00\6e\db\f6\ff\d0\f3\fc\ff\6e\db\f6\ff\d0\f3\fc\ff\9e\e7\f9\ff\d0\f3\fc\ff\9e\e7\f9\ff\d0\f3\fc\ff\9e\e7\f9\ff\49\92\04\00\d0\f3\fc\ff\00\00\00\00\d0\f3\fc\ff\d0\f3\fc\ff\d0\f3\fc\ff\d0\f3\fc\ff\00\00\00\00\d0\f3\fc\ff\00\00\00\00\d0\f3\fc\ff\00\00\00\00\49\92\04\00\30\0c\03\00\49\92\04\00\30\0c\03\00\44\63\fd\ff\30\0c\03\00\44\63\fd\ff\79\9e\03\00\fb\d0\fc\ff\79\9e\03\00\fb\d0\fc\ff\4d\e0\04\00\44\63\fd\ff")
(data (i32.const @arrow_thing) "\00\80\ff\ff\cd\4c\ff\ff\00\00\01\00\00\00\00\00\00\00\01\00\00\00\00\00\00\80\ff\ff\33\b3\00\00\00\80\ff\ff\33\b3\00\00\00\80\ff\ff\cd\4c\ff\ff")
(func $MTOF (param $x i32) (result i32) (i32.shr_s (call $FixedMul (local.get $x) (global.get $mtof)) (i32.const 16)))
(func $FTOM (param $x i32) (result i32) (call $FixedMul (i32.shl (local.get $x) (i32.const 16)) (global.get $ftom)))
(func $CX (param $x i32) (result i32) (call $MTOF (i32.sub (local.get $x) (global.get $m_x))))
(func $CY (param $y i32) (result i32) (i32.sub (i32.const 168) (call $MTOF (i32.sub (local.get $y) (global.get $m_y)))))
(func $half (param $v i32) (result i32) (i32.div_s (local.get $v) (i32.const 2)))
(func $amcorner (global.set $m_x2 (i32.add (global.get $m_x) (global.get $m_w))) (global.set $m_y2 (i32.add (global.get $m_y) (global.get $m_h))))
(func $amplayer (result i32) (i32.load offset=@pl.mo (call $cplayer)))
(func $setmtof (param $s i32) (global.set $mtof (local.get $s)) (global.set $ftom (call $FixedDiv (i32.const 65536) (local.get $s))))
(func $AM_activateNewScale
  (global.set $m_x (i32.add (global.get $m_x) (call $half (global.get $m_w)))) (global.set $m_y (i32.add (global.get $m_y) (call $half (global.get $m_h))))
  (global.set $m_w (call $FTOM (i32.const 320))) (global.set $m_h (call $FTOM (i32.const 168)))
  (global.set $m_x (i32.sub (global.get $m_x) (call $half (global.get $m_w)))) (global.set $m_y (i32.sub (global.get $m_y) (call $half (global.get $m_h)))) (call $amcorner))
(func $clearmarks (memory.fill (i32.const @ammarks) (i32.const 255) (i32.const 80)) (global.set $marknum (i32.const 0)))

(func $AM_LevelInit (local $i i32) (local $x i32) (local $y i32)
  (call $clearmarks)
  (global.set $min_x (i32.const @MAXINT)) (global.set $min_y (i32.const @MAXINT)) (global.set $max_x (i32.const 0x80000001)) (global.set $max_y (i32.const 0x80000001))
  (block $e (loop $l (br_if $e (i32.ge_s (local.get $i) (global.get $numvertexes)))
    (local.set $x (i32.load (call $vertex (local.get $i)))) (local.set $y (i32.load offset=4 (call $vertex (local.get $i))))
    (if (i32.lt_s (local.get $x) (global.get $min_x)) (then (global.set $min_x (local.get $x))) (else (if (i32.gt_s (local.get $x) (global.get $max_x)) (then (global.set $max_x (local.get $x))))))
    (if (i32.lt_s (local.get $y) (global.get $min_y)) (then (global.set $min_y (local.get $y))) (else (if (i32.gt_s (local.get $y) (global.get $max_y)) (then (global.set $max_y (local.get $y))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
  (global.set $minscale (call $min (call $FixedDiv (i32.const 20971520) (i32.sub (global.get $max_x) (global.get $min_x))) (call $FixedDiv (i32.const 11010048) (i32.sub (global.get $max_y) (global.get $min_y)))))
  (global.set $maxscale (i32.const 344064))
  (local.set $i (call $FixedDiv (global.get $minscale) (i32.const 45875)))
  (call $setmtof (select (global.get $minscale) (local.get $i) (i32.gt_s (local.get $i) (global.get $maxscale)))))

(func $AM_Start (local $i i32)
  (if (i32.eqz (global.get $amstopped)) (then (call $AM_Stop))) (global.set $amstopped (i32.const 0))
  (local.set $i (i32.add (i32.mul (global.get $gameepisode) (i32.const 100)) (global.get $gamemap)))
  (if (i32.ne (local.get $i) (global.get $lastlevel)) (then (call $AM_LevelInit) (global.set $lastlevel (local.get $i))))
  (global.set $automapactive (i32.const 1)) (global.set $oldlocx (i32.const @MAXINT)) (global.set $panx (i32.const 0)) (global.set $pany (i32.const 0)) (global.set $mtofmul (i32.const 65536)) (global.set $ftommul (i32.const 65536))
  (global.set $m_w (call $FTOM (i32.const 320))) (global.set $m_h (call $FTOM (i32.const 168)))
  (global.set $m_x (i32.sub (i32.load offset=@mo.x (call $amplayer)) (call $half (global.get $m_w)))) (global.set $m_y (i32.sub (i32.load offset=@mo.y (call $amplayer)) (call $half (global.get $m_h))))
  (call $AM_changeWindowLoc) (call $AM_saveLoc)
  (global.set $st_firsttime (i32.const 1)))
(func $AM_saveLoc (i32.store (i32.const @amsave) (global.get $m_x)) (i32.store offset=4 (i32.const @amsave) (global.get $m_y)) (i32.store offset=8 (i32.const @amsave) (global.get $m_w)) (i32.store offset=12 (i32.const @amsave) (global.get $m_h)))
(func $AM_Stop (global.set $automapactive (i32.const 0)) (if (i32.eqz (global.get $netgame)) (then (call $ST_Cheats (i32.const 1)))) (global.set $amstopped (i32.const 1)))

(func $AM_changeWindowLoc (local $w i32) (local $h i32)
  (if (i32.or (global.get $panx) (global.get $pany)) (then (global.set $followplayer (i32.const 0)) (global.set $oldlocx (i32.const @MAXINT))))
  (global.set $m_x (i32.add (global.get $m_x) (global.get $panx))) (global.set $m_y (i32.add (global.get $m_y) (global.get $pany)))
  (local.set $w (call $half (global.get $m_w))) (local.set $h (call $half (global.get $m_h)))
  (if (i32.gt_s (i32.add (global.get $m_x) (local.get $w)) (global.get $max_x)) (then (global.set $m_x (i32.sub (global.get $max_x) (local.get $w))))
    (else (if (i32.lt_s (i32.add (global.get $m_x) (local.get $w)) (global.get $min_x)) (then (global.set $m_x (i32.sub (global.get $min_x) (local.get $w)))))))
  (if (i32.gt_s (i32.add (global.get $m_y) (local.get $h)) (global.get $max_y)) (then (global.set $m_y (i32.sub (global.get $max_y) (local.get $h))))
    (else (if (i32.lt_s (i32.add (global.get $m_y) (local.get $h)) (global.get $min_y)) (then (global.set $m_y (i32.sub (global.get $min_y) (local.get $h)))))))
  (call $amcorner))

(func $AM_Ticker (local $m i32) (local $s i32)
  (if (i32.eqz (global.get $automapactive)) (then (return)))
  (local.set $m (call $amplayer))
  (if (global.get $followplayer) (then
    (if (i32.or (i32.ne (global.get $oldlocx) (i32.load offset=@mo.x (local.get $m))) (i32.ne (global.get $oldlocy) (i32.load offset=@mo.y (local.get $m)))) (then
      (global.set $oldlocx (i32.load offset=@mo.x (local.get $m))) (global.set $oldlocy (i32.load offset=@mo.y (local.get $m)))
      (global.set $m_x (i32.sub (call $FTOM (call $MTOF (global.get $oldlocx))) (call $half (global.get $m_w)))) (global.set $m_y (i32.sub (call $FTOM (call $MTOF (global.get $oldlocy))) (call $half (global.get $m_h))))
      (call $amcorner)))))
  (if (i32.ne (global.get $ftommul) (i32.const 65536)) (then
    (local.set $s (call $FixedMul (global.get $mtof) (global.get $mtofmul)))
    (call $setmtof (call $max (global.get $minscale) (call $min (global.get $maxscale) (local.get $s)))) (call $AM_activateNewScale)))
  (if (i32.or (global.get $panx) (global.get $pany)) (then (call $AM_changeWindowLoc))))

(func $cmsg (param $s i32) (call $setmsg (call $cplayer) (local.get $s)))
(func $AM_Responder (param $down i32) (param $k i32) (result i32) (local $rc i32) (local $f i32) (local $p i32)
  (if (i32.eqz (global.get $automapactive)) (then
    (if (i32.and (local.get $down) (i32.eq (local.get $k) (i32.const 9))) (then (call $AM_Start) (global.set $viewactive (i32.const 0)) (return (i32.const 1))))
    (return (i32.const 0))))
  (local.set $f (select (call $FTOM (i32.const 4)) (i32.const 0) (local.get $down)))
  (local.set $rc (i32.const 1))
  (block $done
    (if (i32.or (i32.eq (local.get $k) (i32.const @KEY_RIGHT)) (i32.eq (local.get $k) (i32.const @KEY_LEFT))) (then
      (if (global.get $followplayer) (then (local.set $rc (i32.const 0))) (else (global.set $panx (select (local.get $f) (i32.sub (i32.const 0) (local.get $f)) (i32.eq (local.get $k) (i32.const @KEY_RIGHT)))))) (br $done)))
    (if (i32.or (i32.eq (local.get $k) (i32.const @KEY_UP)) (i32.eq (local.get $k) (i32.const @KEY_DOWN))) (then
      (if (global.get $followplayer) (then (local.set $rc (i32.const 0))) (else (global.set $pany (select (local.get $f) (i32.sub (i32.const 0) (local.get $f)) (i32.eq (local.get $k) (i32.const @KEY_UP)))))) (br $done)))
    (if (i32.or (i32.eq (local.get $k) (i32.const 45)) (i32.eq (local.get $k) (i32.const 61))) (then
      (local.set $p (i32.eq (local.get $k) (i32.const 61)))
      (global.set $mtofmul (select (select (i32.const 66846) (i32.const 64250) (local.get $p)) (i32.const 65536) (local.get $down)))
      (global.set $ftommul (select (select (i32.const 64250) (i32.const 66846) (local.get $p)) (i32.const 65536) (local.get $down))) (br $done)))
    (if (i32.eqz (local.get $down)) (then (br $done)))
    (if (i32.eq (local.get $k) (i32.const 9)) (then (global.set $bigstate (i32.const 0)) (global.set $viewactive (i32.const 1)) (call $AM_Stop) (br $done)))
    (if (i32.eq (local.get $k) (i32.const 48)) (then
      (global.set $bigstate (i32.eqz (global.get $bigstate)))
      (if (global.get $bigstate) (then (call $AM_saveLoc) (call $setmtof (global.get $minscale)) (call $AM_activateNewScale))
      (else
        (global.set $m_w (i32.load offset=8 (i32.const @amsave))) (global.set $m_h (i32.load offset=12 (i32.const @amsave)))
        (if (global.get $followplayer) (then (global.set $m_x (i32.sub (i32.load offset=@mo.x (call $amplayer)) (call $half (global.get $m_w)))) (global.set $m_y (i32.sub (i32.load offset=@mo.y (call $amplayer)) (call $half (global.get $m_h)))))
          (else (global.set $m_x (i32.load (i32.const @amsave))) (global.set $m_y (i32.load offset=4 (i32.const @amsave)))))
        (call $amcorner) (call $setmtof (call $FixedDiv (i32.const 20971520) (global.get $m_w))))) (br $done)))
    (if (i32.eq (local.get $k) (i32.const 102)) (then
      (global.set $followplayer (i32.eqz (global.get $followplayer))) (global.set $oldlocx (i32.const @MAXINT)) (call $cmsg (select (i32.const @STR_AMSTR_FOLLOWON) (i32.const @STR_AMSTR_FOLLOWOFF) (global.get $followplayer))) (br $done)))
    (if (i32.eq (local.get $k) (i32.const 103)) (then (global.set $grid (i32.eqz (global.get $grid))) (call $cmsg (select (i32.const @STR_AMSTR_GRIDON) (i32.const @STR_AMSTR_GRIDOFF) (global.get $grid))) (br $done)))
    (if (i32.eq (local.get $k) (i32.const 109)) (then
      (local.set $p (call $copystr (i32.const @msgbuf.mark) (call $str (i32.const @STR_AMSTR_MARKEDSPOT))))
      (i32.store (local.get $p) (i32.add (i32.const 0x3020) (i32.shl (global.get $marknum) (i32.const 8)))) (i32.store offset=@pl.message (call $cplayer) (i32.const @msgbuf.mark))
      (local.set $p (i32.add (i32.const @ammarks) (i32.shl (global.get $marknum) (i32.const 3))))
      (i32.store (local.get $p) (i32.add (global.get $m_x) (call $half (global.get $m_w)))) (i32.store offset=4 (local.get $p) (i32.add (global.get $m_y) (call $half (global.get $m_h))))
      (global.set $marknum (i32.rem_u (i32.add (global.get $marknum) (i32.const 1)) (i32.const 10))) (br $done)))
    (if (i32.eq (local.get $k) (i32.const 99)) (then (call $clearmarks) (call $cmsg (i32.const @STR_AMSTR_MARKSCLEARED)) (br $done)))
    (local.set $rc (i32.const 0)))
  (if (i32.eqz (local.get $down)) (then (return (i32.const 0))))
  (if (i32.eqz (global.get $deathmatch)) (then (if (call $cheat (i32.const 15) (local.get $k)) (then (local.set $rc (i32.const 0)) (global.set $amcheating (i32.rem_u (i32.add (global.get $amcheating) (i32.const 1)) (i32.const 3)))))))
  (local.get $rc))

(func $outcode (param $x i32) (param $y i32) (result i32)
  (i32.or (select (i32.const 8) (select (i32.const 4) (i32.const 0) (i32.ge_s (local.get $y) (i32.const 168))) (i32.lt_s (local.get $y) (i32.const 0)))
          (select (i32.const 1) (select (i32.const 2) (i32.const 0) (i32.ge_s (local.get $x) (i32.const 320))) (i32.lt_s (local.get $x) (i32.const 0)))))
;; clip a map line to the window and draw it
(func $mline (param $ax i32) (param $ay i32) (param $bx i32) (param $by i32) (param $col i32)
  (local $o1 i32) (local $o2 i32) (local $o i32) (local $dx i32) (local $dy i32) (local $x i32) (local $y i32) (local $sx i32) (local $sy i32) (local $d i32) (local $p i32)
  (if (i32.or (i32.and (i32.gt_s (local.get $ay) (global.get $m_y2)) (i32.gt_s (local.get $by) (global.get $m_y2))) (i32.and (i32.lt_s (local.get $ay) (global.get $m_y)) (i32.lt_s (local.get $by) (global.get $m_y)))) (then (return)))
  (if (i32.or (i32.and (i32.gt_s (local.get $ax) (global.get $m_x2)) (i32.gt_s (local.get $bx) (global.get $m_x2))) (i32.and (i32.lt_s (local.get $ax) (global.get $m_x)) (i32.lt_s (local.get $bx) (global.get $m_x)))) (then (return)))
  (local.set $ax (call $CX (local.get $ax))) (local.set $ay (call $CY (local.get $ay))) (local.set $bx (call $CX (local.get $bx))) (local.set $by (call $CY (local.get $by)))
  (local.set $o1 (call $outcode (local.get $ax) (local.get $ay))) (local.set $o2 (call $outcode (local.get $bx) (local.get $by)))
  (if (i32.and (local.get $o1) (local.get $o2)) (then (return)))
  (block $in (loop $l
    (br_if $in (i32.eqz (i32.or (local.get $o1) (local.get $o2))))
    (local.set $o (select (local.get $o1) (local.get $o2) (local.get $o1)))
    (local.set $dx (i32.sub (local.get $bx) (local.get $ax)))
    (if (i32.and (local.get $o) (i32.const 12)) (then
      (local.set $dy (i32.sub (local.get $ay) (local.get $by)))
      (if (i32.and (local.get $o) (i32.const 8))
        (then (local.set $x (i32.add (local.get $ax) (i32.div_s (i32.mul (local.get $dx) (local.get $ay)) (local.get $dy)))) (local.set $y (i32.const 0)))
        (else (local.set $x (i32.add (local.get $ax) (i32.div_s (i32.mul (local.get $dx) (i32.sub (local.get $ay) (i32.const 168))) (local.get $dy)))) (local.set $y (i32.const 167)))))
    (else
      (local.set $dy (i32.sub (local.get $by) (local.get $ay)))
      (local.set $x (select (i32.const 319) (i32.const 0) (i32.and (local.get $o) (i32.const 2))))
      (local.set $y (i32.add (local.get $ay) (i32.div_s (i32.mul (local.get $dy) (i32.sub (local.get $x) (local.get $ax))) (local.get $dx))))))
    (if (i32.eq (local.get $o) (local.get $o1))
      (then (local.set $ax (local.get $x)) (local.set $ay (local.get $y)) (local.set $o1 (call $outcode (local.get $x) (local.get $y))))
      (else (local.set $bx (local.get $x)) (local.set $by (local.get $y)) (local.set $o2 (call $outcode (local.get $x) (local.get $y)))))
    (if (i32.and (local.get $o1) (local.get $o2)) (then (return)))
    (br $l)))
  ;; Bresenham; when y is the major axis the roles are swapped through the step values
  (local.set $dx (i32.sub (local.get $bx) (local.get $ax))) (local.set $dy (i32.sub (local.get $by) (local.get $ay)))
  (local.set $sx (select (i32.const -1) (i32.const 1) (i32.lt_s (local.get $dx) (i32.const 0)))) (local.set $sy (select (i32.const -320) (i32.const 320) (i32.lt_s (local.get $dy) (i32.const 0))))
  (local.set $dx (i32.shl (call $abs (local.get $dx)) (i32.const 1))) (local.set $dy (i32.shl (call $abs (local.get $dy)) (i32.const 1)))
  (if (i32.le_s (local.get $dx) (local.get $dy)) (then
    (local.set $x (local.get $dx)) (local.set $dx (local.get $dy)) (local.set $dy (local.get $x)) (local.set $x (local.get $sx)) (local.set $sx (local.get $sy)) (local.set $sy (local.get $x))))
  (local.set $p (i32.add (i32.const @screens) (i32.add (i32.mul (local.get $ay) (i32.const 320)) (local.get $ax))))
  (local.set $o (i32.shr_u (local.get $dx) (i32.const 1))) (local.set $d (i32.sub (local.get $dy) (local.get $o)))
  (loop $l
    (i32.store8 (local.get $p) (local.get $col))
    (if (local.get $o) (then
      (if (i32.ge_s (local.get $d) (i32.const 0)) (then (local.set $p (i32.add (local.get $p) (local.get $sy))) (local.set $d (i32.sub (local.get $d) (local.get $dx)))))
      (local.set $p (i32.add (local.get $p) (local.get $sx))) (local.set $d (i32.add (local.get $d) (local.get $dy)))
      (local.set $o (i32.sub (local.get $o) (i32.const 1))) (br $l)))))

(func $linechar (param $t i32) (param $n i32) (param $scale i32) (param $an i32) (param $col i32) (param $x i32) (param $y i32) (local $s i32) (local $c i32) (local $i i32) (local $px i32) (local $py i32) (local $fx i32) (local $fy i32)
  (local.set $s (call $sin (i32.shr_u (local.get $an) (i32.const 19)))) (local.set $c (call $cos (i32.shr_u (local.get $an) (i32.const 19))))
  (loop $l
    (local.set $px (i32.load (local.get $t))) (local.set $py (i32.load offset=4 (local.get $t)))
    (if (local.get $scale) (then (local.set $px (call $FixedMul (local.get $scale) (local.get $px))) (local.set $py (call $FixedMul (local.get $scale) (local.get $py)))))
    (if (local.get $an) (then
      (local.set $i (i32.sub (call $FixedMul (local.get $px) (local.get $c)) (call $FixedMul (local.get $py) (local.get $s))))
      (local.set $py (i32.add (call $FixedMul (local.get $px) (local.get $s)) (call $FixedMul (local.get $py) (local.get $c)))) (local.set $px (local.get $i))))
    (local.set $px (i32.add (local.get $px) (local.get $x))) (local.set $py (i32.add (local.get $py) (local.get $y)))
    (if (i32.and (local.get $n) (i32.const 1)) (then (call $mline (local.get $fx) (local.get $fy) (local.get $px) (local.get $py) (local.get $col))))
    (local.set $fx (local.get $px)) (local.set $fy (local.get $py))
    (local.set $t (i32.add (local.get $t) (i32.const 8)))
    (br_if $l (local.tee $n (i32.sub (local.get $n) (i32.const 1))))))
(func $pointchar (param $t i32) (param $n i32) (param $m i32) (param $col i32) (param $scale i32)
  (call $linechar (local.get $t) (i32.shl (local.get $n) (i32.const 1)) (local.get $scale) (i32.load offset=@mo.angle (local.get $m)) (local.get $col) (i32.load offset=@mo.x (local.get $m)) (i32.load offset=@mo.y (local.get $m))))

(func $gridstart (param $s i32) (param $org i32) (result i32) (local $r i32)
  (local.set $r (i32.rem_s (i32.sub (local.get $s) (local.get $org)) (i32.const 8388608)))
  (if (result i32) (local.get $r) (then (i32.add (local.get $s) (i32.sub (i32.const 8388608) (local.get $r)))) (else (local.get $s))))
(func $AM_Drawer (local $i i32) (local $l i32) (local $c i32) (local $f i32) (local $b i32) (local $x i32) (local $t i32)
  (memory.fill (i32.const @screens) (i32.const 0) (i32.const 53760))
  (if (global.get $grid) (then
    (local.set $x (call $gridstart (global.get $m_x) (global.get $bmaporgx)))
    (block $e (loop $k (br_if $e (i32.ge_s (local.get $x) (global.get $m_x2))) (call $mline (local.get $x) (global.get $m_y) (local.get $x) (global.get $m_y2) (i32.const 104)) (local.set $x (i32.add (local.get $x) (i32.const 8388608))) (br $k)))
    (local.set $x (call $gridstart (global.get $m_y) (global.get $bmaporgy)))
    (block $e (loop $k (br_if $e (i32.ge_s (local.get $x) (global.get $m_y2))) (call $mline (global.get $m_x) (local.get $x) (global.get $m_x2) (local.get $x) (i32.const 104)) (local.set $x (i32.add (local.get $x) (i32.const 8388608))) (br $k)))))
  (block $e (loop $k (br_if $e (i32.ge_s (local.get $i) (global.get $numlines)))
    (local.set $l (call $line (local.get $i))) (local.set $f (i32.load offset=@ln.flags (local.get $l))) (local.set $c (i32.const 0))
    (if (i32.or (global.get $amcheating) (i32.and (local.get $f) (i32.const @ML_MAPPED))) (then
      (if (i32.or (i32.eqz (i32.and (local.get $f) (i32.const @ML_DONTDRAW))) (global.get $amcheating)) (then
        (local.set $b (i32.load offset=@ln.back (local.get $l))) (local.set $f (i32.load offset=@ln.front (local.get $l)))
        (local.set $c (if (result i32) (i32.eqz (local.get $b)) (then (i32.const 176)) (else
          (if (result i32) (i32.eq (i32.load offset=@ln.special (local.get $l)) (i32.const 39)) (then (i32.const 184)) (else
          (if (result i32) (i32.and (i32.load offset=@ln.flags (local.get $l)) (i32.const @ML_SECRET)) (then (i32.const 176)) (else
          (if (result i32) (i32.ne (i32.load offset=@sec.floorheight (local.get $b)) (i32.load offset=@sec.floorheight (local.get $f))) (then (i32.const 64)) (else
          (if (result i32) (i32.ne (i32.load offset=@sec.ceilingheight (local.get $b)) (i32.load offset=@sec.ceilingheight (local.get $f))) (then (i32.const 231)) (else
            (select (i32.const 96) (i32.const 0) (global.get $amcheating))))))))))))))))
    (else (if (i32.and (i32.ne (i32.load offset=@pl.power_allmap (call $cplayer)) (i32.const 0)) (i32.eqz (i32.and (local.get $f) (i32.const @ML_DONTDRAW)))) (then (local.set $c (i32.const 99))))))
    (if (local.get $c) (then
      (local.set $f (i32.load offset=@ln.v1 (local.get $l))) (local.set $b (i32.load offset=@ln.v2 (local.get $l)))
      (call $mline (i32.load (local.get $f)) (i32.load offset=4 (local.get $f)) (i32.load (local.get $b)) (i32.load offset=4 (local.get $b)) (local.get $c))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $k)))
  (if (i32.eqz (global.get $netgame)) (then
    (if (global.get $amcheating) (then (call $pointchar (i32.const @arrow_cheat) (i32.const 16) (call $amplayer) (i32.const 209) (i32.const 0))) (else (call $pointchar (i32.const @arrow_player) (i32.const 7) (call $amplayer) (i32.const 209) (i32.const 0)))))
  (else
    (local.set $i (i32.const 0))
    (loop $k (local.set $f (call $player (local.get $i)))
      (if (i32.and (call $ingame (local.get $i)) (i32.eqz (i32.and (i32.ne (global.get $deathmatch) (i32.const 0)) (i32.and (i32.eqz (global.get $singledemo)) (i32.ne (local.get $f) (call $cplayer)))))) (then
        (call $pointchar (i32.const @arrow_player) (i32.const 7) (i32.load offset=@pl.mo (local.get $f))
          (select (i32.const 246) (i32.and (i32.shr_u (i32.const 0xB0406070) (i32.shl (local.get $i) (i32.const 3))) (i32.const 255)) (i32.load offset=@pl.power_invis (local.get $f))) (i32.const 0))))
      (br_if $k (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))))
  (if (i32.eq (global.get $amcheating) (i32.const 2)) (then
    (local.set $i (i32.const 0))
    (loop $k (local.set $t (i32.load offset=@sec.thinglist (call $sector (local.get $i))))
      (block $e (loop $k2 (br_if $e (i32.eqz (local.get $t))) (call $pointchar (i32.const @arrow_thing) (i32.const 3) (local.get $t) (i32.const 112) (i32.const 1048576)) (local.set $t (i32.load offset=@mo.snext (local.get $t))) (br $k2)))
      (br_if $k (i32.lt_s (local.tee $i (i32.add (local.get $i) (i32.const 1))) (global.get $numsectors))))))
  (i32.store8 offset=27040 (i32.const @screens) (i32.const 96))
  (local.set $i (i32.const 0))
  (loop $k (local.set $x (i32.add (i32.const @ammarks) (i32.shl (local.get $i) (i32.const 3))))
    (if (i32.ne (i32.load (local.get $x)) (i32.const -1)) (then
      (local.set $f (call $CX (i32.load (local.get $x)))) (local.set $b (call $CY (i32.load offset=4 (local.get $x))))
      (if (i32.and (i32.le_u (local.get $f) (i32.const 315)) (i32.le_u (local.get $b) (i32.const 162))) (then (call $lumppatch (local.get $f) (local.get $b) (call $nname (i64.const @'AMMNUM0') (i32.const 6) (local.get $i)))))))
    (br_if $k (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 10)))))
