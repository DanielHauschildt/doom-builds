;; ===== 10_game: world state, level loading, player, monsters, weapons, doors, pickups =====
;; map cells: 64x64, 8 bytes: +0 wall tex, +1 kind (0 empty 1 wall 2 door 3 red gate 4 blue gate 5 gold gate 6 exit 7 secret),
;; +2 floor flat, +3 ceiling flat, +4 light (0 bright..31 dark), +5 flags (1 lava, 2 water, 4 seen), +6 door index
(global $MAPC i32 (i32.const 0x160000))
(global $DOORS i32 (i32.const 0x169000))   ;; 32 B: +0 cx +4 cy +8 state +12 timer +16 open f64 +24 kind +28 axis
(global $ENTS i32 (i32.const 0x16A000))    ;; 128 B each, 256
(global $MINFO i32 (i32.const 0x172000))   ;; monster info, 64 B per kind (4 kinds)
(global $MAXENTS i32 (i32.const 256))
(global $mw (mut i32) (i32.const 32)) (global $mh (mut i32) (i32.const 22))
(global $ndoors (mut i32) (i32.const 0))
(global $nents (mut i32) (i32.const 0))
(global $base_light (mut i32) (i32.const 12))
;; entity fields: +0 type +4 state +8 x +16 y +24 z +32 angle +40 vx +48 vy +56 health +60 timer +64 sprite
;; +68 cooldown +72 flags +76 owner +80 radius +88 anim +92 flash +96 vz +104 phase +108 dmg +112 scale f64 +120 aux
(global $EF_SOLID i32 (i32.const 1)) (global $EF_SHOOT i32 (i32.const 2)) (global $EF_KILL i32 (i32.const 4))
(global $EF_ITEM i32 (i32.const 8)) (global $EF_FLY i32 (i32.const 16)) (global $EF_GLOW i32 (i32.const 32))
(global $EF_AMBUSH i32 (i32.const 64))

;; player
(global $px (mut f64) (f64.const 0)) (global $py (mut f64) (f64.const 0)) (global $pa (mut f64) (f64.const 0))
(global $pvx (mut f64) (f64.const 0)) (global $pvy (mut f64) (f64.const 0))
(global $p_health (mut i32) (i32.const 100)) (global $p_armor (mut i32) (i32.const 0))
(global $p_ammo0 (mut i32) (i32.const 40)) (global $p_ammo1 (mut i32) (i32.const 0)) (global $p_ammo2 (mut i32) (i32.const 0))
(global $p_weapons (mut i32) (i32.const 3)) (global $p_weapon (mut i32) (i32.const 1)) (global $p_pending (mut i32) (i32.const -1))
(global $p_wstate (mut i32) (i32.const 0)) (global $p_wtimer (mut i32) (i32.const 0)) (global $p_wframe (mut i32) (i32.const 0))
(global $p_keys (mut i32) (i32.const 0)) (global $p_dead (mut i32) (i32.const 0)) (global $p_deadtimer (mut i32) (i32.const 0))
(global $p_dmgflash (mut i32) (i32.const 0)) (global $p_bonusflash (mut i32) (i32.const 0))
(global $p_bob (mut f64) (f64.const 0)) (global $p_bobamp (mut f64) (f64.const 0))
(global $p_kills (mut i32) (i32.const 0)) (global $p_items (mut i32) (i32.const 0)) (global $p_secrets (mut i32) (i32.const 0))
(global $p_usedown (mut i32) (i32.const 0)) (global $p_hurtdir (mut f64) (f64.const 0))
(global $tot_kills (mut i32) (i32.const 0)) (global $tot_items (mut i32) (i32.const 0)) (global $tot_secrets (mut i32) (i32.const 0))
(global $level (mut i32) (i32.const 1)) (global $level_tics (mut i32) (i32.const 0))
(global $level_state (mut i32) (i32.const 0)) (global $exit_timer (mut i32) (i32.const 0))
(global $skill (mut i32) (i32.const 1))
(global $noise (mut i32) (i32.const 0))
(global $msg_ptr (mut i32) (i32.const 0)) (global $msg_timer (mut i32) (i32.const 0))
;; inventory saved at level start (restart after death)
(global $s_health (mut i32) (i32.const 100)) (global $s_armor (mut i32) (i32.const 0))
(global $s_ammo0 (mut i32) (i32.const 40)) (global $s_ammo1 (mut i32) (i32.const 0)) (global $s_ammo2 (mut i32) (i32.const 0))
(global $s_weapons (mut i32) (i32.const 3)) (global $s_weapon (mut i32) (i32.const 1))
;; this tic's command
(global $cmd_buttons (mut i32) (i32.const 0)) (global $cmd_weapon (mut i32) (i32.const 0)) (global $cmd_turn (mut i32) (i32.const 0))
(global $B_FWD i32 (i32.const 1)) (global $B_BACK i32 (i32.const 2)) (global $B_LEFT i32 (i32.const 4)) (global $B_RIGHT i32 (i32.const 8))
(global $B_SLEFT i32 (i32.const 16)) (global $B_SRIGHT i32 (i32.const 32)) (global $B_FIRE i32 (i32.const 64)) (global $B_USE i32 (i32.const 128))
(global $B_RUN i32 (i32.const 256))

;; ---- messages ----
(data (i32.const 0xA000) "A CLUMP OF GLOWMOSS. +10 HEALTH\00")
(data (i32.const 0xA020) "A HEART CRYSTAL! +40 HEALTH\00")
(data (i32.const 0xA040) "A JAR OF EMBERS\00")
(data (i32.const 0xA060) "A POUCH OF SHARDS\00")
(data (i32.const 0xA080) "A STORM CORE\00")
(data (i32.const 0xA0A0) "THE RED EMBER KEY\00")
(data (i32.const 0xA0C0) "THE BLUE EMBER KEY\00")
(data (i32.const 0xA0E0) "THE GOLD EMBER KEY\00")
(data (i32.const 0xA100) "A BASALT PLATE. ARMOR 100\00")
(data (i32.const 0xA120) "THE SCATTER CANNON!\00")
(data (i32.const 0xA140) "THE ARC LANCE!\00")
(data (i32.const 0xA160) "LANTERN OIL: THE MINE IS REVEALED\00")
(data (i32.const 0xA180) "THIS GATE NEEDS THE RED KEY\00")
(data (i32.const 0xA1A0) "THIS GATE NEEDS THE BLUE KEY\00")
(data (i32.const 0xA1C0) "THIS GATE NEEDS THE GOLD KEY\00")
(data (i32.const 0xA1E0) "A HIDDEN PASSAGE!\00")
(data (i32.const 0xA200) "THE BRAZIER BLAZES AGAIN!\00")
(data (i32.const 0xA220) "YOU NEED MORE AMMO\00")
(data (i32.const 0xA240) "THE DEEP HAS TAKEN YOU. PRESS USE\00")

(func $msg (param $p i32) (global.set $msg_ptr (local.get $p)) (global.set $msg_timer (i32.const 105)))

;; ---- cells ----
(func $cell (param $x i32) (param $y i32) (result i32)
  (i32.add (global.get $MAPC) (i32.shl (i32.add (i32.shl (i32.and (local.get $y) (i32.const 63)) (i32.const 6)) (i32.and (local.get $x) (i32.const 63))) (i32.const 3))))
(func $in_map (param $x i32) (param $y i32) (result i32)
  (i32.and (i32.lt_u (local.get $x) (global.get $mw)) (i32.lt_u (local.get $y) (global.get $mh))))
(func $door_of (param $c i32) (result i32)
  (i32.add (global.get $DOORS) (i32.shl (i32.load8_u offset=6 (local.get $c)) (i32.const 5))))
;; does cell block movement?
(func $cell_blocks (param $x i32) (param $y i32) (result i32)
  (local $c i32) (local $k i32)
  (if (i32.eqz (call $in_map (local.get $x) (local.get $y))) (then (return (i32.const 1))))
  (local.set $c (call $cell (local.get $x) (local.get $y)))
  (local.set $k (i32.load8_u offset=1 (local.get $c)))
  (if (i32.eqz (local.get $k)) (then (return (i32.const 0))))
  (if (i32.or (i32.eq (local.get $k) (i32.const 1)) (i32.eq (local.get $k) (i32.const 6))) (then (return (i32.const 1))))
  (f64.lt (f64.load offset=16 (call $door_of (local.get $c))) (f64.const 0.85)))
;; does cell block sight?
(func $cell_opaque (param $x i32) (param $y i32) (result i32)
  (local $c i32) (local $k i32)
  (if (i32.eqz (call $in_map (local.get $x) (local.get $y))) (then (return (i32.const 1))))
  (local.set $c (call $cell (local.get $x) (local.get $y)))
  (local.set $k (i32.load8_u offset=1 (local.get $c)))
  (if (i32.eqz (local.get $k)) (then (return (i32.const 0))))
  (if (i32.or (i32.eq (local.get $k) (i32.const 1)) (i32.eq (local.get $k) (i32.const 6))) (then (return (i32.const 1))))
  (f64.lt (f64.load offset=16 (call $door_of (local.get $c))) (f64.const 0.5)))

;; ---- entities ----
(func $ent (param $i i32) (result i32) (i32.add (global.get $ENTS) (i32.shl (local.get $i) (i32.const 7))))
(func $spawn (param $type i32) (param $x f64) (param $y f64) (result i32)
  (local $i i32) (local $e i32)
  (block $found (loop $l
    (br_if $found (i32.ge_s (local.get $i) (global.get $MAXENTS)))
    (br_if $found (i32.eqz (i32.load (call $ent (local.get $i)))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
  (if (i32.ge_s (local.get $i) (global.get $MAXENTS)) (then (return (i32.const -1))))
  (local.set $e (call $ent (local.get $i)))
  (memory.fill (local.get $e) (i32.const 0) (i32.const 128))
  (i32.store (local.get $e) (local.get $type))
  (f64.store offset=8 (local.get $e) (local.get $x))
  (f64.store offset=16 (local.get $e) (local.get $y))
  (f64.store offset=80 (local.get $e) (f64.const 0.25))
  (f64.store offset=112 (local.get $e) (f64.const 1))
  (i32.store offset=76 (local.get $e) (i32.const -2))
  (i32.store offset=104 (local.get $e) (call $rand))
  (if (i32.ge_s (local.get $i) (global.get $nents)) (then (global.set $nents (i32.add (local.get $i) (i32.const 1)))))
  (local.get $i))
(func $mi (param $kind i32) (param $f i32) (result i32)
  (i32.load (i32.add (i32.add (global.get $MINFO) (i32.shl (local.get $kind) (i32.const 6))) (i32.shl (local.get $f) (i32.const 2)))))
;; monster info fields: 0 health 1 speed(1/1000) 2 radius(1/1000) 3 sprite base 4 melee min 5 melee max 6 missile type
;; 7 cooldown 8 pain chance 9 alert sound 10 attack sound 11 flying 12 scale(1/100) 13 sight range
(func $set_mi (param $k i32) (param $hp i32) (param $sp i32) (param $r i32) (param $spr i32) (param $mn i32) (param $mx i32)
  (param $mis i32) (param $cd i32) (param $pc i32) (param $al i32) (param $at i32) (param $fly i32) (param $sc i32)
  (local $p i32)
  (local.set $p (i32.add (global.get $MINFO) (i32.shl (local.get $k) (i32.const 6))))
  (i32.store (local.get $p) (local.get $hp)) (i32.store offset=4 (local.get $p) (local.get $sp))
  (i32.store offset=8 (local.get $p) (local.get $r)) (i32.store offset=12 (local.get $p) (local.get $spr))
  (i32.store offset=16 (local.get $p) (local.get $mn)) (i32.store offset=20 (local.get $p) (local.get $mx))
  (i32.store offset=24 (local.get $p) (local.get $mis)) (i32.store offset=28 (local.get $p) (local.get $cd))
  (i32.store offset=32 (local.get $p) (local.get $pc)) (i32.store offset=36 (local.get $p) (local.get $al))
  (i32.store offset=40 (local.get $p) (local.get $at)) (i32.store offset=44 (local.get $p) (local.get $fly))
  (i32.store offset=48 (local.get $p) (local.get $sc)))
(func $G_Init
  ;;          kind hp  speed rad spr mn mx mis cd  pc  al at fly scale
  (call $set_mi (i32.const 0) (i32.const 40) (i32.const 52) (i32.const 280) (i32.const 0) (i32.const 6) (i32.const 12) (i32.const 0) (i32.const 30) (i32.const 170) (i32.const 10) (i32.const 27) (i32.const 0) (i32.const 80))
  (call $set_mi (i32.const 1) (i32.const 60) (i32.const 0) (i32.const 320) (i32.const 8) (i32.const 0) (i32.const 0) (i32.const 20) (i32.const 55) (i32.const 100) (i32.const 11) (i32.const 11) (i32.const 0) (i32.const 90))
  (call $set_mi (i32.const 2) (i32.const 50) (i32.const 66) (i32.const 300) (i32.const 16) (i32.const 0) (i32.const 0) (i32.const 21) (i32.const 45) (i32.const 180) (i32.const 12) (i32.const 12) (i32.const 1) (i32.const 90))
  (call $set_mi (i32.const 3) (i32.const 450) (i32.const 32) (i32.const 480) (i32.const 24) (i32.const 20) (i32.const 35) (i32.const 22) (i32.const 40) (i32.const 30) (i32.const 13) (i32.const 13) (i32.const 0) (i32.const 140)))

;; sound from a world position
(func $snd_at (param $id i32) (param $x f64) (param $y f64)
  (local $dx f64) (local $dy f64) (local $d f64) (local $v f64) (local $a f64)
  (local.set $dx (f64.sub (local.get $x) (global.get $px)))
  (local.set $dy (f64.sub (local.get $y) (global.get $py)))
  (local.set $d (f64.sqrt (f64.add (f64.mul (local.get $dx) (local.get $dx)) (f64.mul (local.get $dy) (local.get $dy)))))
  (local.set $v (f64.sub (f64.const 1) (f64.div (local.get $d) (f64.const 18))))
  (if (f64.le (local.get $v) (f64.const 0.02)) (then (return)))
  (local.set $a (f64.sub (call $atan2 (local.get $dy) (local.get $dx)) (global.get $pa)))
  (call $S_Play (local.get $id) (i32.trunc_f64_s (f64.mul (f64.const 255) (local.get $v)))
    (f64.mul (call $sin (local.get $a)) (f64.const 0.8))))
(func $snd (param $id i32) (call $S_Play (local.get $id) (i32.const 255) (f64.const 0)))

;; ---- level loading ----
(func $lvl_hdr (param $n i32) (result i32) (i32.add (i32.const 0x8000) (i32.mul (i32.sub (local.get $n) (i32.const 1)) (i32.const 48))))
(func $wall_tex_of (param $ch i32) (result i32)
  ;; returns texture slot for wall characters, -1 if not a wall char
  (if (i32.eq (local.get $ch) (i32.const 35)) (then (return (i32.load offset=20 (call $lvl_hdr (global.get $level))))))
  (if (i32.eq (local.get $ch) (i32.const 66)) (then (return (i32.const 1))))   ;; B
  (if (i32.eq (local.get $ch) (i32.const 75)) (then (return (i32.const 2))))   ;; K
  (if (i32.eq (local.get $ch) (i32.const 67)) (then (return (i32.const 3))))   ;; C
  (if (i32.eq (local.get $ch) (i32.const 84)) (then (return (i32.const 10))))  ;; T
  (if (i32.eq (local.get $ch) (i32.const 77)) (then (return (i32.const 11))))  ;; M
  (if (i32.eq (local.get $ch) (i32.const 80)) (then (return (i32.const 12))))  ;; P
  (if (i32.eq (local.get $ch) (i32.const 81)) (then (return (i32.const 0))))   ;; Q
  (i32.const -1))
(func $add_door (param $x i32) (param $y i32) (param $kind i32) (param $tex i32)
  (local $c i32) (local $d i32)
  (local.set $c (call $cell (local.get $x) (local.get $y)))
  (i32.store8 (local.get $c) (local.get $tex))
  (i32.store8 offset=1 (local.get $c) (local.get $kind))
  (i32.store8 offset=6 (local.get $c) (global.get $ndoors))
  (local.set $d (i32.add (global.get $DOORS) (i32.shl (global.get $ndoors) (i32.const 5))))
  (i32.store (local.get $d) (local.get $x)) (i32.store offset=4 (local.get $d) (local.get $y))
  (i32.store offset=8 (local.get $d) (i32.const 0)) (f64.store offset=16 (local.get $d) (f64.const 0))
  (i32.store offset=24 (local.get $d) (local.get $kind))
  (global.set $ndoors (i32.add (global.get $ndoors) (i32.const 1))))
;; spawn a thing for a map character; returns 1 if handled
(func $spawn_char (param $ch i32) (param $x i32) (param $y i32)
  (local $t i32) (local $fx f64) (local $fy f64) (local $e i32) (local $i i32) (local $k i32)
  (local.set $fx (f64.add (f64.convert_i32_s (local.get $x)) (f64.const 0.5)))
  (local.set $fy (f64.add (f64.convert_i32_s (local.get $y)) (f64.const 0.5)))
  (local.set $t (i32.const 0))
  (block $b
    (if (i32.eq (local.get $ch) (i32.const 122)) (then (local.set $t (i32.const 10)) (br $b))) ;; z
    (if (i32.eq (local.get $ch) (i32.const 115)) (then (local.set $t (i32.const 11)) (br $b))) ;; s
    (if (i32.eq (local.get $ch) (i32.const 109)) (then (local.set $t (i32.const 12)) (br $b))) ;; m
    (if (i32.eq (local.get $ch) (i32.const 87)) (then (local.set $t (i32.const 13)) (br $b)))  ;; W
    (if (i32.eq (local.get $ch) (i32.const 43)) (then (local.set $t (i32.const 40)) (br $b)))  ;; +
    (if (i32.eq (local.get $ch) (i32.const 72)) (then (local.set $t (i32.const 41)) (br $b)))  ;; H
    (if (i32.eq (local.get $ch) (i32.const 101)) (then (local.set $t (i32.const 42)) (br $b))) ;; e
    (if (i32.eq (local.get $ch) (i32.const 104)) (then (local.set $t (i32.const 43)) (br $b))) ;; h
    (if (i32.eq (local.get $ch) (i32.const 99)) (then (local.set $t (i32.const 44)) (br $b)))  ;; c
    (if (i32.eq (local.get $ch) (i32.const 49)) (then (local.set $t (i32.const 45)) (br $b)))  ;; 1
    (if (i32.eq (local.get $ch) (i32.const 50)) (then (local.set $t (i32.const 46)) (br $b)))  ;; 2
    (if (i32.eq (local.get $ch) (i32.const 51)) (then (local.set $t (i32.const 47)) (br $b)))  ;; 3
    (if (i32.eq (local.get $ch) (i32.const 97)) (then (local.set $t (i32.const 48)) (br $b)))  ;; a
    (if (i32.eq (local.get $ch) (i32.const 52)) (then (local.set $t (i32.const 49)) (br $b)))  ;; 4
    (if (i32.eq (local.get $ch) (i32.const 53)) (then (local.set $t (i32.const 50)) (br $b)))  ;; 5
    (if (i32.eq (local.get $ch) (i32.const 111)) (then (local.set $t (i32.const 51)) (br $b))) ;; o
    (if (i32.eq (local.get $ch) (i32.const 76)) (then (local.set $t (i32.const 60)) (br $b)))  ;; L
    (if (i32.eq (local.get $ch) (i32.const 105)) (then (local.set $t (i32.const 61)) (br $b))) ;; i
    (if (i32.eq (local.get $ch) (i32.const 117)) (then (local.set $t (i32.const 62)) (br $b))) ;; u
    (if (i32.eq (local.get $ch) (i32.const 82)) (then (local.set $t (i32.const 63)) (br $b)))  ;; R
    (if (i32.eq (local.get $ch) (i32.const 110)) (then (local.set $t (i32.const 65)) (br $b))) ;; n
    (if (i32.eq (local.get $ch) (i32.const 121)) (then (local.set $t (i32.const 66)) (br $b))) ;; y
  )
  (if (i32.eqz (local.get $t)) (then (return)))
  (local.set $i (call $spawn (local.get $t) (local.get $fx) (local.get $fy)))
  (if (i32.lt_s (local.get $i) (i32.const 0)) (then (return)))
  (local.set $e (call $ent (local.get $i)))
  (if (i32.lt_u (i32.sub (local.get $t) (i32.const 10)) (i32.const 4)) (then
    (local.set $k (i32.sub (local.get $t) (i32.const 10)))
    (i32.store offset=56 (local.get $e) (call $mi (local.get $k) (i32.const 0)))
    (i32.store offset=72 (local.get $e) (i32.or (i32.or (global.get $EF_SOLID) (global.get $EF_SHOOT))
       (i32.or (global.get $EF_KILL) (select (global.get $EF_FLY) (i32.const 0) (call $mi (local.get $k) (i32.const 11))))))
    (f64.store offset=80 (local.get $e) (f64.div (f64.convert_i32_s (call $mi (local.get $k) (i32.const 2))) (f64.const 1000)))
    (f64.store offset=112 (local.get $e) (f64.div (f64.convert_i32_s (call $mi (local.get $k) (i32.const 12))) (f64.const 100)))
    (f64.store offset=32 (local.get $e) (f64.mul (f64.convert_i32_s (i32.and (call $rand) (i32.const 7))) (f64.const 0.785398)))
    (i32.store offset=68 (local.get $e) (i32.const 20))
    (if (call $mi (local.get $k) (i32.const 11)) (then (f64.store offset=24 (local.get $e) (f64.const 0.3))))
    (global.set $tot_kills (i32.add (global.get $tot_kills) (i32.const 1)))
    (return)))
  (if (i32.lt_u (i32.sub (local.get $t) (i32.const 40)) (i32.const 12)) (then
    (i32.store offset=72 (local.get $e) (global.get $EF_ITEM))
    (f64.store offset=112 (local.get $e) (f64.const 0.5))
    (i32.store offset=64 (local.get $e) (i32.add (local.get $t) (i32.const 8)))
    (global.set $tot_items (i32.add (global.get $tot_items) (i32.const 1)))
    (return)))
  ;; decorations
  (i32.store offset=64 (local.get $e) (local.get $t))
  (f64.store offset=112 (local.get $e) (f64.const 0.9))
  (if (i32.eq (local.get $t) (i32.const 60)) (then (f64.store offset=24 (local.get $e) (f64.const 0.25))))
  (if (i32.or (i32.eq (local.get $t) (i32.const 61)) (i32.or (i32.eq (local.get $t) (i32.const 62)) (i32.or (i32.eq (local.get $t) (i32.const 63)) (i32.eq (local.get $t) (i32.const 66)))))
    (then (i32.store offset=72 (local.get $e) (global.get $EF_SOLID)) (f64.store offset=80 (local.get $e) (f64.const 0.3)))))

;; brighten cells around (x,y): strength s (light steps), radius r cells
(func $add_light (param $x f64) (param $y f64) (param $s f64) (param $r f64)
  (local $i i32) (local $j i32) (local $d f64) (local $c i32) (local $l i32) (local $dx f64) (local $dy f64)
  (local.set $j (i32.const 0))
  (block $dj (loop $lj
    (br_if $dj (i32.ge_s (local.get $j) (global.get $mh)))
    (local.set $i (i32.const 0))
    (block $di (loop $li
      (br_if $di (i32.ge_s (local.get $i) (global.get $mw)))
      (local.set $dx (f64.sub (f64.add (f64.convert_i32_s (local.get $i)) (f64.const 0.5)) (local.get $x)))
      (local.set $dy (f64.sub (f64.add (f64.convert_i32_s (local.get $j)) (f64.const 0.5)) (local.get $y)))
      (local.set $d (f64.sqrt (f64.add (f64.mul (local.get $dx) (local.get $dx)) (f64.mul (local.get $dy) (local.get $dy)))))
      (if (f64.lt (local.get $d) (local.get $r)) (then
        (local.set $c (call $cell (local.get $i) (local.get $j)))
        (local.set $l (i32.sub (i32.load8_u offset=4 (local.get $c))
           (i32.trunc_f64_s (f64.mul (local.get $s) (f64.sub (f64.const 1) (f64.div (local.get $d) (local.get $r)))))))
        (i32.store8 offset=4 (local.get $c) (call $clampi (local.get $l) (i32.const 0) (i32.const 31)))))
      (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $li)))
    (local.set $j (i32.add (local.get $j) (i32.const 1))) (br $lj))))

(func $level_start (param $n i32)
  (local $h i32) (local $rows i32) (local $x i32) (local $y i32) (local $ch i32) (local $c i32) (local $t i32)
  (local $i i32) (local $e i32) (local $d i32) (local $dir i32)
  (global.set $level (local.get $n))
  (local.set $h (call $lvl_hdr (local.get $n)))
  (call $rand_seed (i32.add (i32.mul (local.get $n) (i32.const 7919)) (i32.add (global.get $skill) (i32.const 17))))
  (memory.fill (global.get $MAPC) (i32.const 0) (i32.const 0x8000))
  (memory.fill (global.get $DOORS) (i32.const 0) (i32.const 0x1000))
  (memory.fill (global.get $ENTS) (i32.const 0) (i32.const 0x8000))
  (global.set $ndoors (i32.const 0)) (global.set $nents (i32.const 0))
  (global.set $mw (i32.load offset=4 (local.get $h))) (global.set $mh (i32.load offset=8 (local.get $h)))
  (global.set $base_light (i32.load offset=16 (local.get $h)))
  (local.set $rows (i32.load (local.get $h)))
  (global.set $tot_kills (i32.const 0)) (global.set $tot_items (i32.const 0)) (global.set $tot_secrets (i32.const 0))
  (global.set $p_kills (i32.const 0)) (global.set $p_items (i32.const 0)) (global.set $p_secrets (i32.const 0))
  (global.set $p_keys (i32.const 0)) (global.set $level_tics (i32.const 0)) (global.set $level_state (i32.const 0))
  (global.set $p_dead (i32.const 0)) (global.set $p_deadtimer (i32.const 0)) (global.set $p_dmgflash (i32.const 0)) (global.set $p_bonusflash (i32.const 0))
  (global.set $pvx (f64.const 0)) (global.set $pvy (f64.const 0)) (global.set $msg_timer (i32.const 0))
  (global.set $p_wstate (i32.const 3)) (global.set $p_wtimer (i32.const 8)) (global.set $p_pending (i32.const -1))
  (global.set $p_usedown (i32.const 1)) (global.set $noise (i32.const 0))
  ;; remember inventory for a restart
  (global.set $s_health (global.get $p_health)) (global.set $s_armor (global.get $p_armor))
  (global.set $s_ammo0 (global.get $p_ammo0)) (global.set $s_ammo1 (global.get $p_ammo1)) (global.set $s_ammo2 (global.get $p_ammo2))
  (global.set $s_weapons (global.get $p_weapons)) (global.set $s_weapon (global.get $p_weapon))
  (local.set $y (i32.const 0))
  (loop $ly
    (local.set $x (i32.const 0))
    (loop $lx
      (local.set $ch (i32.load8_u (i32.add (local.get $rows) (i32.add (i32.mul (local.get $y) (global.get $mw)) (local.get $x)))))
      (local.set $c (call $cell (local.get $x) (local.get $y)))
      (i32.store8 offset=2 (local.get $c) (i32.load offset=24 (local.get $h)))
      (i32.store8 offset=3 (local.get $c) (i32.load offset=28 (local.get $h)))
      (i32.store8 offset=4 (local.get $c) (global.get $base_light))
      (local.set $t (call $wall_tex_of (local.get $ch)))
      (if (i32.ge_s (local.get $t) (i32.const 0))
        (then (i32.store8 (local.get $c) (local.get $t)) (i32.store8 offset=1 (local.get $c) (i32.const 1)))
        (else
          (block $b
            (if (i32.eq (local.get $ch) (i32.const 68)) (then (call $add_door (local.get $x) (local.get $y) (i32.const 2) (i32.const 4)) (br $b)))
            (if (i32.eq (local.get $ch) (i32.const 114)) (then (call $add_door (local.get $x) (local.get $y) (i32.const 3) (i32.const 5)) (br $b)))
            (if (i32.eq (local.get $ch) (i32.const 98)) (then (call $add_door (local.get $x) (local.get $y) (i32.const 4) (i32.const 6)) (br $b)))
            (if (i32.eq (local.get $ch) (i32.const 103)) (then (call $add_door (local.get $x) (local.get $y) (i32.const 5) (i32.const 7)) (br $b)))
            (if (i32.eq (local.get $ch) (i32.const 83)) (then
              (call $add_door (local.get $x) (local.get $y) (i32.const 7) (i32.const 13))
              (global.set $tot_secrets (i32.add (global.get $tot_secrets) (i32.const 1))) (br $b)))
            (if (i32.eq (local.get $ch) (i32.const 88)) (then
              (i32.store8 (local.get $c) (i32.const 8)) (i32.store8 offset=1 (local.get $c) (i32.const 6)) (br $b)))
            (if (i32.eq (local.get $ch) (i32.const 126)) (then (i32.store8 offset=2 (local.get $c) (i32.const 21)) (i32.store8 offset=5 (local.get $c) (i32.const 2)) (br $b)))
            (if (i32.eq (local.get $ch) (i32.const 61)) (then (i32.store8 offset=2 (local.get $c) (i32.const 18)) (i32.store8 offset=5 (local.get $c) (i32.const 1)) (br $b)))
            (if (i32.eq (local.get $ch) (i32.const 58)) (then (i32.store8 offset=2 (local.get $c) (i32.const 27)) (br $b)))
            (if (i32.eq (local.get $ch) (i32.const 37)) (then (i32.store8 offset=2 (local.get $c) (i32.const 24)) (br $b)))
            (if (i32.eq (local.get $ch) (i32.const 44)) (then (i32.store8 offset=2 (local.get $c) (i32.const 25)) (br $b)))
            (if (i32.eq (local.get $ch) (i32.const 64)) (then
              (global.set $px (f64.add (f64.convert_i32_s (local.get $x)) (f64.const 0.5)))
              (global.set $py (f64.add (f64.convert_i32_s (local.get $y)) (f64.const 0.5))) (br $b)))
            (call $spawn_char (local.get $ch) (local.get $x) (local.get $y)))))
      (local.set $x (i32.add (local.get $x) (i32.const 1)))
      (br_if $lx (i32.lt_s (local.get $x) (global.get $mw))))
    (local.set $y (i32.add (local.get $y) (i32.const 1)))
    (br_if $ly (i32.lt_s (local.get $y) (global.get $mh))))
  ;; door axes: plane along x (axis 0) if walls west and east, else along y
  (local.set $i (i32.const 0))
  (block $dd (loop $ld
    (br_if $dd (i32.ge_s (local.get $i) (global.get $ndoors)))
    (local.set $d (i32.add (global.get $DOORS) (i32.shl (local.get $i) (i32.const 5))))
    (local.set $x (i32.load (local.get $d))) (local.set $y (i32.load offset=4 (local.get $d)))
    (i32.store offset=28 (local.get $d)
      (select (i32.const 0) (i32.const 1)
        (i32.and (i32.ne (i32.load8_u offset=1 (call $cell (i32.sub (local.get $x) (i32.const 1)) (local.get $y))) (i32.const 0))
                 (i32.ne (i32.load8_u offset=1 (call $cell (i32.add (local.get $x) (i32.const 1)) (local.get $y))) (i32.const 0)))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $ld)))
  ;; lights: lanterns, braziers, lava, crystal walls
  (local.set $i (i32.const 0))
  (block $de (loop $le
    (br_if $de (i32.ge_s (local.get $i) (global.get $nents)))
    (local.set $e (call $ent (local.get $i)))
    (if (i32.eq (i32.load (local.get $e)) (i32.const 60))
      (then (call $add_light (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)) (f64.const 11) (f64.const 4.5))))
    (if (i32.eq (i32.load (local.get $e)) (i32.const 63))
      (then (call $add_light (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)) (f64.const 13) (f64.const 5.5))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $le)))
  (local.set $y (i32.const 0))
  (loop $ly2
    (local.set $x (i32.const 0))
    (loop $lx2
      (local.set $c (call $cell (local.get $x) (local.get $y)))
      (if (i32.and (i32.load8_u offset=5 (local.get $c)) (i32.const 1))
        (then (call $add_light (f64.add (f64.convert_i32_s (local.get $x)) (f64.const 0.5)) (f64.add (f64.convert_i32_s (local.get $y)) (f64.const 0.5)) (f64.const 3) (f64.const 2.5))))
      (if (i32.and (i32.eq (i32.load8_u offset=1 (local.get $c)) (i32.const 1)) (i32.eq (i32.load8_u (local.get $c)) (i32.const 3)))
        (then (if (i32.eqz (i32.and (i32.add (local.get $x) (local.get $y)) (i32.const 3)))
          (then (call $add_light (f64.add (f64.convert_i32_s (local.get $x)) (f64.const 0.5)) (f64.add (f64.convert_i32_s (local.get $y)) (f64.const 0.5)) (f64.const 4) (f64.const 2.5))))))
      (local.set $x (i32.add (local.get $x) (i32.const 1)))
      (br_if $lx2 (i32.lt_s (local.get $x) (global.get $mw))))
    (local.set $y (i32.add (local.get $y) (i32.const 1)))
    (br_if $ly2 (i32.lt_s (local.get $y) (global.get $mh))))
  (local.set $dir (i32.load offset=36 (local.get $h)))
  (global.set $pa (f64.mul (f64.convert_i32_s (local.get $dir)) (f64.const 1.5707963267948966)))
  (call $S_Music (i32.load offset=32 (local.get $h))))

;; new game
(func $G_NewGame (param $skill i32)
  (global.set $skill (local.get $skill))
  (global.set $p_health (i32.const 100)) (global.set $p_armor (i32.const 0))
  (global.set $p_ammo0 (i32.const 50)) (global.set $p_ammo1 (i32.const 0)) (global.set $p_ammo2 (i32.const 0))
  (global.set $p_weapons (i32.const 3)) (global.set $p_weapon (i32.const 1))
  (call $level_start (i32.const 1)))
(func $G_RestartLevel
  (global.set $p_health (select (global.get $s_health) (i32.const 50) (i32.gt_s (global.get $s_health) (i32.const 50))))
  (global.set $p_armor (global.get $s_armor))
  (global.set $p_ammo0 (select (global.get $s_ammo0) (i32.const 30) (i32.gt_s (global.get $s_ammo0) (i32.const 30)))) (global.set $p_ammo1 (global.get $s_ammo1)) (global.set $p_ammo2 (global.get $s_ammo2))
  (global.set $p_weapons (global.get $s_weapons)) (global.set $p_weapon (global.get $s_weapon))
  (call $level_start (global.get $level)))

;; ---- collision ----
;; is the square of half-size r at (x,y) free of blocking cells?
(func $area_free (param $x f64) (param $y f64) (param $r f64) (result i32)
  (local $x0 i32) (local $x1 i32) (local $y0 i32) (local $y1 i32) (local $i i32) (local $j i32)
  (local.set $x0 (call $fl (f64.sub (local.get $x) (local.get $r)))) (local.set $x1 (call $fl (f64.add (local.get $x) (local.get $r))))
  (local.set $y0 (call $fl (f64.sub (local.get $y) (local.get $r)))) (local.set $y1 (call $fl (f64.add (local.get $y) (local.get $r))))
  (local.set $j (local.get $y0))
  (loop $lj
    (local.set $i (local.get $x0))
    (loop $li
      (if (call $cell_blocks (local.get $i) (local.get $j)) (then (return (i32.const 0))))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br_if $li (i32.le_s (local.get $i) (local.get $x1))))
    (local.set $j (i32.add (local.get $j) (i32.const 1)))
    (br_if $lj (i32.le_s (local.get $j) (local.get $y1))))
  (i32.const 1))
;; is any solid entity (other than self) overlapping a circle at (x,y) radius r? self = -1 for player.
;; also checks the player when self >= 0. Returns entity index, -2 for the player, or -1 for none.
(func $solid_at (param $x f64) (param $y f64) (param $r f64) (param $self i32) (result i32)
  (local $i i32) (local $e i32) (local $dx f64) (local $dy f64) (local $rr f64)
  (block $d (loop $l
    (br_if $d (i32.ge_s (local.get $i) (global.get $nents)))
    (local.set $e (call $ent (local.get $i)))
    (if (i32.and (i32.ne (local.get $i) (local.get $self))
          (i32.and (i32.ne (i32.load (local.get $e)) (i32.const 0)) (i32.and (i32.load offset=72 (local.get $e)) (global.get $EF_SOLID))))
      (then
        (local.set $dx (f64.sub (f64.load offset=8 (local.get $e)) (local.get $x)))
        (local.set $dy (f64.sub (f64.load offset=16 (local.get $e)) (local.get $y)))
        (local.set $rr (f64.add (f64.load offset=80 (local.get $e)) (local.get $r)))
        (if (f64.lt (f64.add (f64.mul (local.get $dx) (local.get $dx)) (f64.mul (local.get $dy) (local.get $dy))) (f64.mul (local.get $rr) (local.get $rr)))
          (then (return (local.get $i))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
  (if (i32.ge_s (local.get $self) (i32.const 0)) (then
    (if (i32.eqz (global.get $p_dead)) (then
      (local.set $dx (f64.sub (global.get $px) (local.get $x)))
      (local.set $dy (f64.sub (global.get $py) (local.get $y)))
      (local.set $rr (f64.add (f64.const 0.25) (local.get $r)))
      (if (f64.lt (f64.add (f64.mul (local.get $dx) (local.get $dx)) (f64.mul (local.get $dy) (local.get $dy))) (f64.mul (local.get $rr) (local.get $rr)))
        (then (return (i32.const -2))))))))
  (i32.const -1))
;; position ok for a mover?
(func $pos_ok (param $x f64) (param $y f64) (param $r f64) (param $self i32) (result i32)
  (if (i32.eqz (call $area_free (local.get $x) (local.get $y) (local.get $r))) (then (return (i32.const 0))))
  (i32.eq (call $solid_at (local.get $x) (local.get $y) (local.get $r) (local.get $self)) (i32.const -1)))
;; distance to the first opaque cell along a ray (DDA). max dist m.
(func $ray_dist (param $x f64) (param $y f64) (param $dx f64) (param $dy f64) (param $m f64) (result f64)
  (local $mx i32) (local $my i32) (local $sx i32) (local $sy i32) (local $tdx f64) (local $tdy f64) (local $tx f64) (local $ty f64) (local $t f64)
  (local.set $mx (call $fl (local.get $x))) (local.set $my (call $fl (local.get $y)))
  (local.set $tdx (if (result f64) (f64.eq (local.get $dx) (f64.const 0)) (then (f64.const 1e30)) (else (f64.abs (f64.div (f64.const 1) (local.get $dx))))))
  (local.set $tdy (if (result f64) (f64.eq (local.get $dy) (f64.const 0)) (then (f64.const 1e30)) (else (f64.abs (f64.div (f64.const 1) (local.get $dy))))))
  (if (f64.lt (local.get $dx) (f64.const 0))
    (then (local.set $sx (i32.const -1)) (local.set $tx (f64.mul (f64.sub (local.get $x) (f64.convert_i32_s (local.get $mx))) (local.get $tdx))))
    (else (local.set $sx (i32.const 1)) (local.set $tx (f64.mul (f64.sub (f64.convert_i32_s (i32.add (local.get $mx) (i32.const 1))) (local.get $x)) (local.get $tdx)))))
  (if (f64.lt (local.get $dy) (f64.const 0))
    (then (local.set $sy (i32.const -1)) (local.set $ty (f64.mul (f64.sub (local.get $y) (f64.convert_i32_s (local.get $my))) (local.get $tdy))))
    (else (local.set $sy (i32.const 1)) (local.set $ty (f64.mul (f64.sub (f64.convert_i32_s (i32.add (local.get $my) (i32.const 1))) (local.get $y)) (local.get $tdy)))))
  (loop $l
    (if (f64.lt (local.get $tx) (local.get $ty))
      (then (local.set $t (local.get $tx)) (local.set $tx (f64.add (local.get $tx) (local.get $tdx))) (local.set $mx (i32.add (local.get $mx) (local.get $sx))))
      (else (local.set $t (local.get $ty)) (local.set $ty (f64.add (local.get $ty) (local.get $tdy))) (local.set $my (i32.add (local.get $my) (local.get $sy)))))
    (if (f64.gt (local.get $t) (local.get $m)) (then (return (local.get $m))))
    (if (call $cell_opaque (local.get $mx) (local.get $my)) (then (return (local.get $t))))
    (br $l))
  (f64.const 0))
;; line of sight between two points
(func $los (param $x0 f64) (param $y0 f64) (param $x1 f64) (param $y1 f64) (result i32)
  (local $dx f64) (local $dy f64) (local $d f64)
  (local.set $dx (f64.sub (local.get $x1) (local.get $x0))) (local.set $dy (f64.sub (local.get $y1) (local.get $y0)))
  (local.set $d (f64.sqrt (f64.add (f64.mul (local.get $dx) (local.get $dx)) (f64.mul (local.get $dy) (local.get $dy)))))
  (if (f64.lt (local.get $d) (f64.const 0.001)) (then (return (i32.const 1))))
  (f64.ge (call $ray_dist (local.get $x0) (local.get $y0) (f64.div (local.get $dx) (local.get $d)) (f64.div (local.get $dy) (local.get $d)) (local.get $d))
          (local.get $d)))
(func $dist_to_player (param $e i32) (result f64)
  (local $dx f64) (local $dy f64)
  (local.set $dx (f64.sub (global.get $px) (f64.load offset=8 (local.get $e))))
  (local.set $dy (f64.sub (global.get $py) (f64.load offset=16 (local.get $e))))
  (f64.sqrt (f64.add (f64.mul (local.get $dx) (local.get $dx)) (f64.mul (local.get $dy) (local.get $dy)))))

;; ---- damage ----
(func $damage_player (param $amt i32) (param $fromx f64) (param $fromy f64)
  (local $a i32)
  (if (global.get $p_dead) (then (return)))
  (if (i32.eqz (global.get $skill)) (then (local.set $amt (i32.shr_u (i32.add (local.get $amt) (i32.const 1)) (i32.const 1)))))
  (if (i32.eq (global.get $skill) (i32.const 2)) (then (local.set $amt (i32.add (local.get $amt) (i32.shr_u (local.get $amt) (i32.const 1))))))
  (if (global.get $p_armor) (then
    (local.set $a (i32.div_u (local.get $amt) (i32.const 3)))
    (if (i32.gt_s (local.get $a) (global.get $p_armor)) (then (local.set $a (global.get $p_armor))))
    (global.set $p_armor (i32.sub (global.get $p_armor) (local.get $a)))
    (local.set $amt (i32.sub (local.get $amt) (local.get $a)))))
  (global.set $p_health (i32.sub (global.get $p_health) (local.get $amt)))
  (global.set $p_dmgflash (call $clampi (i32.add (global.get $p_dmgflash) (i32.mul (local.get $amt) (i32.const 2))) (i32.const 0) (i32.const 40)))
  (global.set $p_hurtdir (call $atan2 (f64.sub (local.get $fromy) (global.get $py)) (f64.sub (local.get $fromx) (global.get $px))))
  (if (i32.le_s (global.get $p_health) (i32.const 0))
    (then (global.set $p_health (i32.const 0)) (global.set $p_dead (i32.const 1)) (global.set $p_deadtimer (i32.const 0))
          (call $snd (i32.const 17)))
    (else (call $snd (i32.const 16)))))

(func $damage_ent (param $i i32) (param $amt i32)
  (local $e i32) (local $k i32)
  (local.set $e (call $ent (local.get $i)))
  (if (i32.eqz (i32.and (i32.load offset=72 (local.get $e)) (global.get $EF_SHOOT))) (then (return)))
  (local.set $k (i32.sub (i32.load (local.get $e)) (i32.const 10)))
  (i32.store offset=56 (local.get $e) (i32.sub (i32.load offset=56 (local.get $e)) (local.get $amt)))
  (i32.store offset=92 (local.get $e) (i32.const 4))
  (if (i32.le_s (i32.load offset=56 (local.get $e)) (i32.const 0)) (then
    (i32.store offset=4 (local.get $e) (i32.const 4)) (i32.store offset=60 (local.get $e) (i32.const 0))
    (i32.store offset=72 (local.get $e) (i32.and (i32.load offset=72 (local.get $e)) (i32.xor (i32.or (global.get $EF_SOLID) (global.get $EF_SHOOT)) (i32.const -1))))
    (global.set $p_kills (i32.add (global.get $p_kills) (i32.const 1)))
    (if (i32.lt_u (call $rand) (i32.const 128)) (then (call $spawn_drop (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)))))
    (call $snd_at (i32.const 15) (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)))
    (return)))
  ;; wake up
  (if (i32.eqz (i32.load offset=4 (local.get $e))) (then (i32.store offset=4 (local.get $e) (i32.const 1))))
  (if (i32.lt_s (call $rand) (call $mi (local.get $k) (i32.const 8))) (then
    (if (i32.ne (i32.load offset=4 (local.get $e)) (i32.const 3)) (then
      (i32.store offset=4 (local.get $e) (i32.const 3)) (i32.store offset=60 (local.get $e) (i32.const 9))
      (call $snd_at (i32.const 14) (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e))))))))

;; a small ember jar dropped by a slain creature (+10 embers, not counted as an item)
(func $spawn_drop (param $x f64) (param $y f64)
  (local $i i32) (local $e i32)
  (local.set $i (call $spawn (i32.const 42) (local.get $x) (local.get $y)))
  (if (i32.lt_s (local.get $i) (i32.const 0)) (then (return)))
  (local.set $e (call $ent (local.get $i)))
  (i32.store offset=72 (local.get $e) (global.get $EF_ITEM))
  (f64.store offset=112 (local.get $e) (f64.const 0.4))
  (i32.store offset=64 (local.get $e) (i32.const 50))
  (i32.store offset=120 (local.get $e) (i32.const 1)))
;; splash damage from (x,y): radius r, max damage d. hurts the player at half
(func $splash (param $x f64) (param $y f64) (param $r f64) (param $d i32) (param $hurtplayer i32)
  (local $i i32) (local $e i32) (local $dx f64) (local $dy f64) (local $dist f64) (local $amt i32)
  (block $dn (loop $l
    (br_if $dn (i32.ge_s (local.get $i) (global.get $nents)))
    (local.set $e (call $ent (local.get $i)))
    (if (i32.and (i32.load offset=72 (local.get $e)) (global.get $EF_SHOOT)) (then
      (local.set $dx (f64.sub (f64.load offset=8 (local.get $e)) (local.get $x)))
      (local.set $dy (f64.sub (f64.load offset=16 (local.get $e)) (local.get $y)))
      (local.set $dist (f64.sub (f64.sqrt (f64.add (f64.mul (local.get $dx) (local.get $dx)) (f64.mul (local.get $dy) (local.get $dy)))) (f64.load offset=80 (local.get $e))))
      (if (f64.lt (local.get $dist) (local.get $r)) (then
        (if (call $los (local.get $x) (local.get $y) (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e))) (then
          (local.set $amt (i32.trunc_f64_s (f64.mul (f64.convert_i32_s (local.get $d)) (f64.sub (f64.const 1) (f64.div (f64.max (local.get $dist) (f64.const 0)) (local.get $r))))))
          (if (i32.gt_s (local.get $amt) (i32.const 0)) (then (call $damage_ent (local.get $i) (local.get $amt))))))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
  (if (local.get $hurtplayer) (then
    (local.set $dx (f64.sub (global.get $px) (local.get $x))) (local.set $dy (f64.sub (global.get $py) (local.get $y)))
    (local.set $dist (f64.sub (f64.sqrt (f64.add (f64.mul (local.get $dx) (local.get $dx)) (f64.mul (local.get $dy) (local.get $dy)))) (f64.const 0.25)))
    (if (f64.lt (local.get $dist) (local.get $r)) (then
      (local.set $amt (i32.trunc_f64_s (f64.mul (f64.convert_i32_s (local.get $d)) (f64.sub (f64.const 1) (f64.div (f64.max (local.get $dist) (f64.const 0)) (local.get $r))))))
      (if (i32.eq (local.get $hurtplayer) (i32.const 2)) (then (local.set $amt (i32.shr_u (local.get $amt) (i32.const 2)))))
      (if (i32.gt_s (local.get $amt) (i32.const 0)) (then (call $damage_player (local.get $amt) (local.get $x) (local.get $y)))))))))

(func $spawn_fx (param $type i32) (param $x f64) (param $y f64) (param $z f64)
  (local $i i32) (local $e i32)
  (local.set $i (call $spawn (local.get $type) (local.get $x) (local.get $y)))
  (if (i32.lt_s (local.get $i) (i32.const 0)) (then (return)))
  (local.set $e (call $ent (local.get $i)))
  (f64.store offset=24 (local.get $e) (local.get $z))
  (f64.store offset=112 (local.get $e) (select (f64.const 1.1) (f64.const 0.45) (i32.eq (local.get $type) (i32.const 30))))
  (i32.store offset=72 (local.get $e) (global.get $EF_GLOW)))

;; player hitscan along angle a: returns 1 if something was hit
(func $hitscan (param $a f64) (param $range f64) (param $dmg i32)
  (local $dx f64) (local $dy f64) (local $wd f64) (local $i i32) (local $e i32) (local $t f64) (local $ex f64) (local $ey f64)
  (local $perp f64) (local $best f64) (local $bi i32)
  (local.set $dx (call $cos (local.get $a))) (local.set $dy (call $sin (local.get $a)))
  (local.set $wd (call $ray_dist (global.get $px) (global.get $py) (local.get $dx) (local.get $dy) (local.get $range)))
  (local.set $best (local.get $wd)) (local.set $bi (i32.const -1))
  (block $dn (loop $l
    (br_if $dn (i32.ge_s (local.get $i) (global.get $nents)))
    (local.set $e (call $ent (local.get $i)))
    (if (i32.and (i32.load offset=72 (local.get $e)) (global.get $EF_SHOOT)) (then
      (local.set $ex (f64.sub (f64.load offset=8 (local.get $e)) (global.get $px)))
      (local.set $ey (f64.sub (f64.load offset=16 (local.get $e)) (global.get $py)))
      (local.set $t (f64.add (f64.mul (local.get $ex) (local.get $dx)) (f64.mul (local.get $ey) (local.get $dy))))
      (local.set $perp (f64.abs (f64.sub (f64.mul (local.get $ex) (local.get $dy)) (f64.mul (local.get $ey) (local.get $dx)))))
      (if (i32.and (f64.gt (local.get $t) (f64.const 0)) (i32.and (f64.lt (local.get $t) (local.get $best))
              (f64.lt (local.get $perp) (f64.add (f64.load offset=80 (local.get $e)) (f64.const 0.06)))))
        (then (local.set $best (local.get $t)) (local.set $bi (local.get $i))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
  (if (i32.ge_s (local.get $bi) (i32.const 0))
    (then
      (call $damage_ent (local.get $bi) (local.get $dmg))
      (call $spawn_fx (i32.const 32) (f64.add (global.get $px) (f64.mul (local.get $dx) (f64.sub (local.get $best) (f64.const 0.2))))
        (f64.add (global.get $py) (f64.mul (local.get $dy) (f64.sub (local.get $best) (f64.const 0.2)))) (f64.const 0.3)))
    (else
      (if (f64.lt (local.get $wd) (local.get $range)) (then
        (call $spawn_fx (i32.const 31) (f64.add (global.get $px) (f64.mul (local.get $dx) (f64.sub (local.get $wd) (f64.const 0.05))))
          (f64.add (global.get $py) (f64.mul (local.get $dy) (f64.sub (local.get $wd) (f64.const 0.05)))) (f64.const 0.3)))))))

;; launch a projectile from (x,y) toward angle a. owner -1 = player
(func $launch (param $type i32) (param $x f64) (param $y f64) (param $a f64) (param $speed f64) (param $dmg i32) (param $owner i32) (param $z f64)
  (local $i i32) (local $e i32)
  (local.set $i (call $spawn (local.get $type) (local.get $x) (local.get $y)))
  (if (i32.lt_s (local.get $i) (i32.const 0)) (then (return)))
  (local.set $e (call $ent (local.get $i)))
  (f64.store offset=40 (local.get $e) (f64.mul (call $cos (local.get $a)) (local.get $speed)))
  (f64.store offset=48 (local.get $e) (f64.mul (call $sin (local.get $a)) (local.get $speed)))
  (f64.store offset=24 (local.get $e) (local.get $z))
  (f64.store offset=32 (local.get $e) (local.get $a))
  (i32.store offset=108 (local.get $e) (local.get $dmg))
  (i32.store offset=76 (local.get $e) (local.get $owner))
  (f64.store offset=80 (local.get $e) (f64.const 0.12))
  (f64.store offset=112 (local.get $e) (f64.const 0.4))
  (i32.store offset=72 (local.get $e) (global.get $EF_GLOW)))

;; ---- weapons ----
;; per weapon: ammo index (-1 none), cooldown tics, ready sprite
(func $w_ammo_idx (param $w i32) (result i32) (i32.sub (local.get $w) (i32.const 1)))
(func $w_ammo (param $w i32) (result i32)
  (if (i32.eqz (local.get $w)) (then (return (i32.const 999))))
  (if (i32.eq (local.get $w) (i32.const 1)) (then (return (global.get $p_ammo0))))
  (if (i32.eq (local.get $w) (i32.const 2)) (then (return (global.get $p_ammo1))))
  (global.get $p_ammo2))
(func $w_use_ammo (param $w i32)
  (if (i32.eq (local.get $w) (i32.const 1)) (then (global.set $p_ammo0 (i32.sub (global.get $p_ammo0) (i32.const 1)))))
  (if (i32.eq (local.get $w) (i32.const 2)) (then (global.set $p_ammo1 (i32.sub (global.get $p_ammo1) (i32.const 1)))))
  (if (i32.eq (local.get $w) (i32.const 3)) (then (global.set $p_ammo2 (i32.sub (global.get $p_ammo2) (i32.const 1))))))
(func $w_cooldown (param $w i32) (result i32)
  (if (i32.eqz (local.get $w)) (then (return (i32.const 20))))
  (if (i32.eq (local.get $w) (i32.const 1)) (then (return (i32.const 9))))
  (if (i32.eq (local.get $w) (i32.const 2)) (then (return (i32.const 30))))
  (i32.const 24))
(func $w_has (param $w i32) (result i32) (i32.and (global.get $p_weapons) (i32.shl (i32.const 1) (local.get $w))))
;; weapon chosen when the current one runs dry: cannon, wand, lance (splash is risky up close), then the pickaxe
(func $w_best (result i32)
  (if (i32.and (i32.ne (call $w_has (i32.const 2)) (i32.const 0)) (i32.gt_s (global.get $p_ammo1) (i32.const 0))) (then (return (i32.const 2))))
  (if (i32.and (i32.ne (call $w_has (i32.const 1)) (i32.const 0)) (i32.gt_s (global.get $p_ammo0) (i32.const 0))) (then (return (i32.const 1))))
  (if (i32.and (i32.ne (call $w_has (i32.const 3)) (i32.const 0)) (i32.gt_s (global.get $p_ammo2) (i32.const 0))) (then (return (i32.const 3))))
  (i32.const 0))
(func $w_fire (param $w i32)
  (local $i i32) (local $a f64)
  (global.set $noise (i32.const 1))
  (if (i32.eqz (local.get $w)) (then
    ;; pickaxe: short hitscan
    (call $snd (i32.const 4))
    (local.set $i (global.get $p_kills))
    (call $hitscan (global.get $pa) (f64.const 1.05) (i32.add (i32.const 18) (i32.rem_u (call $rand) (i32.const 15))))
    (global.set $noise (i32.const 0))
    (return)))
  (call $w_use_ammo (local.get $w))
  (if (i32.eq (local.get $w) (i32.const 1)) (then
    (call $snd (i32.const 0))
    (call $hitscan (f64.add (global.get $pa) (f64.mul (f64.sub (call $frand) (f64.const 0.5)) (f64.const 0.03)))
      (f64.const 24) (i32.add (i32.const 11) (i32.rem_u (call $rand) (i32.const 8))))
    (return)))
  (if (i32.eq (local.get $w) (i32.const 2)) (then
    (call $snd (i32.const 1))
    (local.set $i (i32.const 0))
    (loop $p
      (call $hitscan (f64.add (global.get $pa) (f64.mul (f64.sub (call $frand) (f64.const 0.5)) (f64.const 0.2)))
        (f64.const 16) (i32.add (i32.const 7) (i32.rem_u (call $rand) (i32.const 6))))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br_if $p (i32.lt_s (local.get $i) (i32.const 7))))
    (return)))
  (call $snd (i32.const 2))
  (call $launch (i32.const 23) (f64.add (global.get $px) (f64.mul (call $cos (global.get $pa)) (f64.const 0.3)))
    (f64.add (global.get $py) (f64.mul (call $sin (global.get $pa)) (f64.const 0.3))) (global.get $pa) (f64.const 0.33) (i32.const 45) (i32.const -1) (f64.const 0.3)))

(func $P_Weapon
  (local $sel i32) (local $w i32)
  ;; selection
  (local.set $sel (global.get $cmd_weapon))
  (if (local.get $sel) (then
    (local.set $w (i32.const -1))
    (if (i32.le_s (local.get $sel) (i32.const 4)) (then (local.set $w (i32.sub (local.get $sel) (i32.const 1)))))
    (if (i32.ge_s (local.get $sel) (i32.const 5)) (then
      (local.set $w (global.get $p_weapon))
      (block $f (loop $c
        (local.set $w (i32.and (i32.add (local.get $w) (select (i32.const 1) (i32.const 3) (i32.eq (local.get $sel) (i32.const 5)))) (i32.const 3)))
        (br_if $f (i32.eq (local.get $w) (global.get $p_weapon)))
        (br_if $f (i32.and (call $w_has (local.get $w)) (i32.gt_s (call $w_ammo (local.get $w)) (i32.const 0))))
        (br $c)))))
    (if (i32.ge_s (local.get $w) (i32.const 0)) (then
      (if (i32.and (call $w_has (local.get $w)) (i32.ne (local.get $w) (global.get $p_weapon))) (then
        (global.set $p_pending (local.get $w))))))))
  ;; states: 0 ready 1 firing 2 lowering 3 raising
  (if (i32.eqz (global.get $p_wstate)) (then
    (if (i32.ge_s (global.get $p_pending) (i32.const 0)) (then
      (global.set $p_wstate (i32.const 2)) (global.set $p_wtimer (i32.const 7)) (return)))
    (if (i32.and (global.get $cmd_buttons) (global.get $B_FIRE)) (then
      (if (i32.gt_s (call $w_ammo (global.get $p_weapon)) (i32.const 0))
        (then
          (global.set $p_wstate (i32.const 1))
          (global.set $p_wtimer (call $w_cooldown (global.get $p_weapon)))
          (if (global.get $p_weapon) (then (call $w_fire (global.get $p_weapon)))))
        (else
          (call $msg (i32.const 0xA220))
          (global.set $p_pending (call $w_best))))))
    (return)))
  (global.set $p_wtimer (i32.sub (global.get $p_wtimer) (i32.const 1)))
  (if (i32.eq (global.get $p_wstate) (i32.const 1)) (then
    (if (i32.and (i32.eqz (global.get $p_weapon)) (i32.eq (global.get $p_wtimer) (i32.const 14))) (then (call $w_fire (i32.const 0))))
    (if (i32.le_s (global.get $p_wtimer) (i32.const 0)) (then
      (global.set $p_wstate (i32.const 0))
      (if (i32.eqz (call $w_ammo (global.get $p_weapon))) (then (global.set $p_pending (call $w_best))))))
    (return)))
  (if (i32.eq (global.get $p_wstate) (i32.const 2)) (then
    (if (i32.le_s (global.get $p_wtimer) (i32.const 0)) (then
      (if (i32.ge_s (global.get $p_pending) (i32.const 0)) (then (global.set $p_weapon (global.get $p_pending))))
      (global.set $p_pending (i32.const -1))
      (global.set $p_wstate (i32.const 3)) (global.set $p_wtimer (i32.const 7))))
    (return)))
  (if (i32.le_s (global.get $p_wtimer) (i32.const 0)) (then (global.set $p_wstate (i32.const 0)))))

;; sprite slot and vertical offset (pixels) of the first-person weapon
(func $weapon_sprite (result i32)
  (local $base i32) (local $cd i32)
  (local.set $base (i32.add (i32.const 70) (i32.mul (global.get $p_weapon) (i32.const 3))))
  (if (i32.eq (global.get $p_wstate) (i32.const 1)) (then
    (local.set $cd (call $w_cooldown (global.get $p_weapon)))
    (if (i32.eqz (global.get $p_weapon)) (then
      (return (i32.add (local.get $base) (select (i32.const 1) (i32.const 2) (i32.gt_s (global.get $p_wtimer) (i32.const 14)))))))
    (if (i32.gt_s (global.get $p_wtimer) (i32.sub (local.get $cd) (i32.const 3))) (then (return (i32.add (local.get $base) (i32.const 1)))))
    (if (i32.gt_s (global.get $p_wtimer) (i32.sub (local.get $cd) (i32.const 7))) (then (return (i32.add (local.get $base) (i32.const 2)))))))
  (local.get $base))
(func $weapon_drop (result i32)
  (if (i32.eq (global.get $p_wstate) (i32.const 2)) (then (return (i32.mul (i32.sub (i32.const 7) (global.get $p_wtimer)) (i32.const 12)))))
  (if (i32.eq (global.get $p_wstate) (i32.const 3)) (then (return (i32.mul (global.get $p_wtimer) (i32.const 12)))))
  (i32.const 0))

;; ---- using doors, gates, exit ----
(func $P_Use
  (local $i i32) (local $x i32) (local $y i32) (local $c i32) (local $k i32) (local $d i32) (local $f f64)
  (local.set $f (f64.const 0.4))
  (loop $l
    (local.set $x (call $fl (f64.add (global.get $px) (f64.mul (call $cos (global.get $pa)) (local.get $f)))))
    (local.set $y (call $fl (f64.add (global.get $py) (f64.mul (call $sin (global.get $pa)) (local.get $f)))))
    (if (call $in_map (local.get $x) (local.get $y)) (then
      (local.set $c (call $cell (local.get $x) (local.get $y)))
      (local.set $k (i32.load8_u offset=1 (local.get $c)))
      (if (i32.eq (local.get $k) (i32.const 1)) (then (return)))
      (if (i32.eq (local.get $k) (i32.const 6)) (then
        (if (i32.eqz (global.get $level_state)) (then
          (i32.store8 (local.get $c) (i32.const 9))
          (global.set $level_state (i32.const 1)) (global.set $exit_timer (i32.const 70))
          (call $snd (i32.const 22)) (call $msg (i32.const 0xA200))
          (call $add_light (f64.add (f64.convert_i32_s (local.get $x)) (f64.const 0.5)) (f64.add (f64.convert_i32_s (local.get $y)) (f64.const 0.5)) (f64.const 12) (f64.const 5))))
        (return)))
      (if (i32.ge_u (local.get $k) (i32.const 2)) (then
        (local.set $d (call $door_of (local.get $c)))
        (if (i32.and (i32.ge_u (local.get $k) (i32.const 3)) (i32.le_u (local.get $k) (i32.const 5))) (then
          (if (i32.eqz (i32.and (global.get $p_keys) (i32.shl (i32.const 1) (i32.sub (local.get $k) (i32.const 3))))) (then
            (call $msg (i32.add (i32.const 0xA180) (i32.shl (i32.sub (local.get $k) (i32.const 3)) (i32.const 5))))
            (call $snd (i32.const 19))
            (return)))))
        (if (i32.eq (i32.load offset=8 (local.get $d)) (i32.const 0)) (then
          (i32.store offset=8 (local.get $d) (i32.const 1))
          (call $snd_at (i32.const 8) (f64.add (f64.convert_i32_s (local.get $x)) (f64.const 0.5)) (f64.add (f64.convert_i32_s (local.get $y)) (f64.const 0.5)))
          (if (i32.eq (local.get $k) (i32.const 7)) (then
            (global.set $p_secrets (i32.add (global.get $p_secrets) (i32.const 1)))
            (call $msg (i32.const 0xA1E0)) (call $snd (i32.const 26))))))
        (if (i32.eq (i32.load offset=8 (local.get $d)) (i32.const 2)) (then
          (if (i32.eq (local.get $k) (i32.const 2)) (then (i32.store offset=12 (local.get $d) (i32.const 0))))))
        (return)))))
    (local.set $f (f64.add (local.get $f) (f64.const 0.3)))
    (br_if $l (f64.le (local.get $f) (f64.const 1.3)))))

(func $doors_tick
  (local $i i32) (local $d i32) (local $st i32) (local $o f64) (local $cx f64) (local $cy f64)
  (block $dn (loop $l
    (br_if $dn (i32.ge_s (local.get $i) (global.get $ndoors)))
    (local.set $d (i32.add (global.get $DOORS) (i32.shl (local.get $i) (i32.const 5))))
    (local.set $st (i32.load offset=8 (local.get $d)))
    (local.set $o (f64.load offset=16 (local.get $d)))
    (local.set $cx (f64.add (f64.convert_i32_s (i32.load (local.get $d))) (f64.const 0.5)))
    (local.set $cy (f64.add (f64.convert_i32_s (i32.load offset=4 (local.get $d))) (f64.const 0.5)))
    (if (i32.eq (local.get $st) (i32.const 1)) (then
      (local.set $o (f64.add (local.get $o) (f64.const 0.045)))
      (if (f64.ge (local.get $o) (f64.const 1)) (then
        (local.set $o (f64.const 1)) (i32.store offset=8 (local.get $d) (i32.const 2)) (i32.store offset=12 (local.get $d) (i32.const 0))))))
    (if (i32.eq (local.get $st) (i32.const 2)) (then
      (if (i32.eq (i32.load offset=24 (local.get $d)) (i32.const 2)) (then
        (i32.store offset=12 (local.get $d) (i32.add (i32.load offset=12 (local.get $d)) (i32.const 1)))
        (if (i32.gt_s (i32.load offset=12 (local.get $d)) (i32.const 150)) (then
          (if (i32.eq (call $solid_at (local.get $cx) (local.get $cy) (f64.const 0.55) (i32.const 9999)) (i32.const -1))
            (then (i32.store offset=8 (local.get $d) (i32.const 3)) (call $snd_at (i32.const 9) (local.get $cx) (local.get $cy)))
            (else (i32.store offset=12 (local.get $d) (i32.const 120))))))))))
    (if (i32.eq (local.get $st) (i32.const 3)) (then
      (if (i32.ne (call $solid_at (local.get $cx) (local.get $cy) (f64.const 0.55) (i32.const 9999)) (i32.const -1))
        (then (i32.store offset=8 (local.get $d) (i32.const 1)))
        (else
          (local.set $o (f64.sub (local.get $o) (f64.const 0.045)))
          (if (f64.le (local.get $o) (f64.const 0)) (then (local.set $o (f64.const 0)) (i32.store offset=8 (local.get $d) (i32.const 0))))))))
    (f64.store offset=16 (local.get $d) (local.get $o))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l))))

;; ---- pickups ----
(func $try_pickup (param $i i32)
  (local $e i32) (local $t i32) (local $ok i32) (local $m i32) (local $s i32)
  (local.set $e (call $ent (local.get $i)))
  (local.set $t (i32.load (local.get $e)))
  (local.set $ok (i32.const 1)) (local.set $s (i32.const 6))
  (local.set $m (i32.add (i32.const 0xA000) (i32.shl (i32.sub (local.get $t) (i32.const 40)) (i32.const 5))))
  (block $b
    (if (i32.eq (local.get $t) (i32.const 40)) (then
      (if (i32.ge_s (global.get $p_health) (i32.const 100)) (then (return)))
      (global.set $p_health (call $clampi (i32.add (global.get $p_health) (i32.const 10)) (i32.const 0) (i32.const 100))) (br $b)))
    (if (i32.eq (local.get $t) (i32.const 41)) (then
      (if (i32.ge_s (global.get $p_health) (i32.const 150)) (then (return)))
      (global.set $p_health (call $clampi (i32.add (global.get $p_health) (i32.const 40)) (i32.const 0) (i32.const 150))) (br $b)))
    (if (i32.eq (local.get $t) (i32.const 42)) (then
      (if (i32.ge_s (global.get $p_ammo0) (i32.const 200)) (then (return)))
      (global.set $p_ammo0 (call $clampi (i32.add (global.get $p_ammo0) (select (i32.const 10) (i32.const 20) (i32.load offset=120 (local.get $e)))) (i32.const 0) (i32.const 200))) (br $b)))
    (if (i32.eq (local.get $t) (i32.const 43)) (then
      (if (i32.ge_s (global.get $p_ammo1) (i32.const 60)) (then (return)))
      (global.set $p_ammo1 (call $clampi (i32.add (global.get $p_ammo1) (i32.const 8)) (i32.const 0) (i32.const 60))) (br $b)))
    (if (i32.eq (local.get $t) (i32.const 44)) (then
      (if (i32.ge_s (global.get $p_ammo2) (i32.const 40)) (then (return)))
      (global.set $p_ammo2 (call $clampi (i32.add (global.get $p_ammo2) (i32.const 5)) (i32.const 0) (i32.const 40))) (br $b)))
    (if (i32.le_u (i32.sub (local.get $t) (i32.const 45)) (i32.const 2)) (then
      (global.set $p_keys (i32.or (global.get $p_keys) (i32.shl (i32.const 1) (i32.sub (local.get $t) (i32.const 45)))))
      (local.set $s (i32.const 18)) (br $b)))
    (if (i32.eq (local.get $t) (i32.const 48)) (then
      (if (i32.ge_s (global.get $p_armor) (i32.const 100)) (then (return)))
      (global.set $p_armor (i32.const 100)) (br $b)))
    (if (i32.eq (local.get $t) (i32.const 49)) (then
      (if (i32.eqz (call $w_has (i32.const 2))) (then (global.set $p_pending (i32.const 2))))
      (global.set $p_weapons (i32.or (global.get $p_weapons) (i32.const 4)))
      (global.set $p_ammo1 (call $clampi (i32.add (global.get $p_ammo1) (i32.const 8)) (i32.const 0) (i32.const 60)))
      (local.set $s (i32.const 7)) (br $b)))
    (if (i32.eq (local.get $t) (i32.const 50)) (then
      (if (i32.eqz (call $w_has (i32.const 3))) (then (global.set $p_pending (i32.const 3))))
      (global.set $p_weapons (i32.or (global.get $p_weapons) (i32.const 8)))
      (global.set $p_ammo2 (call $clampi (i32.add (global.get $p_ammo2) (i32.const 5)) (i32.const 0) (i32.const 40)))
      (local.set $s (i32.const 7)) (br $b)))
    (if (i32.eq (local.get $t) (i32.const 51)) (then
      (local.set $ok (i32.const 0))
      (loop $r
        (i32.store8 offset=5 (call $cell (i32.and (local.get $ok) (i32.const 63)) (i32.shr_u (local.get $ok) (i32.const 6)))
          (i32.or (i32.load8_u offset=5 (call $cell (i32.and (local.get $ok) (i32.const 63)) (i32.shr_u (local.get $ok) (i32.const 6)))) (i32.const 4)))
        (local.set $ok (i32.add (local.get $ok) (i32.const 1)))
        (br_if $r (i32.lt_u (local.get $ok) (i32.const 4096))))
      (br $b))))
  (call $msg (local.get $m))
  (call $snd (local.get $s))
  (if (i32.eqz (i32.load offset=120 (local.get $e))) (then (global.set $p_items (i32.add (global.get $p_items) (i32.const 1)))))
  (global.set $p_bonusflash (i32.const 8))
  (i32.store (local.get $e) (i32.const 0)))

;; ---- the player's tic ----
(func $P_PlayerThink
  (local $fwd f64) (local $side f64) (local $sp f64) (local $tx f64) (local $ty f64) (local $nx f64) (local $ny f64)
  (local $i i32) (local $e i32) (local $c i32) (local $dx f64) (local $dy f64) (local $turn f64) (local $run i32)
  (local $mx i32) (local $my i32) (local $yy i32) (local $xx i32)
  (if (global.get $p_dead) (then
    (global.set $p_deadtimer (i32.add (global.get $p_deadtimer) (i32.const 1)))
    (if (i32.eq (global.get $p_deadtimer) (i32.const 40)) (then (call $msg (i32.const 0xA240))))
    (if (i32.and (i32.gt_s (global.get $p_deadtimer) (i32.const 40)) (i32.ne (i32.and (global.get $cmd_buttons) (global.get $B_USE)) (i32.const 0)))
      (then (call $G_RestartLevel)))
    (return)))
  (local.set $run (i32.ne (i32.and (global.get $cmd_buttons) (global.get $B_RUN)) (i32.const 0)))
  ;; turning
  (local.set $turn (f64.const 0))
  (if (i32.and (global.get $cmd_buttons) (global.get $B_LEFT)) (then (local.set $turn (f64.const -1))))
  (if (i32.and (global.get $cmd_buttons) (global.get $B_RIGHT)) (then (local.set $turn (f64.add (local.get $turn) (f64.const 1)))))
  (global.set $pa (call $wrap_angle (f64.add (f64.add (global.get $pa)
     (f64.mul (local.get $turn) (select (f64.const 0.085) (f64.const 0.055) (local.get $run))))
     (f64.mul (f64.convert_i32_s (global.get $cmd_turn)) (f64.const 0.0045)))))
  ;; moving
  (local.set $fwd (f64.const 0)) (local.set $side (f64.const 0))
  (if (i32.and (global.get $cmd_buttons) (global.get $B_FWD)) (then (local.set $fwd (f64.const 1))))
  (if (i32.and (global.get $cmd_buttons) (global.get $B_BACK)) (then (local.set $fwd (f64.sub (local.get $fwd) (f64.const 1)))))
  (if (i32.and (global.get $cmd_buttons) (global.get $B_SRIGHT)) (then (local.set $side (f64.const 1))))
  (if (i32.and (global.get $cmd_buttons) (global.get $B_SLEFT)) (then (local.set $side (f64.sub (local.get $side) (f64.const 1)))))
  (local.set $sp (select (f64.const 0.095) (f64.const 0.06) (local.get $run)))
  (local.set $c (call $cell (call $fl (global.get $px)) (call $fl (global.get $py))))
  (if (i32.and (i32.load8_u offset=5 (local.get $c)) (i32.const 2)) (then (local.set $sp (f64.mul (local.get $sp) (f64.const 0.65)))))
  (if (i32.and (f64.ne (local.get $fwd) (f64.const 0)) (f64.ne (local.get $side) (f64.const 0))) (then
    (local.set $fwd (f64.mul (local.get $fwd) (f64.const 0.7071))) (local.set $side (f64.mul (local.get $side) (f64.const 0.7071)))))
  (local.set $tx (f64.mul (local.get $sp) (f64.sub (f64.mul (call $cos (global.get $pa)) (local.get $fwd)) (f64.mul (call $sin (global.get $pa)) (local.get $side)))))
  (local.set $ty (f64.mul (local.get $sp) (f64.add (f64.mul (call $sin (global.get $pa)) (local.get $fwd)) (f64.mul (call $cos (global.get $pa)) (local.get $side)))))
  (global.set $pvx (f64.add (global.get $pvx) (f64.mul (f64.sub (local.get $tx) (global.get $pvx)) (f64.const 0.4))))
  (global.set $pvy (f64.add (global.get $pvy) (f64.mul (f64.sub (local.get $ty) (global.get $pvy)) (f64.const 0.4))))
  (local.set $nx (f64.add (global.get $px) (global.get $pvx)))
  (if (call $pos_ok (local.get $nx) (global.get $py) (f64.const 0.25) (i32.const -1))
    (then (global.set $px (local.get $nx))) (else (global.set $pvx (f64.const 0))))
  (local.set $ny (f64.add (global.get $py) (global.get $pvy)))
  (if (call $pos_ok (global.get $px) (local.get $ny) (f64.const 0.25) (i32.const -1))
    (then (global.set $py (local.get $ny))) (else (global.set $pvy (f64.const 0))))
  ;; bob
  (local.set $sp (f64.sqrt (f64.add (f64.mul (global.get $pvx) (global.get $pvx)) (f64.mul (global.get $pvy) (global.get $pvy)))))
  (global.set $p_bob (f64.add (global.get $p_bob) (f64.mul (local.get $sp) (f64.const 2.6))))
  (global.set $p_bobamp (f64.add (f64.mul (global.get $p_bobamp) (f64.const 0.8)) (f64.mul (f64.min (f64.mul (local.get $sp) (f64.const 10)) (f64.const 1)) (f64.const 0.2))))
  ;; automap: mark cells near the player as seen
  (local.set $mx (call $fl (global.get $px))) (local.set $my (call $fl (global.get $py)))
  (local.set $yy (i32.sub (local.get $my) (i32.const 3)))
  (loop $sy
    (local.set $xx (i32.sub (local.get $mx) (i32.const 3)))
    (loop $sx
      (if (call $in_map (local.get $xx) (local.get $yy)) (then
        (local.set $c (call $cell (local.get $xx) (local.get $yy)))
        (i32.store8 offset=5 (local.get $c) (i32.or (i32.load8_u offset=5 (local.get $c)) (i32.const 4)))))
      (local.set $xx (i32.add (local.get $xx) (i32.const 1)))
      (br_if $sx (i32.le_s (local.get $xx) (i32.add (local.get $mx) (i32.const 3)))))
    (local.set $yy (i32.add (local.get $yy) (i32.const 1)))
    (br_if $sy (i32.le_s (local.get $yy) (i32.add (local.get $my) (i32.const 3)))))
  ;; lava
  (local.set $c (call $cell (local.get $mx) (local.get $my)))
  (if (i32.and (i32.load8_u offset=5 (local.get $c)) (i32.const 1)) (then
    (if (i32.eqz (i32.and (global.get $level_tics) (i32.const 15))) (then
      (call $damage_player (i32.add (i32.const 4) (i32.and (call $rand) (i32.const 3))) (global.get $px) (global.get $py))
      (call $snd (i32.const 23))))))
  ;; use
  (if (i32.and (global.get $cmd_buttons) (global.get $B_USE))
    (then (if (i32.eqz (global.get $p_usedown)) (then (call $P_Use))) (global.set $p_usedown (i32.const 1)))
    (else (global.set $p_usedown (i32.const 0))))
  (call $P_Weapon)
  ;; pickups
  (local.set $i (i32.const 0))
  (block $dn (loop $l
    (br_if $dn (i32.ge_s (local.get $i) (global.get $nents)))
    (local.set $e (call $ent (local.get $i)))
    (if (i32.and (i32.load offset=72 (local.get $e)) (global.get $EF_ITEM)) (then
      (local.set $dx (f64.sub (f64.load offset=8 (local.get $e)) (global.get $px)))
      (local.set $dy (f64.sub (f64.load offset=16 (local.get $e)) (global.get $py)))
      (if (f64.lt (f64.add (f64.mul (local.get $dx) (local.get $dx)) (f64.mul (local.get $dy) (local.get $dy))) (f64.const 0.36))
        (then (call $try_pickup (local.get $i))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l))))

;; ---- monsters ----
(func $m_try_move (param $i i32) (param $a f64) (param $sp f64) (result i32)
  (local $e i32) (local $nx f64) (local $ny f64) (local $r f64)
  (local.set $e (call $ent (local.get $i)))
  (local.set $r (f64.load offset=80 (local.get $e)))
  (local.set $nx (f64.add (f64.load offset=8 (local.get $e)) (f64.mul (call $cos (local.get $a)) (local.get $sp))))
  (local.set $ny (f64.add (f64.load offset=16 (local.get $e)) (f64.mul (call $sin (local.get $a)) (local.get $sp))))
  (if (call $pos_ok (local.get $nx) (local.get $ny) (local.get $r) (local.get $i)) (then
    (f64.store offset=8 (local.get $e) (local.get $nx)) (f64.store offset=16 (local.get $e) (local.get $ny))
    (f64.store offset=32 (local.get $e) (local.get $a))
    (return (i32.const 1))))
  (i32.const 0))
(func $monster_think (param $i i32)
  (local $e i32) (local $k i32) (local $st i32) (local $d f64) (local $a f64) (local $sp f64) (local $see i32)
  (local $t i32) (local $base i32) (local $mis i32) (local $dmg i32) (local $off f64) (local $z f64)
  (local.set $e (call $ent (local.get $i)))
  (local.set $k (i32.sub (i32.load (local.get $e)) (i32.const 10)))
  (local.set $st (i32.load offset=4 (local.get $e)))
  (local.set $base (call $mi (local.get $k) (i32.const 3)))
  (i32.store offset=88 (local.get $e) (i32.add (i32.load offset=88 (local.get $e)) (i32.const 1)))
  (if (i32.load offset=92 (local.get $e)) (then (i32.store offset=92 (local.get $e) (i32.sub (i32.load offset=92 (local.get $e)) (i32.const 1)))))
  ;; flying bob
  (if (call $mi (local.get $k) (i32.const 11)) (then
    (if (i32.lt_s (local.get $st) (i32.const 4)) (then
      (f64.store offset=24 (local.get $e) (f64.add (f64.const 0.28) (f64.mul (f64.const 0.08)
         (call $sin (f64.mul (f64.convert_i32_s (i32.add (i32.load offset=88 (local.get $e)) (i32.load offset=104 (local.get $e)))) (f64.const 0.12)))))))
      (else (f64.store offset=24 (local.get $e) (f64.max (f64.const 0) (f64.sub (f64.load offset=24 (local.get $e)) (f64.const 0.04))))))))
  ;; dying
  (if (i32.eq (local.get $st) (i32.const 4)) (then
    (local.set $t (i32.add (i32.load offset=60 (local.get $e)) (i32.const 1)))
    (i32.store offset=60 (local.get $e) (local.get $t))
    (if (i32.ge_s (local.get $t) (i32.const 18))
      (then (i32.store offset=4 (local.get $e) (i32.const 5)) (i32.store offset=64 (local.get $e) (i32.add (local.get $base) (i32.const 7))))
      (else (i32.store offset=64 (local.get $e) (i32.add (local.get $base) (i32.add (i32.const 4) (i32.div_u (local.get $t) (i32.const 6)))))))
    (return)))
  (if (i32.eq (local.get $st) (i32.const 5)) (then (return)))
  (local.set $d (call $dist_to_player (local.get $e)))
  (local.set $a (call $atan2 (f64.sub (global.get $py) (f64.load offset=16 (local.get $e))) (f64.sub (global.get $px) (f64.load offset=8 (local.get $e)))))
  ;; idle: look for the player
  (if (i32.eqz (local.get $st)) (then
    (i32.store offset=64 (local.get $e) (i32.add (local.get $base) (i32.and (i32.shr_u (i32.load offset=88 (local.get $e)) (i32.const 4)) (i32.const 1))))
    (if (i32.eq (i32.and (i32.add (i32.load offset=88 (local.get $e)) (local.get $i)) (i32.const 3)) (i32.const 0)) (then
      (local.set $see (i32.const 0))
      (if (i32.and (f64.lt (local.get $d) (f64.const 14)) (i32.eqz (global.get $p_dead))) (then
        (if (call $los (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)) (global.get $px) (global.get $py))
          (then (local.set $see (i32.const 1))))))
      (if (i32.and (global.get $noise) (f64.lt (local.get $d) (f64.const 7))) (then (local.set $see (i32.const 1))))
      (if (local.get $see) (then
        (i32.store offset=4 (local.get $e) (i32.const 1))
        (i32.store offset=68 (local.get $e) (i32.add (i32.const 10) (i32.and (call $rand) (i32.const 15))))
        (call $snd_at (call $mi (local.get $k) (i32.const 9)) (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)))))))
    (return)))
  ;; pain
  (if (i32.eq (local.get $st) (i32.const 3)) (then
    (i32.store offset=64 (local.get $e) (i32.add (local.get $base) (i32.const 3)))
    (i32.store offset=60 (local.get $e) (i32.sub (i32.load offset=60 (local.get $e)) (i32.const 1)))
    (if (i32.le_s (i32.load offset=60 (local.get $e)) (i32.const 0)) (then (i32.store offset=4 (local.get $e) (i32.const 1))))
    (return)))
  ;; attack windup
  (if (i32.eq (local.get $st) (i32.const 2)) (then
    (i32.store offset=64 (local.get $e) (i32.add (local.get $base) (i32.const 2)))
    (f64.store offset=32 (local.get $e) (local.get $a))
    (i32.store offset=60 (local.get $e) (i32.sub (i32.load offset=60 (local.get $e)) (i32.const 1)))
    (if (i32.le_s (i32.load offset=60 (local.get $e)) (i32.const 0)) (then
      (i32.store offset=4 (local.get $e) (i32.const 1))
      (i32.store offset=68 (local.get $e) (i32.add (call $mi (local.get $k) (i32.const 7)) (i32.and (call $rand) (i32.const 15))))
      (if (i32.eq (global.get $skill) (i32.const 2)) (then
        (i32.store offset=68 (local.get $e) (i32.shr_u (i32.mul (i32.load offset=68 (local.get $e)) (i32.const 3)) (i32.const 2)))))
      (if (i32.eqz (global.get $p_dead)) (then
        (if (i32.and (i32.ne (call $mi (local.get $k) (i32.const 5)) (i32.const 0)) (f64.lt (local.get $d) (f64.add (f64.load offset=80 (local.get $e)) (f64.const 0.75))))
          (then
            (local.set $dmg (i32.add (call $mi (local.get $k) (i32.const 4))
              (i32.rem_u (call $rand) (i32.add (i32.const 1) (i32.sub (call $mi (local.get $k) (i32.const 5)) (call $mi (local.get $k) (i32.const 4)))))))
            (call $damage_player (local.get $dmg) (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)))
            (call $snd_at (select (i32.const 27) (i32.const 24) (i32.eqz (local.get $k))) (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e))))
          (else
            (local.set $mis (call $mi (local.get $k) (i32.const 6)))
            (if (local.get $mis) (then
              (call $snd_at (call $mi (local.get $k) (i32.const 10)) (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)))
              (local.set $off (f64.mul (f64.sub (call $frand) (f64.const 0.5)) (f64.const 0.12)))
              (local.set $z (f64.add (f64.load offset=24 (local.get $e)) (f64.const 0.25)))
              (if (i32.eq (local.get $mis) (i32.const 20)) (then
                (call $launch (i32.const 20) (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)) (f64.add (local.get $a) (local.get $off)) (f64.const 0.16)
                  (i32.add (i32.const 8) (i32.and (call $rand) (i32.const 7))) (local.get $i) (local.get $z))))
              (if (i32.eq (local.get $mis) (i32.const 21)) (then
                (call $launch (i32.const 21) (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)) (f64.add (local.get $a) (local.get $off)) (f64.const 0.24)
                  (i32.add (i32.const 6) (i32.and (call $rand) (i32.const 7))) (local.get $i) (local.get $z))))
              (if (i32.eq (local.get $mis) (i32.const 22)) (then
                (call $launch (i32.const 22) (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)) (f64.add (local.get $a) (local.get $off)) (f64.const 0.2)
                  (i32.add (i32.const 10) (i32.and (call $rand) (i32.const 7))) (local.get $i) (f64.const 0.45))
                (if (i32.eq (global.get $skill) (i32.const 2)) (then
                (call $launch (i32.const 22) (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)) (f64.sub (f64.add (local.get $a) (local.get $off)) (f64.const 0.25)) (f64.const 0.2)
                  (i32.add (i32.const 10) (i32.and (call $rand) (i32.const 7))) (local.get $i) (f64.const 0.45))
                (call $launch (i32.const 22) (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)) (f64.add (f64.add (local.get $a) (local.get $off)) (f64.const 0.25)) (f64.const 0.2)
                  (i32.add (i32.const 10) (i32.and (call $rand) (i32.const 7))) (local.get $i) (f64.const 0.45))))))))))))))
    (return)))
  ;; chase
  (i32.store offset=64 (local.get $e) (i32.add (local.get $base) (i32.and (i32.shr_u (i32.load offset=88 (local.get $e)) (i32.const 3)) (i32.const 1))))
  (if (i32.load offset=68 (local.get $e)) (then (i32.store offset=68 (local.get $e) (i32.sub (i32.load offset=68 (local.get $e)) (i32.const 1)))))
  (if (global.get $p_dead) (then (return)))
  (if (i32.eqz (i32.load offset=68 (local.get $e))) (then
    (local.set $see (call $los (f64.load offset=8 (local.get $e)) (f64.load offset=16 (local.get $e)) (global.get $px) (global.get $py)))
    (if (local.get $see) (then
      ;; melee
      (if (i32.and (i32.ne (call $mi (local.get $k) (i32.const 5)) (i32.const 0)) (f64.lt (local.get $d) (f64.add (f64.load offset=80 (local.get $e)) (f64.const 0.6))))
        (then (i32.store offset=4 (local.get $e) (i32.const 2)) (i32.store offset=60 (local.get $e) (i32.const 8)) (return)))
      ;; ranged
      (if (i32.and (i32.ne (call $mi (local.get $k) (i32.const 6)) (i32.const 0))
                   (i32.and (f64.lt (local.get $d) (f64.const 16)) (i32.lt_s (call $rand) (i32.const 40))))
        (then (i32.store offset=4 (local.get $e) (i32.const 2)) (i32.store offset=60 (local.get $e) (i32.const 12)) (return)))))))
  ;; walk toward the player
  (local.set $sp (f64.div (f64.convert_i32_s (call $mi (local.get $k) (i32.const 1))) (f64.const 1000)))
  (if (i32.eq (global.get $skill) (i32.const 2)) (then (local.set $sp (f64.mul (local.get $sp) (f64.const 1.25)))))
  (if (f64.eq (local.get $sp) (f64.const 0)) (then (f64.store offset=32 (local.get $e) (local.get $a)) (return)))
  (if (f64.lt (local.get $d) (f64.add (f64.load offset=80 (local.get $e)) (f64.const 0.4))) (then (return)))
  ;; moths wobble
  (if (i32.eq (local.get $k) (i32.const 2)) (then
    (local.set $a (f64.add (local.get $a) (f64.mul (f64.const 0.9) (call $sin (f64.mul (f64.convert_i32_s (i32.add (i32.load offset=88 (local.get $e)) (i32.load offset=104 (local.get $e)))) (f64.const 0.05))))))))
  ;; detour memory: aux holds a remaining detour time, angle offset in vz
  (if (i32.gt_s (i32.load offset=120 (local.get $e)) (i32.const 0)) (then
    (i32.store offset=120 (local.get $e) (i32.sub (i32.load offset=120 (local.get $e)) (i32.const 1)))
    (if (call $m_try_move (local.get $i) (f64.add (local.get $a) (f64.load offset=96 (local.get $e))) (local.get $sp)) (then (return)))))
  (if (call $m_try_move (local.get $i) (local.get $a) (local.get $sp)) (then (return)))
  (local.set $off (select (f64.const 0.9) (f64.const -0.9) (i32.and (call $rand) (i32.const 1))))
  (if (call $m_try_move (local.get $i) (f64.add (local.get $a) (local.get $off)) (local.get $sp)) (then
    (f64.store offset=96 (local.get $e) (local.get $off)) (i32.store offset=120 (local.get $e) (i32.const 12)) (return)))
  (if (call $m_try_move (local.get $i) (f64.sub (local.get $a) (local.get $off)) (local.get $sp)) (then
    (f64.store offset=96 (local.get $e) (f64.neg (local.get $off))) (i32.store offset=120 (local.get $e) (i32.const 12)) (return)))
  (local.set $off (f64.mul (local.get $off) (f64.const 1.8)))
  (if (call $m_try_move (local.get $i) (f64.add (local.get $a) (local.get $off)) (local.get $sp)) (then
    (f64.store offset=96 (local.get $e) (local.get $off)) (i32.store offset=120 (local.get $e) (i32.const 20)) (return)))
  (if (call $m_try_move (local.get $i) (f64.sub (local.get $a) (local.get $off)) (local.get $sp)) (then
    (f64.store offset=96 (local.get $e) (f64.neg (local.get $off))) (i32.store offset=120 (local.get $e) (i32.const 20)) (return))))

;; ---- projectiles and effects ----
(func $proj_explode (param $i i32)
  (local $e i32) (local $t i32) (local $x f64) (local $y f64)
  (local.set $e (call $ent (local.get $i)))
  (local.set $t (i32.load (local.get $e)))
  (local.set $x (f64.load offset=8 (local.get $e))) (local.set $y (f64.load offset=16 (local.get $e)))
  (i32.store (local.get $e) (i32.const 0))
  (if (i32.eq (local.get $t) (i32.const 23)) (then
    (call $spawn_fx (i32.const 30) (local.get $x) (local.get $y) (f64.const 0))
    (call $snd_at (i32.const 3) (local.get $x) (local.get $y))
    (call $splash (local.get $x) (local.get $y) (f64.const 1.8) (i32.const 75) (i32.const 2))
    (return)))
  (if (i32.eq (local.get $t) (i32.const 22)) (then
    (call $spawn_fx (i32.const 30) (local.get $x) (local.get $y) (f64.const 0))
    (call $snd_at (i32.const 3) (local.get $x) (local.get $y))
    (call $splash (local.get $x) (local.get $y) (f64.const 1.1) (i32.const 18) (i32.const 1))
    (return)))
  (call $spawn_fx (i32.const 31) (local.get $x) (local.get $y) (f64.const 0.3))
  (call $snd_at (i32.const 25) (local.get $x) (local.get $y)))
(func $proj_think (param $i i32)
  (local $e i32) (local $nx f64) (local $ny f64) (local $j i32) (local $o i32) (local $f i32) (local $dx f64) (local $dy f64) (local $r f64)
  (local $step i32)
  (local.set $e (call $ent (local.get $i)))
  (i32.store offset=88 (local.get $e) (i32.add (i32.load offset=88 (local.get $e)) (i32.const 1)))
  (i32.store offset=64 (local.get $e) (i32.add (i32.add (i32.const 32) (i32.shl (i32.sub (i32.load (local.get $e)) (i32.const 20)) (i32.const 1)))
     (i32.and (i32.shr_u (i32.load offset=88 (local.get $e)) (i32.const 2)) (i32.const 1))))
  (local.set $o (i32.load offset=76 (local.get $e)))
  ;; two half steps for better hit detection
  (loop $s
    (local.set $nx (f64.add (f64.load offset=8 (local.get $e)) (f64.mul (f64.load offset=40 (local.get $e)) (f64.const 0.5))))
    (local.set $ny (f64.add (f64.load offset=16 (local.get $e)) (f64.mul (f64.load offset=48 (local.get $e)) (f64.const 0.5))))
    (if (call $cell_blocks (call $fl (local.get $nx)) (call $fl (local.get $ny))) (then (call $proj_explode (local.get $i)) (return)))
    (f64.store offset=8 (local.get $e) (local.get $nx)) (f64.store offset=16 (local.get $e) (local.get $ny))
    ;; hits
    (if (i32.eq (local.get $o) (i32.const -1))
      (then
        (local.set $j (i32.const 0))
        (block $dn (loop $l
          (br_if $dn (i32.ge_s (local.get $j) (global.get $nents)))
          (local.set $f (call $ent (local.get $j)))
          (if (i32.and (i32.load offset=72 (local.get $f)) (global.get $EF_SHOOT)) (then
            (local.set $dx (f64.sub (f64.load offset=8 (local.get $f)) (local.get $nx)))
            (local.set $dy (f64.sub (f64.load offset=16 (local.get $f)) (local.get $ny)))
            (local.set $r (f64.add (f64.load offset=80 (local.get $f)) (f64.const 0.12)))
            (if (f64.lt (f64.add (f64.mul (local.get $dx) (local.get $dx)) (f64.mul (local.get $dy) (local.get $dy))) (f64.mul (local.get $r) (local.get $r))) (then
              (call $damage_ent (local.get $j) (i32.load offset=108 (local.get $e)))
              (call $proj_explode (local.get $i)) (return)))))
          (local.set $j (i32.add (local.get $j) (i32.const 1))) (br $l))))
      (else
        (local.set $dx (f64.sub (global.get $px) (local.get $nx)))
        (local.set $dy (f64.sub (global.get $py) (local.get $ny)))
        (if (i32.and (i32.eqz (global.get $p_dead)) (f64.lt (f64.add (f64.mul (local.get $dx) (local.get $dx)) (f64.mul (local.get $dy) (local.get $dy))) (f64.const 0.1225))) (then
          (call $damage_player (i32.load offset=108 (local.get $e)) (local.get $nx) (local.get $ny))
          (call $proj_explode (local.get $i)) (return)))))
    (local.set $step (i32.add (local.get $step) (i32.const 1)))
    (br_if $s (i32.lt_s (local.get $step) (i32.const 2))))
  (if (i32.gt_s (i32.load offset=88 (local.get $e)) (i32.const 400)) (then (i32.store (local.get $e) (i32.const 0)))))
(func $fx_think (param $i i32)
  (local $e i32) (local $t i32) (local $ty i32)
  (local.set $e (call $ent (local.get $i)))
  (local.set $ty (i32.load (local.get $e)))
  (local.set $t (i32.add (i32.load offset=88 (local.get $e)) (i32.const 1)))
  (i32.store offset=88 (local.get $e) (local.get $t))
  (if (i32.eq (local.get $ty) (i32.const 30)) (then
    (if (i32.ge_s (local.get $t) (i32.const 15)) (then (i32.store (local.get $e) (i32.const 0)) (return)))
    (i32.store offset=64 (local.get $e) (i32.add (i32.const 40) (i32.div_u (local.get $t) (i32.const 5)))) (return)))
  (if (i32.eq (local.get $ty) (i32.const 31)) (then
    (if (i32.ge_s (local.get $t) (i32.const 8)) (then (i32.store (local.get $e) (i32.const 0)) (return)))
    (f64.store offset=24 (local.get $e) (f64.add (f64.load offset=24 (local.get $e)) (f64.const 0.01)))
    (i32.store offset=64 (local.get $e) (i32.add (i32.const 43) (i32.div_u (local.get $t) (i32.const 4)))) (return)))
  ;; splat
  (if (i32.ge_s (local.get $t) (i32.const 10)) (then (i32.store (local.get $e) (i32.const 0)) (return)))
  (f64.store offset=24 (local.get $e) (f64.max (f64.const 0) (f64.sub (f64.load offset=24 (local.get $e)) (f64.const 0.03))))
  (i32.store offset=64 (local.get $e) (i32.const 45)))

;; ---- one game tic ----
(func $G_Ticker
  (local $i i32) (local $t i32) (local $e i32)
  (if (i32.eq (global.get $level_state) (i32.const 2)) (then (return)))
  (call $P_PlayerThink)
  (local.set $i (i32.const 0))
  (block $dn (loop $l
    (br_if $dn (i32.ge_s (local.get $i) (global.get $nents)))
    (local.set $e (call $ent (local.get $i)))
    (local.set $t (i32.load (local.get $e)))
    (if (i32.lt_u (i32.sub (local.get $t) (i32.const 10)) (i32.const 4)) (then (call $monster_think (local.get $i))))
    (if (i32.lt_u (i32.sub (local.get $t) (i32.const 20)) (i32.const 4)) (then (call $proj_think (local.get $i))))
    (if (i32.lt_u (i32.sub (local.get $t) (i32.const 30)) (i32.const 3)) (then (call $fx_think (local.get $i))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
  (call $doors_tick)
  (global.set $noise (i32.const 0))
  (if (global.get $msg_timer) (then (global.set $msg_timer (i32.sub (global.get $msg_timer) (i32.const 1)))))
  (if (global.get $p_dmgflash) (then (global.set $p_dmgflash (i32.sub (global.get $p_dmgflash) (i32.const 1)))))
  (if (global.get $p_bonusflash) (then (global.set $p_bonusflash (i32.sub (global.get $p_bonusflash) (i32.const 1)))))
  (if (i32.eq (global.get $level_state) (i32.const 1)) (then
    (global.set $exit_timer (i32.sub (global.get $exit_timer) (i32.const 1)))
    (if (i32.le_s (global.get $exit_timer) (i32.const 0)) (then (global.set $level_state (i32.const 2))))))
  (global.set $level_tics (i32.add (global.get $level_tics) (i32.const 1))))
