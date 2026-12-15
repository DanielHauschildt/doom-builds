;; ===================================================================
;; HUD text (hu_stuff, hu_lib) and text helpers
;; ===================================================================
(global $message_on (mut i32) (i32.const 0)) (global $message_counter (mut i32) (i32.const 0)) (global $showmessages (mut i32) (i32.const 1))
(global $message_force (mut i32) (i32.const 0)) (global $message_locked (mut i32) (i32.const 0))

;; font patch for a character, 0 if it only advances the pen
(func $glyph (param $c i32) (result i32)
  (if (i32.lt_u (i32.sub (local.get $c) (i32.const 97)) (i32.const 26)) (then (local.set $c (i32.sub (local.get $c) (i32.const 32)))))
  (if (i32.gt_u (i32.sub (local.get $c) (i32.const 33)) (i32.const 62)) (then (return (i32.const 0))))
  (call $pic (i32.add (local.get $c) (i32.const 47))))
(func $fontheight (result i32) (call $ph (call $pic (i32.const @P_FONT))))

(func $HU_Init)
(func $HU_Start (global.set $message_on (i32.const 0)) (global.set $message_force (i32.const 0)) (global.set $message_locked (i32.const 0)) (i32.store8 (i32.const @hudmsg) (i32.const 0)))

(func $HU_Ticker (local $p i32)
  (if (global.get $message_counter) (then
    (global.set $message_counter (i32.sub (global.get $message_counter) (i32.const 1)))
    (if (i32.eqz (global.get $message_counter)) (then (global.set $message_on (i32.const 0)) (global.set $message_locked (i32.const 0))))))
  (local.set $p (call $cplayer))
  (if (i32.or (global.get $showmessages) (global.get $message_force)) (then
    (if (i32.and (i32.ne (i32.load offset=@pl.message (local.get $p)) (i32.const 0)) (i32.or (i32.eqz (global.get $message_locked)) (global.get $message_force))) (then
      (memory.copy (i32.const @hudmsg) (i32.load offset=@pl.message (local.get $p)) (i32.const 80))
      (i32.store8 (i32.add (i32.const @hudmsg) (i32.const 80)) (i32.const 0))
      (i32.store offset=@pl.message (local.get $p) (i32.const 0))
      (global.set $message_on (i32.const 1)) (global.set $message_counter (i32.const 140))
      (global.set $message_locked (global.get $message_force)) (global.set $message_force (i32.const 0)))))))

(func $hudline (param $x i32) (param $y i32) (param $s i32) (local $c i32) (local $g i32)
  (block $e (loop $l
    (local.set $c (i32.load8_u (local.get $s))) (br_if $e (i32.eqz (local.get $c)))
    (local.set $s (i32.add (local.get $s) (i32.const 1)))
    (local.set $g (call $glyph (local.get $c)))
    (if (local.get $g) (then
      (br_if $e (i32.gt_s (i32.add (local.get $x) (call $pw (local.get $g))) (i32.const 320)))
      (call $stpatch (local.get $x) (local.get $y) (local.get $g)) (local.set $x (i32.add (local.get $x) (call $pw (local.get $g)))))
    (else (local.set $x (i32.add (local.get $x) (i32.const 4))) (br_if $e (i32.ge_s (local.get $x) (i32.const 320)))))
    (br $l))))

(func $HU_Erase (local $y i32) (local $o i32)
  (if (i32.or (global.get $automapactive) (i32.eqz (global.get $viewwindowx))) (then (return)))
  (loop $l
    (local.set $o (i32.mul (local.get $y) (i32.const 320)))
    (if (i32.or (i32.lt_s (local.get $y) (global.get $viewwindowy)) (i32.ge_s (local.get $y) (i32.add (global.get $viewwindowy) (global.get $viewheight))))
      (then (call $R_VideoErase (local.get $o) (i32.const 320)))
      (else (call $R_VideoErase (local.get $o) (global.get $viewwindowx))
        (call $R_VideoErase (i32.add (local.get $o) (i32.add (global.get $viewwindowx) (global.get $scaledviewwidth))) (global.get $viewwindowx))))
    (br_if $l (i32.le_s (local.tee $y (i32.add (local.get $y) (i32.const 1))) (call $fontheight)))))

(func $HU_Drawer
  (if (global.get $message_on) (then (call $hudline (i32.const 0) (i32.const 0) (i32.const @hudmsg))))
  (if (global.get $automapactive) (then
    (call $hudline (i32.const 0) (i32.sub (i32.const 167) (call $fontheight))
      (call $str (if (result i32) (i32.eq (global.get $gamemode) (i32.const @commercial)) (then (i32.add (i32.const @STR_HUSTR_1) (i32.sub (call $min (global.get $gamemap) (i32.const 32)) (i32.const 1))))
        (else (i32.add (i32.const @STR_HUSTR_E1M1) (i32.add (i32.mul (i32.sub (global.get $gameepisode) (i32.const 1)) (i32.const 9)) (i32.sub (global.get $gamemap) (i32.const 1)))))))))))

;; ------------------------------------------------ menu-style text
(func $M_StringWidth (param $s i32) (param $line i32) (result i32) (local $w i32) (local $c i32) (local $g i32) ;; line: stop at newline
  (block $e (loop $l
    (local.set $c (i32.load8_u (local.get $s))) (br_if $e (i32.eqz (local.get $c)))
    (br_if $e (i32.and (local.get $line) (i32.eq (local.get $c) (i32.const 10))))
    (local.set $g (call $glyph (local.get $c)))
    (local.set $w (i32.add (local.get $w) (if (result i32) (local.get $g) (then (call $pw (local.get $g))) (else (i32.const 4)))))
    (local.set $s (i32.add (local.get $s) (i32.const 1))) (br $l)))
  (local.get $w))
;; draws at most n characters; newline returns the pen to x and moves down lh
(func $writetext (param $x i32) (param $y i32) (param $s i32) (param $n i32) (param $lh i32) (local $cx i32) (local $c i32) (local $g i32)
  (local.set $cx (local.get $x))
  (block $e (loop $l
    (br_if $e (i32.le_s (local.get $n) (i32.const 0))) (local.set $n (i32.sub (local.get $n) (i32.const 1)))
    (local.set $c (i32.load8_u (local.get $s))) (br_if $e (i32.eqz (local.get $c)))
    (local.set $s (i32.add (local.get $s) (i32.const 1)))
    (if (i32.eq (local.get $c) (i32.const 10)) (then
      (if (i32.eqz (local.get $lh)) (then (return))) (local.set $cx (local.get $x)) (local.set $y (i32.add (local.get $y) (local.get $lh))) (br $l)))
    (local.set $g (call $glyph (local.get $c)))
    (if (i32.eqz (local.get $g)) (then (local.set $cx (i32.add (local.get $cx) (i32.const 4))) (br $l)))
    (br_if $e (i32.gt_s (i32.add (local.get $cx) (call $pw (local.get $g))) (i32.const 320)))
    (call $stpatch (local.get $cx) (local.get $y) (local.get $g)) (local.set $cx (i32.add (local.get $cx) (call $pw (local.get $g))))
    (br $l))))
