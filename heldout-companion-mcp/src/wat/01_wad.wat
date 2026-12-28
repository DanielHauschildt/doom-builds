;; Game files (spec 03 §1)
(global $numlumps (export "numlumps") (mut i32) (i32.const 0))
(global $lumpinfo (mut i32) (i32.const 0))      ;; 16 bytes each: name[8], ptr, len
(global $wad_top (mut i32) (i32.const @WAD_BASE))

;; glue: room for a file that the host copies in
(func (export "wad_alloc") (param $len i32) (result i32)
  (local $p i32)
  (local.set $p (global.get $wad_top))
  (global.set $wad_top (i32.and (i32.add (i32.add (local.get $p) (local.get $len)) (i32.const 7)) (i32.const -8)))
  (if (i32.gt_u (global.get $wad_top) (i32.const @WAD_LIMIT)) (then (call $I_Error (i32.const @STR_NOMEM))))
  (local.get $p))

;; spec 03 §1.1, §1.2: add a file's lumps to the one list. $name: for a non-WAD file, its lump name
(func $W_AddFile (export "wad_add") (param $p i32) (param $len i32) (param $iswad i32) (param $name i32) (result i32)
  (local $n i32) (local $dir i32) (local $i i32) (local $e i32) (local $d i32) (local $id i32)
  (if (i32.eqz (global.get $lumpinfo)) (then (global.set $lumpinfo (call $perm_alloc (i32.const 262144)))))
  (if (i32.eqz (local.get $iswad))
    (then
      (local.set $e (i32.add (global.get $lumpinfo) (i32.shl (global.get $numlumps) (i32.const 4))))
      (call $name8copy (local.get $e) (local.get $name))
      (i32.store offset=8 (local.get $e) (local.get $p))
      (i32.store offset=12 (local.get $e) (local.get $len))
      (global.set $numlumps (i32.add (global.get $numlumps) (i32.const 1)))
      (return (i32.const 1))))
  (local.set $id (i32.load (local.get $p)))
  (if (i32.and (i32.ne (local.get $id) (i32.const 0x44415749)) (i32.ne (local.get $id) (i32.const 0x44415750)))
    (then (call $I_Error (i32.const @STR_BADWAD))))
  (local.set $n (i32.load offset=4 (local.get $p)))
  (if (i32.and (i32.eq (local.get $id) (i32.const 0x44415750)) (i32.gt_s (local.get $n) (i32.const 4046)))
    (then (call $I_Error (i32.const @STR_BADWAD))))
  (local.set $dir (i32.add (local.get $p) (i32.load offset=8 (local.get $p))))
  (local.set $i (i32.const 0))
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $i) (local.get $n)))
    (local.set $d (i32.add (local.get $dir) (i32.shl (local.get $i) (i32.const 4))))
    (local.set $e (i32.add (global.get $lumpinfo) (i32.shl (global.get $numlumps) (i32.const 4))))
    (call $name8copy (local.get $e) (i32.add (local.get $d) (i32.const 8)))
    (i32.store offset=8 (local.get $e) (i32.add (local.get $p) (i32.load (local.get $d))))
    (i32.store offset=12 (local.get $e) (i32.load offset=4 (local.get $d)))
    ;; spec 03 §1.1: a lump that reaches past the end of the file can't be used
    (if (i32.gt_u (i32.add (i32.load (local.get $d)) (i32.load offset=4 (local.get $d))) (local.get $len))
      (then (i32.store offset=12 (local.get $e) (i32.const -1))))
    (global.set $numlumps (i32.add (global.get $numlumps) (i32.const 1)))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br $l)))
  (i32.const 1))
(; str BADWAD "Wad file doesn't have IWAD or PWAD id" ;)
(; str NOLUMP "W_GetNumForName: lump not found: " ;)
(; str BADLUMP "W_ReadLump: lump past the end of its file" ;)

;; spec 03 §1.3: find a lump by name, the last one wins; -1 if missing
(func $W_CheckNumForName (param $name i32) (result i32)
  (local $i i32)
  (local.set $i (global.get $numlumps))
  (block $b (loop $l
    (local.set $i (i32.sub (local.get $i) (i32.const 1)))
    (br_if $b (i32.lt_s (local.get $i) (i32.const 0)))
    (if (call $name8eq (i32.add (global.get $lumpinfo) (i32.shl (local.get $i) (i32.const 4))) (local.get $name))
      (then (return (local.get $i))))
    (br $l)))
  (i32.const -1))
;; spec 03 §1.3: a missing lump is a fatal error
(func $W_GetNumForName (param $name i32) (result i32)
  (local $i i32)
  (local.set $i (call $W_CheckNumForName (local.get $name)))
  (if (i32.lt_s (local.get $i) (i32.const 0))
    (then
      (call $strcpy (i32.const @SCRATCH) (i32.const @STR_NOLUMP))
      (call $memcpy (i32.add (i32.const @SCRATCH) (i32.const 33)) (local.get $name) (i32.const 8))
      (i32.store8 (i32.const 0x4C0029) (i32.const 0))
      (call $I_Error (i32.const @SCRATCH))))
  (local.get $i))
;; glue
(func $W_LumpName (param $i i32) (result i32)
  (i32.add (global.get $lumpinfo) (i32.shl (local.get $i) (i32.const 4))))
;; spec 03 §1.1: data of a lump; using one that ends past its file is a fatal error
(func $W_LumpPtr (param $i i32) (result i32)
  (local $e i32)
  (local.set $e (i32.add (global.get $lumpinfo) (i32.shl (local.get $i) (i32.const 4))))
  (if (i32.lt_s (i32.load offset=12 (local.get $e)) (i32.const 0)) (then (call $I_Error (i32.const @STR_BADLUMP))))
  (i32.load offset=8 (local.get $e)))
;; glue
(func $W_LumpLength (param $i i32) (result i32)
  (i32.load offset=12 (i32.add (global.get $lumpinfo) (i32.shl (local.get $i) (i32.const 4)))))
;; glue
(func $W_CacheLumpName (param $name i32) (result i32)
  (call $W_LumpPtr (call $W_GetNumForName (local.get $name))))

;; glue: little-endian reads of unaligned 16-bit values
(func $rd16s (param $p i32) (result i32) (i32.load16_s (local.get $p)))
(func $rd16u (param $p i32) (result i32) (i32.load16_u (local.get $p)))
