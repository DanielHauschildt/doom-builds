;; Program start, command line, versions, time keeping and the host interface (spec 01 §1, §3.5, spec 16)

(global $quit_flag (export "quit_flag") (mut i32) (i32.const 0))
(global $myargc (mut i32) (i32.const 0))
(global $myargv i32 (i32.const 0x13400))          ;; 64 pointers
(global $argtext i32 (i32.const 0x13500))         ;; strings, up to 0x13F00
(global $events i32 (i32.const 0x14000))          ;; 64 × 16 bytes
(global $eventhead (mut i32) (i32.const 0))
(global $eventtail (mut i32) (i32.const 0))
(global $singletics (mut i32) (i32.const 0))
(global $startskill (mut i32) (i32.const 2))
(global $startepisode (mut i32) (i32.const 1))
(global $startmap (mut i32) (i32.const 1))
(global $autostart (mut i32) (i32.const 0))
(global $iwadname (mut i32) (i32.const 0))

;; glue: where the host writes the command line words, separated by bytes 0
(func (export "args_buf") (result i32) (global.get $argtext))
;; glue: split the words the host wrote; $len bytes in total
(func $set_args (param $len i32)
  (local $i i32) (local $n i32)
  (i32.store (global.get $myargv) (global.get $argtext))
  (local.set $n (i32.const 1))
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $i) (local.get $len)))
    (if (i32.and (i32.eqz (i32.load8_u (i32.add (global.get $argtext) (local.get $i)))) (i32.lt_s (local.get $n) (i32.const 64)))
      (then (if (i32.lt_s (i32.add (local.get $i) (i32.const 1)) (local.get $len))
        (then
          (i32.store (i32.add (global.get $myargv) (i32.shl (local.get $n) (i32.const 2))) (i32.add (global.get $argtext) (i32.add (local.get $i) (i32.const 1))))
          (local.set $n (i32.add (local.get $n) (i32.const 1)))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br $l)))
  (global.set $myargc (local.get $n)))
;; glue
(func $argv (param $i i32) (result i32) (i32.load (i32.add (global.get $myargv) (i32.shl (local.get $i) (i32.const 2)))))

;; spec 01 §1.2: option names ignore case; the first occurrence counts. Result: its position, or 0
(func $M_CheckParm (param $name i32) (result i32)
  (local $i i32)
  (local.set $i (i32.const 1))
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $i) (global.get $myargc)))
    (if (call $streq_ci (call $argv (local.get $i)) (local.get $name)) (then (return (local.get $i))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br $l)))
  (i32.const 0))
;; spec 01 §1.2: an option with a value; 0 if nothing follows it
(func $M_CheckParmWithArgs (param $name i32) (param $n i32) (result i32)
  (local $i i32)
  (local.set $i (call $M_CheckParm (local.get $name)))
  (if (i32.and (i32.ne (local.get $i) (i32.const 0)) (i32.lt_s (i32.add (local.get $i) (local.get $n)) (global.get $myargc)))
    (then (return (local.get $i))))
  (i32.const 0))
;; glue: C atoi
(func $atoi (param $p i32) (result i32) (call $dh_number (local.get $p)))

;; glue: the base name of a path, in lower case, copied to SCRATCH+0x200
(func $basename_lower (param $p i32) (result i32)
  (local $s i32) (local $d i32) (local $c i32)
  (local.set $s (local.get $p))
  (block $b (loop $l
    (local.set $c (i32.load8_u (local.get $p)))
    (br_if $b (i32.eqz (local.get $c)))
    (if (i32.or (i32.eq (local.get $c) (i32.const 47)) (i32.eq (local.get $c) (i32.const 92))) (then (local.set $s (i32.add (local.get $p) (i32.const 1)))))
    (local.set $p (i32.add (local.get $p) (i32.const 1)))
    (br $l)))
  (local.set $d (i32.const 0x4C0200))
  (block $b2 (loop $l2
    (local.set $c (i32.load8_u (local.get $s)))
    (i32.store8 (local.get $d) (call $tolower (local.get $c)))
    (br_if $b2 (i32.eqz (local.get $c)))
    (local.set $s (i32.add (local.get $s) (i32.const 1)))
    (local.set $d (i32.add (local.get $d) (i32.const 1)))
    (br $l2)))
  (i32.const 0x4C0200))

;; spec 16 §2.2: a lump counts if it exists and is not the very first of the file
(func $lump_counts (param $name i32) (result i32)
  (i32.gt_s (call $W_CheckNumForName (local.get $name)) (i32.const 0)))

;; spec 16 §2: game, edition and version
(func $D_IdentifyVersion
  (local $n i32) (local $game i32) (local $i i32) (local $p i32) (local $v i32) (local $b i32) (local $lump i32)
  ;; game: 0 unknown, 1 Doom, 2 Doom II, 3 Plutonia, 4 TNT, 5 Chex, 6 Hacx
  (if (global.get $iwadname)
    (then
      (local.set $n (call $basename_lower (global.get $iwadname)))
      (if (i32.or (i32.or (call $streq (local.get $n) (i32.const @STR_IW_DOOM2)) (call $streq (local.get $n) (i32.const @STR_IW_DOOM2F)))
                  (i32.or (call $streq (local.get $n) (i32.const @STR_IW_FREEDOOM2)) (call $streq (local.get $n) (i32.const @STR_IW_FREEDM))))
        (then (local.set $game (i32.const 2))))
      (if (call $streq (local.get $n) (i32.const @STR_IW_PLUTONIA)) (then (local.set $game (i32.const 3))))
      (if (call $streq (local.get $n) (i32.const @STR_IW_TNT)) (then (local.set $game (i32.const 4))))
      (if (i32.or (i32.or (call $streq (local.get $n) (i32.const @STR_IW_DOOM)) (call $streq (local.get $n) (i32.const @STR_IW_DOOM1)))
                  (call $streq (local.get $n) (i32.const @STR_IW_FREEDOOM1)))
        (then (local.set $game (i32.const 1))))
      (if (call $streq (local.get $n) (i32.const @STR_IW_CHEX)) (then (local.set $game (i32.const 5))))
      (if (call $streq (local.get $n) (i32.const @STR_IW_HACX)) (then (local.set $game (i32.const 6))))))
  (if (i32.eqz (local.get $game))
    (then
      (block $f (loop $l
        (br_if $f (i32.ge_s (local.get $i) (global.get $numlumps)))
        (if (call $name8eq (call $W_LumpName (local.get $i)) (i32.const @STR_MAP01)) (then (local.set $game (i32.const 2)) (br $f)))
        (if (call $name8eq (call $W_LumpName (local.get $i)) (i32.const @STR_E1M1)) (then (local.set $game (i32.const 1)) (br $f)))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br $l)))))
  (if (i32.eqz (local.get $game)) (then (call $I_Error (i32.const @STR_BADIWAD))))
  ;; edition
  (if (i32.or (i32.eq (local.get $game) (i32.const 1)) (i32.eq (local.get $game) (i32.const 5)))
    (then
      (if (call $lump_counts (i32.const @STR_E4M1)) (then (global.set $retail (i32.const 1)))
        (else (if (call $lump_counts (i32.const @STR_E3M1)) (then (global.set $registered (i32.const 1)))
          (else (global.set $shareware (i32.const 1)))))))
    (else
      (global.set $commercial (i32.const 1))
      (local.set $p (call $M_CheckParmWithArgs (i32.const @STR_OPT_PACK) (i32.const 1)))
      (if (local.get $p)
        (then
          (local.set $n (call $argv (i32.add (local.get $p) (i32.const 1))))
          (block $ok
            (if (call $streq_ci (local.get $n) (i32.const @STR_PK_DOOM2)) (then (local.set $game (i32.const 2)) (br $ok)))
            (if (call $streq_ci (local.get $n) (i32.const @STR_PK_TNT)) (then (local.set $game (i32.const 4)) (br $ok)))
            (if (call $streq_ci (local.get $n) (i32.const @STR_PK_PLUTONIA)) (then (local.set $game (i32.const 3)) (br $ok)))
            (call $I_Error (i32.const @STR_BADPACK)))))))
  ;; version
  (local.set $v (i32.const -1))
  (local.set $p (call $M_CheckParmWithArgs (i32.const @STR_OPT_GAMEVERSION) (i32.const 1)))
  (if (local.get $p)
    (then
      (local.set $n (call $argv (i32.add (local.get $p) (i32.const 1))))
      (if (call $streq (local.get $n) (i32.const @STR_GV_12)) (then (local.set $v (i32.const @VER_1_2))))
      (if (call $streq (local.get $n) (i32.const @STR_GV_15)) (then (local.set $v (i32.const 2))))
      (if (call $streq (local.get $n) (i32.const @STR_GV_1666)) (then (local.set $v (i32.const 3))))
      (if (call $streq (local.get $n) (i32.const @STR_GV_17)) (then (local.set $v (i32.const 4))))
      (if (call $streq (local.get $n) (i32.const @STR_GV_18)) (then (local.set $v (i32.const 5))))
      (if (call $streq (local.get $n) (i32.const @STR_GV_19)) (then (local.set $v (i32.const @VER_1_9))))
      (if (call $streq (local.get $n) (i32.const @STR_GV_HACX)) (then (local.set $v (i32.const @VER_HACX))))
      (if (call $streq (local.get $n) (i32.const @STR_GV_ULTIMATE)) (then (local.set $v (i32.const @VER_ULTIMATE))))
      (if (call $streq (local.get $n) (i32.const @STR_GV_FINAL)) (then (local.set $v (i32.const @VER_FINAL))))
      (if (call $streq (local.get $n) (i32.const @STR_GV_FINAL2)) (then (local.set $v (i32.const @VER_FINAL2))))
      (if (call $streq (local.get $n) (i32.const @STR_GV_CHEX)) (then (local.set $v (i32.const @VER_CHEX))))
      (if (i32.lt_s (local.get $v) (i32.const 0))
        (then
          (call $log (i32.const @STR_GV_LIST))
          (call $strcpy (i32.const 0x4C0400) (i32.const @STR_BADVERSION))
          (call $strcat (i32.const 0x4C0400) (local.get $n))
          (call $I_Error (i32.const 0x4C0400))))))
  (if (i32.lt_s (local.get $v) (i32.const 0))
    (then
      (block $d
        (if (i32.eq (local.get $game) (i32.const 5)) (then (local.set $v (i32.const @VER_CHEX)) (br $d)))
        (if (i32.eq (local.get $game) (i32.const 6)) (then (local.set $v (i32.const @VER_HACX)) (br $d)))
        (if (i32.and (i32.eq (local.get $game) (i32.const 1)) (global.get $retail)) (then (local.set $v (i32.const @VER_ULTIMATE)) (br $d)))
        (if (i32.or (i32.eq (local.get $game) (i32.const 3)) (i32.eq (local.get $game) (i32.const 4))) (then (local.set $v (i32.const @VER_FINAL)) (br $d)))
        ;; by the recordings
        (local.set $v (i32.const @VER_1_9))
        (local.set $i (i32.const 0))
        (block $r (loop $l
          (br_if $r (i32.ge_s (local.get $i) (i32.const 3)))
          (local.set $lump (call $W_CheckNumForName (if (result i32) (i32.eqz (local.get $i)) (then (i32.const @STR_IV_DEMO1)) (else (if (result i32) (i32.eq (local.get $i) (i32.const 1)) (then (i32.const @STR_IV_DEMO2)) (else (i32.const @STR_IV_DEMO3)))))))
          (if (i32.gt_s (local.get $lump) (i32.const 0))
            (then
              (local.set $b (i32.load8_u (call $W_LumpPtr (local.get $lump))))
              (if (i32.le_u (local.get $b) (i32.const 4)) (then (local.set $v (i32.const @VER_1_2)) (br $r)))
              (if (i32.eq (local.get $b) (i32.const 106)) (then (local.set $v (i32.const 3)) (br $r)))
              (if (i32.eq (local.get $b) (i32.const 107)) (then (local.set $v (i32.const 4)) (br $r)))
              (if (i32.eq (local.get $b) (i32.const 108)) (then (local.set $v (i32.const 5)) (br $r)))
              (if (i32.eq (local.get $b) (i32.const 109)) (then (local.set $v (i32.const @VER_1_9)) (br $r)))))
          (local.set $i (i32.add (local.get $i) (i32.const 1)))
          (br $l))))))
  (global.set $gameversion (local.get $v))
  ;; afterwards
  (if (i32.and (global.get $retail) (i32.lt_s (local.get $v) (i32.const @VER_ULTIMATE)))
    (then (global.set $retail (i32.const 0)) (global.set $registered (i32.const 1))))
  (if (i32.and (i32.or (i32.eq (local.get $game) (i32.const 3)) (i32.eq (local.get $game) (i32.const 4))) (i32.lt_s (local.get $v) (i32.const @VER_FINAL)))
    (then (local.set $game (i32.const 2))))
  (global.set $ultimate (i32.ge_s (local.get $v) (i32.const @VER_ULTIMATE)))
  (global.set $gamemission
    (block $m (result i32)
      (if (i32.eq (local.get $game) (i32.const 2)) (then (br $m (i32.const @MISSION_DOOM2))))
      (if (i32.eq (local.get $game) (i32.const 3)) (then (br $m (i32.const @MISSION_PLUTONIA))))
      (if (i32.eq (local.get $game) (i32.const 4)) (then (br $m (i32.const @MISSION_TNT))))
      (if (i32.eq (local.get $game) (i32.const 5)) (then (br $m (i32.const @MISSION_CHEX))))
      (if (i32.eq (local.get $game) (i32.const 6)) (then (br $m (i32.const @MISSION_HACX))))
      (i32.const @MISSION_DOOM))))
(; str IW_DOOM2 "doom2.wad" ;)
(; str IW_DOOM2F "doom2f.wad" ;)
(; str IW_FREEDOOM2 "freedoom2.wad" ;)
(; str IW_FREEDM "freedm.wad" ;)
(; str IW_PLUTONIA "plutonia.wad" ;)
(; str IW_TNT "tnt.wad" ;)
(; str IW_DOOM "doom.wad" ;)
(; str IW_DOOM1 "doom1.wad" ;)
(; str IW_FREEDOOM1 "freedoom1.wad" ;)
(; str IW_CHEX "chex.wad" ;)
(; str IW_HACX "hacx.wad" ;)
(; str MAP01 "MAP01" ;)
(; str E1M1 "E1M1" ;)
(; str E3M1 "E3M1" ;)
(; str E4M1 "E4M1" ;)
(; str IV_DEMO1 "DEMO1" ;)
(; str IV_DEMO2 "DEMO2" ;)
(; str IV_DEMO3 "DEMO3" ;)
(; str BADIWAD "Unknown or invalid IWAD file." ;)
(; str OPT_PACK "-pack" ;)
(; str PK_DOOM2 "doom2" ;)
(; str PK_TNT "tnt" ;)
(; str PK_PLUTONIA "plutonia" ;)
(; str BADPACK "Invalid mission pack name" ;)
(; str OPT_GAMEVERSION "-gameversion" ;)
(; str GV_12 "1.2" ;)
(; str GV_15 "1.5" ;)
(; str GV_1666 "1.666" ;)
(; str GV_17 "1.7" ;)
(; str GV_18 "1.8" ;)
(; str GV_19 "1.9" ;)
(; str GV_HACX "hacx" ;)
(; str GV_ULTIMATE "ultimate" ;)
(; str GV_FINAL "final" ;)
(; str GV_FINAL2 "final2" ;)
(; str GV_CHEX "chex" ;)
(; str GV_LIST "Supported game versions: 1.2 1.5 1.666 1.7 1.8 1.9 hacx ultimate final final2 chex" ;)
(; str BADVERSION "Unknown game version " ;)

;; spec 01 §1.2: the game options of the command line
(func $D_ReadOptions
  (local $p i32) (local $n i32) (local $w i32)
  (global.set $nomonsters (i32.ne (call $M_CheckParm (i32.const @STR_OPT_NOMONSTERS)) (i32.const 0)))
  (global.set $respawnparm (i32.ne (call $M_CheckParm (i32.const @STR_OPT_RESPAWN)) (i32.const 0)))
  (global.set $fastparm (i32.ne (call $M_CheckParm (i32.const @STR_OPT_FAST)) (i32.const 0)))
  (global.set $devparm (i32.ne (call $M_CheckParm (i32.const @STR_OPT_DEVPARM)) (i32.const 0)))
  (global.set $nodrawers (i32.ne (call $M_CheckParm (i32.const @STR_OPT_NODRAW)) (i32.const 0)))
  (if (call $M_CheckParm (i32.const @STR_OPT_DEATHMATCH)) (then (global.set $deathmatch (i32.const 1))))
  (if (call $M_CheckParm (i32.const @STR_OPT_ALTDEATH))
    (then (global.set $deathmatch (if (result i32) (i32.eq (global.get $gameversion) (i32.const @VER_1_2)) (then (i32.const 1)) (else (i32.const 2))))))
  ;; turbo
  (local.set $p (call $M_CheckParm (i32.const @STR_OPT_TURBO)))
  (if (local.get $p)
    (then
      (local.set $n (i32.const 200))
      (if (i32.lt_s (i32.add (local.get $p) (i32.const 1)) (global.get $myargc))
        (then (local.set $n (call $atoi (call $argv (i32.add (local.get $p) (i32.const 1)))))))
      (if (i32.lt_s (local.get $n) (i32.const 10)) (then (local.set $n (i32.const 10))))
      (if (i32.gt_s (local.get $n) (i32.const 400)) (then (local.set $n (i32.const 400))))
      (global.set $turbo_scale (local.get $n))))
  (local.set $p (call $M_CheckParmWithArgs (i32.const @STR_OPT_SKILL) (i32.const 1)))
  (if (local.get $p)
    (then
      (global.set $startskill (i32.sub (i32.load8_u (call $argv (i32.add (local.get $p) (i32.const 1)))) (i32.const 49)))
      (global.set $autostart (i32.const 1))))
  (local.set $p (call $M_CheckParmWithArgs (i32.const @STR_OPT_EPISODE) (i32.const 1)))
  (if (local.get $p)
    (then
      (global.set $startepisode (i32.sub (i32.load8_u (call $argv (i32.add (local.get $p) (i32.const 1)))) (i32.const 48)))
      (global.set $startmap (i32.const 1))
      (global.set $autostart (i32.const 1))))
  (local.set $p (call $M_CheckParmWithArgs (i32.const @STR_OPT_TIMER) (i32.const 1)))
  (if (i32.and (i32.ne (local.get $p) (i32.const 0)) (i32.ne (global.get $deathmatch) (i32.const 0)))
    (then (global.set $timelimit (call $atoi (call $argv (i32.add (local.get $p) (i32.const 1)))))))
  (if (i32.and (i32.ne (call $M_CheckParm (i32.const @STR_OPT_AVG)) (i32.const 0)) (i32.ne (global.get $deathmatch) (i32.const 0)))
    (then (global.set $timelimit (i32.const 20))))
  (local.set $p (call $M_CheckParmWithArgs (i32.const @STR_OPT_WARP) (i32.const 1)))
  (if (local.get $p)
    (then
      (if (global.get $commercial)
        (then (global.set $startmap (call $atoi (call $argv (i32.add (local.get $p) (i32.const 1))))))
        (else
          (global.set $startepisode (i32.sub (i32.load8_u (call $argv (i32.add (local.get $p) (i32.const 1)))) (i32.const 48)))
          (if (i32.lt_s (i32.add (local.get $p) (i32.const 2)) (global.get $myargc))
            (then (global.set $startmap (i32.sub (i32.load8_u (call $argv (i32.add (local.get $p) (i32.const 2)))) (i32.const 48))))
            (else (global.set $startmap (i32.const 1))))))
      (global.set $autostart (i32.const 1))))
  (local.set $p (call $M_CheckParmWithArgs (i32.const @STR_OPT_DUP) (i32.const 1)))
  (if (local.get $p)
    (then
      (global.set $ticdup (call $atoi (call $argv (i32.add (local.get $p) (i32.const 1)))))
      (if (i32.lt_s (global.get $ticdup) (i32.const 1)) (then (call $I_Error (i32.const @STR_BADDUP)))))))
(; str OPT_NOMONSTERS "-nomonsters" ;)
(; str OPT_RESPAWN "-respawn" ;)
(; str OPT_FAST "-fast" ;)
(; str OPT_DEVPARM "-devparm" ;)
(; str OPT_NODRAW "-nodraw" ;)
(; str OPT_DEATHMATCH "-deathmatch" ;)
(; str OPT_ALTDEATH "-altdeath" ;)
(; str OPT_TURBO "-turbo" ;)
(; str OPT_SKILL "-skill" ;)
(; str OPT_EPISODE "-episode" ;)
(; str OPT_TIMER "-timer" ;)
(; str OPT_AVG "-avg" ;)
(; str OPT_WARP "-warp" ;)
(; str OPT_DUP "-dup" ;)
(; str BADDUP "-dup must be at least 1" ;)
(; str OPT_PLAYDEMO "-playdemo" ;)
(; str OPT_TIMEDEMO "-timedemo" ;)
(; str OPT_LOADGAME "-loadgame" ;)
(; str OPT_RECORD "-record" ;)
(; str OPT_MAXDEMO "-maxdemo" ;)
(; str OPT_IWAD "-iwad" ;)

;; glue: a recording name: the word up to a dot, in upper case, at most 8 characters
(func $demo_lumpname (param $s i32) (result i32)
  (local $d i32) (local $i i32) (local $c i32) (local $b i32)
  (local.set $d (i32.const 0x4C0300))
  (local.set $b (call $basename_lower (local.get $s)))
  (block $x (loop $l
    (local.set $c (i32.load8_u (i32.add (local.get $b) (local.get $i))))
    (br_if $x (i32.or (i32.eqz (local.get $c)) (i32.eq (local.get $c) (i32.const 46))))
    (br_if $x (i32.ge_s (local.get $i) (i32.const 8)))
    (i32.store8 (i32.add (local.get $d) (local.get $i)) (call $toupper (local.get $c)))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br $l)))
  (i32.store8 (i32.add (local.get $d) (local.get $i)) (i32.const 0))
  (local.get $d))

;; spec 01 §1.1: the order of the start. The host has loaded the game file with wad_add and written the words with args_buf
(func $D_DoomMain (export "start") (param $arglen i32) (result i32)
  (local $p i32)
  (call $set_args (local.get $arglen))
  (local.set $p (call $M_CheckParmWithArgs (i32.const @STR_OPT_IWAD) (i32.const 1)))
  (if (local.get $p) (then (global.set $iwadname (call $argv (i32.add (local.get $p) (i32.const 1))))))
  (call $M_LoadDefaults)
  (call $D_IdentifyVersion)
  (call $cheat_init)
  (call $D_ApplyDehacked)
  (call $D_ReadOptions)
  (call $R_InitData)
  (call $P_InitEnemyTables)
  (call $P_InitSwitchList)
  (call $P_InitPicAnims)
  (call $R_Init)
  (call $S_Init (global.get $sfxVolume) (global.get $musicVolume))
  (call $UI_Init)
  (call $C_Init)
  ;; spec 01 §10: a single computer: player 0 is in the game, as the local player
  (call $set_ingame (i32.const 0) (i32.const 1))
  ;; step 5: what to begin with
  (local.set $p (call $M_CheckParmWithArgs (i32.const @STR_OPT_RECORD) (i32.const 1)))
  (if (local.get $p)
    (then
      (call $G_RecordDemo (if (result i32) (call $M_CheckParmWithArgs (i32.const @STR_OPT_MAXDEMO) (i32.const 1))
        (then (call $atoi (call $argv (i32.add (call $M_CheckParm (i32.const @STR_OPT_MAXDEMO)) (i32.const 1))))) (else (i32.const 128))))
      (global.set $autostart (i32.const 1))))
  (local.set $p (call $M_CheckParmWithArgs (i32.const @STR_OPT_PLAYDEMO) (i32.const 1)))
  (if (local.get $p)
    (then
      (global.set $singledemo (i32.const 1))
      (call $G_DeferedPlayDemo (call $demo_lumpname (call $argv (i32.add (local.get $p) (i32.const 1)))))
      (return (i32.const 1))))
  (local.set $p (call $M_CheckParmWithArgs (i32.const @STR_OPT_TIMEDEMO) (i32.const 1)))
  (if (local.get $p)
    (then
      (global.set $timingdemo (i32.const 1))
      (global.set $singletics (i32.const 1))
      (call $G_DeferedPlayDemo (call $demo_lumpname (call $argv (i32.add (local.get $p) (i32.const 1)))))
      (return (i32.const 1))))
  (local.set $p (call $M_CheckParmWithArgs (i32.const @STR_OPT_LOADGAME) (i32.const 1)))
  (if (local.get $p)
    (then (call $G_LoadGame (call $atoi (call $argv (i32.add (local.get $p) (i32.const 1)))))))
  (if (i32.ne (global.get $gameaction) (i32.const @GA_LOADGAME))
    (then
      (if (i32.or (global.get $autostart) (global.get $netgame))
        (then (call $G_InitNew (global.get $startskill) (global.get $startepisode) (global.get $startmap)))
        (else (call $D_StartTitle)))))
  (if (call $M_CheckParmWithArgs (i32.const @STR_OPT_RECORD) (i32.const 1)) (then (call $G_BeginRecording)))
  (i32.const 1))

;; spec 01 §7.1: leaving the program. The host sees quit_flag after the trap
(func $I_Quit
  (call $M_SaveDefaults)
  (global.set $quit_flag (i32.const 1))
  (unreachable))

;; spec 12 §6: before a saved game is read, the level's thinkers are forgotten
(func $P_ResetThinkerList (call $P_InitThinkers))

;; ---------------------------------------------------------------- reports (spec 01 §2.1)
;; glue: the host posts a report; a full ring counts as empty
(func $D_PostEvent (export "post_event") (param $type i32) (param $d1 i32) (param $d2 i32) (param $d3 i32)
  (local $e i32)
  (if (i32.and (global.get $commercial) (i32.lt_s (call $W_CheckNumForName (i32.const @STR_MAP01)) (i32.const 0))) (then (return)))
  ;; both Ctrl, Alt and Shift keys count as one: the host sends the right-hand codes
  (local.set $e (i32.add (global.get $events) (i32.shl (global.get $eventhead) (i32.const 4))))
  (i32.store (local.get $e) (local.get $type))
  (i32.store offset=4 (local.get $e) (local.get $d1))
  (i32.store offset=8 (local.get $e) (local.get $d2))
  (i32.store offset=12 (local.get $e) (local.get $d3))
  (global.set $eventhead (i32.and (i32.add (global.get $eventhead) (i32.const 1)) (i32.const 63))))

;; spec 01 §2.2: who gets the waiting reports
(func $D_ProcessEvents
  (local $e i32)
  (block $b (loop $l
    (br_if $b (i32.eq (global.get $eventtail) (global.get $eventhead)))
    (local.set $e (i32.add (global.get $events) (i32.shl (global.get $eventtail) (i32.const 4))))
    (global.set $eventtail (i32.and (i32.add (global.get $eventtail) (i32.const 1)) (i32.const 63)))
    (if (i32.eqz (call $C_Responder (local.get $e)))
      (then (if (i32.eqz (call $M_Responder (local.get $e)))
        (then (drop (call $G_Responder (local.get $e)))))))
    (br $l))))

;; ---------------------------------------------------------------- time keeping (spec 01 §3.5, VARIANT-companion §2)
(global $realtics (mut i32) (i32.const 0))
(global $t0 (mut f64) (f64.const -1))
(global $last_ms (mut f64) (f64.const 0))
(global $lastreal (mut i32) (i32.const 0))
(global $world_ms (mut f64) (f64.const 0))
(global $lastworld (mut i32) (i32.const 0))
(global $wiping (export "wiping") (mut i32) (i32.const 0))
(global $wipe_last (mut i32) (i32.const 0))
(global $first_group (mut i32) (i32.const 1))
(global $has_focus (mut i32) (i32.const 1))
(global $held (export "held") (mut i32) (i32.const 0))
(global $level_pic_ok (mut i32) (i32.const 0))   ;; a level picture after its first tic is complete
(global $ran_tics (mut i32) (i32.const 0))

;; glue: focus of the page
(func (export "set_focus") (param $f i32) (global.set $has_focus (local.get $f)))

;; glue: the clock of the host in milliseconds
(func $now_step (param $now f64) (result i32)
  (i32.trunc_sat_f64_s (f64.div (f64.mul (f64.sub (local.get $now) (global.get $t0)) (f64.const 35)) (f64.const 1000))))

;; spec 01 §3.5: one command for a new world time step, unless too many wait
(func $make_command (param $limit i32)
  (if (i32.ge_s (i32.sub (global.get $maketic) (i32.div_u (global.get $gametic) (global.get $ticdup))) (local.get $limit)) (then (return)))
  (call $G_BuildTiccmd (i32.add (global.get $localcmds) (i32.shl (i32.and (global.get $maketic) (i32.const 127)) (i32.const 3))))
  (global.set $maketic (i32.add (global.get $maketic) (i32.const 1))))

;; spec 01 §3.1: one tic, with the title loop's step first
(func $run_tic
  (if (global.get $advancedemo) (then (call $D_DoAdvanceDemo)))
  (call $G_Ticker)
  (global.set $gametic (i32.add (global.get $gametic) (i32.const 1)))
  (global.set $ran_tics (i32.add (global.get $ran_tics) (i32.const 1))))

;; VARIANT-companion §2: may the world be held now
(func $hold_wanted (result i32)
  (if (global.get $has_focus) (then (return (i32.const 0))))
  (if (i32.eqz (call $C_HoldAllowed)) (then (return (i32.const 0))))
  (if (global.get $held) (then (return (i32.const 1))))
  ;; a hold never begins before the level has been seen
  (i32.and (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL)) (global.get $level_pic_ok)))

;; spec 01 §3.5 and VARIANT-companion §2: the host calls this for every animation frame or timer; result 1 if a new picture is ready
(func $D_Frame (export "frame") (param $now f64) (result i32)
  (local $step i32) (local $n i32) (local $rate i32) (local $wstep i32) (local $limit i32) (local $catch i32) (local $draw i32) (local $dt f64)
  (if (i32.or (global.get $quit_flag) (global.get $fatal_flag)) (then (return (i32.const 0))))
  (if (f64.lt (global.get $t0) (f64.const 0))
    (then (global.set $t0 (local.get $now)) (global.set $last_ms (local.get $now))))
  (local.set $dt (f64.sub (local.get $now) (global.get $last_ms)))
  (if (f64.lt (local.get $dt) (f64.const 0)) (then (local.set $dt (f64.const 0))))
  (global.set $last_ms (local.get $now))
  (local.set $step (call $now_step (local.get $now)))
  (global.set $realtics (local.get $step))
  ;; a screen melt runs at its normal speed; no tics, no commands
  (if (global.get $wiping)
    (then
      (local.set $n (i32.sub (local.get $step) (global.get $wipe_last)))
      (if (i32.le_s (local.get $n) (i32.const 0)) (then (return (i32.const 0))))
      (global.set $wipe_last (local.get $step))
      (if (call $D_WipeStep (local.get $n))
        (then
          (global.set $wiping (i32.const 0))
          (global.set $lastreal (local.get $step))
          (if (i32.and (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL)) (i32.gt_s (global.get $leveltime) (i32.const 0)))
            (then (global.set $level_pic_ok (i32.const 1))))))
      (call $I_FinishUpdate)
      (return (i32.const 1))))
  ;; held world
  (if (call $hold_wanted)
    (then (if (i32.eqz (global.get $held))
      (then
        (global.set $held (i32.const 1))
        (call $G_ClearInput)
        (global.set $maketic (i32.div_u (global.get $gametic) (global.get $ticdup))))))
    (else (global.set $held (i32.const 0))))
  ;; world speed: thousandths of the normal speed
  (local.set $rate (call $C_WorldRate))
  (if (global.get $held) (then (local.set $rate (i32.const 0))))
  (local.set $catch (call $C_CatchupLeft))
  (local.set $limit (i32.const 3))
  (if (i32.gt_s (local.get $catch) (i32.const 0)) (then (local.set $limit (local.get $catch))))
  (if (i32.eq (local.get $rate) (i32.const 1000))
    (then (global.set $world_ms (f64.add (global.get $world_ms) (local.get $dt))))
    (else (global.set $world_ms (f64.add (global.get $world_ms) (f64.div (f64.mul (local.get $dt) (f64.convert_i32_s (local.get $rate))) (f64.const 1000))))))
  (local.set $wstep (i32.trunc_sat_f64_s (f64.div (f64.mul (global.get $world_ms) (f64.const 35)) (f64.const 1000))))
  ;; time that passes beyond what can wait is lost, not caught up (except while an order runs)
  (if (i32.gt_s (i32.sub (local.get $wstep) (global.get $lastworld)) (i32.add (local.get $limit) (i32.const 1)))
    (then (global.set $lastworld (i32.sub (local.get $wstep) (i32.add (local.get $limit) (i32.const 1))))))
  ;; reports and the menu: 35 times a second at every world speed
  (local.set $n (i32.sub (local.get $step) (global.get $lastreal)))
  (if (i32.gt_s (local.get $n) (i32.const 35)) (then (local.set $n (i32.const 35))))
  (global.set $lastreal (local.get $step))
  (block $b (loop $l
    (br_if $b (i32.le_s (local.get $n) (i32.const 0)))
    (call $D_ProcessEvents)
    (call $M_Ticker)
    (call $C_RealStep)
    (local.set $n (i32.sub (local.get $n) (i32.const 1)))
    (br $l)))
  ;; commands follow the world speed; each is run as soon as it is made
  (global.set $ran_tics (i32.const 0))
  (block $b2 (loop $l2
    (br_if $b2 (i32.ge_s (global.get $lastworld) (local.get $wstep)))
    (global.set $lastworld (i32.add (global.get $lastworld) (i32.const 1)))
    (call $make_command (local.get $limit))
    (block $b3 (loop $l3
      (br_if $b3 (i32.ge_s (i32.div_u (global.get $gametic) (global.get $ticdup)) (global.get $maketic)))
      (call $run_tic)
      (br_if $b2 (i32.or (global.get $quit_flag) (global.get $fatal_flag)))
      (if (call $C_AfterTic)
        (then
          (global.set $maketic (i32.div_u (global.get $gametic) (global.get $ticdup)))
          (global.set $lastworld (local.get $wstep))
          (br $b2)))
      (br $l3)))
    ;; the limits may change after a tic
    (local.set $catch (call $C_CatchupLeft))
    (local.set $limit (i32.const 3))
    (if (i32.gt_s (local.get $catch) (i32.const 0)) (then (local.set $limit (local.get $catch))))
    (if (i32.eqz (call $C_WorldRate)) (then (global.set $lastworld (local.get $wstep)) (br $b2)))
    (br $l2)))
  (local.set $draw (i32.ne (global.get $ran_tics) (i32.const 0)))
  (if (i32.and (global.get $first_group) (local.get $draw))
    (then (global.set $first_group (i32.const 0)) (return (i32.const 0))))
  (if (i32.eqz (local.get $draw))
    (then
      (if (i32.eqz (call $C_RedrawWanted)) (then (return (i32.const 0))))))
  (if (global.get $nodrawers) (then (return (i32.const 0))))
  (if (global.get $ran_tics) (then (call $S_UpdateSounds (i32.load offset=@PL_MO (call $player (global.get $consoleplayer))))))
  (call $present_picture (local.get $step))
  (i32.const 1))

;; glue: draw the picture, starting a melt if one is due
(func $present_picture (param $step i32)
  (if (call $D_Display)
    (then
      (global.set $wiping (i32.const 1))
      (global.set $level_pic_ok (i32.const 0))
      (global.set $wipe_last (i32.sub (local.get $step) (i32.const 1)))
      (return)))
  (if (i32.and (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL)) (i32.gt_s (global.get $leveltime) (i32.const 0)))
    (then (global.set $level_pic_ok (i32.const 1))))
  (call $I_FinishUpdate))

;; spec 01 §3.6: without a clock, one command and one tic per repetition (used by -timedemo and the test player).
;; The melt is finished at once; result 1 if a picture was drawn
(func $D_SingleTic (export "single_tic") (param $now f64) (result i32)
  (if (i32.or (global.get $quit_flag) (global.get $fatal_flag)) (then (return (i32.const 0))))
  (if (f64.lt (global.get $t0) (f64.const 0)) (then (global.set $t0 (local.get $now))))
  (global.set $realtics (call $now_step (local.get $now)))
  (call $D_ProcessEvents)
  (call $G_BuildTiccmd (i32.add (global.get $localcmds) (i32.shl (i32.and (global.get $maketic) (i32.const 127)) (i32.const 3))))
  (global.set $maketic (i32.add (global.get $maketic) (i32.const 1)))
  (call $M_Ticker)
  (call $run_tic)
  (if (global.get $nodrawers) (then (return (i32.const 0))))
  (call $S_UpdateSounds (i32.load offset=@PL_MO (call $player (global.get $consoleplayer))))
  (if (call $D_Display)
    (then
      (block $d (loop $l
        (br_if $d (call $D_WipeStep (i32.const 1)))
        (br $l)))))
  (call $I_FinishUpdate)
  (i32.const 1))

;; glue: the 320×200 picture as RGBA through the current palette and brightness
(func $I_FinishUpdate
  (local $pal i32) (local $src i32) (local $dst i32) (local $end i32) (local $c i32) (local $g i32)
  (local.set $pal (call $V_PaletteRGB))
  (local.set $src (i32.const @SCREENS))
  (local.set $dst (i32.const @RGBA_BUF))
  (local.set $end (i32.add (local.get $src) (i32.const 64000)))
  (block $b (loop $l
    (br_if $b (i32.ge_u (local.get $src) (local.get $end)))
    (local.set $c (i32.mul (i32.load8_u (local.get $src)) (i32.const 3)))
    (local.set $c (i32.add (local.get $pal) (local.get $c)))
    (i32.store (local.get $dst)
      (i32.or (i32.or (i32.load8_u (local.get $c)) (i32.shl (i32.load8_u offset=1 (local.get $c)) (i32.const 8)))
              (i32.or (i32.shl (i32.load8_u offset=2 (local.get $c)) (i32.const 16)) (i32.const 0xFF000000))))
    (local.set $src (i32.add (local.get $src) (i32.const 1)))
    (local.set $dst (i32.add (local.get $dst) (i32.const 4)))
    (br $l))))
;; spec 01 §3.5, VARIANT-companion §2
(func (export "rgba_ptr") (result i32) (i32.const @RGBA_BUF))
