;; ---- render: column and span drawers (chapter 09 §5.5, §6.2, §8.3, §12) ----
  (global $r_dc_x (mut i32) (i32.const 0))
  (global $r_dc_yl (mut i32) (i32.const 0))
  (global $r_dc_yh (mut i32) (i32.const 0))
  (global $r_dc_iscale (mut i32) (i32.const 0))
  (global $r_dc_texturemid (mut i32) (i32.const 0))
  (global $r_dc_source (mut i32) (i32.const 0))
  (global $r_dc_colormap (mut i32) (i32.const 0))
  (global $r_dc_translation (mut i32) (i32.const 0))
  (global $r_colmode (mut i32) (i32.const 0))   ;; 0 normal, 1 shadow, 2 player colors
  (global $r_fuzzpos (mut i32) (i32.const 0))
  (global $r_ds_xfrac (mut i32) (i32.const 0))
  (global $r_ds_yfrac (mut i32) (i32.const 0))
  (global $r_ds_xstep (mut i32) (i32.const 0))
  (global $r_ds_ystep (mut i32) (i32.const 0))
  (global $r_ds_colormap (mut i32) (i32.const 0))
  (global $r_ds_source (mut i32) (i32.const 0))

  ;; fuzz pattern: +320 = row below, -320 = row above (chapter 09 §12.1)
  (data (i32.const 0x110600) "\40\01\00\00\c0\fe\ff\ff\40\01\00\00\c0\fe\ff\ff\40\01\00\00\40\01\00\00\c0\fe\ff\ff\40\01\00\00\40\01\00\00\c0\fe\ff\ff"
    "\40\01\00\00\40\01\00\00\40\01\00\00\c0\fe\ff\ff\40\01\00\00\40\01\00\00\40\01\00\00\c0\fe\ff\ff\c0\fe\ff\ff\c0\fe\ff\ff"
    "\c0\fe\ff\ff\40\01\00\00\c0\fe\ff\ff\c0\fe\ff\ff\40\01\00\00\40\01\00\00\40\01\00\00\40\01\00\00\c0\fe\ff\ff\40\01\00\00"
    "\c0\fe\ff\ff\40\01\00\00\40\01\00\00\c0\fe\ff\ff\c0\fe\ff\ff\40\01\00\00\40\01\00\00\c0\fe\ff\ff\c0\fe\ff\ff\c0\fe\ff\ff"
    "\c0\fe\ff\ff\40\01\00\00\40\01\00\00\40\01\00\00\40\01\00\00\c0\fe\ff\ff\40\01\00\00\40\01\00\00\c0\fe\ff\ff\40\01\00\00")
  (data (i32.const 0x3F0680) "R_DrawColumn: out of the screen\00")

  (func $r_colcheck (result i32)
    ;; returns the first destination byte, or 0 if nothing to draw
    (if (i32.lt_s (global.get $r_dc_yh) (global.get $r_dc_yl)) (then (return (i32.const 0))))
    (if (i32.or (i32.lt_s (global.get $r_dc_yl) (i32.const 0)) (i32.ge_s (global.get $r_dc_yh) (i32.const 200)))
      (then (call $I_Error (i32.const 0x3F0680))))
    (i32.add (i32.add (i32.const 0x400000) (i32.mul (i32.add (global.get $r_dc_yl) (global.get $viewwindowy)) (i32.const 320)))
      (i32.add (global.get $viewwindowx) (i32.shl (global.get $r_dc_x) (global.get $r_detailshift)))))

  (func $r_DrawColumn
    (local $dest i32) (local $count i32) (local $frac i32) (local $step i32) (local $src i32) (local $cm i32) (local $c i32)
    (local.set $dest (call $r_colcheck))
    (if (i32.eqz (local.get $dest)) (then (return)))
    (local.set $count (i32.sub (global.get $r_dc_yh) (global.get $r_dc_yl)))
    (local.set $step (global.get $r_dc_iscale))
    (local.set $frac (i32.add (global.get $r_dc_texturemid)
      (i32.mul (i32.sub (global.get $r_dc_yl) (global.get $r_centery)) (local.get $step))))
    (local.set $src (global.get $r_dc_source))
    (local.set $cm (global.get $r_dc_colormap))
    (if (global.get $r_detailshift)
      (then
        (loop $l
          (local.set $c (i32.load8_u (i32.add (local.get $cm)
            (i32.load8_u (i32.add (local.get $src) (i32.and (i32.shr_s (local.get $frac) (i32.const 16)) (i32.const 127)))))))
          (i32.store16 (local.get $dest) (i32.mul (local.get $c) (i32.const 0x101)))
          (local.set $dest (i32.add (local.get $dest) (i32.const 320)))
          (local.set $frac (i32.add (local.get $frac) (local.get $step)))
          (local.set $count (i32.sub (local.get $count) (i32.const 1)))
          (br_if $l (i32.ge_s (local.get $count) (i32.const 0)))))
      (else
        (loop $l
          (i32.store8 (local.get $dest) (i32.load8_u (i32.add (local.get $cm)
            (i32.load8_u (i32.add (local.get $src) (i32.and (i32.shr_s (local.get $frac) (i32.const 16)) (i32.const 127)))))))
          (local.set $dest (i32.add (local.get $dest) (i32.const 320)))
          (local.set $frac (i32.add (local.get $frac) (local.get $step)))
          (local.set $count (i32.sub (local.get $count) (i32.const 1)))
          (br_if $l (i32.ge_s (local.get $count) (i32.const 0)))))))

  ;; player colors: no remainder by 128
  (func $r_DrawTranslatedColumn
    (local $dest i32) (local $count i32) (local $frac i32) (local $step i32) (local $c i32)
    (local.set $dest (call $r_colcheck))
    (if (i32.eqz (local.get $dest)) (then (return)))
    (local.set $count (i32.sub (global.get $r_dc_yh) (global.get $r_dc_yl)))
    (local.set $step (global.get $r_dc_iscale))
    (local.set $frac (i32.add (global.get $r_dc_texturemid)
      (i32.mul (i32.sub (global.get $r_dc_yl) (global.get $r_centery)) (local.get $step))))
    (loop $l
      (local.set $c (i32.load8_u (i32.add (global.get $r_dc_colormap)
        (i32.load8_u (i32.add (global.get $r_dc_translation)
          (i32.load8_u (i32.add (global.get $r_dc_source) (i32.shr_s (local.get $frac) (i32.const 16)))))))))
      (if (global.get $r_detailshift)
        (then (i32.store16 (local.get $dest) (i32.mul (local.get $c) (i32.const 0x101))))
        (else (i32.store8 (local.get $dest) (local.get $c))))
      (local.set $dest (i32.add (local.get $dest) (i32.const 320)))
      (local.set $frac (i32.add (local.get $frac) (local.get $step)))
      (local.set $count (i32.sub (local.get $count) (i32.const 1)))
      (br_if $l (i32.ge_s (local.get $count) (i32.const 0)))))

  ;; shadow: blur with light table 6, continuing 50-step pattern
  (func $r_DrawFuzzColumn
    (local $dest i32) (local $count i32) (local $cm i32) (local $off i32) (local $pos i32)
    (if (i32.eqz (global.get $r_dc_yl)) (then (global.set $r_dc_yl (i32.const 1))))
    (if (i32.eq (global.get $r_dc_yh) (i32.sub (global.get $viewheight) (i32.const 1)))
      (then (global.set $r_dc_yh (i32.sub (global.get $viewheight) (i32.const 2)))))
    (local.set $dest (call $r_colcheck))
    (if (i32.eqz (local.get $dest)) (then (return)))
    (local.set $count (i32.sub (global.get $r_dc_yh) (global.get $r_dc_yl)))
    (local.set $cm (i32.add (global.get $r_colormaps) (i32.const 0x600)))
    (local.set $pos (global.get $r_fuzzpos))
    (loop $l
      (local.set $off (i32.load offset=0x110600 (i32.shl (local.get $pos) (i32.const 2))))
      (i32.store8 (local.get $dest) (i32.load8_u (i32.add (local.get $cm) (i32.load8_u (i32.add (local.get $dest) (local.get $off))))))
      (if (global.get $r_detailshift)
        (then (i32.store8 offset=1 (local.get $dest)
          (i32.load8_u (i32.add (local.get $cm) (i32.load8_u offset=1 (i32.add (local.get $dest) (local.get $off))))))))
      (local.set $pos (i32.add (local.get $pos) (i32.const 1)))
      (if (i32.eq (local.get $pos) (i32.const 50)) (then (local.set $pos (i32.const 0))))
      (local.set $dest (i32.add (local.get $dest) (i32.const 320)))
      (local.set $count (i32.sub (local.get $count) (i32.const 1)))
      (br_if $l (i32.ge_s (local.get $count) (i32.const 0))))
    (global.set $r_fuzzpos (local.get $pos)))

  (func $r_colfunc
    (if (i32.eqz (global.get $r_colmode)) (then (call $r_DrawColumn) (return)))
    (if (i32.eq (global.get $r_colmode) (i32.const 1)) (then (call $r_DrawFuzzColumn) (return)))
    (call $r_DrawTranslatedColumn))

  ;; one row of a flat, columns x1..x2 (packed 6.10 position, chapter 09 §6.2)
  (func $r_DrawSpan (param $y i32) (param $x1 i32) (param $x2 i32)
    (local $pos i32) (local $step i32) (local $dest i32) (local $count i32) (local $src i32) (local $cm i32) (local $c i32)
    (local.set $pos (i32.or
      (i32.and (i32.shl (global.get $r_ds_xfrac) (i32.const 10)) (i32.const 0xffff0000))
      (i32.and (i32.shr_s (global.get $r_ds_yfrac) (i32.const 6)) (i32.const 0xffff))))
    (local.set $step (i32.or
      (i32.and (i32.shl (global.get $r_ds_xstep) (i32.const 10)) (i32.const 0xffff0000))
      (i32.and (i32.shr_s (global.get $r_ds_ystep) (i32.const 6)) (i32.const 0xffff))))
    (local.set $src (global.get $r_ds_source))
    (local.set $cm (global.get $r_ds_colormap))
    (local.set $count (i32.sub (local.get $x2) (local.get $x1)))
    (local.set $dest (i32.add (i32.add (i32.const 0x400000) (i32.mul (i32.add (local.get $y) (global.get $viewwindowy)) (i32.const 320)))
      (i32.add (global.get $viewwindowx) (i32.shl (local.get $x1) (global.get $r_detailshift)))))
    (if (global.get $r_detailshift)
      (then
        (loop $l
          (local.set $c (i32.load8_u (i32.add (local.get $cm) (i32.load8_u (i32.add (local.get $src)
            (i32.or (i32.shr_u (local.get $pos) (i32.const 26)) (i32.and (i32.shr_u (local.get $pos) (i32.const 4)) (i32.const 0xfc0))))))))
          (i32.store16 (local.get $dest) (i32.mul (local.get $c) (i32.const 0x101)))
          (local.set $dest (i32.add (local.get $dest) (i32.const 2)))
          (local.set $pos (i32.add (local.get $pos) (local.get $step)))
          (local.set $count (i32.sub (local.get $count) (i32.const 1)))
          (br_if $l (i32.ge_s (local.get $count) (i32.const 0)))))
      (else
        (loop $l
          (i32.store8 (local.get $dest) (i32.load8_u (i32.add (local.get $cm) (i32.load8_u (i32.add (local.get $src)
            (i32.or (i32.shr_u (local.get $pos) (i32.const 26)) (i32.and (i32.shr_u (local.get $pos) (i32.const 4)) (i32.const 0xfc0))))))))
          (local.set $dest (i32.add (local.get $dest) (i32.const 1)))
          (local.set $pos (i32.add (local.get $pos) (local.get $step)))
          (local.set $count (i32.sub (local.get $count) (i32.const 1)))
          (br_if $l (i32.ge_s (local.get $count) (i32.const 0)))))))
