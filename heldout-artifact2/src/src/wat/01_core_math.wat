;; ---- core: numbers, angles, random (chapter 02) ----
  (func $FixedMul (param $a i32) (param $b i32) (result i32)
    (i32.wrap_i64 (i64.shr_s (i64.mul (i64.extend_i32_s (local.get $a)) (i64.extend_i32_s (local.get $b))) (i64.const 16))))

  (func $iabs (param $a i32) (result i32)
    (select (i32.sub (i32.const 0) (local.get $a)) (local.get $a) (i32.lt_s (local.get $a) (i32.const 0))))

  (func $FixedDiv (param $a i32) (param $b i32) (result i32)
    (if (i32.ge_s (i32.shr_s (call $iabs (local.get $a)) (i32.const 14)) (call $iabs (local.get $b)))
      (then
        (return (select (i32.const 0x80000000) (i32.const 0x7fffffff)
          (i32.lt_s (i32.xor (local.get $a) (local.get $b)) (i32.const 0))))))
    (if (i32.eqz (local.get $b)) (then (call $I_Error (i32.const 0x36000))))
    (i32.wrap_i64 (i64.div_s (i64.shl (i64.extend_i32_s (local.get $a)) (i64.const 16)) (i64.extend_i32_s (local.get $b)))))

  (func $P_Random (result i32)
    (global.set $prndindex (i32.and (i32.add (global.get $prndindex) (i32.const 1)) (i32.const 255)))
    (i32.load8_u offset=0x1000 (global.get $prndindex)))

  (func $M_Random (result i32)
    (global.set $rndindex (i32.and (i32.add (global.get $rndindex) (i32.const 1)) (i32.const 255)))
    (i32.load8_u offset=0x1000 (global.get $rndindex)))

  (func $finesine (param $i i32) (result i32) (i32.load offset=0x6000 (i32.shl (local.get $i) (i32.const 2))))
  (func $finecosine (param $i i32) (result i32) (i32.load offset=0x8000 (i32.shl (local.get $i) (i32.const 2))))

  ;; SlopeDiv: unsigned
  (func $SlopeDiv (param $num i32) (param $den i32) (result i32)
    (local $ans i32)
    (if (i32.lt_u (local.get $den) (i32.const 512)) (then (return (i32.const 2048))))
    (local.set $ans (i32.div_u (i32.shl (local.get $num) (i32.const 3)) (i32.shr_u (local.get $den) (i32.const 8))))
    (select (local.get $ans) (i32.const 2048) (i32.le_u (local.get $ans) (i32.const 2048))))

  (func $tantoangle (param $i i32) (result i32) (i32.load offset=0x10000 (i32.shl (local.get $i) (i32.const 2))))

  (func $PointToAngle (param $x i32) (param $y i32) (result i32)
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

  (func $R_PointToAngle2 (param $x1 i32) (param $y1 i32) (param $x2 i32) (param $y2 i32) (result i32)
    (call $PointToAngle (i32.sub (local.get $x2) (local.get $x1)) (i32.sub (local.get $y2) (local.get $y1))))

  (func $P_AproxDistance (param $dx i32) (param $dy i32) (result i32)
    (local.set $dx (call $iabs (local.get $dx)))
    (local.set $dy (call $iabs (local.get $dy)))
    (if (result i32) (i32.lt_s (local.get $dx) (local.get $dy))
      (then (i32.sub (i32.add (local.get $dx) (local.get $dy)) (i32.shr_s (local.get $dx) (i32.const 1))))
      (else (i32.sub (i32.add (local.get $dx) (local.get $dy)) (i32.shr_s (local.get $dy) (i32.const 1))))))

  ;; ---- memory helpers ----
  (func $strlen (param $p i32) (result i32)
    (local $n i32)
    (block $d (loop $l
      (br_if $d (i32.eqz (i32.load8_u (i32.add (local.get $p) (local.get $n)))))
      (local.set $n (i32.add (local.get $n) (i32.const 1))) (br $l)))
    (local.get $n))
  (func $memcpy (param $d i32) (param $s i32) (param $n i32) (memory.copy (local.get $d) (local.get $s) (local.get $n)))
  (func $memset (param $d i32) (param $v i32) (param $n i32) (memory.fill (local.get $d) (local.get $v) (local.get $n)))

  (func $ensure_mem (param $end i32)
    (local $have i32)
    (local.set $have (i32.shl (memory.size) (i32.const 16)))
    (if (i32.gt_u (local.get $end) (local.get $have))
      (then
        (if (i32.lt_s (memory.grow (i32.add (i32.shr_u (i32.sub (local.get $end) (local.get $have)) (i32.const 16)) (i32.const 64))) (i32.const 0))
          (then (call $I_Error (i32.const 0x36020)))))))

  (func $Z_Static (param $n i32) (result i32)
    (local $p i32)
    (local.set $p (global.get $static_ptr))
    (global.set $static_ptr (i32.and (i32.add (i32.add (local.get $p) (local.get $n)) (i32.const 15)) (i32.const -16)))
    (if (i32.gt_u (global.get $static_ptr) (i32.const 0x1000000)) (then (call $I_Error (i32.const 0x36040))))
    (memory.fill (local.get $p) (i32.const 0) (local.get $n))
    (local.get $p))

  (func $Z_Level (param $n i32) (result i32)
    (local $p i32)
    (local.set $p (global.get $level_ptr))
    (global.set $level_ptr (i32.and (i32.add (i32.add (local.get $p) (local.get $n)) (i32.const 15)) (i32.const -16)))
    (call $ensure_mem (global.get $level_ptr))
    (memory.fill (local.get $p) (i32.const 0) (local.get $n))
    (local.get $p))

  ;; ---- errors and logging ----
  (func $I_Error (param $msg i32)
    (call $js_fatal (local.get $msg) (call $strlen (local.get $msg)))
    (unreachable))
  ;; message followed by a decimal number
  (func $fmt_num (param $dst i32) (param $v i32) (result i32)
    (local $buf i32) (local $n i32) (local $neg i32) (local $u i32)
    (local.set $buf (i32.const 0x36F00)) ;; scratch 32 bytes
    (local.set $neg (i32.lt_s (local.get $v) (i32.const 0)))
    (local.set $u (select (i32.sub (i32.const 0) (local.get $v)) (local.get $v) (local.get $neg)))
    (loop $l
      (i32.store8 (i32.sub (i32.add (local.get $buf) (i32.const 31)) (local.get $n))
        (i32.add (i32.const 48) (i32.rem_u (local.get $u) (i32.const 10))))
      (local.set $n (i32.add (local.get $n) (i32.const 1)))
      (local.set $u (i32.div_u (local.get $u) (i32.const 10)))
      (br_if $l (local.get $u)))
    (if (local.get $neg) (then
      (i32.store8 (local.get $dst) (i32.const 45))
      (local.set $dst (i32.add (local.get $dst) (i32.const 1)))))
    (memory.copy (local.get $dst) (i32.sub (i32.add (local.get $buf) (i32.const 32)) (local.get $n)) (local.get $n))
    (i32.store8 (i32.add (local.get $dst) (local.get $n)) (i32.const 0))
    (i32.add (local.get $dst) (local.get $n)))
  (func $I_ErrorNum (param $msg i32) (param $v i32)
    (local $l i32)
    (local.set $l (call $strlen (local.get $msg)))
    (memory.copy (i32.const 0x36E00) (local.get $msg) (local.get $l))
    (i32.store8 (i32.add (i32.const 0x36E00) (local.get $l)) (i32.const 32))
    (drop (call $fmt_num (i32.add (i32.const 0x36E01) (local.get $l)) (local.get $v)))
    (call $I_Error (i32.const 0x36E00)))
  (func $dbg (param $msg i32) (call $js_log (local.get $msg) (call $strlen (local.get $msg))))
  (func $dbgn (param $msg i32) (param $v i32)
    (local $l i32)
    (local.set $l (call $strlen (local.get $msg)))
    (memory.copy (i32.const 0x36E00) (local.get $msg) (local.get $l))
    (i32.store8 (i32.add (i32.const 0x36E00) (local.get $l)) (i32.const 32))
    (drop (call $fmt_num (i32.add (i32.const 0x36E01) (local.get $l)) (local.get $v)))
    (call $dbg (i32.const 0x36E00)))

  (data (i32.const 0x36000) "FixedDiv: division by zero\00")
  (data (i32.const 0x36020) "Out of memory\00")
  (data (i32.const 0x36040) "Static heap exhausted\00")
  ;; text by index (docs/lists/texts.txt) -> pointer to zero-terminated current text
  (func $txt (param $i i32) (result i32) (i32.load (i32.add (i32.const 0x22000) (i32.mul (local.get $i) (i32.const 12)))))
