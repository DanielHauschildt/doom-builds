;; ===== 20_render: raycasting renderer: walls, doors, floors/ceilings, sprites, weapon, status panel =====
(global $VIEWH i32 (i32.const 168))
(global $FH f64 (f64.const 242.42))     ;; horizontal focal length in pixels (FOV ~67 deg)
(global $FV f64 (f64.const 202.0))      ;; vertical focal length: pixels are 1.2x taller on screen
(global $ZBUF i32 (i32.const 0x150000)) ;; f64 per column
(global $SPRL i32 (i32.const 0x151000)) ;; sprite list: depth f64, index i32, pad
(global $hz (mut f64) (f64.const 84))   ;; horizon row
(global $eyez (mut f64) (f64.const 0.5))
(global $rtic (mut i32) (i32.const 0))  ;; animation clock for the renderer
(global $flicker (mut i32) (i32.const 0))
(global $cdx (mut f64) (f64.const 1)) (global $cdy (mut f64) (f64.const 0))   ;; view direction
(global $cpx (mut f64) (f64.const 0)) (global $cpy (mut f64) (f64.const 1))   ;; camera plane (right), length 0.66

(func $tex_ptr (param $slot i32) (result i32) (i32.add (i32.const 0x030000) (i32.shl (local.get $slot) (i32.const 12))))
(func $flat_anim (param $f i32) (result i32)
  (if (i32.eq (local.get $f) (i32.const 18)) (then (return (i32.add (i32.const 18) (i32.rem_u (i32.shr_u (global.get $rtic) (i32.const 3)) (i32.const 3))))))
  (if (i32.eq (local.get $f) (i32.const 21)) (then (return (i32.add (i32.const 21) (i32.rem_u (i32.shr_u (global.get $rtic) (i32.const 3)) (i32.const 3))))))
  (local.get $f))
;; shade a color: glowing ramps (lava 11, crystal 12) stay full bright
(func $shade (param $c i32) (param $l i32) (result i32)
  (local $r i32)
  (local.set $r (i32.shr_u (local.get $c) (i32.const 4)))
  (if (i32.or (i32.eq (local.get $r) (i32.const 11)) (i32.eq (local.get $r) (i32.const 12))) (then (return (local.get $c))))
  (i32.load8_u (i32.add (i32.add (i32.const 0x020800) (i32.shl (local.get $l) (i32.const 8))) (local.get $c))))
(func $light_at (param $cellx i32) (param $celly i32) (param $dist f64) (result i32)
  (local $l i32)
  (local.set $l (i32.load8_u offset=4 (call $cell (local.get $cellx) (local.get $celly))))
  (call $clampi (i32.add (i32.add (local.get $l) (i32.trunc_f64_s (f64.mul (local.get $dist) (f64.const 1.3)))) (global.get $flicker)) (i32.const 0) (i32.const 31)))

;; ---- floors and ceilings ----
(func $R_Planes
  (local $y i32) (local $x i32) (local $rd f64) (local $fx f64) (local $fy f64) (local $sx f64) (local $sy f64)
  (local $cx i32) (local $cy i32) (local $c i32) (local $flat i32) (local $l i32) (local $u i32) (local $v i32) (local $dst i32)
  (local $isfloor i32) (local $lastcell i32) (local $tp i32) (local $den f64) (local $lbase i32)
  (local.set $y (i32.const 0))
  (block $dy (loop $ly
    (br_if $dy (i32.ge_s (local.get $y) (global.get $VIEWH)))
    (local.set $den (f64.sub (f64.add (f64.convert_i32_s (local.get $y)) (f64.const 0.5)) (global.get $hz)))
    (local.set $isfloor (f64.gt (local.get $den) (f64.const 0)))
    (if (f64.lt (f64.abs (local.get $den)) (f64.const 0.5)) (then (local.set $den (f64.const 0.5))))
    (local.set $rd (f64.div (f64.mul (select (global.get $eyez) (f64.sub (f64.const 1) (global.get $eyez)) (local.get $isfloor)) (global.get $FV))
                            (f64.abs (local.get $den))))
    ;; leftmost ray: dir - plane ; step per column: 2*plane/320
    (local.set $fx (f64.add (global.get $px) (f64.mul (local.get $rd) (f64.sub (global.get $cdx) (global.get $cpx)))))
    (local.set $fy (f64.add (global.get $py) (f64.mul (local.get $rd) (f64.sub (global.get $cdy) (global.get $cpy)))))
    (local.set $sx (f64.div (f64.mul (local.get $rd) (f64.mul (f64.const 2) (global.get $cpx))) (f64.const 320)))
    (local.set $sy (f64.div (f64.mul (local.get $rd) (f64.mul (f64.const 2) (global.get $cpy))) (f64.const 320)))
    (local.set $lbase (i32.add (i32.trunc_f64_s (f64.mul (local.get $rd) (f64.const 1.3))) (global.get $flicker)))
    (local.set $dst (i32.add (global.get $FB) (i32.mul (local.get $y) (i32.const 320))))
    (local.set $lastcell (i32.const -1))
    (local.set $x (i32.const 0))
    (loop $lx
      (local.set $cx (call $fl (local.get $fx))) (local.set $cy (call $fl (local.get $fy)))
      (local.set $c (i32.add (i32.and (local.get $cx) (i32.const 63)) (i32.shl (i32.and (local.get $cy) (i32.const 63)) (i32.const 6))))
      (if (i32.ne (local.get $c) (local.get $lastcell)) (then
        (local.set $lastcell (local.get $c))
        (local.set $c (call $cell (local.get $cx) (local.get $cy)))
        (local.set $flat (call $flat_anim (select (i32.load8_u offset=2 (local.get $c)) (i32.load8_u offset=3 (local.get $c)) (local.get $isfloor))))
        (local.set $tp (call $tex_ptr (local.get $flat)))
        (local.set $l (call $clampi (i32.add (i32.load8_u offset=4 (local.get $c)) (local.get $lbase)) (i32.const 0) (i32.const 31)))
        (local.set $lastcell (i32.add (i32.and (local.get $cx) (i32.const 63)) (i32.shl (i32.and (local.get $cy) (i32.const 63)) (i32.const 6))))))
      (local.set $u (i32.and (i32.trunc_f64_s (f64.mul (f64.sub (local.get $fx) (f64.floor (local.get $fx))) (f64.const 64))) (i32.const 63)))
      (local.set $v (i32.and (i32.trunc_f64_s (f64.mul (f64.sub (local.get $fy) (f64.floor (local.get $fy))) (f64.const 64))) (i32.const 63)))
      (i32.store8 (i32.add (local.get $dst) (local.get $x))
        (call $shade (i32.load8_u (i32.add (local.get $tp) (i32.add (i32.shl (local.get $u) (i32.const 6)) (local.get $v)))) (local.get $l)))
      (local.set $fx (f64.add (local.get $fx) (local.get $sx))) (local.set $fy (f64.add (local.get $fy) (local.get $sy)))
      (local.set $x (i32.add (local.get $x) (i32.const 1)))
      (br_if $lx (i32.lt_s (local.get $x) (i32.const 320))))
    (local.set $y (i32.add (local.get $y) (i32.const 1))) (br $ly))))

;; ---- walls ----
;; draws one textured wall column
(func $wall_column (param $x i32) (param $d f64) (param $tex i32) (param $u i32) (param $l i32)
  (local $top f64) (local $bot f64) (local $y0 i32) (local $y1 i32) (local $y i32) (local $tp i32) (local $vs f64) (local $v f64)
  (local $dst i32)
  (local.set $top (f64.sub (global.get $hz) (f64.div (f64.mul (f64.sub (f64.const 1) (global.get $eyez)) (global.get $FV)) (local.get $d))))
  (local.set $bot (f64.add (global.get $hz) (f64.div (f64.mul (global.get $eyez) (global.get $FV)) (local.get $d))))
  (local.set $y0 (call $clampi (i32.trunc_f64_s (f64.ceil (f64.sub (local.get $top) (f64.const 0.5)))) (i32.const 0) (global.get $VIEWH)))
  (local.set $y1 (call $clampi (i32.trunc_f64_s (f64.ceil (f64.sub (local.get $bot) (f64.const 0.5)))) (i32.const 0) (global.get $VIEWH)))
  (local.set $tp (i32.add (call $tex_ptr (local.get $tex)) (i32.shl (i32.and (local.get $u) (i32.const 63)) (i32.const 6))))
  (local.set $vs (f64.div (f64.const 64) (f64.sub (local.get $bot) (local.get $top))))
  (local.set $v (f64.mul (f64.sub (f64.add (f64.convert_i32_s (local.get $y0)) (f64.const 0.5)) (local.get $top)) (local.get $vs)))
  (local.set $dst (i32.add (global.get $FB) (i32.add (i32.mul (local.get $y0) (i32.const 320)) (local.get $x))))
  (local.set $y (local.get $y0))
  (block $d (loop $l
    (br_if $d (i32.ge_s (local.get $y) (local.get $y1)))
    (i32.store8 (local.get $dst)
      (call $shade (i32.load8_u (i32.add (local.get $tp) (i32.and (i32.trunc_f64_s (local.get $v)) (i32.const 63)))) (local.get $l)))
    (local.set $v (f64.add (local.get $v) (local.get $vs)))
    (local.set $dst (i32.add (local.get $dst) (i32.const 320)))
    (local.set $y (i32.add (local.get $y) (i32.const 1))) (br $l))))

(func $R_Walls
  (local $x i32) (local $camx f64) (local $rx f64) (local $ry f64) (local $mx i32) (local $my i32) (local $sx i32) (local $sy i32)
  (local $tdx f64) (local $tdy f64) (local $tx f64) (local $ty f64) (local $side i32) (local $c i32) (local $k i32) (local $d f64)
  (local $hit f64) (local $u i32) (local $tex i32) (local $l i32) (local $door i32) (local $t f64) (local $o f64) (local $axis i32)
  (local $lmx i32) (local $lmy i32) (local $steps i32)
  (block $dx (loop $lx
    (br_if $dx (i32.ge_s (local.get $x) (i32.const 320)))
    (local.set $camx (f64.sub (f64.div (f64.mul (f64.const 2) (f64.add (f64.convert_i32_s (local.get $x)) (f64.const 0.5))) (f64.const 320)) (f64.const 1)))
    (local.set $rx (f64.add (global.get $cdx) (f64.mul (global.get $cpx) (local.get $camx))))
    (local.set $ry (f64.add (global.get $cdy) (f64.mul (global.get $cpy) (local.get $camx))))
    (local.set $mx (call $fl (global.get $px))) (local.set $my (call $fl (global.get $py)))
    (local.set $tdx (if (result f64) (f64.eq (local.get $rx) (f64.const 0)) (then (f64.const 1e30)) (else (f64.abs (f64.div (f64.const 1) (local.get $rx))))))
    (local.set $tdy (if (result f64) (f64.eq (local.get $ry) (f64.const 0)) (then (f64.const 1e30)) (else (f64.abs (f64.div (f64.const 1) (local.get $ry))))))
    (if (f64.lt (local.get $rx) (f64.const 0))
      (then (local.set $sx (i32.const -1)) (local.set $tx (f64.mul (f64.sub (global.get $px) (f64.convert_i32_s (local.get $mx))) (local.get $tdx))))
      (else (local.set $sx (i32.const 1)) (local.set $tx (f64.mul (f64.sub (f64.convert_i32_s (i32.add (local.get $mx) (i32.const 1))) (global.get $px)) (local.get $tdx)))))
    (if (f64.lt (local.get $ry) (f64.const 0))
      (then (local.set $sy (i32.const -1)) (local.set $ty (f64.mul (f64.sub (global.get $py) (f64.convert_i32_s (local.get $my))) (local.get $tdy))))
      (else (local.set $sy (i32.const 1)) (local.set $ty (f64.mul (f64.sub (f64.convert_i32_s (i32.add (local.get $my) (i32.const 1))) (global.get $py)) (local.get $tdy)))))
    (local.set $d (f64.const 64)) (local.set $tex (i32.const -1)) (local.set $steps (i32.const 0))
    (block $hitdone (loop $step
      (local.set $lmx (local.get $mx)) (local.set $lmy (local.get $my))
      (if (f64.lt (local.get $tx) (local.get $ty))
        (then (local.set $d (local.get $tx)) (local.set $tx (f64.add (local.get $tx) (local.get $tdx))) (local.set $mx (i32.add (local.get $mx) (local.get $sx))) (local.set $side (i32.const 0)))
        (else (local.set $d (local.get $ty)) (local.set $ty (f64.add (local.get $ty) (local.get $tdy))) (local.set $my (i32.add (local.get $my) (local.get $sy))) (local.set $side (i32.const 1))))
      (local.set $steps (i32.add (local.get $steps) (i32.const 1)))
      (if (i32.or (i32.eqz (call $in_map (local.get $mx) (local.get $my))) (i32.gt_s (local.get $steps) (i32.const 200)))
        (then (local.set $tex (i32.const 0)) (br $hitdone)))
      (local.set $c (call $cell (local.get $mx) (local.get $my)))
      (local.set $k (i32.load8_u offset=1 (local.get $c)))
      (if (i32.or (i32.eq (local.get $k) (i32.const 1)) (i32.eq (local.get $k) (i32.const 6))) (then
        (local.set $tex (i32.load8_u (local.get $c)))
        (if (i32.eqz (local.get $side))
          (then (local.set $hit (f64.add (global.get $py) (f64.mul (local.get $d) (local.get $ry)))))
          (else (local.set $hit (f64.add (global.get $px) (f64.mul (local.get $d) (local.get $rx))))))
        (local.set $u (i32.trunc_f64_s (f64.mul (f64.sub (local.get $hit) (f64.floor (local.get $hit))) (f64.const 64))))
        (if (i32.or (i32.and (i32.eqz (local.get $side)) (i32.lt_s (local.get $sx) (i32.const 0)))
                    (i32.and (i32.eq (local.get $side) (i32.const 1)) (i32.gt_s (local.get $sy) (i32.const 0))))
          (then (local.set $u (i32.sub (i32.const 63) (local.get $u)))))
        ;; jambs: a wall next to a door shows the door frame (timber)
        (br $hitdone)))
      (if (i32.ge_u (local.get $k) (i32.const 2)) (then
        ;; door: plane through the middle of the cell
        (local.set $door (call $door_of (local.get $c)))
        (local.set $o (f64.load offset=16 (local.get $door)))
        (local.set $axis (i32.load offset=28 (local.get $door)))
        (if (i32.eqz (local.get $axis))
          (then
            ;; plane y = my + 0.5
            (if (f64.ne (local.get $ry) (f64.const 0)) (then
              (local.set $t (f64.div (f64.sub (f64.add (f64.convert_i32_s (local.get $my)) (f64.const 0.5)) (global.get $py)) (local.get $ry)))
              (local.set $hit (f64.add (global.get $px) (f64.mul (local.get $t) (local.get $rx))))
              (if (i32.and (f64.gt (local.get $t) (f64.const 0)) (i32.eq (call $fl (local.get $hit)) (local.get $mx))) (then
                (local.set $hit (f64.sub (local.get $hit) (f64.floor (local.get $hit))))
                (if (f64.ge (local.get $hit) (local.get $o)) (then
                  (local.set $d (local.get $t)) (local.set $tex (i32.load8_u (local.get $c)))
                  (local.set $u (i32.trunc_f64_s (f64.mul (f64.sub (local.get $hit) (local.get $o)) (f64.const 64))))
                  (local.set $side (i32.const 1))
                  (br $hitdone))))))))
          (else
            (if (f64.ne (local.get $rx) (f64.const 0)) (then
              (local.set $t (f64.div (f64.sub (f64.add (f64.convert_i32_s (local.get $mx)) (f64.const 0.5)) (global.get $px)) (local.get $rx)))
              (local.set $hit (f64.add (global.get $py) (f64.mul (local.get $t) (local.get $ry))))
              (if (i32.and (f64.gt (local.get $t) (f64.const 0)) (i32.eq (call $fl (local.get $hit)) (local.get $my))) (then
                (local.set $hit (f64.sub (local.get $hit) (f64.floor (local.get $hit))))
                (if (f64.ge (local.get $hit) (local.get $o)) (then
                  (local.set $d (local.get $t)) (local.set $tex (i32.load8_u (local.get $c)))
                  (local.set $u (i32.trunc_f64_s (f64.mul (f64.sub (local.get $hit) (local.get $o)) (f64.const 64))))
                  (local.set $side (i32.const 0))
                  (br $hitdone)))))))))))
      (br $step)))
    (if (f64.lt (local.get $d) (f64.const 0.05)) (then (local.set $d (f64.const 0.05))))
    (f64.store (i32.add (global.get $ZBUF) (i32.shl (local.get $x) (i32.const 3))) (local.get $d))
    (local.set $l (call $light_at (local.get $lmx) (local.get $lmy) (local.get $d)))
    (if (local.get $side) (then (local.set $l (call $clampi (i32.add (local.get $l) (i32.const 2)) (i32.const 0) (i32.const 31)))))
    (call $wall_column (local.get $x) (local.get $d) (local.get $tex) (local.get $u) (local.get $l))
    (local.set $x (i32.add (local.get $x) (i32.const 1))) (br $lx))))

;; ---- sprites ----
(func $R_Sprites
  (local $i i32) (local $e i32) (local $n i32) (local $rx f64) (local $ry f64) (local $depth f64) (local $j i32)
  (local $p i32) (local $q i32) (local $td f64) (local $ti i32)
  (local $camx f64) (local $sxc f64) (local $sc f64) (local $w f64) (local $h f64) (local $bot f64) (local $top f64) (local $left f64)
  (local $x0 i32) (local $x1 i32) (local $y0 i32) (local $y1 i32) (local $x i32) (local $y i32) (local $src i32) (local $col i32)
  (local $c i32) (local $l i32) (local $glow i32) (local $vs f64) (local $v f64) (local $dst i32) (local $flash i32)
  ;; collect
  (block $dn (loop $lc
    (br_if $dn (i32.ge_s (local.get $i) (global.get $nents)))
    (local.set $e (call $ent (local.get $i)))
    (if (i32.load (local.get $e)) (then
      (local.set $rx (f64.sub (f64.load offset=8 (local.get $e)) (global.get $px)))
      (local.set $ry (f64.sub (f64.load offset=16 (local.get $e)) (global.get $py)))
      (local.set $depth (f64.add (f64.mul (local.get $rx) (global.get $cdx)) (f64.mul (local.get $ry) (global.get $cdy))))
      (if (f64.gt (local.get $depth) (f64.const 0.12)) (then
        (local.set $p (i32.add (global.get $SPRL) (i32.shl (local.get $n) (i32.const 4))))
        (f64.store (local.get $p) (local.get $depth)) (i32.store offset=8 (local.get $p) (local.get $i))
        (local.set $n (i32.add (local.get $n) (i32.const 1)))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $lc)))
  ;; insertion sort by depth, far first
  (local.set $i (i32.const 1))
  (block $sd (loop $ls
    (br_if $sd (i32.ge_s (local.get $i) (local.get $n)))
    (local.set $p (i32.add (global.get $SPRL) (i32.shl (local.get $i) (i32.const 4))))
    (local.set $td (f64.load (local.get $p))) (local.set $ti (i32.load offset=8 (local.get $p)))
    (local.set $j (i32.sub (local.get $i) (i32.const 1)))
    (block $ins (loop $li
      (br_if $ins (i32.lt_s (local.get $j) (i32.const 0)))
      (local.set $q (i32.add (global.get $SPRL) (i32.shl (local.get $j) (i32.const 4))))
      (br_if $ins (f64.ge (f64.load (local.get $q)) (local.get $td)))
      (f64.store offset=16 (local.get $q) (f64.load (local.get $q))) (i32.store offset=24 (local.get $q) (i32.load offset=8 (local.get $q)))
      (local.set $j (i32.sub (local.get $j) (i32.const 1))) (br $li)))
    (local.set $q (i32.add (global.get $SPRL) (i32.shl (i32.add (local.get $j) (i32.const 1)) (i32.const 4))))
    (f64.store (local.get $q) (local.get $td)) (i32.store offset=8 (local.get $q) (local.get $ti))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $ls)))
  ;; draw
  (local.set $i (i32.const 0))
  (block $dd (loop $ld
    (br_if $dd (i32.ge_s (local.get $i) (local.get $n)))
    (local.set $p (i32.add (global.get $SPRL) (i32.shl (local.get $i) (i32.const 4))))
    (local.set $depth (f64.load (local.get $p)))
    (local.set $e (call $ent (i32.load offset=8 (local.get $p))))
    (local.set $rx (f64.sub (f64.load offset=8 (local.get $e)) (global.get $px)))
    (local.set $ry (f64.sub (f64.load offset=16 (local.get $e)) (global.get $py)))
    (local.set $camx (f64.div (f64.div (f64.add (f64.mul (local.get $rx) (global.get $cpx)) (f64.mul (local.get $ry) (global.get $cpy))) (f64.const 0.4356)) (local.get $depth)))
    (local.set $sxc (f64.mul (f64.const 160) (f64.add (f64.const 1) (local.get $camx))))
    (local.set $sc (f64.load offset=112 (local.get $e)))
    (local.set $w (f64.div (f64.mul (local.get $sc) (global.get $FH)) (local.get $depth)))
    (local.set $h (f64.div (f64.mul (local.get $sc) (global.get $FV)) (local.get $depth)))
    (local.set $bot (f64.add (global.get $hz) (f64.div (f64.mul (f64.sub (global.get $eyez) (f64.load offset=24 (local.get $e))) (global.get $FV)) (local.get $depth))))
    (local.set $top (f64.sub (local.get $bot) (local.get $h)))
    (local.set $left (f64.sub (local.get $sxc) (f64.mul (local.get $w) (f64.const 0.5))))
    (local.set $x0 (call $clampi (i32.trunc_f64_s (f64.ceil (f64.sub (local.get $left) (f64.const 0.5)))) (i32.const 0) (i32.const 320)))
    (local.set $x1 (call $clampi (i32.trunc_f64_s (f64.ceil (f64.sub (f64.add (local.get $left) (local.get $w)) (f64.const 0.5)))) (i32.const 0) (i32.const 320)))
    (local.set $y0 (call $clampi (i32.trunc_f64_s (f64.ceil (f64.sub (local.get $top) (f64.const 0.5)))) (i32.const 0) (global.get $VIEWH)))
    (local.set $y1 (call $clampi (i32.trunc_f64_s (f64.ceil (f64.sub (local.get $bot) (f64.const 0.5)))) (i32.const 0) (global.get $VIEWH)))
    (local.set $src (i32.add (i32.const 0x050000) (i32.shl (i32.load offset=64 (local.get $e)) (i32.const 12))))
    (local.set $glow (i32.and (i32.load offset=72 (local.get $e)) (global.get $EF_GLOW)))
    (local.set $flash (i32.load offset=92 (local.get $e)))
    (local.set $l (if (result i32) (local.get $glow) (then (i32.const 0))
      (else (call $light_at (call $fl (f64.load offset=8 (local.get $e))) (call $fl (f64.load offset=16 (local.get $e))) (local.get $depth)))))
    (if (local.get $flash) (then (local.set $l (i32.const 0))))
    (local.set $vs (f64.div (f64.const 64) (local.get $h)))
    (local.set $x (local.get $x0))
    (block $cx (loop $lcx
      (br_if $cx (i32.ge_s (local.get $x) (local.get $x1)))
      (if (f64.lt (local.get $depth) (f64.load (i32.add (global.get $ZBUF) (i32.shl (local.get $x) (i32.const 3))))) (then
        (local.set $col (call $clampi (i32.trunc_f64_s (f64.div (f64.mul (f64.sub (f64.add (f64.convert_i32_s (local.get $x)) (f64.const 0.5)) (local.get $left)) (f64.const 64)) (local.get $w)))
           (i32.const 0) (i32.const 63)))
        (local.set $v (f64.mul (f64.sub (f64.add (f64.convert_i32_s (local.get $y0)) (f64.const 0.5)) (local.get $top)) (local.get $vs)))
        (local.set $dst (i32.add (global.get $FB) (i32.add (i32.mul (local.get $y0) (i32.const 320)) (local.get $x))))
        (local.set $y (local.get $y0))
        (block $cy (loop $lcy
          (br_if $cy (i32.ge_s (local.get $y) (local.get $y1)))
          (local.set $c (i32.load8_u (i32.add (local.get $src) (i32.add (i32.shl (local.get $col) (i32.const 6)) (call $clampi (i32.trunc_f64_s (local.get $v)) (i32.const 0) (i32.const 63))))))
          (if (local.get $c) (then
            (i32.store8 (local.get $dst) (if (result i32) (local.get $flash)
              (then (i32.load8_u (i32.add (i32.const 0x022800) (local.get $c))))
              (else (call $shade (local.get $c) (local.get $l)))))))
          (local.set $v (f64.add (local.get $v) (local.get $vs)))
          (local.set $dst (i32.add (local.get $dst) (i32.const 320)))
          (local.set $y (i32.add (local.get $y) (i32.const 1))) (br $lcy)))))
      (local.set $x (i32.add (local.get $x) (i32.const 1))) (br $lcx)))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $ld))))

;; ---- first-person weapon ----
(func $R_Weapon
  (local $slot i32) (local $bx f64) (local $by f64) (local $l i32) (local $s f64) (local $x i32) (local $y i32)
  (if (global.get $p_dead) (then (return)))
  (local.set $slot (call $weapon_sprite))
  (local.set $bx (f64.mul (f64.mul (call $cos (global.get $p_bob)) (global.get $p_bobamp)) (f64.const 30)))
  (local.set $by (f64.mul (f64.abs (f64.mul (call $sin (global.get $p_bob)) (global.get $p_bobamp))) (f64.const 22)))
  (local.set $l (call $clampi (i32.sub (call $light_at (call $fl (global.get $px)) (call $fl (global.get $py)) (f64.const 0)) (i32.const 4)) (i32.const 0) (i32.const 20)))
  (if (i32.and (i32.eq (global.get $p_wstate) (i32.const 1)) (i32.ne (local.get $slot) (i32.add (i32.const 70) (i32.mul (global.get $p_weapon) (i32.const 3)))))
    (then (if (global.get $p_weapon) (then (local.set $l (i32.const 0))))))
  (local.set $s (f64.const 2.0))
  (local.set $x (i32.trunc_f64_s (f64.add (f64.sub (f64.const 160) (f64.mul (f64.const 32) (local.get $s))) (local.get $bx))))
  (local.set $y (i32.add (i32.trunc_f64_s (f64.add (f64.sub (f64.convert_i32_s (global.get $VIEWH)) (f64.mul (f64.const 64) (local.get $s))) (f64.add (local.get $by) (f64.const 8))))
     (call $weapon_drop)))
  (call $draw_sprite_clip (local.get $slot) (local.get $x) (local.get $y) (local.get $s) (local.get $l) (global.get $VIEWH)))
;; like draw_sprite_2d but clipped at row ymax and with glow handling
(func $draw_sprite_clip (param $slot i32) (param $x i32) (param $y i32) (param $scale f64) (param $l i32) (param $ymax i32)
  (local $w i32) (local $i i32) (local $j i32) (local $src i32) (local $c i32) (local $sx i32) (local $sy i32) (local $py i32)
  (local.set $src (i32.add (i32.const 0x050000) (i32.shl (local.get $slot) (i32.const 12))))
  (local.set $w (i32.trunc_f64_s (f64.mul (f64.const 64) (local.get $scale))))
  (block $d (loop $li
    (br_if $d (i32.ge_s (local.get $i) (local.get $w)))
    (local.set $sx (i32.trunc_f64_s (f64.div (f64.convert_i32_s (local.get $i)) (local.get $scale))))
    (local.set $j (i32.const 0))
    (block $d2 (loop $lj
      (br_if $d2 (i32.ge_s (local.get $j) (local.get $w)))
      (local.set $py (i32.add (local.get $y) (local.get $j)))
      (br_if $d2 (i32.ge_s (local.get $py) (local.get $ymax)))
      (local.set $sy (i32.trunc_f64_s (f64.div (f64.convert_i32_s (local.get $j)) (local.get $scale))))
      (local.set $c (i32.load8_u (i32.add (local.get $src) (i32.add (i32.shl (local.get $sx) (i32.const 6)) (local.get $sy)))))
      (if (local.get $c) (then
        (call $pset (i32.add (local.get $x) (local.get $i)) (local.get $py) (call $shade (local.get $c) (local.get $l)))))
      (local.set $j (i32.add (local.get $j) (i32.const 1))) (br $lj)))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $li))))

;; ---- status panel (rows 168..199) ----
(data (i32.const 0xA300) "HEALTH\00ARMOR\00AMMO\00KEYS\00")
(func $R_Panel
  (local $c i32) (local $i i32) (local $a i32) (local $col i32) (local $x i32)
  ;; background: dark stone with a bright rim
  (call $fill_rect (i32.const 0) (i32.const 168) (i32.const 320) (i32.const 32) (call $C (i32.const 1) (i32.const 2)))
  (call $fill_rect (i32.const 0) (i32.const 168) (i32.const 320) (i32.const 1) (call $C (i32.const 3) (i32.const 9)))
  (call $fill_rect (i32.const 0) (i32.const 169) (i32.const 320) (i32.const 1) (call $C (i32.const 1) (i32.const 6)))
  (local.set $i (i32.const 0))
  (loop $sep
    (call $fill_rect (i32.add (i32.const 78) (i32.mul (local.get $i) (i32.const 80))) (i32.const 172) (i32.const 1) (i32.const 25) (call $C (i32.const 1) (i32.const 5)))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $sep (i32.lt_s (local.get $i) (i32.const 3))))
  ;; health
  (drop (call $draw_text_sh (i32.const 0xA300) (i32.const 6) (i32.const 173) (call $C (i32.const 14) (i32.const 10)) (i32.const 1)))
  (local.set $col (call $C (i32.const 5) (i32.const 13)))
  (if (i32.lt_s (global.get $p_health) (i32.const 50)) (then (local.set $col (call $C (i32.const 4) (i32.const 13)))))
  (if (i32.lt_s (global.get $p_health) (i32.const 25)) (then (local.set $col (call $C (i32.const 2) (i32.const 12)))))
  (call $draw_num_r (global.get $p_health) (i32.const 72) (i32.const 182) (local.get $col) (i32.const 2))
  ;; armor
  (drop (call $draw_text_sh (i32.const 0xA307) (i32.const 84) (i32.const 173) (call $C (i32.const 14) (i32.const 10)) (i32.const 1)))
  (call $draw_num_r (global.get $p_armor) (i32.const 152) (i32.const 182) (call $C (i32.const 7) (i32.const 13)) (i32.const 2))
  ;; ammo of the current weapon + weapon slots
  (drop (call $draw_text_sh (i32.const 0xA30D) (i32.const 164) (i32.const 173) (call $C (i32.const 14) (i32.const 10)) (i32.const 1)))
  (if (global.get $p_weapon)
    (then (call $draw_num_r (call $w_ammo (global.get $p_weapon)) (i32.const 232) (i32.const 182) (call $C (i32.const 4) (i32.const 14)) (i32.const 2)))
    (else (drop (call $draw_text_sh (i32.const 0xA330) (i32.const 196) (i32.const 186) (call $C (i32.const 14) (i32.const 8)) (i32.const 1)))))
  (local.set $i (i32.const 0))
  (loop $ws
    (local.set $col (call $C (i32.const 1) (i32.const 5)))
    (if (call $w_has (local.get $i)) (then (local.set $col (call $C (i32.const 14) (i32.const 9)))))
    (if (i32.eq (local.get $i) (global.get $p_weapon)) (then (local.set $col (call $C (i32.const 4) (i32.const 15)))))
    (call $draw_char (i32.add (i32.const 49) (local.get $i)) (i32.add (i32.const 196) (i32.mul (local.get $i) (i32.const 8))) (i32.const 173) (local.get $col) (i32.const 1))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $ws (i32.lt_s (local.get $i) (i32.const 4))))
  ;; keys
  (drop (call $draw_text_sh (i32.const 0xA312) (i32.const 246) (i32.const 173) (call $C (i32.const 14) (i32.const 10)) (i32.const 1)))
  (local.set $i (i32.const 0))
  (loop $ks
    (local.set $x (i32.add (i32.const 246) (i32.mul (local.get $i) (i32.const 22))))
    (call $fill_rect (local.get $x) (i32.const 183) (i32.const 18) (i32.const 13) (call $C (i32.const 1) (i32.const 1)))
    (if (i32.and (global.get $p_keys) (i32.shl (i32.const 1) (local.get $i))) (then
      (call $draw_sprite_2d (i32.add (i32.const 53) (local.get $i)) (i32.sub (local.get $x) (i32.const 2)) (i32.const 178) (f64.const 0.34) (i32.const 0))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $ks (i32.lt_s (local.get $i) (i32.const 3)))))
(data (i32.const 0xA330) "PICK\00")

;; ---- whole 3D view ----
(func $R_RenderView
  (local $bobz f64) (local $i i32) (local $p i32) (local $tab i32)
  (global.set $rtic (i32.add (global.get $rtic) (i32.const 1)))
  (if (i32.eqz (i32.and (global.get $rtic) (i32.const 3))) (then
    (global.set $flicker (select (i32.const 1) (i32.const 0) (i32.lt_u (call $vrand) (i32.const 60))))))
  (global.set $cdx (call $cos (global.get $pa))) (global.set $cdy (call $sin (global.get $pa)))
  (global.set $cpx (f64.mul (f64.neg (global.get $cdy)) (f64.const 0.66)))
  (global.set $cpy (f64.mul (global.get $cdx) (f64.const 0.66)))
  (local.set $bobz (f64.mul (f64.mul (call $sin (f64.mul (global.get $p_bob) (f64.const 2))) (global.get $p_bobamp)) (f64.const 0.04)))
  (global.set $eyez (f64.add (f64.const 0.5) (local.get $bobz)))
  (if (global.get $p_dead) (then
    (global.set $eyez (f64.max (f64.const 0.12) (f64.sub (f64.const 0.5) (f64.mul (f64.convert_i32_s (global.get $p_deadtimer)) (f64.const 0.02)))))))
  (global.set $hz (f64.const 84))
  (call $R_Planes)
  (call $R_Walls)
  (call $R_Sprites)
  (call $R_Weapon)
  ;; flashes
  (local.set $tab (i32.const 0))
  (if (global.get $p_bonusflash) (then (local.set $tab (i32.const 0x022900))))
  (if (global.get $p_dmgflash) (then (local.set $tab (i32.const 0x022800))))
  (if (global.get $p_dead) (then (local.set $tab (i32.const 0x022800))))
  (if (local.get $tab) (then
    (local.set $i (i32.const 0))
    (loop $t
      (if (i32.or (i32.or (i32.gt_s (global.get $p_dmgflash) (i32.const 12)) (global.get $p_dead))
                  (i32.and (i32.add (local.get $i) (i32.div_u (local.get $i) (i32.const 320))) (i32.const 1)))
        (then
          (local.set $p (i32.add (global.get $FB) (local.get $i)))
          (i32.store8 (local.get $p) (i32.load8_u (i32.add (local.get $tab) (i32.load8_u (local.get $p)))))))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br_if $t (i32.lt_s (local.get $i) (i32.const 53760))))))
  (call $R_Panel))

;; palette indices -> RGBA
(func $R_Finish (result i32)
  (local $n i32)
  (loop $c
    (i32.store (i32.add (i32.const 0x110000) (i32.shl (local.get $n) (i32.const 2)))
      (i32.load (i32.add (i32.const 0x020400) (i32.shl (i32.load8_u (i32.add (global.get $FB) (local.get $n))) (i32.const 2)))))
    (local.set $n (i32.add (local.get $n) (i32.const 1)))
    (br_if $c (i32.lt_u (local.get $n) (i32.const 64000))))
  (i32.const 0x110000))
