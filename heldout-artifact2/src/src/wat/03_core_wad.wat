;; ---- core: WAD file (chapter 03 §1). The file lies at $WADBASE; lumps are used in place. ----
  ;; 8-byte name at p -> i64, upper case, zero-padded after the first zero byte
  (func $name_to_i64 (param $p i32) (result i64)
    (local $i i32) (local $c i32) (local $r i64)
    (block $d (loop $l
      (br_if $d (i32.ge_u (local.get $i) (i32.const 8)))
      (local.set $c (i32.load8_u (i32.add (local.get $p) (local.get $i))))
      (br_if $d (i32.eqz (local.get $c)))
      (if (i32.and (i32.ge_u (local.get $c) (i32.const 97)) (i32.le_u (local.get $c) (i32.const 122)))
        (then (local.set $c (i32.sub (local.get $c) (i32.const 32)))))
      (local.set $r (i64.or (local.get $r) (i64.shl (i64.extend_i32_u (local.get $c)) (i64.extend_i32_u (i32.shl (local.get $i) (i32.const 3))))))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l)))
    (local.get $r))

  (func $W_Init (param $len i32)
    (local $i i32) (local $tag i32)
    (global.set $wadlen (local.get $len))
    (local.set $tag (i32.load (global.get $WADBASE)))
    (if (i32.and (i32.ne (local.get $tag) (i32.const 0x44415749)) (i32.ne (local.get $tag) (i32.const 0x44415750)))
      (then (call $I_Error (i32.const 0x36080))))
    (global.set $numlumps (i32.load offset=4 (global.get $WADBASE)))
    (global.set $lumpinfo (i32.add (global.get $WADBASE) (i32.load offset=8 (global.get $WADBASE))))
    (global.set $lumpnames (call $Z_Static (i32.shl (global.get $numlumps) (i32.const 3))))
    (block $d (loop $l
      (br_if $d (i32.ge_s (local.get $i) (global.get $numlumps)))
      (i64.store (i32.add (global.get $lumpnames) (i32.shl (local.get $i) (i32.const 3)))
        (call $name_to_i64 (i32.add (i32.add (global.get $lumpinfo) (i32.shl (local.get $i) (i32.const 4))) (i32.const 8))))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l)))
    ;; level heap starts 1 MB-aligned after the WAD
    (global.set $level_base (i32.and (i32.add (i32.add (global.get $WADBASE) (local.get $len)) (i32.const 0x1fffff)) (i32.const -0x100000)))
    (global.set $level_ptr (global.get $level_base)))

  (func $W_CheckNumForName64 (param $n i64) (result i32)
    (local $i i32)
    (local.set $i (global.get $numlumps))
    (block $d (loop $l
      (local.set $i (i32.sub (local.get $i) (i32.const 1)))
      (br_if $d (i32.lt_s (local.get $i) (i32.const 0)))
      (br_if $d (i64.eq (i64.load (i32.add (global.get $lumpnames) (i32.shl (local.get $i) (i32.const 3)))) (local.get $n)))
      (br $l)))
    (local.get $i))

  (func $W_CheckNumForName (param $p i32) (result i32)
    (call $W_CheckNumForName64 (call $name_to_i64 (local.get $p))))

  (func $W_GetNumForName (param $p i32) (result i32)
    (local $i i32)
    (local.set $i (call $W_CheckNumForName (local.get $p)))
    (if (i32.lt_s (local.get $i) (i32.const 0))
      (then
        (memory.copy (i32.const 0x360BC) (local.get $p) (i32.const 8))
        (i32.store8 (i32.const 0x360C4) (i32.const 0))
        (call $I_Error (i32.const 0x360A0))))
    (local.get $i))

  (func $W_LumpPtr (param $i i32) (result i32)
    (i32.add (global.get $WADBASE) (i32.load (i32.add (global.get $lumpinfo) (i32.shl (local.get $i) (i32.const 4))))))
  (func $W_LumpLength (param $i i32) (result i32)
    (i32.load offset=4 (i32.add (global.get $lumpinfo) (i32.shl (local.get $i) (i32.const 4)))))
  (func $W_LumpName (param $i i32) (result i32)
    (i32.add (i32.add (global.get $lumpinfo) (i32.shl (local.get $i) (i32.const 4))) (i32.const 8)))
  (func $W_CacheLumpName (param $p i32) (result i32)
    (call $W_LumpPtr (call $W_GetNumForName (local.get $p))))

  (data (i32.const 0x36080) "Game file is neither IWAD nor PWAD\00")
  (data (i32.const 0x360A0) "W_GetNumForName: not found: \00\00\00\00")
