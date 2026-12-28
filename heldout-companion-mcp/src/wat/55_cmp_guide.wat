;; Companion: what the guide and the companion draw — trail, outlines, hint, the line on the screen, automap marks
;; (VARIANT-companion §4.3–4.6, §5.5)

(global $trail_dirty (mut i32) (i32.const 0))
(global $bright_tab i32 (i32.const 0x720000))   ;; 9 × 256: palette color → the nearest color k/24 of the way to white
(global $bright_ok (mut i32) (i32.const 0))
(global $trail_mask i32 (i32.const 0x700000))   ;; 256 × 256 u16: distance along the route + 1, 0 none; cells of 4 units
(global $tm_x0 (mut i32) (i32.const 0))          ;; map units of the mask's left and bottom edge
(global $tm_y0 (mut i32) (i32.const 0))
(global $trail_ok (mut i32) (i32.const 0))
(global $hint_left (mut i32) (i32.const 0))      ;; world tics the hint still shows
(global $hint_on (mut i32) (i32.const 0))
(global $line_copy i32 (i32.const 0x6A0380))     ;; the line's text in the last picture, 64 bytes
(global $line_had (mut i32) (i32.const 0))

;; ---------------------------------------------------------------- the other hooks of the game
;; glue: start of the program
(func $C_Init
  (i32.store8 (global.get $line_copy) (i32.const 0)))
;; VARIANT-companion §4.3: brighter colors of the palette, for the trail
(func $bright_build
  (local $k i32) (local $c i32) (local $j i32) (local $r i32) (local $g i32) (local $b i32)
  (local $d i32) (local $best i32) (local $bj i32) (local $q i32) (local $e i32)
  (block $bk (loop $lk
    (br_if $bk (i32.gt_s (local.get $k) (i32.const 8)))
    (local.set $c (i32.const 0))
    (block $bc (loop $lc
      (br_if $bc (i32.ge_s (local.get $c) (i32.const 256)))
      (local.set $q (i32.add (global.get $playpal) (i32.mul (local.get $c) (i32.const 3))))
      (local.set $r (i32.load8_u (local.get $q)))
      (local.set $g (i32.load8_u offset=1 (local.get $q)))
      (local.set $b (i32.load8_u offset=2 (local.get $q)))
      (local.set $r (i32.add (local.get $r) (i32.div_s (i32.mul (i32.sub (i32.const 255) (local.get $r)) (local.get $k)) (i32.const 24))))
      (local.set $g (i32.add (local.get $g) (i32.div_s (i32.mul (i32.sub (i32.const 255) (local.get $g)) (local.get $k)) (i32.const 24))))
      (local.set $b (i32.add (local.get $b) (i32.div_s (i32.mul (i32.sub (i32.const 255) (local.get $b)) (local.get $k)) (i32.const 24))))
      (local.set $best (i32.const 0x7fffffff)) (local.set $bj (local.get $c))
      (local.set $j (i32.const 0))
      (block $bj0 (loop $lj
        (br_if $bj0 (i32.ge_s (local.get $j) (i32.const 256)))
        (local.set $q (i32.add (global.get $playpal) (i32.mul (local.get $j) (i32.const 3))))
        (local.set $e (i32.sub (i32.load8_u (local.get $q)) (local.get $r)))
        (local.set $d (i32.mul (local.get $e) (local.get $e)))
        (local.set $e (i32.sub (i32.load8_u offset=1 (local.get $q)) (local.get $g)))
        (local.set $d (i32.add (local.get $d) (i32.mul (local.get $e) (local.get $e))))
        (local.set $e (i32.sub (i32.load8_u offset=2 (local.get $q)) (local.get $b)))
        (local.set $d (i32.add (local.get $d) (i32.mul (local.get $e) (local.get $e))))
        (if (i32.lt_s (local.get $d) (local.get $best)) (then (local.set $best (local.get $d)) (local.set $bj (local.get $j))))
        (local.set $j (i32.add (local.get $j) (i32.const 1)))
        (br $lj)))
      (i32.store8 (i32.add (i32.add (global.get $bright_tab) (i32.shl (local.get $k) (i32.const 8))) (local.get $c)) (local.get $bj))
      (local.set $c (i32.add (local.get $c) (i32.const 1)))
      (br $lc)))
    (local.set $k (i32.add (local.get $k) (i32.const 1)))
    (br $lk)))
  (global.set $bright_ok (i32.const 1)))
;; VARIANT-companion §4: a level starts
(func $C_LevelStarted
  (global.set $ap_hurt_src (i32.const 0))
  (if (i32.eqz (global.get $bright_ok)) (then (call $bright_build)))
  (global.set $trail_ok (i32.const 0))
  (global.set $hint_on (i32.const 0)))
;; VARIANT-companion §4: an object is gone for good
(func $C_MobjRemoved (param $mo i32)
  (if (i32.and (global.get $tg_on) (i32.eq (local.get $mo) (global.get $tg_obj)))
    (then (if (i32.eq (global.get $tg_kind) (i32.const 1)) (then (global.set $tg_removed (i32.const 1))))))
  (if (i32.eq (local.get $mo) (global.get $ap_hurt_src)) (then (global.set $ap_hurt_src (i32.const 0))))
  (if (i32.eq (local.get $mo) (global.get $dt_item)) (then (global.set $dt_item (i32.const 0)))))
;; glue: an object from a saved game
(func $C_MobjLoaded (param $mo i32)
  (i32.store8 offset=@MO_OUTLINE (local.get $mo) (i32.const 0)))

;; VARIANT-companion §4.3, §4.4: each real time step: what the renderer marks
(func $C_RealStep
  (global.set $outline_enabled (i32.and (global.get $guide_on) (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL))))
  (global.set $trail_enabled (i32.and (i32.and (global.get $guide_on) (global.get $plan_ok))
    (i32.and (i32.eqz (global.get $guide_near_tics)) (i32.eqz (global.get $fixedcolormap)))))
  (if (global.get $trail_enabled) (then (call $trail_build))))

;; ---------------------------------------------------------------- trail (§4.3)
;; glue: a point of the route in map units
(func $rp_x (param $i i32) (result i32) (call $cell_cx (i32.load (i32.add (global.get $path) (i32.shl (local.get $i) (i32.const 2))))))
(func $rp_y (param $i i32) (result i32) (call $cell_cy (i32.load (i32.add (global.get $path) (i32.shl (local.get $i) (i32.const 2))))))

;; VARIANT-companion §4.3: the band along the first 512 units of the route, as distances in a mask around the player
(func $trail_build
  (local $px i32) (local $py i32) (local $i i32) (local $bi i32) (local $best i32) (local $d i32)
  (local $ax i32) (local $ay i32) (local $bx i32) (local $by i32) (local $len i32) (local $acc i32) (local $t i32) (local $n i32)
  (if (i32.eqz (global.get $npath)) (then (global.set $trail_enabled (i32.const 0)) (return)))
  (local.set $px (i32.shr_s (i32.load offset=@MO_X (call $pmo)) (i32.const 16)))
  (local.set $py (i32.shr_s (i32.load offset=@MO_Y (call $pmo)) (i32.const 16)))
  (global.set $tm_x0 (i32.sub (local.get $px) (i32.const 512)))
  (global.set $tm_y0 (i32.sub (local.get $py) (i32.const 512)))
  (call $memset (global.get $trail_mask) (i32.const 0) (i32.const 131072))
  ;; the route point nearest to the player
  (local.set $best (i32.const 0x7fffffff))
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $i) (global.get $npath)))
    (local.set $d (i32.add (call $abs (i32.sub (call $rp_x (local.get $i)) (local.get $px))) (call $abs (i32.sub (call $rp_y (local.get $i)) (local.get $py)))))
    (if (i32.le_s (local.get $d) (local.get $best)) (then (local.set $best (local.get $d)) (local.set $bi (local.get $i))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br $l)))
  ;; from the feet along the route
  (local.set $ax (local.get $px)) (local.set $ay (local.get $py))
  (local.set $i (local.get $bi))
  (block $b2 (loop $l2
    (br_if $b2 (i32.ge_s (local.get $i) (global.get $npath)))
    (br_if $b2 (i32.ge_s (local.get $acc) (i32.const 512)))
    (local.set $bx (call $rp_x (local.get $i))) (local.set $by (call $rp_y (local.get $i)))
    (local.set $len (call $isqrt (i32.add (i32.mul (i32.sub (local.get $bx) (local.get $ax)) (i32.sub (local.get $bx) (local.get $ax)))
                                          (i32.mul (i32.sub (local.get $by) (local.get $ay)) (i32.sub (local.get $by) (local.get $ay))))))
    ;; a jump (teleport) ends the trail
    (br_if $b2 (i32.gt_s (local.get $len) (i32.const 48)))
    (local.set $n (i32.shr_u (local.get $len) (i32.const 1)))
    (local.set $t (i32.const 0))
    (loop $l3
      (call $trail_disc
        (i32.add (local.get $ax) (i32.div_s (i32.mul (i32.sub (local.get $bx) (local.get $ax)) (local.get $t)) (i32.add (local.get $n) (i32.const 1))))
        (i32.add (local.get $ay) (i32.div_s (i32.mul (i32.sub (local.get $by) (local.get $ay)) (local.get $t)) (i32.add (local.get $n) (i32.const 1))))
        (i32.add (local.get $acc) (i32.div_s (i32.mul (local.get $len) (local.get $t)) (i32.add (local.get $n) (i32.const 1)))))
      (local.set $t (i32.add (local.get $t) (i32.const 1)))
      (br_if $l3 (i32.le_s (local.get $t) (local.get $n))))
    (local.set $acc (i32.add (local.get $acc) (local.get $len)))
    (local.set $ax (local.get $bx)) (local.set $ay (local.get $by))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br $l2))))
;; glue: marks the cells within 8 units of a point with a distance (the smaller one stays)
(func $trail_disc (param $x i32) (param $y i32) (param $dist i32)
  (local $cx i32) (local $cy i32) (local $i i32) (local $j i32) (local $a i32) (local $v i32) (local $old i32)
  (if (i32.ge_s (local.get $dist) (i32.const 512)) (then (return)))
  (local.set $cx (i32.shr_s (i32.sub (local.get $x) (global.get $tm_x0)) (i32.const 2)))
  (local.set $cy (i32.shr_s (i32.sub (local.get $y) (global.get $tm_y0)) (i32.const 2)))
  (local.set $v (i32.add (local.get $dist) (i32.const 1)))
  (local.set $j (i32.const -2))
  (loop $lj
    (local.set $i (i32.const -2))
    (loop $li
      (if (i32.le_s (i32.add (i32.mul (local.get $i) (local.get $i)) (i32.mul (local.get $j) (local.get $j))) (i32.const 5))
        (then (if (i32.and (i32.lt_u (i32.add (local.get $cx) (local.get $i)) (i32.const 256)) (i32.lt_u (i32.add (local.get $cy) (local.get $j)) (i32.const 256)))
          (then
            (local.set $a (i32.add (global.get $trail_mask)
              (i32.shl (i32.add (i32.shl (i32.add (local.get $cy) (local.get $j)) (i32.const 8)) (i32.add (local.get $cx) (local.get $i))) (i32.const 1))))
            (local.set $old (i32.load16_u (local.get $a)))
            (if (i32.or (i32.eqz (local.get $old)) (i32.lt_u (local.get $v) (local.get $old))) (then (i32.store16 (local.get $a) (local.get $v))))))))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br_if $li (i32.le_s (local.get $i) (i32.const 2))))
    (local.set $j (i32.add (local.get $j) (i32.const 1)))
    (br_if $lj (i32.le_s (local.get $j) (i32.const 2)))))
;; glue: whole square root
(func $isqrt (param $v i32) (result i32)
  (i32.trunc_f64_s (f64.sqrt (f64.convert_i32_s (local.get $v)))))

;; VARIANT-companion §4.3: a run of floor pixels was drawn; brighten those on the trail.
;; The texel is taken again as R_DrawSpan took it, through a lighter row of the light table.
(func $R_TrailSpan (param $y i32) (param $x1 i32) (param $x2 i32) (param $wx i32) (param $wy i32) (param $wxstep i32) (param $wystep i32) (param $source i32) (param $colormap i32)
  (local $x i32) (local $mx i32) (local $my i32) (local $v i32) (local $d i32) (local $b i32) (local $row i32) (local $dest i32)
  (local $pos i32) (local $step i32) (local $spot i32) (local $c i32) (local $ph i32) (local $p i32)
  (local.set $row (i32.shr_s (i32.sub (local.get $colormap) (global.get $colormaps)) (i32.const 8)))
  (local.set $pos (i32.or (i32.and (i32.shl (local.get $wx) (i32.const 10)) (i32.const 0xffff0000))
                          (i32.and (i32.shr_s (i32.sub (i32.const 0) (local.get $wy)) (i32.const 6)) (i32.const 0xffff))))
  (local.set $step (i32.or (i32.and (i32.shl (local.get $wxstep) (i32.const 10)) (i32.const 0xffff0000))
                           (i32.and (i32.shr_s (i32.sub (i32.const 0) (local.get $wystep)) (i32.const 6)) (i32.const 0xffff))))
  (local.set $ph (i32.and (i32.shl (global.get $leveltime) (i32.const 3)) (i32.const 127)))
  (local.set $x (local.get $x1))
  (block $b0 (loop $l
    (br_if $b0 (i32.gt_s (local.get $x) (local.get $x2)))
    (local.set $mx (i32.shr_s (i32.sub (i32.shr_s (local.get $wx) (i32.const 16)) (global.get $tm_x0)) (i32.const 2)))
    (local.set $my (i32.shr_s (i32.sub (i32.shr_s (local.get $wy) (i32.const 16)) (global.get $tm_y0)) (i32.const 2)))
    (if (i32.and (i32.lt_u (local.get $mx) (i32.const 256)) (i32.lt_u (local.get $my) (i32.const 256)))
      (then
        (local.set $v (i32.load16_u (i32.add (global.get $trail_mask) (i32.shl (i32.add (i32.shl (local.get $my) (i32.const 8)) (local.get $mx)) (i32.const 1)))))
        (if (local.get $v)
          (then
            (local.set $d (i32.sub (local.get $v) (i32.const 1)))
            ;; pulse: 0..1 bump every 128 units, moving away from the player
            (local.set $p (i32.and (i32.sub (local.get $d) (local.get $ph)) (i32.const 127)))
            (local.set $p (if (result i32) (i32.lt_s (local.get $p) (i32.const 32)) (then (i32.sub (i32.const 32) (local.get $p))) (else (i32.const 0))))
            ;; brightening in light table rows: up to 14, fading to 0 at 512
            (local.set $b (i32.div_s (i32.mul (i32.add (i32.const 6) (i32.shr_s (local.get $p) (i32.const 4))) (i32.sub (i32.const 512) (local.get $d))) (i32.const 400)))
            (if (i32.gt_s (local.get $b) (i32.const 0))
              (then
                (local.set $spot (i32.or (i32.shr_u (local.get $pos) (i32.const 26)) (i32.and (i32.shr_u (local.get $pos) (i32.const 4)) (i32.const 0xfc0))))
                (local.set $c (i32.load8_u (i32.add (local.get $colormap) (i32.load8_u (i32.add (local.get $source) (local.get $spot))))))
                (if (i32.gt_s (local.get $b) (i32.const 8)) (then (local.set $b (i32.const 8))))
                (local.set $c (i32.load8_u (i32.add (i32.add (global.get $bright_tab) (i32.shl (local.get $b) (i32.const 8))) (local.get $c))))
                (local.set $dest (call $view_addr (local.get $x) (local.get $y)))
                (i32.store8 (local.get $dest) (local.get $c))
                (if (global.get $detailshift) (then (i32.store8 offset=1 (local.get $dest) (local.get $c))))))))))
    (local.set $wx (i32.add (local.get $wx) (local.get $wxstep)))
    (local.set $wy (i32.add (local.get $wy) (local.get $wystep)))
    (local.set $pos (i32.add (local.get $pos) (local.get $step)))
    (local.set $x (i32.add (local.get $x) (i32.const 1)))
    (br $l))))

;; ---------------------------------------------------------------- hint (§4.5) and the line (§5.5)
;; VARIANT-companion §4.5: a hint arrived with a guide order
(func $hint_start
  (global.set $hint_on (i32.ne (i32.load8_u (global.get $guide_hint)) (i32.const 0)))
  (global.set $hint_left (i32.const 140)))
;; VARIANT-companion §4.5: the hint's clock runs with the world
(func $hint_tic
  (if (global.get $hint_on)
    (then
      (global.set $hint_left (i32.sub (global.get $hint_left) (i32.const 1)))
      (if (i32.le_s (global.get $hint_left) (i32.const 0))
        (then (global.set $hint_on (i32.const 0)) (global.set $dd_borderdrawcount (i32.const 3)))))))
;; glue: characters the font doesn't have become spaces (in place)
(func $hint_clean (param $s i32)
  (local $c i32)
  (block $b (loop $l
    (local.set $c (i32.load8_u (local.get $s)))
    (br_if $b (i32.eqz (local.get $c)))
    (if (i32.and (i32.ge_u (local.get $c) (i32.const 97)) (i32.le_u (local.get $c) (i32.const 122))) (then (local.set $c (i32.sub (local.get $c) (i32.const 32)))))
    (if (i32.or (i32.lt_u (local.get $c) (i32.const 32)) (i32.lt_s (call $font_index (local.get $c)) (i32.const 0)))
      (then (local.set $c (i32.const 32))))
    (i32.store8 (local.get $s) (local.get $c))
    (local.set $s (i32.add (local.get $s) (i32.const 1)))
    (br $l))))

;; VARIANT-companion §4.5, §5.5: drawn after step 6 of the picture
(func $C_DrawOverlay
  (local $t i32) (local $w i32)
  ;; hint, like a message at the top left
  (if (i32.and (global.get $hint_on) (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL)))
    (then (call $M_WriteText (i32.const 0) (i32.const 0) (global.get $guide_hint) (i32.const 8))))
  ;; the line
  (local.set $t (call $C_LineText))
  (if (call $line_changed (local.get $t))
    (then
      (global.set $dd_borderdrawcount (i32.const 3))
      (if (local.get $t) (then (call $strcpy (global.get $line_copy) (local.get $t))) (else (i32.store8 (global.get $line_copy) (i32.const 0))))))
  (global.set $line_prev (local.get $t))
  (if (local.get $t)
    (then
      (local.set $w (call $M_StringWidth (local.get $t)))
      (call $M_WriteText (i32.div_s (i32.sub (i32.const 320) (local.get $w)) (i32.const 2)) (i32.const 150) (local.get $t) (i32.const 12)))))
;; glue: did the text of the line change since the last picture
(func $line_changed (param $t i32) (result i32)
  (if (i32.eqz (local.get $t)) (then (return (i32.ne (i32.load8_u (global.get $line_copy)) (i32.const 0)))))
  (i32.eqz (call $streq (local.get $t) (global.get $line_copy))))

;; ---------------------------------------------------------------- automap (§4.6)
;; VARIANT-companion §4.6: route, target cross and outlined objects on the automap
(func $C_AutomapOverlay
  (local $i i32) (local $th i32) (local $c i32) (local $x i32) (local $y i32) (local $u i32)
  (if (i32.eqz (global.get $guide_on)) (then (return)))
  (if (global.get $plan_ok)
    (then
      (local.set $i (i32.const 1))
      (block $b (loop $l
        (br_if $b (i32.ge_s (local.get $i) (global.get $npath)))
        (call $am_mline (i32.shl (call $rp_x (i32.sub (local.get $i) (i32.const 1))) (i32.const 16)) (i32.shl (call $rp_y (i32.sub (local.get $i) (i32.const 1))) (i32.const 16))
                        (i32.shl (call $rp_x (local.get $i)) (i32.const 16)) (i32.shl (call $rp_y (local.get $i)) (i32.const 16)) (i32.const 231))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br $l)))))
  ;; a cross of 9 × 9 pixels at the target
  (if (call $target_point)
    (then
      (local.set $u (call $FixedDiv (i32.const 0x40000) (global.get $am_smtof)))
      (call $am_mline (i32.sub (global.get $tp_x) (local.get $u)) (i32.sub (global.get $tp_y) (local.get $u))
                      (i32.add (global.get $tp_x) (local.get $u)) (i32.add (global.get $tp_y) (local.get $u)) (i32.const 231))
      (call $am_mline (i32.sub (global.get $tp_x) (local.get $u)) (i32.add (global.get $tp_y) (local.get $u))
                      (i32.add (global.get $tp_x) (local.get $u)) (i32.sub (global.get $tp_y) (local.get $u)) (i32.const 231))))
  ;; outlined objects that are visible now
  (local.set $th (i32.load offset=@TH_NEXT (global.get $thinkercap)))
  (block $b2 (loop $l2
    (br_if $b2 (i32.eq (local.get $th) (global.get $thinkercap)))
    (if (i32.eq (i32.load offset=@TH_KIND (local.get $th)) (i32.const @TK_MOBJ))
      (then
        (local.set $c (i32.load8_u offset=@MO_OUTLINE (local.get $th)))
        (if (local.get $c)
          (then (if (call $visible_now (call $pmo) (local.get $th))
            (then (call $am_shape (i32.const 23) (i32.const 3) (i32.load offset=@MO_ANGLE (local.get $th)) (local.get $c)
                    (i32.load offset=@MO_X (local.get $th)) (i32.load offset=@MO_Y (local.get $th)))))))))
    (local.set $th (i32.load offset=@TH_NEXT (local.get $th)))
    (br $l2))))
(global $tp_x (mut i32) (i32.const 0))
(global $tp_y (mut i32) (i32.const 0))
;; glue: where the target is, in fixed-point map units; 0 if there is none
(func $target_point (result i32)
  (if (i32.eqz (global.get $tg_on)) (then (return (i32.const 0))))
  (if (i32.eq (global.get $tg_kind) (i32.const 1))
    (then (if (i32.eqz (call $target_exists)) (then (return (i32.const 0))))
          (global.set $tp_x (i32.load offset=@MO_X (global.get $tg_obj))) (global.set $tp_y (i32.load offset=@MO_Y (global.get $tg_obj))) (return (i32.const 1))))
  (drop (call $place_dist (global.get $tg_num) (i32.load offset=@MO_X (call $pmo)) (i32.load offset=@MO_Y (call $pmo))))
  (global.set $tp_x (global.get $np_x)) (global.set $tp_y (global.get $np_y))
  (i32.const 1))
