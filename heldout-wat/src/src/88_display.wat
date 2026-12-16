;; ===================================================================
;; D_Display, intermission and finale drawing, frame output
;; ===================================================================
(data (i32.const @lnodes) "\b9\00\a4\00\94\00\8f\00\45\00\7a\00\d1\00\66\00\74\00\59\00\a6\00\37\00\47\00\38\00\87\00\1d\00\47\00\18\00\fe\00\19\00\61\00\32\00\bc\00\40\00\80\00\4e\00\d6\00\5c\00\85\00\82\00\d0\00\88\00\94\00\8c\00\eb\00\9e\00\9c\00\a8\00\30\00\9a\00\ae\00\5f\00\09\01\4b\00\82\00\30\00\17\01\17\00\c6\00\30\00\8c\00\19\00\19\01\88\00")
(global $oldgamestate (mut i32) (i32.const -1)) (global $borderdrawcount (mut i32) (i32.const 0)) (global $fullscreen (mut i32) (i32.const 0))
(global $viewactivestate (mut i32) (i32.const 0)) (global $menuactivestate (mut i32) (i32.const 0)) (global $inhelpstate (mut i32) (i32.const 0)) (global $inhelpscreens (mut i32) (i32.const 0))
(global (export "screen") i32 (i32.const @screens))
(global $livewipe (export "opt_livewipe") (mut i32) (i32.const 0)) (global $melting (mut i32) (i32.const 0))

(func $framepal (export "framepal") (result i32) (local $i i32) (local $p i32)
  (local.set $p (i32.add (call $W_LumpName (i64.const @'PLAYPAL')) (i32.mul (global.get $curpal) (i32.const 768))))
  (loop $l
    (i32.store8 offset=@palout (local.get $i) (i32.and (i32.const 0xfc) (i32.load8_u offset=@gammatable
      (i32.add (i32.shl (global.get $usegamma) (i32.const 8)) (i32.load8_u (i32.add (local.get $p) (local.get $i)))))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 768))))
  (i32.const @palout))
(func (export "rgb") (result i32) (local $i i32) (local $o i32) (local $c i32)
  (drop (call $framepal))
  (loop $l
    (local.set $c (i32.mul (i32.load8_u offset=@screens (local.get $i)) (i32.const 3)))
    (i32.store16 offset=@rgbout (local.get $o) (i32.load16_u offset=@palout (local.get $c)))
    (i32.store8 offset=@rgbout (i32.add (local.get $o) (i32.const 2)) (i32.load8_u offset=@palout (i32.add (local.get $c) (i32.const 2))))
    (local.set $o (i32.add (local.get $o) (i32.const 3)))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 64000))))
  (i32.const @rgbout))

;; Draws one frame for the current state. Returns 1 if it is a level frame that belongs in the video output.
(func (export "display") (result i32) (local $wipe i32) (local $red i32) (local $i i32) (local $level i32)
  (local.set $level (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL)))
  (if (i32.lt_s (global.get $gamestate) (i32.const 0)) (then (return (i32.const 0))))
  ;; the first tic of a level is never shown (chapter 14)
  (if (i32.and (local.get $level) (i32.eq (global.get $gametic) (i32.add (global.get $levelstarttic) (i32.const 1)))) (then (return (i32.const 0))))
  (if (global.get $setsizeneeded) (then (call $R_ExecuteSetViewSize) (global.set $oldgamestate (i32.const -1)) (global.set $borderdrawcount (i32.const 3))))
  (if (i32.ne (global.get $gamestate) (global.get $wipegamestate)) (then
    (local.set $wipe (i32.const 1)) (memory.copy (i32.const @screen2) (i32.const @screens) (i32.const 64000))))
  (if (local.get $level) (then
    (call $HU_Erase)
    (if (global.get $automapactive) (then (call $AM_Drawer)))
    (local.set $red (i32.or (local.get $wipe) (i32.and (i32.ne (global.get $viewheight) (i32.const 200)) (global.get $fullscreen))))
    (local.set $red (i32.or (local.get $red) (i32.and (global.get $inhelpstate) (i32.eqz (global.get $inhelpscreens)))))
    (call $ST_Drawer (i32.eq (global.get $viewheight) (i32.const 200)) (local.get $red))
    (global.set $fullscreen (i32.eq (global.get $viewheight) (i32.const 200)))
    (if (i32.eqz (global.get $automapactive)) (then (call $R_RenderPlayerView (call $player (global.get $displayplayer)))))
    (call $HU_Drawer))
  (else
    (if (i32.eq (global.get $gamestate) (i32.const @GS_INTERMISSION)) (then (call $WI_Drawer)))
    (if (i32.eq (global.get $gamestate) (i32.const @GS_FINALE)) (then (call $F_Drawer)))
    (if (i32.eq (global.get $gamestate) (i32.const @GS_DEMOSCREEN)) (then (call $lumppatch (i32.const 0) (i32.const 0) (global.get $pagename))))
    (if (i32.ne (global.get $gamestate) (global.get $oldgamestate)) (then (global.set $curpal (i32.const 0))))))
  (if (i32.and (local.get $level) (i32.ne (global.get $oldgamestate) (i32.const @GS_LEVEL))) (then
    (global.set $viewactivestate (i32.const 0)) (call $R_FillBackScreen)))
  (if (i32.and (local.get $level) (i32.and (i32.eqz (global.get $automapactive)) (i32.ne (global.get $scaledviewwidth) (i32.const 320)))) (then
    (if (i32.or (i32.or (global.get $menuactive) (global.get $menuactivestate)) (i32.eqz (global.get $viewactivestate))) (then (global.set $borderdrawcount (i32.const 3))))
    (if (global.get $borderdrawcount) (then (call $R_DrawViewBorder) (global.set $borderdrawcount (i32.sub (global.get $borderdrawcount) (i32.const 1)))))))
  (global.set $menuactivestate (global.get $menuactive)) (global.set $viewactivestate (global.get $viewactive)) (global.set $inhelpstate (global.get $inhelpscreens))
  (global.set $oldgamestate (global.get $gamestate)) (global.set $wipegamestate (global.get $gamestate))
  (if (global.get $pausedflag) (then
    (call $lumppatch (i32.add (global.get $viewwindowx) (i32.div_s (i32.sub (global.get $scaledviewwidth) (i32.const 68)) (i32.const 2)))
      (select (i32.const 4) (i32.add (global.get $viewwindowy) (i32.const 4)) (global.get $automapactive)) (i64.const @'M_PAUSE'))))
  (if (local.get $wipe) (then (call $wipe_init)))
  (call $M_Drawer)
  (local.get $level))

;; the melt itself is not shown in headless output; its random numbers are still drawn
(func $wipe_init (local $i i32) (local $y i32) (local $r i32)
  (local.set $y (i32.sub (i32.const 0) (i32.and (call $M_Random) (i32.const 15))))
  (i32.store (i32.const @meltbss) (local.get $y))
  (local.set $i (i32.const 1))
  (loop $l
    (local.set $r (i32.sub (i32.rem_u (call $M_Random) (i32.const 3)) (i32.const 1)))
    (local.set $y (i32.add (local.get $y) (local.get $r)))
    (if (i32.gt_s (local.get $y) (i32.const 0)) (then (local.set $y (i32.const 0))))
    (if (i32.eq (local.get $y) (i32.const -16)) (then (local.set $y (i32.const -15))))
    (if (i32.lt_u (local.get $i) (i32.const 160)) (then (i32.store offset=@meltbss (i32.shl (local.get $i) (i32.const 2)) (local.get $y))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 320))))
  (if (global.get $livewipe) (then
    (memory.copy (i32.const @screen3) (i32.const @screens) (i32.const 64000))
    (memory.copy (i32.const @screens) (i32.const @screen2) (i32.const 64000))
    (global.set $melting (i32.const 1)))))

;; interactive use: one melt step per call; returns 1 while the melt is running
(func (export "melt") (result i32) (local $i i32) (local $y i32) (local $dy i32) (local $k i32) (local $p i32) (local $busy i32)
  (if (i32.eqz (global.get $melting)) (then (return (i32.const 0))))
  (loop $l
    (local.set $p (i32.add (i32.const @meltbss) (i32.shl (local.get $i) (i32.const 2)))) (local.set $y (i32.load (local.get $p)))
    (if (i32.lt_s (local.get $y) (i32.const 0)) (then (i32.store (local.get $p) (i32.add (local.get $y) (i32.const 1))) (local.set $busy (i32.const 1)))
    (else (if (i32.lt_s (local.get $y) (i32.const 200)) (then
      (local.set $dy (call $min (select (i32.add (local.get $y) (i32.const 1)) (i32.const 8) (i32.lt_s (local.get $y) (i32.const 16))) (i32.sub (i32.const 200) (local.get $y))))
      (local.set $y (i32.add (local.get $y) (local.get $dy))) (i32.store (local.get $p) (local.get $y))
      (local.set $k (i32.const 0))
      (loop $r
        (i32.store16 (i32.add (i32.const @screens) (i32.add (i32.mul (local.get $k) (i32.const 320)) (i32.shl (local.get $i) (i32.const 1))))
          (i32.load16_u (i32.add (if (result i32) (i32.lt_s (local.get $k) (local.get $y)) (then (i32.add (i32.const @screen3) (i32.mul (local.get $k) (i32.const 320))))
            (else (i32.add (i32.const @screen2) (i32.mul (i32.sub (local.get $k) (local.get $y)) (i32.const 320))))) (i32.shl (local.get $i) (i32.const 1)))))
        (br_if $r (i32.lt_u (local.tee $k (i32.add (local.get $k) (i32.const 1))) (i32.const 200))))
      (local.set $busy (i32.const 1))))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 160))))
  (global.set $melting (local.get $busy))
  (call $M_Drawer)
  (local.get $busy))

;; ------------------------------------------------------- intermission
(func $wipatch (param $x i32) (param $y i32) (param $n i64) (call $lumppatch (local.get $x) (local.get $y) (local.get $n)))
(func $wiw (param $n i64) (result i32) (call $pw (call $W_LumpName (local.get $n))))
(func $wih (param $n i64) (result i32) (call $ph (call $W_LumpName (local.get $n))))
(func $wicenter (param $y i32) (param $n i64) (call $wipatch (i32.div_s (i32.sub (i32.const 320) (call $wiw (local.get $n))) (i32.const 2)) (local.get $y) (local.get $n)))
(func $iscom (result i32) (i32.eq (global.get $gamemode) (i32.const @commercial)))
(func $wilevel (param $m i32) (result i64)
  (if (result i64) (call $iscom)
    (then (call $nname (call $nname (i64.const @'CWILV00') (i32.const 5) (i32.div_u (local.get $m) (i32.const 10))) (i32.const 6) (i32.rem_u (local.get $m) (i32.const 10))))
    (else (call $nname (call $nname (i64.const @'WILV00') (i32.const 4) (global.get $wbepsd)) (i32.const 5) (local.get $m)))))

(func $wiback (local $i i32) (local $n i32) (local $d i32) (local $c i32) (local $e i32)
  (local.set $e (global.get $wbepsd))
  (call $wipatch (i32.const 0) (i32.const 0)
    (if (result i64) (i32.or (call $iscom) (i32.gt_s (local.get $e) (i32.const 2))) (then (i64.const @'INTERPIC')) (else (call $nname (i64.const @'WIMAP0') (i32.const 5) (local.get $e)))))
  (local.set $n (call $wianimcount))
  (block $x (loop $l (br_if $x (i32.ge_s (local.get $i) (local.get $n)))
    (local.set $c (i32.load offset=@wianim (i32.shl (local.get $i) (i32.const 3)))) (local.set $d (call $wianimdef (local.get $i)))
    (if (i32.ge_s (local.get $c) (i32.const 0)) (then
      (call $wipatch (i32.load8_u offset=3 (local.get $d)) (i32.load8_u offset=4 (local.get $d))
        (call $nname (call $nname (call $nname (i64.const @'WIA00000') (i32.const 3) (local.get $e)) (i32.const 5)
          (select (i32.const 4) (local.get $i) (i32.and (i32.eq (local.get $e) (i32.const 1)) (i32.eq (local.get $i) (i32.const 8))))) (i32.const 7) (local.get $c)))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l))))

(func $winum (param $x i32) (param $y i32) (param $n i32) (param $dig i32) (result i32) (local $w i32) (local $neg i32) (local $t i32)
  (local.set $w (call $wiw (i64.const @'WINUM0')))
  (if (i32.lt_s (local.get $dig) (i32.const 0)) (then
    (local.set $dig (i32.const 0)) (local.set $t (local.get $n))
    (loop $l (local.set $dig (i32.add (local.get $dig) (i32.const 1))) (br_if $l (local.tee $t (i32.div_s (local.get $t) (i32.const 10)))))))
  (local.set $neg (i32.lt_s (local.get $n) (i32.const 0))) (local.set $n (call $abs (local.get $n)))
  (if (i32.eq (local.get $n) (i32.const 1994)) (then (return (i32.const 0))))
  (block $e (loop $l
    (br_if $e (i32.eqz (local.get $dig))) (local.set $dig (i32.sub (local.get $dig) (i32.const 1)))
    (local.set $x (i32.sub (local.get $x) (local.get $w)))
    (call $wipatch (local.get $x) (local.get $y) (call $nname (i64.const @'WINUM0') (i32.const 5) (i32.rem_u (local.get $n) (i32.const 10))))
    (local.set $n (i32.div_u (local.get $n) (i32.const 10))) (br $l)))
  (if (local.get $neg) (then (local.set $x (i32.sub (local.get $x) (i32.const 8))) (call $wipatch (local.get $x) (local.get $y) (i64.const @'WIMINUS'))))
  (local.get $x))
(func $wipercent (param $x i32) (param $y i32) (param $p i32)
  (if (i32.lt_s (local.get $p) (i32.const 0)) (then (return)))
  (call $wipatch (local.get $x) (local.get $y) (i64.const @'WIPCNT')) (drop (call $winum (local.get $x) (local.get $y) (local.get $p) (i32.const -1))))
(func $witime (param $x i32) (param $y i32) (param $t i32) (local $div i32)
  (if (i32.lt_s (local.get $t) (i32.const 0)) (then (return)))
  (if (i32.gt_s (local.get $t) (i32.const 3599)) (then (call $wipatch (i32.sub (local.get $x) (call $wiw (i64.const @'WISUCKS'))) (local.get $y) (i64.const @'WISUCKS')) (return)))
  (local.set $div (i32.const 1))
  (loop $l
    (local.set $x (i32.sub (call $winum (local.get $x) (local.get $y) (i32.rem_s (i32.div_s (local.get $t) (local.get $div)) (i32.const 60)) (i32.const 2)) (call $wiw (i64.const @'WICOLON'))))
    (local.set $div (i32.mul (local.get $div) (i32.const 60)))
    (if (i32.or (i32.eq (local.get $div) (i32.const 60)) (i32.ne (i32.div_s (local.get $t) (local.get $div)) (i32.const 0))) (then (call $wipatch (local.get $x) (local.get $y) (i64.const @'WICOLON'))))
    (br_if $l (i32.div_s (local.get $t) (local.get $div)))))

(func $wiLF (local $n i64)
  (local.set $n (call $wilevel (global.get $wblast)))
  (call $wicenter (i32.const 2) (local.get $n))
  (call $wicenter (i32.add (i32.const 2) (i32.div_s (i32.mul (i32.const 5) (call $wih (local.get $n))) (i32.const 4))) (i64.const @'WIF')))
(func $wiEL (local $n i64)
  (local.set $n (call $wilevel (global.get $wbnext)))
  (call $wicenter (i32.const 2) (i64.const @'WIENTER'))
  (call $wicenter (i32.add (i32.const 2) (i32.div_s (i32.mul (i32.const 5) (call $wih (local.get $n))) (i32.const 4))) (local.get $n)))

(func $winode (param $n i32) (param $a i64) (param $b i64) (local $p i32) (local $x i32) (local $y i32) (local $l i32) (local $t i32)
  (local.set $n (i32.add (i32.const @lnodes) (i32.shl (i32.add (i32.mul (global.get $wbepsd) (i32.const 9)) (local.get $n)) (i32.const 2))))
  (local.set $x (i32.load16_u (local.get $n))) (local.set $y (i32.load16_u offset=2 (local.get $n)))
  (loop $again
    (if (i64.eqz (local.get $a)) (then (return)))
    (local.set $p (call $W_LumpName (local.get $a)))
    (local.set $l (i32.sub (local.get $x) (call $pleft (local.get $p)))) (local.set $t (i32.sub (local.get $y) (call $ptop (local.get $p))))
    (if (i32.and (i32.and (i32.ge_s (local.get $l) (i32.const 0)) (i32.ge_s (local.get $t) (i32.const 0)))
        (i32.and (i32.lt_s (i32.add (local.get $l) (call $pw (local.get $p))) (i32.const 320)) (i32.lt_s (i32.add (local.get $t) (call $ph (local.get $p))) (i32.const 200))))
      (then (call $stpatch (local.get $x) (local.get $y) (local.get $p)) (return)))
    (local.set $a (local.get $b)) (local.set $b (i64.const 0)) (br $again)))

(func $WI_drawNext (param $pointer i32) (local $i i32) (local $last i32)
  (call $wiback)
  (if (i32.eqz (call $iscom)) (then
    (if (i32.gt_s (global.get $wbepsd) (i32.const 2)) (then (call $wiEL) (return)))
    (local.set $last (select (i32.sub (global.get $wbnext) (i32.const 1)) (global.get $wblast) (i32.eq (global.get $wblast) (i32.const 8))))
    (block $e (loop $l (br_if $e (i32.gt_s (local.get $i) (local.get $last)))
      (call $winode (local.get $i) (i64.const @'WISPLAT') (i64.const 0)) (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
    (if (global.get $wbdidsecret) (then (call $winode (i32.const 8) (i64.const @'WISPLAT') (i64.const 0))))
    (if (local.get $pointer) (then (call $winode (global.get $wbnext) (i64.const @'WIURH0') (i64.const @'WIURH1'))))))
  (if (i32.or (i32.eqz (call $iscom)) (i32.ne (global.get $wbnext) (i32.const 30))) (then (call $wiEL))))

(func $WI_drawStats (local $lh i32)
  (local.set $lh (i32.div_s (i32.mul (i32.const 3) (call $wih (i64.const @'WINUM0'))) (i32.const 2)))
  (call $wiLF)
  (call $wipatch (i32.const 50) (i32.const 50) (i64.const @'WIOSTK')) (call $wipercent (i32.const 270) (i32.const 50) (i32.load (call $cnt (i32.const 0) (global.get $consoleplayer))))
  (call $wipatch (i32.const 50) (i32.add (i32.const 50) (local.get $lh)) (i64.const @'WIOSTI')) (call $wipercent (i32.const 270) (i32.add (i32.const 50) (local.get $lh)) (i32.load (call $cnt (i32.const 1) (global.get $consoleplayer))))
  (local.set $lh (i32.shl (local.get $lh) (i32.const 1)))
  (call $wipatch (i32.const 50) (i32.add (i32.const 50) (local.get $lh)) (i64.const @'WISCRT2')) (call $wipercent (i32.const 270) (i32.add (i32.const 50) (local.get $lh)) (i32.load (call $cnt (i32.const 2) (global.get $consoleplayer))))
  (call $wipatch (i32.const 16) (i32.const 168) (i64.const @'WITIME')) (call $witime (i32.const 144) (i32.const 168) (global.get $cnttime))
  (if (i32.lt_s (global.get $wbepsd) (i32.const 3)) (then
    (call $wipatch (i32.const 176) (i32.const 168) (i64.const @'WIPAR')) (call $witime (i32.const 304) (i32.const 168) (global.get $cntpar)))))

(func $stpb (param $i i32) (result i64) (call $nname (i64.const @'STPB0') (i32.const 4) (local.get $i)))
(func $WI_drawNetStats (local $x i32) (local $y i32) (local $i i32) (local $p i32)
  (call $wiLF)
  (local.set $x (i32.add (i32.add (i32.const 32) (i32.div_s (call $wiw (i64.const @'STFST01')) (i32.const 2))) (select (i32.const 0) (i32.const 32) (global.get $dofrags))))
  (call $wipatch (i32.sub (i32.add (local.get $x) (i32.const 64)) (call $wiw (i64.const @'WIOSTK'))) (i32.const 50) (i64.const @'WIOSTK'))
  (call $wipatch (i32.sub (i32.add (local.get $x) (i32.const 128)) (call $wiw (i64.const @'WIOSTI'))) (i32.const 50) (i64.const @'WIOSTI'))
  (call $wipatch (i32.sub (i32.add (local.get $x) (i32.const 192)) (call $wiw (i64.const @'WIOSTS'))) (i32.const 50) (i64.const @'WIOSTS'))
  (if (global.get $dofrags) (then (call $wipatch (i32.sub (i32.add (local.get $x) (i32.const 256)) (call $wiw (i64.const @'WIFRGS'))) (i32.const 50) (i64.const @'WIFRGS'))))
  (local.set $y (i32.add (i32.const 50) (call $wih (i64.const @'WIOSTK')))) (local.set $p (call $wiw (i64.const @'WIPCNT')))
  (loop $l
    (if (call $ingame (local.get $i)) (then
      (call $wipatch (i32.sub (local.get $x) (call $wiw (call $stpb (local.get $i)))) (local.get $y) (call $stpb (local.get $i)))
      (if (i32.eq (local.get $i) (global.get $consoleplayer)) (then (call $wipatch (i32.sub (local.get $x) (call $wiw (call $stpb (local.get $i)))) (local.get $y) (i64.const @'STFST01'))))
      (call $wipercent (i32.sub (i32.add (local.get $x) (i32.const 64)) (local.get $p)) (i32.add (local.get $y) (i32.const 10)) (i32.load (call $cnt (i32.const 0) (local.get $i))))
      (call $wipercent (i32.sub (i32.add (local.get $x) (i32.const 128)) (local.get $p)) (i32.add (local.get $y) (i32.const 10)) (i32.load (call $cnt (i32.const 1) (local.get $i))))
      (call $wipercent (i32.sub (i32.add (local.get $x) (i32.const 192)) (local.get $p)) (i32.add (local.get $y) (i32.const 10)) (i32.load (call $cnt (i32.const 2) (local.get $i))))
      (if (global.get $dofrags) (then (drop (call $winum (i32.add (local.get $x) (i32.const 256)) (i32.add (local.get $y) (i32.const 10)) (i32.load (call $cnt (i32.const 3) (local.get $i))) (i32.const -1)))))
      (local.set $y (i32.add (local.get $y) (i32.const 33)))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4)))))

(func $WI_drawDeathmatch (local $i i32) (local $j i32) (local $x i32) (local $y i32) (local $w i32) (local $h i32)
  (call $wiLF)
  (call $wipatch (i32.sub (i32.const 269) (i32.div_s (call $wiw (i64.const @'WIMSTT')) (i32.const 2))) (i32.const 45) (i64.const @'WIMSTT'))
  (call $wipatch (i32.const 10) (i32.const 100) (i64.const @'WIKILRS')) (call $wipatch (i32.const 5) (i32.const 50) (i64.const @'WIVCTMS'))
  (local.set $w (call $wiw (i64.const @'WINUM0')))
  (loop $l
    (if (call $ingame (local.get $i)) (then
      (local.set $x (i32.add (i32.const 82) (i32.mul (local.get $i) (i32.const 40)))) (local.set $y (i32.add (i32.const 68) (i32.mul (local.get $i) (i32.const 33))))
      (local.set $h (i32.div_s (call $wiw (call $stpb (local.get $i))) (i32.const 2)))
      (call $wipatch (i32.sub (local.get $x) (local.get $h)) (i32.const 35) (call $stpb (local.get $i))) (call $wipatch (i32.sub (i32.const 42) (local.get $h)) (local.get $y) (call $stpb (local.get $i)))
      (if (i32.eq (local.get $i) (global.get $consoleplayer)) (then
        (call $wipatch (i32.sub (local.get $x) (local.get $h)) (i32.const 35) (i64.const @'STFDEAD0')) (call $wipatch (i32.sub (i32.const 42) (local.get $h)) (local.get $y) (i64.const @'STFST01'))))
      (local.set $y (i32.add (local.get $y) (i32.const 10)))
      (local.set $j (i32.const 0))
      (loop $k
        (if (call $ingame (local.get $j)) (then
          (drop (call $winum (i32.add (i32.add (i32.const 82) (local.get $w)) (i32.mul (local.get $j) (i32.const 40))) (local.get $y) (i32.load (call $cnt (local.get $i) (local.get $j))) (i32.const 2)))))
        (br_if $k (i32.lt_u (local.tee $j (i32.add (local.get $j) (i32.const 1))) (i32.const 4))))
      (drop (call $winum (i32.add (i32.const 269) (local.get $w)) (local.get $y)
        (if (result i32) (i32.lt_s (global.get $stepstate) (i32.const 2)) (then (i32.const 0)) (else (call $max (i32.const -99) (call $min (i32.const 99) (call $WI_fragSum (local.get $i)))))) (i32.const 2)))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4)))))

(func $WI_Drawer
  (if (i32.eq (global.get $wistate) (i32.const @WI_StatCount)) (then
    (call $wiback)
    (if (global.get $deathmatch) (then (call $WI_drawDeathmatch) (return))) (if (global.get $netgame) (then (call $WI_drawNetStats) (return)))
    (call $WI_drawStats) (return)))
  (call $WI_drawNext (i32.or (global.get $pointeron) (i32.eq (global.get $wistate) (i32.const @WI_NoState)))))

;; ------------------------------------------------------------- finale
(func $F_Drawer (local $n i32) (local $p i32) (local $e i32) (local $x i32) (local $s i32) (local $q i32) (local $k i32)
  (if (i32.eq (global.get $finalestage) (i32.const 2)) (then (call $F_CastDrawer) (return)))
  (if (i32.eqz (global.get $finalestage)) (then
    (call $tileflat (i32.const @screens) (call $W_LumpName (global.get $finaleflat)) (i32.const 200))
    (call $writetext (i32.const 10) (i32.const 10) (global.get $finaletext) (i32.div_s (i32.sub (global.get $finalecount) (i32.const 10)) (i32.const 3)) (i32.const 11)) (return)))
  (local.set $e (global.get $gameepisode))
  (if (i32.eq (local.get $e) (i32.const 1)) (then (call $lumppatch (i32.const 0) (i32.const 0) (select (i64.const @'CREDIT') (i64.const @'HELP2') (i32.eq (global.get $gamemode) (i32.const @retail)))) (return)))
  (if (i32.eq (local.get $e) (i32.const 2)) (then (call $lumppatch (i32.const 0) (i32.const 0) (i64.const @'VICTORY2')) (return)))
  (if (i32.ne (local.get $e) (i32.const 3)) (then (call $lumppatch (i32.const 0) (i32.const 0) (i64.const @'ENDPIC')) (return)))
  (local.set $n (global.get $finalecount))
  (local.set $s (call $max (i32.const 0) (call $min (i32.const 320) (i32.sub (i32.const 320) (i32.div_s (i32.sub (local.get $n) (i32.const 230)) (i32.const 2))))))
  (loop $l
    (local.set $k (i32.add (local.get $x) (local.get $s)))
    (local.set $p (call $W_LumpName (select (i64.const @'PFUB2') (i64.const @'PFUB1') (i32.lt_s (local.get $k) (i32.const 320)))))
    (local.set $q (i32.add (local.get $p) (i32.load offset=8 (i32.add (local.get $p) (i32.shl (i32.rem_u (local.get $k) (i32.const 320)) (i32.const 2))))))
    (block $d (loop $posts
      (br_if $d (i32.eq (i32.load8_u (local.get $q)) (i32.const 255)))
      (local.set $k (i32.const 0))
      (block $d2 (loop $px (br_if $d2 (i32.ge_u (local.get $k) (i32.load8_u offset=1 (local.get $q))))
        (i32.store8 (i32.add (i32.add (i32.const @screens) (local.get $x)) (i32.mul (i32.add (local.get $k) (i32.load8_u (local.get $q))) (i32.const 320))) (i32.load8_u offset=3 (i32.add (local.get $q) (local.get $k))))
        (local.set $k (i32.add (local.get $k) (i32.const 1))) (br $px)))
      (local.set $q (i32.add (local.get $q) (i32.add (i32.load8_u offset=1 (local.get $q)) (i32.const 4)))) (br $posts)))
    (br_if $l (i32.lt_u (local.tee $x (i32.add (local.get $x) (i32.const 1))) (i32.const 320))))
  (if (i32.lt_s (local.get $n) (i32.const 1130)) (then (return)))
  (local.set $s (call $max (i32.const 0) (call $min (i32.const 6) (i32.div_s (i32.sub (local.get $n) (i32.const 1180)) (i32.const 5)))))
  (if (i32.lt_s (local.get $n) (i32.const 1180)) (then (global.set $laststage (i32.const 0))))
  (if (i32.gt_s (local.get $s) (global.get $laststage)) (then (call $uisound (i32.const @sfx_pistol)) (global.set $laststage (local.get $s))))
  (call $lumppatch (i32.const 108) (i32.const 68) (call $nname (i64.const @'END0') (i32.const 3) (local.get $s))))
(global $laststage (mut i32) (i32.const 0))
(func $F_CastDrawer (local $f i32) (local $s i32)
  (call $lumppatch (i32.const 0) (i32.const 0) (i64.const @'BOSSBACK'))
  (local.set $s (call $str (i32.add (i32.const @STR_CC_ZOMBIE) (global.get $castnum))))
  (call $writetext (i32.sub (i32.const 160) (i32.div_s (call $M_StringWidth (local.get $s) (i32.const 0)) (i32.const 2))) (i32.const 180) (local.get $s) (i32.const 100) (i32.const 0))
  (local.set $s (call $state (global.get $caststate)))
  (local.set $f (call $spriteframe (i32.load offset=@st.sprite (local.get $s)) (i32.load offset=@st.frame (local.get $s))))
  (call $drawpatch (i32.const 160) (i32.const 170) (i32.const @screens) (call $W_Lump (i32.load offset=@sf.lump (local.get $f))) (i32.load offset=@sf.flip (local.get $f))))
