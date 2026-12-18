;; ---- screen melt (chapter 10 §7, chapter 09 §14.2) ----
;; Screens: 2 = old picture (start), 3 = new picture (end), 0 = shown. Offsets: 320 x i32 at 0x91000.
;; Use: wipe_StartScreen before drawing the new picture, wipe_EndScreen after it (puts the old one back on
;; screen 0), then wipe_ScreenWipe(tics) for each refresh until it returns 1.
  (global $wipe_go (mut i32) (i32.const 0))
  (func $wipe_StartScreen
    (memory.copy (i32.const 0x420000) (i32.const 0x400000) (i32.const 64000)))
  (func $wipe_EndScreen
    (memory.copy (i32.const 0x430000) (i32.const 0x400000) (i32.const 64000))
    (memory.copy (i32.const 0x400000) (i32.const 0x420000) (i32.const 64000)))
  (func $wipe_initMelt
    (local $i i32) (local $v i32)
    (memory.copy (i32.const 0x400000) (i32.const 0x420000) (i32.const 64000))
    (local.set $v (i32.sub (i32.const 0) (i32.rem_s (call $M_Random) (i32.const 16))))
    (i32.store (i32.const 0x91000) (local.get $v))
    (local.set $i (i32.const 1))
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (i32.const 320)))
      (local.set $v (i32.add (local.get $v) (i32.sub (i32.rem_s (call $M_Random) (i32.const 3)) (i32.const 1))))
      (if (i32.gt_s (local.get $v) (i32.const 0))
        (then (local.set $v (i32.const 0)))
        (else (if (i32.eq (local.get $v) (i32.const -16)) (then (local.set $v (i32.const -15))))))
      (i32.store (i32.add (i32.const 0x91000) (i32.shl (local.get $i) (i32.const 2))) (local.get $v))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l))))
  ;; band i (2 columns) with offset v >= 0: new picture rows 0..v-1, old picture moved down by v below
  (func $wipe_band (param $i i32) (param $v i32)
    (local $r i32) (local $o i32)
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $r) (i32.const 200)))
      (local.set $o (i32.add (i32.mul (local.get $r) (i32.const 320)) (i32.shl (local.get $i) (i32.const 1))))
      (if (i32.lt_s (local.get $r) (local.get $v))
        (then (i32.store16 offset=0x400000 (local.get $o) (i32.load16_u offset=0x430000 (local.get $o))))
        (else (i32.store16 offset=0x400000 (local.get $o)
                (i32.load16_u offset=0x420000 (i32.sub (local.get $o) (i32.mul (local.get $v) (i32.const 320)))))))
      (local.set $r (i32.add (local.get $r) (i32.const 1)))
      (br $l))))
  (func $wipe_doMelt (param $ticks i32) (result i32)
    (local $done i32) (local $i i32) (local $p i32) (local $v i32) (local $dy i32)
    (local.set $done (i32.const 1))
    (block $dt (loop $lt
      (br_if $dt (i32.le_s (local.get $ticks) (i32.const 0)))
      (local.set $ticks (i32.sub (local.get $ticks) (i32.const 1)))
      (local.set $i (i32.const 0))
      (block $d (loop $l
        (br_if $d (i32.ge_s (local.get $i) (i32.const 160)))
        (local.set $p (i32.add (i32.const 0x91000) (i32.shl (local.get $i) (i32.const 2))))
        (local.set $v (i32.load (local.get $p)))
        (if (i32.lt_s (local.get $v) (i32.const 0))
          (then (i32.store (local.get $p) (i32.add (local.get $v) (i32.const 1))) (local.set $done (i32.const 0)))
          (else (if (i32.lt_s (local.get $v) (i32.const 200))
            (then
              (local.set $dy (select (i32.add (local.get $v) (i32.const 1)) (i32.const 8) (i32.lt_s (local.get $v) (i32.const 16))))
              (if (i32.ge_s (i32.add (local.get $v) (local.get $dy)) (i32.const 200))
                (then (local.set $dy (i32.sub (i32.const 200) (local.get $v)))))
              (local.set $v (i32.add (local.get $v) (local.get $dy)))
              (i32.store (local.get $p) (local.get $v))
              (call $wipe_band (local.get $i) (local.get $v))
              (local.set $done (i32.const 0))))))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br $l)))
      (br $lt)))
    (local.get $done))
  (func $wipe_ScreenWipe (param $ticks i32) (result i32)
    (if (i32.eqz (global.get $wipe_go))
      (then (global.set $wipe_go (i32.const 1)) (call $wipe_initMelt)))
    (if (call $wipe_doMelt (local.get $ticks))
      (then (global.set $wipe_go (i32.const 0))))
    (i32.eqz (global.get $wipe_go)))
