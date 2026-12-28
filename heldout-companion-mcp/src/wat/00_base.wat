;; Base: memory, imports, fixed-point math, angles, random numbers, allocation, strings.
(import "env" "log" (func $js_log (param i32 i32)))          ;; glue
(import "env" "fatal" (func $js_fatal (param i32 i32)))      ;; glue
(import "env" "screenshot" (func $js_screenshot))            ;; glue
(import "env" "timedemo" (func $js_timedemo (param i32 i32)))   ;; glue
(import "env" "write_demo" (func $js_write_demo (param i32 i32)))   ;; glue
(import "env" "save_write" (func $js_save_write (param i32 i32 i32)))   ;; glue
(import "env" "save_read" (func $js_save_read (param i32 i32 i32) (result i32)))   ;; glue
(import "env" "config_write" (func $js_config_write (param i32 i32)))   ;; glue
(memory (export "memory") @MEM_PAGES @MEM_PAGES)

(global $perm_top (mut i32) (i32.const @PERM_BASE))
(global $level_top (mut i32) (i32.const @LEVEL_BASE))
(global $fatal_flag (export "fatal_flag") (mut i32) (i32.const 0))

;; glue: write a zero-terminated message to the log
(func $log (param $s i32) (call $js_log (local.get $s) (call $strlen (local.get $s))))

;; spec 00 §5: a fatal error ends the program with a message
(func $I_Error (param $s i32)
  (global.set $fatal_flag (i32.const 1))
  (call $js_fatal (local.get $s) (call $strlen (local.get $s)))
  (unreachable))

;; glue: fatal error with a message and a number appended
(func $I_ErrorNum (param $s i32) (param $n i32)
  (local $p i32)
  (local.set $p (i32.const @SCRATCH))
  (call $strcpy (local.get $p) (local.get $s))
  (call $str_append_int (local.get $p) (local.get $n))
  (call $I_Error (local.get $p)))

;; ---------------------------------------------------------------- memory helpers (glue)
;; glue
(func $memcpy (param $d i32) (param $s i32) (param $n i32)
  (memory.copy (local.get $d) (local.get $s) (local.get $n)))
;; glue
(func $memset (param $d i32) (param $v i32) (param $n i32)
  (memory.fill (local.get $d) (local.get $v) (local.get $n)))
;; glue
(func $strlen (param $s i32) (result i32)
  (local $n i32)
  (block $b (loop $l
    (br_if $b (i32.eqz (i32.load8_u (i32.add (local.get $s) (local.get $n)))))
    (local.set $n (i32.add (local.get $n) (i32.const 1)))
    (br $l)))
  (local.get $n))
;; glue
(func $strcpy (param $d i32) (param $s i32)
  (call $memcpy (local.get $d) (local.get $s) (i32.add (call $strlen (local.get $s)) (i32.const 1))))
;; glue
(func $strcat (param $d i32) (param $s i32)
  (call $strcpy (i32.add (local.get $d) (call $strlen (local.get $d))) (local.get $s)))
;; glue: append a decimal number
(func $str_append_int (param $d i32) (param $n i32)
  (local $buf i32) (local $i i32) (local $neg i32) (local $u i64)
  (local.set $d (i32.add (local.get $d) (call $strlen (local.get $d))))
  (local.set $u (i64.extend_i32_s (local.get $n)))
  (if (i64.lt_s (local.get $u) (i64.const 0))
    (then (i32.store8 (local.get $d) (i32.const 45))
          (local.set $d (i32.add (local.get $d) (i32.const 1)))
          (local.set $u (i64.sub (i64.const 0) (local.get $u)))))
  (local.set $buf (i32.const 0x4C0F00))
  (local.set $i (i32.const 0))
  (loop $l
    (i32.store8 (i32.add (local.get $buf) (local.get $i))
      (i32.add (i32.const 48) (i32.wrap_i64 (i64.rem_u (local.get $u) (i64.const 10)))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (local.set $u (i64.div_u (local.get $u) (i64.const 10)))
    (br_if $l (i64.ne (local.get $u) (i64.const 0))))
  (loop $m
    (local.set $i (i32.sub (local.get $i) (i32.const 1)))
    (i32.store8 (local.get $d) (i32.load8_u (i32.add (local.get $buf) (local.get $i))))
    (local.set $d (i32.add (local.get $d) (i32.const 1)))
    (br_if $m (i32.gt_s (local.get $i) (i32.const 0))))
  (i32.store8 (local.get $d) (i32.const 0)))
;; glue: upper-case a byte
(func $toupper (param $c i32) (result i32)
  (if (result i32) (i32.and (i32.ge_u (local.get $c) (i32.const 97)) (i32.le_u (local.get $c) (i32.const 122)))
    (then (i32.sub (local.get $c) (i32.const 32))) (else (local.get $c))))
;; spec 03 §1.3: names compare without case, at most 8 letters, a zero ends a name
(func $name8eq (param $a i32) (param $b i32) (result i32)
  (local $i i32) (local $ca i32) (local $cb i32)
  (block $done (loop $l
    (br_if $done (i32.ge_u (local.get $i) (i32.const 8)))
    (local.set $ca (call $toupper (i32.load8_u (i32.add (local.get $a) (local.get $i)))))
    (local.set $cb (call $toupper (i32.load8_u (i32.add (local.get $b) (local.get $i)))))
    (if (i32.ne (local.get $ca) (local.get $cb)) (then (return (i32.const 0))))
    (br_if $done (i32.eqz (local.get $ca)))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br $l)))
  (i32.const 1))
;; glue: copy a name of up to 8 letters into an 8-byte field padded with zeros
(func $name8copy (param $d i32) (param $s i32)
  (local $i i32) (local $c i32) (local $z i32)
  (loop $l
    (local.set $c (if (result i32) (local.get $z) (then (i32.const 0)) (else (i32.load8_u (i32.add (local.get $s) (local.get $i))))))
    (if (i32.eqz (local.get $c)) (then (local.set $z (i32.const 1))))
    (i32.store8 (i32.add (local.get $d) (local.get $i)) (local.get $c))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_u (local.get $i) (i32.const 8)))))

;; glue: permanent and per-level allocation, zero-filled, 8-aligned
(func $perm_alloc (param $n i32) (result i32)
  (local $p i32)
  (local.set $p (global.get $perm_top))
  (global.set $perm_top (i32.and (i32.add (i32.add (local.get $p) (local.get $n)) (i32.const 7)) (i32.const -8)))
  (if (i32.gt_u (global.get $perm_top) (i32.const @PERM_LIMIT)) (then (call $I_Error (i32.const @STR_NOMEM))))
  (call $memset (local.get $p) (i32.const 0) (local.get $n))
  (local.get $p))
;; glue
(func $level_alloc (param $n i32) (result i32)
  (local $p i32)
  (local.set $p (global.get $level_top))
  (global.set $level_top (i32.and (i32.add (i32.add (local.get $p) (local.get $n)) (i32.const 7)) (i32.const -8)))
  (if (i32.gt_u (global.get $level_top) (i32.const @LEVEL_LIMIT)) (then (call $I_Error (i32.const @STR_NOMEM))))
  (call $memset (local.get $p) (i32.const 0) (local.get $n))
  (local.get $p))
(; str NOMEM "Out of memory" ;)

;; ---------------------------------------------------------------- fixed point
;; spec 02 §2: fixed-point multiplication, rounded down
(func $FixedMul (param $a i32) (param $b i32) (result i32)
  (i32.wrap_i64 (i64.shr_s (i64.mul (i64.extend_i32_s (local.get $a)) (i64.extend_i32_s (local.get $b))) (i64.const 16))))
;; spec 02 §1: the size of a number; the lowest number stays itself
(func $abs (param $a i32) (result i32)
  (if (result i32) (i32.lt_s (local.get $a) (i32.const 0)) (then (i32.sub (i32.const 0) (local.get $a))) (else (local.get $a))))
;; spec 02 §3: fixed-point division with the overflow rule
(func $FixedDiv (param $a i32) (param $b i32) (result i32)
  (if (i32.ge_s (i32.shr_s (call $abs (local.get $a)) (i32.const 14)) (call $abs (local.get $b)))
    (then (return (if (result i32) (i32.lt_s (i32.xor (local.get $a) (local.get $b)) (i32.const 0))
                    (then (i32.const 0x80000000)) (else (i32.const 0x7fffffff))))))
  (if (i32.eqz (local.get $b)) (then (call $I_Error (i32.const @STR_DIVZERO))))
  (i32.wrap_i64 (i64.div_s (i64.shl (i64.extend_i32_s (local.get $a)) (i64.const 16)) (i64.extend_i32_s (local.get $b)))))
(; str DIVZERO "Division by zero" ;)

;; spec 00 §2: angle tables
(func $finesine (param $i i32) (result i32)
  (i32.load (i32.add (i32.const @T_SINE) (i32.shl (local.get $i) (i32.const 2)))))
;; glue
(func $finecosine (param $i i32) (result i32)
  (i32.load (i32.add (i32.const @T_SINE) (i32.shl (i32.add (local.get $i) (i32.const 2048)) (i32.const 2)))))
;; glue
(func $finetangent (param $i i32) (result i32)
  (i32.load (i32.add (i32.const @T_TANGENT) (i32.shl (local.get $i) (i32.const 2)))))
;; glue
(func $tantoangle (param $i i32) (result i32)
  (i32.load (i32.add (i32.const @T_ATAN) (i32.shl (local.get $i) (i32.const 2)))))
;; spec 02 §4: table index of an angle
(func $fineidx (param $a i32) (result i32) (i32.shr_u (local.get $a) (i32.const 19)))

;; spec 02 §5: partial angle index
(func $SlopeDiv (param $num i32) (param $den i32) (result i32)
  (local $r i32)
  (if (i32.lt_u (local.get $den) (i32.const 512)) (then (return (i32.const 2048))))
  (local.set $r (i32.div_u (i32.shl (local.get $num) (i32.const 3)) (i32.shr_u (local.get $den) (i32.const 8))))
  (if (result i32) (i32.gt_u (local.get $r) (i32.const 2048)) (then (i32.const 2048)) (else (local.get $r))))

;; spec 02 §5: angle from one point to another
(func $PointToAngle2 (param $x1 i32) (param $y1 i32) (param $x2 i32) (param $y2 i32) (result i32)
  (local $x i32) (local $y i32)
  (local.set $x (i32.sub (local.get $x2) (local.get $x1)))
  (local.set $y (i32.sub (local.get $y2) (local.get $y1)))
  (if (i32.and (i32.eqz (local.get $x)) (i32.eqz (local.get $y))) (then (return (i32.const 0))))
  (if (i32.ge_s (local.get $x) (i32.const 0))
    (then
      (if (i32.ge_s (local.get $y) (i32.const 0))
        (then
          (if (i32.gt_s (local.get $x) (local.get $y))
            (then (return (call $tantoangle (call $SlopeDiv (local.get $y) (local.get $x)))))
            (else (return (i32.sub (i32.const 0x3fffffff) (call $tantoangle (call $SlopeDiv (local.get $x) (local.get $y))))))))
        (else
          (local.set $y (i32.sub (i32.const 0) (local.get $y)))
          (if (i32.gt_s (local.get $x) (local.get $y))
            (then (return (i32.sub (i32.const 0) (call $tantoangle (call $SlopeDiv (local.get $y) (local.get $x))))))
            (else (return (i32.add (i32.const 0xc0000000) (call $tantoangle (call $SlopeDiv (local.get $x) (local.get $y))))))))))
    (else
      (local.set $x (i32.sub (i32.const 0) (local.get $x)))
      (if (i32.ge_s (local.get $y) (i32.const 0))
        (then
          (if (i32.gt_s (local.get $x) (local.get $y))
            (then (return (i32.sub (i32.const 0x7fffffff) (call $tantoangle (call $SlopeDiv (local.get $y) (local.get $x))))))
            (else (return (i32.add (i32.const 0x40000000) (call $tantoangle (call $SlopeDiv (local.get $x) (local.get $y))))))))
        (else
          (local.set $y (i32.sub (i32.const 0) (local.get $y)))
          (if (i32.gt_s (local.get $x) (local.get $y))
            (then (return (i32.add (i32.const 0x80000000) (call $tantoangle (call $SlopeDiv (local.get $y) (local.get $x))))))
            (else (return (i32.sub (i32.const 0xbfffffff) (call $tantoangle (call $SlopeDiv (local.get $x) (local.get $y)))))))))))
  (i32.const 0))

;; spec 02 §6: approximate distance
(func $AproxDistance (param $dx i32) (param $dy i32) (result i32)
  (local.set $dx (call $abs (local.get $dx)))
  (local.set $dy (call $abs (local.get $dy)))
  (if (i32.lt_s (local.get $dx) (local.get $dy))
    (then (return (i32.sub (i32.add (local.get $dx) (local.get $dy)) (i32.shr_s (local.get $dx) (i32.const 1))))))
  (i32.sub (i32.add (local.get $dx) (local.get $dy)) (i32.shr_s (local.get $dy) (i32.const 1))))

;; ---------------------------------------------------------------- random numbers
(global $prndindex (export "prndindex") (mut i32) (i32.const 0))
(global $rndindex (export "rndindex") (mut i32) (i32.const 0))
;; spec 02 §9: a draw of the game sequence
(func $P_Random (result i32)
  (global.set $prndindex (i32.and (i32.add (global.get $prndindex) (i32.const 1)) (i32.const 255)))
  (i32.load8_u (i32.add (i32.const @T_RANDOM) (global.get $prndindex))))
;; spec 02 §9: a display draw
(func $M_Random (result i32)
  (global.set $rndindex (i32.and (i32.add (global.get $rndindex) (i32.const 1)) (i32.const 255)))
  (i32.load8_u (i32.add (i32.const @T_RANDOM) (global.get $rndindex))))
;; spec 02 §9: both sequences back to the start
(func $M_ClearRandom (global.set $prndindex (i32.const 0)) (global.set $rndindex (i32.const 0)))
;; spec 00 §3: spread n — two draws, (first − second) × 2^n
(func $P_Spread (param $n i32) (result i32)
  (local $a i32)
  (local.set $a (call $P_Random))
  (i32.shl (i32.sub (local.get $a) (call $P_Random)) (local.get $n)))
