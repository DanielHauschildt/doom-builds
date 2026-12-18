;; ===== 02_draw: 5x7 font (hand-made), 2D drawing into the 320x200 frame =====
(global $FB i32 (i32.const 0x100000))
;; font: chars 32..95, 7 rows each, 5 bits per row (bit 4 = left column)
(data (i32.const 0x1000)
  "\00\00\00\00\00\00\00" "\04\04\04\04\04\00\04" "\0a\0a\00\00\00\00\00" "\0a\0a\1f\0a\1f\0a\0a"
  "\04\0f\14\0e\05\1e\04" "\18\19\02\04\08\13\03" "\0c\12\14\08\15\12\0d" "\04\04\00\00\00\00\00"
  "\02\04\08\08\08\04\02" "\08\04\02\02\02\04\08" "\00\04\15\0e\15\04\00" "\00\04\04\1f\04\04\00"
  "\00\00\00\00\0c\04\08" "\00\00\00\1f\00\00\00" "\00\00\00\00\00\0c\0c" "\00\01\02\04\08\10\00"
  "\0e\11\13\15\19\11\0e" "\04\0c\04\04\04\04\0e" "\0e\11\01\02\04\08\1f" "\1f\02\04\02\01\11\0e"
  "\02\06\0a\12\1f\02\02" "\1f\10\1e\01\01\11\0e" "\06\08\10\1e\11\11\0e" "\1f\01\02\04\08\08\08"
  "\0e\11\11\0e\11\11\0e" "\0e\11\11\0f\01\02\0c" "\00\0c\0c\00\0c\0c\00" "\00\0c\0c\00\0c\04\08"
  "\02\04\08\10\08\04\02" "\00\00\1f\00\1f\00\00" "\08\04\02\01\02\04\08" "\0e\11\01\02\04\00\04"
  "\0e\11\01\0d\15\15\0e" "\0e\11\11\11\1f\11\11" "\1e\11\11\1e\11\11\1e" "\0e\11\10\10\10\11\0e"
  "\1c\12\11\11\11\12\1c" "\1f\10\10\1e\10\10\1f" "\1f\10\10\1e\10\10\10" "\0e\11\10\17\11\11\0f"
  "\11\11\11\1f\11\11\11" "\0e\04\04\04\04\04\0e" "\07\02\02\02\02\12\0c" "\11\12\14\18\14\12\11"
  "\10\10\10\10\10\10\1f" "\11\1b\15\15\11\11\11" "\11\11\19\15\13\11\11" "\0e\11\11\11\11\11\0e"
  "\1e\11\11\1e\10\10\10" "\0e\11\11\11\15\12\0d" "\1e\11\11\1e\14\12\11" "\0f\10\10\0e\01\01\1e"
  "\1f\04\04\04\04\04\04" "\11\11\11\11\11\11\0e" "\11\11\11\11\11\0a\04" "\11\11\11\15\15\15\0a"
  "\11\11\0a\04\0a\11\11" "\11\11\11\0a\04\04\04" "\1f\01\02\04\08\10\1f" "\0e\08\08\08\08\08\0e"
  "\00\10\08\04\02\01\00" "\0e\02\02\02\02\02\0e" "\04\0a\11\00\00\00\00" "\00\00\00\00\00\00\1f")


(func $pset (param $x i32) (param $y i32) (param $c i32)
  (if (i32.and (i32.lt_u (local.get $x) (i32.const 320)) (i32.lt_u (local.get $y) (i32.const 200)))
    (then (i32.store8 (i32.add (global.get $FB) (i32.add (i32.mul (local.get $y) (i32.const 320)) (local.get $x))) (local.get $c)))))
(func $fill_rect (param $x i32) (param $y i32) (param $w i32) (param $h i32) (param $c i32)
  (local $j i32) (local $x0 i32) (local $x1 i32)
  (local.set $x0 (call $clampi (local.get $x) (i32.const 0) (i32.const 320)))
  (local.set $x1 (call $clampi (i32.add (local.get $x) (local.get $w)) (i32.const 0) (i32.const 320)))
  (if (i32.le_s (local.get $x1) (local.get $x0)) (then (return)))
  (local.set $j (call $clampi (local.get $y) (i32.const 0) (i32.const 200)))
  (local.set $h (call $clampi (i32.add (local.get $y) (local.get $h)) (i32.const 0) (i32.const 200)))
  (block $d (loop $l
    (br_if $d (i32.ge_s (local.get $j) (local.get $h)))
    (memory.fill (i32.add (global.get $FB) (i32.add (i32.mul (local.get $j) (i32.const 320)) (local.get $x0)))
      (local.get $c) (i32.sub (local.get $x1) (local.get $x0)))
    (local.set $j (i32.add (local.get $j) (i32.const 1))) (br $l))))
;; darken a rectangle through light table l
(func $shade_rect (param $x i32) (param $y i32) (param $w i32) (param $h i32) (param $l i32)
  (local $i i32) (local $j i32) (local $p i32) (local $tab i32)
  (local.set $tab (i32.add (i32.const 0x020800) (i32.shl (local.get $l) (i32.const 8))))
  (local.set $j (local.get $y))
  (block $d (loop $ly
    (br_if $d (i32.ge_s (local.get $j) (i32.add (local.get $y) (local.get $h))))
    (local.set $i (local.get $x))
    (block $d2 (loop $lx
      (br_if $d2 (i32.ge_s (local.get $i) (i32.add (local.get $x) (local.get $w))))
      (if (i32.and (i32.lt_u (local.get $i) (i32.const 320)) (i32.lt_u (local.get $j) (i32.const 200))) (then
        (local.set $p (i32.add (global.get $FB) (i32.add (i32.mul (local.get $j) (i32.const 320)) (local.get $i))))
        (i32.store8 (local.get $p) (i32.load8_u (i32.add (local.get $tab) (i32.load8_u (local.get $p)))))))
      (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $lx)))
    (local.set $j (i32.add (local.get $j) (i32.const 1))) (br $ly))))

;; one character at scale s
(func $draw_char (param $ch i32) (param $x i32) (param $y i32) (param $c i32) (param $s i32)
  (local $r i32) (local $b i32) (local $bits i32)
  (if (i32.and (i32.ge_u (local.get $ch) (i32.const 97)) (i32.le_u (local.get $ch) (i32.const 122)))
    (then (local.set $ch (i32.sub (local.get $ch) (i32.const 32)))))
  (if (i32.or (i32.lt_u (local.get $ch) (i32.const 32)) (i32.gt_u (local.get $ch) (i32.const 95))) (then (return)))
  (loop $lr
    (local.set $bits (i32.load8_u (i32.add (i32.const 0x1000) (i32.add (i32.mul (i32.sub (local.get $ch) (i32.const 32)) (i32.const 7)) (local.get $r)))))
    (local.set $b (i32.const 0))
    (loop $lb
      (if (i32.and (local.get $bits) (i32.shr_u (i32.const 16) (local.get $b)))
        (then (call $fill_rect (i32.add (local.get $x) (i32.mul (local.get $b) (local.get $s)))
                               (i32.add (local.get $y) (i32.mul (local.get $r) (local.get $s))) (local.get $s) (local.get $s) (local.get $c))))
      (local.set $b (i32.add (local.get $b) (i32.const 1)))
      (br_if $lb (i32.lt_u (local.get $b) (i32.const 5))))
    (local.set $r (i32.add (local.get $r) (i32.const 1)))
    (br_if $lr (i32.lt_u (local.get $r) (i32.const 7)))))
;; text (0-terminated, '\n' = new line). Returns the x after the text.
(func $draw_text (param $p i32) (param $x i32) (param $y i32) (param $c i32) (param $s i32) (result i32)
  (local $ch i32) (local $x0 i32)
  (local.set $x0 (local.get $x))
  (block $d (loop $l
    (local.set $ch (i32.load8_u (local.get $p)))
    (br_if $d (i32.eqz (local.get $ch)))
    (if (i32.eq (local.get $ch) (i32.const 10))
      (then (local.set $x (local.get $x0)) (local.set $y (i32.add (local.get $y) (i32.mul (i32.const 9) (local.get $s)))))
      (else
        (call $draw_char (local.get $ch) (local.get $x) (local.get $y) (local.get $c) (local.get $s))
        (local.set $x (i32.add (local.get $x) (i32.mul (i32.const 6) (local.get $s))))))
    (local.set $p (i32.add (local.get $p) (i32.const 1))) (br $l)))
  (local.get $x))
;; text with a dark drop shadow
(func $draw_text_sh (param $p i32) (param $x i32) (param $y i32) (param $c i32) (param $s i32) (result i32)
  (drop (call $draw_text (local.get $p) (i32.add (local.get $x) (local.get $s)) (i32.add (local.get $y) (local.get $s)) (i32.const 240) (local.get $s)))
  (call $draw_text (local.get $p) (local.get $x) (local.get $y) (local.get $c) (local.get $s)))
;; width of the longest line in pixels
(func $text_width (param $p i32) (param $s i32) (result i32)
  (local $n i32) (local $m i32) (local $ch i32)
  (block $d (loop $l
    (local.set $ch (i32.load8_u (local.get $p)))
    (br_if $d (i32.eqz (local.get $ch)))
    (if (i32.eq (local.get $ch) (i32.const 10)) (then (local.set $n (i32.const 0)))
      (else (local.set $n (i32.add (local.get $n) (i32.const 1)))
        (if (i32.gt_s (local.get $n) (local.get $m)) (then (local.set $m (local.get $n))))))
    (local.set $p (i32.add (local.get $p) (i32.const 1))) (br $l)))
  (i32.sub (i32.mul (local.get $m) (i32.mul (i32.const 6) (local.get $s))) (local.get $s)))
(func $draw_text_center (param $p i32) (param $y i32) (param $c i32) (param $s i32)
  (drop (call $draw_text_sh (local.get $p) (i32.div_s (i32.sub (i32.const 320) (call $text_width (local.get $p) (local.get $s))) (i32.const 2))
    (local.get $y) (local.get $c) (local.get $s))))
;; number at x,y; returns x after
(func $draw_num (param $v i32) (param $x i32) (param $y i32) (param $c i32) (param $s i32) (result i32)
  (local $n i32)
  (local.set $n (call $fmt_int (i32.const 0x0FE00) (local.get $v)))
  (i32.store8 (i32.add (i32.const 0x0FE00) (local.get $n)) (i32.const 0))
  (call $draw_text_sh (i32.const 0x0FE00) (local.get $x) (local.get $y) (local.get $c) (local.get $s)))
;; right-aligned number ending at x
(func $draw_num_r (param $v i32) (param $x i32) (param $y i32) (param $c i32) (param $s i32)
  (local $n i32)
  (local.set $n (call $fmt_int (i32.const 0x0FE00) (local.get $v)))
  (i32.store8 (i32.add (i32.const 0x0FE00) (local.get $n)) (i32.const 0))
  (drop (call $draw_text_sh (i32.const 0x0FE00) (i32.sub (local.get $x) (i32.sub (i32.mul (local.get $n) (i32.mul (i32.const 6) (local.get $s))) (local.get $s)))
     (local.get $y) (local.get $c) (local.get $s))))
;; sprite slot scaled by integer-free factor (f64), anchor top-left; light table l (0 = as is)
(func $draw_sprite_2d (param $slot i32) (param $x i32) (param $y i32) (param $scale f64) (param $l i32)
  (local $w i32) (local $i i32) (local $j i32) (local $src i32) (local $c i32) (local $tab i32) (local $sx i32) (local $sy i32)
  (local.set $src (i32.add (i32.const 0x050000) (i32.shl (local.get $slot) (i32.const 12))))
  (local.set $tab (i32.add (i32.const 0x020800) (i32.shl (local.get $l) (i32.const 8))))
  (local.set $w (i32.trunc_f64_s (f64.mul (f64.const 64) (local.get $scale))))
  (block $d (loop $li
    (br_if $d (i32.ge_s (local.get $i) (local.get $w)))
    (local.set $sx (i32.trunc_f64_s (f64.div (f64.convert_i32_s (local.get $i)) (local.get $scale))))
    (local.set $j (i32.const 0))
    (block $d2 (loop $lj
      (br_if $d2 (i32.ge_s (local.get $j) (local.get $w)))
      (local.set $sy (i32.trunc_f64_s (f64.div (f64.convert_i32_s (local.get $j)) (local.get $scale))))
      (local.set $c (i32.load8_u (i32.add (local.get $src) (i32.add (i32.shl (local.get $sx) (i32.const 6)) (local.get $sy)))))
      (if (local.get $c) (then
        (call $pset (i32.add (local.get $x) (local.get $i)) (i32.add (local.get $y) (local.get $j))
          (i32.load8_u (i32.add (local.get $tab) (local.get $c))))))
      (local.set $j (i32.add (local.get $j) (i32.const 1))) (br $lj)))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $li))))
