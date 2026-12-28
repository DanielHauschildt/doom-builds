;; Screen helpers, palette, font (spec 10 §0; spec 09 §1). Patch drawing, border and melt are in 20_render.wat

(global $pal_shown (mut i32) (i32.const 0))       ;; PLAYPAL entry in effect
(global $font_height (mut i32) (i32.const 7))


;; glue: address of a pixel of a screen
(func $scr (param $s i32) (result i32)
  (i32.add (i32.const @SCREENS) (i32.mul (local.get $s) (i32.const @SCREENSIZE))))
;; glue
(func $pw (param $p i32) (result i32) (i32.load16_s (local.get $p)))
;; glue
(func $ph (param $p i32) (result i32) (i32.load16_s offset=2 (local.get $p)))
;; glue
(func $plo (param $p i32) (result i32) (i32.load16_s offset=4 (local.get $p)))
;; glue
(func $pto (param $p i32) (result i32) (i32.load16_s offset=6 (local.get $p)))

;; glue: a graphic by name; missing is a fatal error (spec 10 §0.2)
(func $pname (param $name i32) (result i32)
  (call $W_CacheLumpName (local.get $name)))
;; glue: a graphic by name or 0 when the file lacks it
(func $ptry (param $name i32) (result i32)
  (local $l i32)
  (local.set $l (call $W_CheckNumForName (local.get $name)))
  (if (result i32) (i32.lt_s (local.get $l) (i32.const 0)) (then (i32.const 0)) (else (call $W_LumpPtr (local.get $l)))))

;; glue: build a lump name: prefix, then n with at least `width` digits (width 0: no number), then suffix
(func $mkname (param $prefix i32) (param $n i32) (param $width i32) (param $suffix i32) (result i32)
  (local $d i32) (local $k i32) (local $v i32) (local $digits i32)
  (local.set $d (i32.const @UI_NAMEBUF))
  (call $memset (local.get $d) (i32.const 0) (i32.const 16))
  (call $strcpy (local.get $d) (local.get $prefix))
  (local.set $d (i32.add (local.get $d) (call $strlen (local.get $d))))
  (if (local.get $width)
    (then
      (local.set $digits (i32.const 1))
      (local.set $v (local.get $n))
      (block $b (loop $l
        (local.set $v (i32.div_u (local.get $v) (i32.const 10)))
        (br_if $b (i32.eqz (local.get $v)))
        (local.set $digits (i32.add (local.get $digits) (i32.const 1)))
        (br $l)))
      (if (i32.lt_s (local.get $digits) (local.get $width)) (then (local.set $digits (local.get $width))))
      (local.set $k (local.get $digits))
      (local.set $v (local.get $n))
      (loop $l2
        (local.set $k (i32.sub (local.get $k) (i32.const 1)))
        (i32.store8 (i32.add (local.get $d) (local.get $k)) (i32.add (i32.const 48) (i32.rem_u (local.get $v) (i32.const 10))))
        (local.set $v (i32.div_u (local.get $v) (i32.const 10)))
        (br_if $l2 (i32.gt_s (local.get $k) (i32.const 0))))
      (local.set $d (i32.add (local.get $d) (local.get $digits)))))
  (if (local.get $suffix) (then (call $strcpy (local.get $d) (local.get $suffix))))
  (i32.const @UI_NAMEBUF))

;; glue: by name on screen 0
(func $V_DrawNamed (param $x i32) (param $y i32) (param $name i32)
  (call $V_DrawPatch (local.get $x) (local.get $y) (i32.const 0) (call $pname (local.get $name))))

;; glue: copy a rectangle between screens
(func $V_CopyRect (param $sx i32) (param $sy i32) (param $ss i32) (param $w i32) (param $h i32) (param $dx i32) (param $dy i32) (param $ds i32)
  (local $src i32) (local $dst i32)
  (if (i32.or (i32.le_s (local.get $w) (i32.const 0)) (i32.le_s (local.get $h) (i32.const 0))) (then (return)))
  (local.set $src (i32.add (call $scr (local.get $ss)) (i32.add (i32.mul (local.get $sy) (i32.const 320)) (local.get $sx))))
  (local.set $dst (i32.add (call $scr (local.get $ds)) (i32.add (i32.mul (local.get $dy) (i32.const 320)) (local.get $dx))))
  (loop $l
    (call $memcpy (local.get $dst) (local.get $src) (local.get $w))
    (local.set $src (i32.add (local.get $src) (i32.const 320)))
    (local.set $dst (i32.add (local.get $dst) (i32.const 320)))
    (local.set $h (i32.sub (local.get $h) (i32.const 1)))
    (br_if $l (i32.gt_s (local.get $h) (i32.const 0)))))

;; spec 10 §6.1, spec 09 §14.1: a flat in tiles of 64 from the top left corner, rows 0..rows-1
(func $V_TileFlat (param $s i32) (param $flat i32) (param $rows i32)
  (local $y i32) (local $x i32) (local $d i32)
  (local.set $d (call $scr (local.get $s)))
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $y) (local.get $rows)))
    (local.set $x (i32.const 0))
    (loop $l2
      (call $memcpy (local.get $d) (i32.add (local.get $flat) (i32.shl (i32.and (local.get $y) (i32.const 63)) (i32.const 6))) (i32.const 64))
      (local.set $d (i32.add (local.get $d) (i32.const 64)))
      (local.set $x (i32.add (local.get $x) (i32.const 1)))
      (br_if $l2 (i32.lt_s (local.get $x) (i32.const 5))))
    (local.set $y (i32.add (local.get $y) (i32.const 1)))
    (br $l))))

;; spec 09 §1.3: the palette in effect, through the gamma curve, lowest two bits cleared
(func $V_SetPalette (param $n i32)
  (local $i i32) (local $src i32) (local $g i32)
  (global.set $pal_shown (local.get $n))
  (local.set $src (i32.add (global.get $playpal) (i32.mul (local.get $n) (i32.const 768))))
  (local.set $g (i32.add (i32.const @T_GAMMA) (i32.shl (global.get $usegamma) (i32.const 8))))
  (loop $l
    (i32.store8 (i32.add (i32.const @UI_PALBUF) (local.get $i))
      (i32.and (i32.load8_u (i32.add (local.get $g) (i32.load8_u (i32.add (local.get $src) (local.get $i))))) (i32.const 0xFC)))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_u (local.get $i) (i32.const 768)))))
;; glue: the 768-byte RGB palette (gamma applied) to show screen 0 with
(func $V_PaletteRGB (result i32) (i32.const @UI_PALBUF))
(func $V_CurrentPalette (export "ui_palette") (result i32) (i32.const @UI_PALBUF))

;; ---------------------------------------------------------------- font (spec 10 §0.3)
;; spec 10 §0.3
(func $font_patch (param $c i32) (result i32)
  (i32.load (i32.add (i32.const @UI_FONT) (i32.shl (local.get $c) (i32.const 2)))))
;; spec 10 §0.3: index in the font of a character, or -1 (moves on by 4)
(func $font_index (param $c i32) (result i32)
  (local.set $c (i32.sub (call $toupper (local.get $c)) (i32.const 33)))
  (if (result i32) (i32.or (i32.lt_s (local.get $c) (i32.const 0)) (i32.ge_s (local.get $c) (i32.const 63)))
    (then (i32.const -1)) (else (local.get $c))))
;; spec 10 §0.3
(func $V_InitFont
  (local $i i32)
  (loop $l
    (i32.store (i32.add (i32.const @UI_FONT) (i32.shl (local.get $i) (i32.const 2)))
      (call $pname (call $mkname (i32.const @STR_UI_STCFN) (i32.add (local.get $i) (i32.const 33)) (i32.const 3) (i32.const 0))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 63))))
  (global.set $font_height (call $ph (call $font_patch (i32.const 0)))))
(; str UI_STCFN "STCFN" ;)

;; spec 10 §0.3: width of a text (up to a line break or the end)
(func $M_StringWidth (param $s i32) (result i32)
  (local $w i32) (local $c i32) (local $f i32)
  (block $b (loop $l
    (local.set $c (i32.load8_u (local.get $s)))
    (br_if $b (i32.eqz (local.get $c)))
    (local.set $f (call $font_index (local.get $c)))
    (local.set $w (i32.add (local.get $w)
      (if (result i32) (i32.lt_s (local.get $f) (i32.const 0)) (then (i32.const 4)) (else (call $pw (call $font_patch (local.get $f)))))))
    (local.set $s (i32.add (local.get $s) (i32.const 1)))
    (br $l)))
  (local.get $w))

;; spec 10 §4.1: menu text; a line break goes back to x and 12 down; a character beyond 320 ends it
(func $M_WriteText (param $x i32) (param $y i32) (param $s i32) (param $lh i32)
  (local $cx i32) (local $cy i32) (local $c i32) (local $f i32) (local $w i32)
  (local.set $cx (local.get $x)) (local.set $cy (local.get $y))
  (block $b (loop $l
    (local.set $c (i32.load8_u (local.get $s)))
    (br_if $b (i32.eqz (local.get $c)))
    (local.set $s (i32.add (local.get $s) (i32.const 1)))
    (if (i32.eq (local.get $c) (i32.const 10))
      (then (local.set $cx (local.get $x)) (local.set $cy (i32.add (local.get $cy) (local.get $lh))) (br $l)))
    (local.set $f (call $font_index (local.get $c)))
    (if (i32.lt_s (local.get $f) (i32.const 0)) (then (local.set $cx (i32.add (local.get $cx) (i32.const 4))) (br $l)))
    (local.set $w (call $pw (call $font_patch (local.get $f))))
    (br_if $b (i32.gt_s (i32.add (local.get $cx) (local.get $w)) (i32.const 320)))
    (call $V_DrawPatch (local.get $cx) (local.get $cy) (i32.const 0) (call $font_patch (local.get $f)))
    (local.set $cx (i32.add (local.get $cx) (local.get $w)))
    (br $l))))

