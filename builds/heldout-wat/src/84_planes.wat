;; ===================================================================
;; Visplanes, sky (r_plane, r_sky)
;; ===================================================================
(global $lastvisplane (mut i32) (i32.const 0)) ;; address of next free plane
(global $basexscale (mut i32) (i32.const 0)) (global $baseyscale (mut i32) (i32.const 0))
(global $planeheight (mut i32) (i32.const 0)) (global $planezlight (mut i32) (i32.const 0)) (global $ds_source (mut i32) (i32.const 0))

(func $R_ClearPlanes (local $i i32) (local $a i32)
  (loop $l
    (i32.store16 offset=@floorclip (local.get $i) (global.get $viewheight)) (i32.store16 offset=@ceilingclip (local.get $i) (i32.const -1))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 2))) (i32.shl (global.get $viewwidth) (i32.const 1)))))
  (global.set $lastvisplane (i32.const @visplanes)) (global.set $lastopening (i32.const @openings))
  (memory.fill (i32.const @cachedheight) (i32.const 0) (i32.const 800))
  (local.set $a (i32.shr_u (i32.sub (global.get $viewangle) (i32.const @ANG90)) (i32.const 19)))
  (global.set $basexscale (call $FixedDiv (call $cos (local.get $a)) (global.get $centerxfrac)))
  (global.set $baseyscale (i32.sub (i32.const 0) (call $FixedDiv (call $sin (local.get $a)) (global.get $centerxfrac)))))

(func $newplane (param $h i32) (param $pic i32) (param $light i32) (param $x1 i32) (param $x2 i32) (result i32) (local $p i32)
  (local.set $p (global.get $lastvisplane))
  (if (i32.ge_u (local.get $p) (i32.add (i32.const @visplanes) (i32.mul (i32.const @MAXPLANES) (i32.const @vp.SIZE)))) (then (call $I_Error (i64.const @'VISPLANE') (i32.const @MAXPLANES))))
  (global.set $lastvisplane (i32.add (local.get $p) (i32.const @vp.SIZE)))
  (i32.store offset=@vp.height (local.get $p) (local.get $h)) (i32.store offset=@vp.picnum (local.get $p) (local.get $pic)) (i32.store offset=@vp.light (local.get $p) (local.get $light))
  (i32.store offset=@vp.minx (local.get $p) (local.get $x1)) (i32.store offset=@vp.maxx (local.get $p) (local.get $x2))
  (memory.fill (i32.add (local.get $p) (i32.const @vp.top)) (i32.const 255) (i32.const 320))
  (local.get $p))

(func $R_FindPlane (param $h i32) (param $pic i32) (param $light i32) (result i32) (local $p i32)
  (if (i32.eq (local.get $pic) (global.get $skyflatnum)) (then (local.set $h (i32.const 0)) (local.set $light (i32.const 0))))
  (local.set $p (i32.const @visplanes))
  (block $e (loop $l
    (br_if $e (i32.eq (local.get $p) (global.get $lastvisplane)))
    (if (i32.and (i32.eq (local.get $h) (i32.load offset=@vp.height (local.get $p)))
        (i32.and (i32.eq (local.get $pic) (i32.load offset=@vp.picnum (local.get $p))) (i32.eq (local.get $light) (i32.load offset=@vp.light (local.get $p))))) (then (return (local.get $p))))
    (local.set $p (i32.add (local.get $p) (i32.const @vp.SIZE))) (br $l)))
  (if (i32.ge_u (local.get $p) (i32.add (i32.const @visplanes) (i32.mul (i32.const 128) (i32.const @vp.SIZE)))) (then (call $I_Error (i64.const @'VISPLANE') (i32.const 128))))
  (call $newplane (local.get $h) (local.get $pic) (local.get $light) (i32.const 320) (i32.const -1)))

(func $R_CheckPlane (param $p i32) (param $start i32) (param $stop i32) (result i32) (local $il i32) (local $ul i32) (local $ih i32) (local $uh i32)
  (local.set $il (call $max (local.get $start) (i32.load offset=@vp.minx (local.get $p)))) (local.set $ul (call $min (local.get $start) (i32.load offset=@vp.minx (local.get $p))))
  (local.set $ih (call $min (local.get $stop) (i32.load offset=@vp.maxx (local.get $p)))) (local.set $uh (call $max (local.get $stop) (i32.load offset=@vp.maxx (local.get $p))))
  (block $used
    (block $e (loop $l
      (br_if $e (i32.gt_s (local.get $il) (local.get $ih)))
      (br_if $used (i32.ne (i32.load8_u offset=@vp.top (i32.add (local.get $p) (local.get $il))) (i32.const 255)))
      (local.set $il (i32.add (local.get $il) (i32.const 1))) (br $l)))
    (i32.store offset=@vp.minx (local.get $p) (local.get $ul)) (i32.store offset=@vp.maxx (local.get $p) (local.get $uh))
    (return (local.get $p)))
  (call $newplane (i32.load offset=@vp.height (local.get $p)) (i32.load offset=@vp.picnum (local.get $p)) (i32.load offset=@vp.light (local.get $p)) (local.get $start) (local.get $stop)))

(func $R_MapPlane (param $y i32) (param $x1 i32) (param $x2 i32) (local $o i32) (local $dist i32) (local $xs i32) (local $ys i32) (local $len i32) (local $a i32)
  (local.set $o (i32.shl (local.get $y) (i32.const 2)))
  (if (i32.ne (global.get $planeheight) (i32.load offset=@cachedheight (local.get $o))) (then
    (i32.store offset=@cachedheight (local.get $o) (global.get $planeheight))
    (i32.store offset=@cacheddistance (local.get $o) (local.tee $dist (call $FixedMul (global.get $planeheight) (i32.load offset=@yslope (local.get $o)))))
    (i32.store offset=@cachedxstep (local.get $o) (local.tee $xs (call $FixedMul (local.get $dist) (global.get $basexscale))))
    (i32.store offset=@cachedystep (local.get $o) (local.tee $ys (call $FixedMul (local.get $dist) (global.get $baseyscale)))))
  (else
    (local.set $dist (i32.load offset=@cacheddistance (local.get $o))) (local.set $xs (i32.load offset=@cachedxstep (local.get $o))) (local.set $ys (i32.load offset=@cachedystep (local.get $o)))))
  (local.set $len (call $FixedMul (local.get $dist) (i32.load offset=@distscale (i32.shl (local.get $x1) (i32.const 2)))))
  (local.set $a (i32.shr_u (i32.add (global.get $viewangle) (i32.load offset=@xtoviewangle (i32.shl (local.get $x1) (i32.const 2)))) (i32.const 19)))
  (local.set $dist (i32.shr_u (local.get $dist) (i32.const 20)))
  (if (i32.ge_u (local.get $dist) (i32.const 128)) (then (local.set $dist (i32.const 127))))
  (call $R_DrawSpan (local.get $y) (local.get $x1) (local.get $x2) (global.get $ds_source)
    (if (result i32) (global.get $fixedcolormap) (then (global.get $fixedcolormap)) (else (i32.load (i32.add (global.get $planezlight) (i32.shl (local.get $dist) (i32.const 2))))))
    (i32.add (global.get $viewx) (call $FixedMul (call $cos (local.get $a)) (local.get $len)))
    (i32.sub (i32.sub (i32.const 0) (global.get $viewy)) (call $FixedMul (call $sin (local.get $a)) (local.get $len)))
    (local.get $xs) (local.get $ys)))

(func $spanend (param $y i32) (param $x i32)
  (call $R_MapPlane (local.get $y) (i32.load offset=@spanstart (i32.shl (local.get $y) (i32.const 2))) (i32.sub (local.get $x) (i32.const 1))))
(func $R_MakeSpans (param $x i32) (param $t1 i32) (param $b1 i32) (param $t2 i32) (param $b2 i32)
  (block $e (loop $l (br_if $e (i32.eqz (i32.and (i32.lt_s (local.get $t1) (local.get $t2)) (i32.le_s (local.get $t1) (local.get $b1)))))
    (call $spanend (local.get $t1) (local.get $x)) (local.set $t1 (i32.add (local.get $t1) (i32.const 1))) (br $l)))
  (block $e (loop $l (br_if $e (i32.eqz (i32.and (i32.gt_s (local.get $b1) (local.get $b2)) (i32.ge_s (local.get $b1) (local.get $t1)))))
    (call $spanend (local.get $b1) (local.get $x)) (local.set $b1 (i32.sub (local.get $b1) (i32.const 1))) (br $l)))
  (block $e (loop $l (br_if $e (i32.eqz (i32.and (i32.lt_s (local.get $t2) (local.get $t1)) (i32.le_s (local.get $t2) (local.get $b2)))))
    (i32.store offset=@spanstart (i32.shl (local.get $t2) (i32.const 2)) (local.get $x)) (local.set $t2 (i32.add (local.get $t2) (i32.const 1))) (br $l)))
  (block $e (loop $l (br_if $e (i32.eqz (i32.and (i32.gt_s (local.get $b2) (local.get $b1)) (i32.ge_s (local.get $b2) (local.get $t2)))))
    (i32.store offset=@spanstart (i32.shl (local.get $b2) (i32.const 2)) (local.get $x)) (local.set $b2 (i32.sub (local.get $b2) (i32.const 1))) (br $l))))

(func $R_DrawPlanes (local $p i32) (local $x i32) (local $q i32) (local $max i32)
  (if (i32.gt_u (global.get $lastvisplane) (i32.add (i32.const @visplanes) (i32.mul (i32.const 128) (i32.const @vp.SIZE))))
    (then (call $I_Error (i64.const @'VISPLANE') (i32.div_u (i32.sub (global.get $lastvisplane) (i32.const @visplanes)) (i32.const @vp.SIZE)))))
  (if (i32.gt_u (global.get $lastopening) (i32.add (i32.const @openings) (i32.const 40960)))
    (then (call $I_Error (i64.const @'OPENINGS') (i32.shr_u (i32.sub (global.get $lastopening) (i32.const @openings)) (i32.const 1)))))
  (local.set $p (i32.const @visplanes))
  (block $done (loop $lp
    (br_if $done (i32.eq (local.get $p) (global.get $lastvisplane)))
    (local.set $x (i32.load offset=@vp.minx (local.get $p))) (local.set $max (i32.load offset=@vp.maxx (local.get $p)))
    (if (i32.le_s (local.get $x) (local.get $max)) (then
      (if (i32.eq (i32.load offset=@vp.picnum (local.get $p)) (global.get $skyflatnum)) (then
        (global.set $dc_iscale (i32.shr_s (global.get $pspriteiscale) (global.get $detailshift)))
        (global.set $dc_colormap (global.get $colormaps)) (global.set $dc_texturemid (i32.const 6553600))
        (loop $l
          (global.set $dc_yl (i32.load8_u offset=@vp.top (i32.add (local.get $p) (local.get $x)))) (global.set $dc_yh (i32.load8_u offset=@vp.bottom (i32.add (local.get $p) (local.get $x))))
          (if (i32.le_s (global.get $dc_yl) (global.get $dc_yh)) (then
            (global.set $dc_x (local.get $x))
            (global.set $dc_source (call $R_GetColumn (global.get $skytexture) (i32.shr_u (i32.add (global.get $viewangle) (i32.load offset=@xtoviewangle (i32.shl (local.get $x) (i32.const 2)))) (i32.const 22))))
            (call $R_DrawColumn)))
          (br_if $l (i32.le_s (local.tee $x (i32.add (local.get $x) (i32.const 1))) (local.get $max)))))
      (else
        (global.set $ds_source (call $W_Lump (i32.add (global.get $firstflat) (i32.load (i32.add (global.get $flattranslation) (i32.shl (i32.load offset=@vp.picnum (local.get $p)) (i32.const 2)))))))
        (global.set $planeheight (call $abs (i32.sub (i32.load offset=@vp.height (local.get $p)) (global.get $viewz))))
        (global.set $planezlight (i32.add (i32.const @zlight) (i32.shl (call $max (i32.const 0) (call $min (i32.const 15)
          (i32.add (i32.shr_s (i32.load offset=@vp.light (local.get $p)) (i32.const 4)) (global.get $extralight)))) (i32.const 9))))
        (i32.store8 offset=@vp.top (i32.add (i32.add (local.get $p) (local.get $max)) (i32.const 1)) (i32.const 255))
        (i32.store8 offset=@vp.top (i32.sub (i32.add (local.get $p) (local.get $x)) (i32.const 1)) (i32.const 255))
        (loop $l
          (local.set $q (i32.sub (i32.add (local.get $p) (local.get $x)) (i32.const 1)))
          (call $R_MakeSpans (local.get $x) (i32.load8_u offset=@vp.top (local.get $q)) (i32.load8_u offset=@vp.bottom (local.get $q))
            (i32.load8_u offset=@vp.top (i32.add (local.get $q) (i32.const 1))) (i32.load8_u offset=@vp.bottom (i32.add (local.get $q) (i32.const 1))))
          (br_if $l (i32.le_s (local.tee $x (i32.add (local.get $x) (i32.const 1))) (i32.add (local.get $max) (i32.const 1)))))))))
    (local.set $p (i32.add (local.get $p) (i32.const @vp.SIZE))) (br $lp))))
