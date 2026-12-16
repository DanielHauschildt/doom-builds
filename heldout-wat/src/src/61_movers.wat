;; ===================================================================
;; Moving sectors and lights (p_floor, p_doors, p_ceilng, p_plats, p_lights)
;; ===================================================================
;; step a plane (field offset $f). $keep: crushing steps stay when crush == 1. 0 ok, 1 crushed, 2 pastdest
(func $T_MovePlane (param $s i32) (param $speed i32) (param $dest i32) (param $crush i32) (param $ceil i32) (param $dir i32) (result i32)
  (local $a i32) (local $last i32) (local $to i32)
  (local.set $a (select (i32.add (local.get $s) (i32.const @sec.ceilingheight)) (local.get $s) (local.get $ceil)))
  (local.set $last (i32.load (local.get $a)))
  (if (i32.eqz (local.get $dir)) (then (return (i32.const 0))))
  (local.set $to (i32.add (local.get $last) (i32.mul (local.get $speed) (local.get $dir))))
  (if (select (i32.lt_s (local.get $to) (local.get $dest)) (i32.gt_s (local.get $to) (local.get $dest)) (i32.eq (local.get $dir) (i32.const -1))) (then
    (i32.store (local.get $a) (local.get $dest))
    (if (call $P_ChangeSector (local.get $s) (local.get $crush)) (then (i32.store (local.get $a) (local.get $last)) (drop (call $P_ChangeSector (local.get $s) (local.get $crush)))))
    (return (i32.const 2))))
  (i32.store (local.get $a) (local.get $to))
  (if (call $P_ChangeSector (local.get $s) (local.get $crush)) (then
    ;; a rising ceiling never reports a block
    (if (i32.and (local.get $ceil) (i32.eq (local.get $dir) (i32.const 1))) (then (return (i32.const 0))))
    ;; planes closing the gap keep the new height when crushing
    (if (i32.and (i32.eq (local.get $crush) (i32.const 1)) (i32.eq (local.get $dir) (select (i32.const -1) (i32.const 1) (local.get $ceil)))) (then (return (i32.const 1))))
    (i32.store (local.get $a) (local.get $last)) (drop (call $P_ChangeSector (local.get $s) (local.get $crush)))
    (return (i32.const 1))))
  (i32.const 0))

(func $newmover (param $size i32) (param $fn i32) (result i32) (local $t i32)
  (local.set $t (call $alloc (local.get $size))) (call $P_AddThinker (local.get $t) (local.get $fn)) (local.get $t))
(func $endmover (param $t i32) (param $s i32) (i32.store offset=@sec.specialdata (local.get $s) (i32.const 0)) (call $P_RemoveThinker (local.get $t)))
(func $movesound (param $s i32) (if (i32.eqz (i32.and (global.get $leveltime) (i32.const 7))) (then (call $secsound (local.get $s) (i32.const @sfx_stnmov)))))

;; ----------------------------------------------------------- doors
(func $T_VerticalDoor (param $d i32) (local $s i32) (local $r i32) (local $ty i32) (local $dir i32)
  (local.set $s (i32.load offset=@vd.sector (local.get $d))) (local.set $ty (i32.load offset=@vd.type (local.get $d))) (local.set $dir (i32.load offset=@vd.direction (local.get $d)))
  (if (i32.eqz (local.get $dir)) (then
    (i32.store offset=@vd.topcountdown (local.get $d) (i32.sub (i32.load offset=@vd.topcountdown (local.get $d)) (i32.const 1)))
    (if (i32.eqz (i32.load offset=@vd.topcountdown (local.get $d))) (then
      (if (i32.eq (local.get $ty) (i32.const @blazeRaise)) (then (i32.store offset=@vd.direction (local.get $d) (i32.const -1)) (call $secsound (local.get $s) (i32.const @sfx_bdcls))))
      (if (i32.eq (local.get $ty) (i32.const @door_normal)) (then (i32.store offset=@vd.direction (local.get $d) (i32.const -1)) (call $secsound (local.get $s) (i32.const @sfx_dorcls))))
      (if (i32.eq (local.get $ty) (i32.const @close30ThenOpen)) (then (i32.store offset=@vd.direction (local.get $d) (i32.const 1)) (call $secsound (local.get $s) (i32.const @sfx_doropn))))))
    (return)))
  (if (i32.eq (local.get $dir) (i32.const 2)) (then
    (i32.store offset=@vd.topcountdown (local.get $d) (i32.sub (i32.load offset=@vd.topcountdown (local.get $d)) (i32.const 1)))
    (if (i32.eqz (i32.load offset=@vd.topcountdown (local.get $d))) (then
      (if (i32.eq (local.get $ty) (i32.const @raiseIn5Mins)) (then
        (i32.store offset=@vd.direction (local.get $d) (i32.const 1)) (i32.store offset=@vd.type (local.get $d) (i32.const @door_normal)) (call $secsound (local.get $s) (i32.const @sfx_doropn))))))
    (return)))
  (if (i32.eq (local.get $dir) (i32.const -1)) (then
    (local.set $r (call $T_MovePlane (local.get $s) (i32.load offset=@vd.speed (local.get $d)) (i32.load offset=@sec.floorheight (local.get $s)) (i32.const 0) (i32.const 1) (i32.const -1)))
    (if (i32.eq (local.get $r) (i32.const 2)) (then
      (if (i32.or (i32.eq (local.get $ty) (i32.const @blazeRaise)) (i32.eq (local.get $ty) (i32.const @blazeClose))) (then (call $endmover (local.get $d) (local.get $s)) (call $secsound (local.get $s) (i32.const @sfx_bdcls)) (return)))
      (if (i32.or (i32.eq (local.get $ty) (i32.const @door_normal)) (i32.eq (local.get $ty) (i32.const @door_close))) (then (call $endmover (local.get $d) (local.get $s)) (return)))
      (if (i32.eq (local.get $ty) (i32.const @close30ThenOpen)) (then (i32.store offset=@vd.direction (local.get $d) (i32.const 0)) (i32.store offset=@vd.topcountdown (local.get $d) (i32.const 1050))))
      (return)))
    (if (i32.and (i32.eq (local.get $r) (i32.const 1)) (i32.and (i32.ne (local.get $ty) (i32.const @blazeClose)) (i32.ne (local.get $ty) (i32.const @door_close)))) (then
      (i32.store offset=@vd.direction (local.get $d) (i32.const 1)) (call $secsound (local.get $s) (i32.const @sfx_doropn))))
    (return)))
  (if (i32.eq (local.get $dir) (i32.const 1)) (then
    (if (i32.eq (i32.const 2) (call $T_MovePlane (local.get $s) (i32.load offset=@vd.speed (local.get $d)) (i32.load offset=@vd.topheight (local.get $d)) (i32.const 0) (i32.const 1) (i32.const 1))) (then
      (if (i32.or (i32.eq (local.get $ty) (i32.const @blazeRaise)) (i32.eq (local.get $ty) (i32.const @door_normal))) (then
        (i32.store offset=@vd.direction (local.get $d) (i32.const 0)) (i32.store offset=@vd.topcountdown (local.get $d) (i32.load offset=@vd.topwait (local.get $d))) (return)))
      (if (i32.or (i32.or (i32.eq (local.get $ty) (i32.const @close30ThenOpen)) (i32.eq (local.get $ty) (i32.const @blazeOpen))) (i32.eq (local.get $ty) (i32.const @door_open))) (then (call $endmover (local.get $d) (local.get $s))))))))
)

(func $newdoor (param $s i32) (param $type i32) (param $dir i32) (param $speed i32) (param $top i32) (result i32) (local $d i32)
  (local.set $d (call $newmover (i32.const @vd.SIZE) (i32.const @TF_DOOR)))
  (i32.store offset=@sec.specialdata (local.get $s) (local.get $d))
  (i32.store offset=@vd.sector (local.get $d) (local.get $s)) (i32.store offset=@vd.type (local.get $d) (local.get $type)) (i32.store offset=@vd.direction (local.get $d) (local.get $dir))
  (i32.store offset=@vd.speed (local.get $d) (local.get $speed)) (i32.store offset=@vd.topheight (local.get $d) (local.get $top)) (i32.store offset=@vd.topwait (local.get $d) (i32.const 150))
  (local.get $d))

(func $EV_DoDoor (param $l i32) (param $type i32) (result i32) (local $n i32) (local $r i32) (local $s i32) (local $top i32)
  (local.set $n (i32.const -1))
  (block $e (loop $k
    (br_if $e (i32.lt_s (local.tee $n (call $SectorFromTag (local.get $l) (local.get $n))) (i32.const 0)))
    (local.set $s (call $sector (local.get $n)))
    (br_if $k (i32.load offset=@sec.specialdata (local.get $s)))
    (local.set $r (i32.const 1))
    (local.set $top (i32.sub (call $LowestCeiling (local.get $s)) (i32.const 0x40000)))
    (if (i32.eq (local.get $type) (i32.const @blazeClose)) (then (drop (call $newdoor (local.get $s) (local.get $type) (i32.const -1) (i32.const 0x80000) (local.get $top))) (call $secsound (local.get $s) (i32.const @sfx_bdcls)) (br $k)))
    (if (i32.eq (local.get $type) (i32.const @door_close)) (then (drop (call $newdoor (local.get $s) (local.get $type) (i32.const -1) (i32.const 0x20000) (local.get $top))) (call $secsound (local.get $s) (i32.const @sfx_dorcls)) (br $k)))
    (if (i32.eq (local.get $type) (i32.const @close30ThenOpen)) (then (drop (call $newdoor (local.get $s) (local.get $type) (i32.const -1) (i32.const 0x20000) (i32.load offset=@sec.ceilingheight (local.get $s)))) (call $secsound (local.get $s) (i32.const @sfx_dorcls)) (br $k)))
    (if (i32.or (i32.eq (local.get $type) (i32.const @blazeRaise)) (i32.eq (local.get $type) (i32.const @blazeOpen)))
      (then (drop (call $newdoor (local.get $s) (local.get $type) (i32.const 1) (i32.const 0x80000) (local.get $top)))
        (if (i32.ne (local.get $top) (i32.load offset=@sec.ceilingheight (local.get $s))) (then (call $secsound (local.get $s) (i32.const @sfx_bdopn)))))
      (else (drop (call $newdoor (local.get $s) (local.get $type) (i32.const 1) (i32.const 0x20000) (local.get $top)))
        (if (i32.ne (local.get $top) (i32.load offset=@sec.ceilingheight (local.get $s))) (then (call $secsound (local.get $s) (i32.const @sfx_doropn))))))
    (br $k)))
  (local.get $r))

;; does the player own card or skull $c? otherwise message + grunt
(func $haskey (param $p i32) (param $c i32) (param $msg i32) (result i32)
  (local $a i32) (local.set $a (i32.add (local.get $p) (i32.shl (local.get $c) (i32.const 2))))
  (if (i32.or (i32.load offset=@pl.cards (local.get $a)) (i32.load offset=@pl.skulls (local.get $a))) (then (return (i32.const 1))))
  (call $setmsg (local.get $p) (local.get $msg)) (call $S_StartSound (i32.const 0) (i32.const @sfx_oof))
  (i32.const 0))
(func $EV_DoLockedDoor (param $l i32) (param $type i32) (param $t i32) (result i32) (local $p i32) (local $sp i32)
  (local.set $p (i32.load offset=@mo.player (local.get $t))) (local.set $sp (i32.load offset=@ln.special (local.get $l)))
  (if (i32.eqz (local.get $p)) (then (return (i32.const 0))))
  (if (i32.or (i32.eq (local.get $sp) (i32.const 99)) (i32.eq (local.get $sp) (i32.const 133))) (then (if (i32.eqz (call $haskey (local.get $p) (i32.const @it_bluecard) (i32.const @STR_PD_BLUEO))) (then (return (i32.const 0))))))
  (if (i32.or (i32.eq (local.get $sp) (i32.const 134)) (i32.eq (local.get $sp) (i32.const 135))) (then (if (i32.eqz (call $haskey (local.get $p) (i32.const @it_redcard) (i32.const @STR_PD_REDO))) (then (return (i32.const 0))))))
  (if (i32.or (i32.eq (local.get $sp) (i32.const 136)) (i32.eq (local.get $sp) (i32.const 137))) (then (if (i32.eqz (call $haskey (local.get $p) (i32.const @it_yellowcard) (i32.const @STR_PD_YELLOWO))) (then (return (i32.const 0))))))
  (call $EV_DoDoor (local.get $l) (local.get $type)))

(func $EV_VerticalDoor (param $l i32) (param $t i32) (local $p i32) (local $sp i32) (local $key i32) (local $msg i32) (local $s i32) (local $d i32) (local $k i32) (local $ty i32)
  (local.set $p (i32.load offset=@mo.player (local.get $t))) (local.set $sp (i32.load offset=@ln.special (local.get $l)))
  (local.set $key (i32.const -1))
  (if (i32.or (i32.eq (local.get $sp) (i32.const 26)) (i32.eq (local.get $sp) (i32.const 32))) (then (local.set $key (i32.const @it_bluecard)) (local.set $msg (i32.const @STR_PD_BLUEK))))
  (if (i32.or (i32.eq (local.get $sp) (i32.const 27)) (i32.eq (local.get $sp) (i32.const 34))) (then (local.set $key (i32.const @it_yellowcard)) (local.set $msg (i32.const @STR_PD_YELLOWK))))
  (if (i32.or (i32.eq (local.get $sp) (i32.const 28)) (i32.eq (local.get $sp) (i32.const 33))) (then (local.set $key (i32.const @it_redcard)) (local.set $msg (i32.const @STR_PD_REDK))))
  (if (i32.ge_s (local.get $key) (i32.const 0)) (then
    (if (i32.eqz (local.get $p)) (then (return)))
    (if (i32.eqz (call $haskey (local.get $p) (local.get $key) (local.get $msg))) (then (return)))))
  (if (i32.lt_s (i32.load offset=@ln.side1 (local.get $l)) (i32.const 0)) (then (return)))
  (local.set $s (i32.load offset=@sd.sector (call $side (i32.load offset=@ln.side1 (local.get $l)))))
  (local.set $d (i32.load offset=@sec.specialdata (local.get $s)))
  (if (local.get $d) (then
    (if (i32.or (i32.or (i32.eq (local.get $sp) (i32.const 1)) (i32.lt_u (i32.sub (local.get $sp) (i32.const 26)) (i32.const 3))) (i32.eq (local.get $sp) (i32.const 117))) (then
      ;; the mover is treated as a door whatever it is (DOS field aliasing)
      (local.set $k (i32.load offset=@th.kind (local.get $d)))
      (local.set $d (i32.add (local.get $d) (i32.const @vd.direction)))
      (if (i32.eq (local.get $k) (i32.const @TF_FLOOR)) (then (local.set $d (i32.add (local.get $d) (i32.const @alias.floor)))))
      (if (i32.eq (local.get $k) (i32.const @TF_CEILING)) (then (local.set $d (i32.add (local.get $d) (i32.const @alias.ceil)))))
      (if (i32.eq (local.get $k) (i32.const @TF_PLAT)) (then (local.set $d (i32.add (local.get $d) (i32.const @alias.plat)))))
      (if (i32.eq (i32.load (local.get $d)) (i32.const -1)) (then (i32.store (local.get $d) (i32.const 1)) (return)))
      (if (local.get $p) (then (i32.store (local.get $d) (i32.const -1))))
      (return)))))
  (call $secsound (local.get $s) (select (i32.const @sfx_bdopn) (i32.const @sfx_doropn) (i32.ge_s (local.get $sp) (i32.const 117))))
  (if (i32.lt_u (i32.sub (local.get $sp) (i32.const 31)) (i32.const 4)) (then (local.set $ty (i32.const @door_open)) (i32.store offset=@ln.special (local.get $l) (i32.const 0))))
  (if (i32.eq (local.get $sp) (i32.const 117)) (then (local.set $ty (i32.const @blazeRaise))))
  (if (i32.eq (local.get $sp) (i32.const 118)) (then (local.set $ty (i32.const @blazeOpen)) (i32.store offset=@ln.special (local.get $l) (i32.const 0))))
  (drop (call $newdoor (local.get $s) (local.get $ty) (i32.const 1) (select (i32.const 0x80000) (i32.const 0x20000) (i32.ge_s (local.get $sp) (i32.const 117))) (i32.sub (call $LowestCeiling (local.get $s)) (i32.const 0x40000)))))

(func $P_SpawnDoorCloseIn30 (param $s i32) (local $d i32)
  (local.set $d (call $newdoor (local.get $s) (i32.const @door_normal) (i32.const 0) (i32.const 0x20000) (i32.const 0)))
  (i32.store offset=@vd.topwait (local.get $d) (i32.const 0)) (i32.store offset=@vd.topcountdown (local.get $d) (i32.const 1050)) (i32.store offset=@sec.special (local.get $s) (i32.const 0)))
(func $P_SpawnDoorRaiseIn5Mins (param $s i32)
  (i32.store offset=@vd.topcountdown (call $newdoor (local.get $s) (i32.const @raiseIn5Mins) (i32.const 2) (i32.const 0x20000) (i32.sub (call $LowestCeiling (local.get $s)) (i32.const 0x40000))) (i32.const 10500))
  (i32.store offset=@sec.special (local.get $s) (i32.const 0)))

;; ----------------------------------------------------------- floors
(func $T_MoveFloor (param $f i32) (local $s i32) (local $r i32) (local $dir i32)
  (local.set $s (i32.load offset=@fm.sector (local.get $f))) (local.set $dir (i32.load offset=@fm.direction (local.get $f)))
  (local.set $r (call $T_MovePlane (local.get $s) (i32.load offset=@fm.speed (local.get $f)) (i32.load offset=@fm.dest (local.get $f)) (i32.load offset=@fm.crush (local.get $f)) (i32.const 0) (local.get $dir)))
  (call $movesound (local.get $s))
  (if (i32.ne (local.get $r) (i32.const 2)) (then (return)))
  (if (i32.or (i32.and (i32.eq (local.get $dir) (i32.const 1)) (i32.eq (i32.load offset=@fm.type (local.get $f)) (i32.const @donutRaise)))
              (i32.and (i32.eq (local.get $dir) (i32.const -1)) (i32.eq (i32.load offset=@fm.type (local.get $f)) (i32.const @lowerAndChange)))) (then
    (i32.store offset=@sec.special (local.get $s) (i32.load offset=@fm.newspecial (local.get $f))) (i32.store offset=@sec.floorpic (local.get $s) (i32.load offset=@fm.texture (local.get $f)))))
  (call $endmover (local.get $f) (local.get $s))
  (if (i32.gt_s (global.get $gameversion) (i32.const 0)) (then (call $secsound (local.get $s) (i32.const @sfx_pstop)))))

(func $newfloor (param $s i32) (param $type i32) (param $dir i32) (param $speed i32) (param $dest i32) (result i32) (local $f i32)
  (local.set $f (call $newmover (i32.const @fm.SIZE) (i32.const @TF_FLOOR)))
  (i32.store offset=@sec.specialdata (local.get $s) (local.get $f))
  (i32.store offset=@fm.type (local.get $f) (local.get $type)) (i32.store offset=@fm.sector (local.get $f) (local.get $s)) (i32.store offset=@fm.direction (local.get $f) (local.get $dir))
  (i32.store offset=@fm.speed (local.get $f) (local.get $speed)) (i32.store offset=@fm.dest (local.get $f) (local.get $dest))
  (local.get $f))

(func $shortesttex (param $s i32) (result i32) (local $i i32) (local $l i32) (local $m i32) (local $t i32)
  (local.set $m (i32.const @MAXINT))
  (block $e (loop $k (br_if $e (i32.ge_s (local.get $i) (i32.load offset=@sec.linecount (local.get $s))))
    (local.set $l (call $secline (local.get $s) (local.get $i)))
    (if (i32.and (i32.load offset=@ln.flags (local.get $l)) (i32.const @ML_TWOSIDED)) (then
      (local.set $t (i32.load offset=@sd.bottom (call $side (i32.load offset=@ln.side0 (local.get $l)))))
      (if (i32.ge_s (local.get $t) (i32.const 0)) (then (local.set $m (call $min (local.get $m) (i32.shl (i32.load offset=@tx.height (call $tex (local.get $t))) (i32.const 16))))))
      (local.set $t (i32.load offset=@sd.bottom (call $side (i32.load offset=@ln.side1 (local.get $l)))))
      (if (i32.ge_s (local.get $t) (i32.const 0)) (then (local.set $m (call $min (local.get $m) (i32.shl (i32.load offset=@tx.height (call $tex (local.get $t))) (i32.const 16))))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $k)))
  (local.get $m))

;; lowerAndChange: model sector search; the loop bound follows the neighbour last examined
(func $changemodel (param $f i32) (param $s0 i32) (local $s i32) (local $i i32) (local $l i32) (local $a i32)
  (local.set $s (local.get $s0))
  (i32.store offset=@fm.texture (local.get $f) (i32.load offset=@sec.floorpic (local.get $s0)))
  (block $e (loop $k (br_if $e (i32.ge_s (local.get $i) (i32.load offset=@sec.linecount (local.get $s))))
    (local.set $a (i32.add (i32.load offset=@sec.lines (local.get $s0)) (i32.shl (local.get $i) (i32.const 2))))
    (br_if $e (i32.ge_u (local.get $a) (global.get $linebufferend)))
    (local.set $l (i32.load (local.get $a)))
    (if (i32.and (i32.load offset=@ln.flags (local.get $l)) (i32.const @ML_TWOSIDED)) (then
      (local.set $s (i32.load offset=@sd.sector (call $side (i32.load offset=@ln.side1 (local.get $l)))))
      (if (i32.ne (i32.load offset=@sd.sector (call $side (i32.load offset=@ln.side0 (local.get $l)))) (local.get $s0))
        (then (local.set $s (i32.load offset=@sd.sector (call $side (i32.load offset=@ln.side0 (local.get $l)))))))
      (if (i32.or (i32.lt_s (global.get $gameversion) (i32.const @exe_doom_1_5)) (i32.eq (i32.load offset=@sec.floorheight (local.get $s)) (i32.load offset=@fm.dest (local.get $f)))) (then
        (i32.store offset=@fm.texture (local.get $f) (i32.load offset=@sec.floorpic (local.get $s))) (i32.store offset=@fm.newspecial (local.get $f) (i32.load offset=@sec.special (local.get $s)))
        (return)))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $k))))

(func $EV_DoFloor (param $l i32) (param $type i32) (result i32) (local $n i32) (local $r i32) (local $s i32) (local $h i32) (local $dir i32) (local $speed i32) (local $d i32) (local $f i32)
  (local.set $n (i32.const -1))
  (block $e (loop $k
    (br_if $e (i32.lt_s (local.tee $n (call $SectorFromTag (local.get $l) (local.get $n))) (i32.const 0)))
    (local.set $s (call $sector (local.get $n)))
    (br_if $k (i32.load offset=@sec.specialdata (local.get $s)))
    (local.set $r (i32.const 1))
    (local.set $h (i32.load offset=@sec.floorheight (local.get $s))) (local.set $dir (i32.const 1)) (local.set $speed (i32.const 65536))
    (block $set
      (if (i32.eq (local.get $type) (i32.const @lowerFloor)) (then (local.set $dir (i32.const -1)) (local.set $d (call $HighestFloor (local.get $s))) (br $set)))
      (if (i32.or (i32.eq (local.get $type) (i32.const @lowerFloorToLowest)) (i32.eq (local.get $type) (i32.const @lowerAndChange))) (then (local.set $dir (i32.const -1)) (local.set $d (call $LowestFloor (local.get $s))) (br $set)))
      (if (i32.eq (local.get $type) (i32.const @turboLower)) (then (local.set $dir (i32.const -1)) (local.set $speed (i32.const 0x40000)) (local.set $d (call $HighestFloor (local.get $s)))
        (if (i32.or (i32.eqz (global.get $gameversion)) (i32.ne (local.get $d) (local.get $h))) (then (local.set $d (i32.add (local.get $d) (i32.const 0x80000))))) (br $set)))
      (if (i32.or (i32.eq (local.get $type) (i32.const @raiseFloor)) (i32.eq (local.get $type) (i32.const @raiseFloorCrush))) (then
        (local.set $d (call $min (call $LowestCeiling (local.get $s)) (i32.load offset=@sec.ceilingheight (local.get $s))))
        (if (i32.eq (local.get $type) (i32.const @raiseFloorCrush)) (then (local.set $d (i32.sub (local.get $d) (i32.const 0x80000))))) (br $set)))
      (if (i32.or (i32.eq (local.get $type) (i32.const @raiseFloorTurbo)) (i32.eq (local.get $type) (i32.const @raiseFloorToNearest))) (then
        (if (i32.eq (local.get $type) (i32.const @raiseFloorTurbo)) (then (local.set $speed (i32.const 0x40000))))
        (local.set $d (call $NextHighestFloor (local.get $s) (local.get $h))) (br $set)))
      (if (i32.or (i32.eq (local.get $type) (i32.const @raiseFloor24)) (i32.eq (local.get $type) (i32.const @raiseFloor24AndChange))) (then (local.set $d (i32.add (local.get $h) (i32.const 0x180000))) (br $set)))
      (if (i32.eq (local.get $type) (i32.const @raiseFloor512)) (then (local.set $d (i32.add (local.get $h) (i32.const 0x2000000))) (br $set)))
      (local.set $d (i32.add (local.get $h) (call $shortesttex (local.get $s)))))
    (local.set $f (call $newfloor (local.get $s) (local.get $type) (local.get $dir) (local.get $speed) (local.get $d)))
    (if (i32.eq (local.get $type) (i32.const @raiseFloorCrush)) (then (i32.store offset=@fm.crush (local.get $f) (i32.const 1))))
    (if (i32.eq (local.get $type) (i32.const @raiseFloor24AndChange)) (then
      (i32.store offset=@sec.floorpic (local.get $s) (i32.load offset=@sec.floorpic (i32.load offset=@ln.front (local.get $l)))) (i32.store offset=@sec.special (local.get $s) (i32.load offset=@sec.special (i32.load offset=@ln.front (local.get $l))))))
    (if (i32.eq (local.get $type) (i32.const @lowerAndChange)) (then (call $changemodel (local.get $f) (local.get $s))))
    (br $k)))
  (local.get $r))

(func $EV_BuildStairs (param $l i32) (param $turbo i32) (result i32) (local $n i32) (local $r i32) (local $s i32) (local $speed i32) (local $size i32) (local $h i32) (local $pic i32) (local $i i32) (local $li i32) (local $t i32)
  (local.set $speed (select (i32.const 0x40000) (i32.const 0x4000) (local.get $turbo))) (local.set $size (select (i32.const 0x100000) (i32.const 0x80000) (local.get $turbo)))
  (local.set $n (i32.const -1))
  (block $e (loop $k
    (br_if $e (i32.lt_s (local.tee $n (call $SectorFromTag (local.get $l) (local.get $n))) (i32.const 0)))
    (local.set $s (call $sector (local.get $n)))
    (br_if $k (i32.load offset=@sec.specialdata (local.get $s)))
    (local.set $r (i32.const 1))
    (local.set $h (i32.add (i32.load offset=@sec.floorheight (local.get $s)) (local.get $size))) (local.set $pic (i32.load offset=@sec.floorpic (local.get $s)))
    (loop $step
      (i32.store offset=@fm.crush (call $newfloor (local.get $s) (i32.const 0) (i32.const 1) (local.get $speed) (local.get $h)) (i32.const 10))
      (local.set $i (i32.const -1))
      (loop $scan
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (if (i32.lt_s (local.get $i) (i32.load offset=@sec.linecount (local.get $s))) (then
          (local.set $li (call $secline (local.get $s) (local.get $i)))
          (br_if $scan (i32.eqz (i32.and (i32.load offset=@ln.flags (local.get $li)) (i32.const @ML_TWOSIDED))))
          (br_if $scan (i32.ne (i32.load offset=@ln.front (local.get $li)) (local.get $s)))
          (local.set $t (i32.load offset=@ln.back (local.get $li)))
          (br_if $scan (i32.ne (i32.load offset=@sec.floorpic (local.get $t)) (local.get $pic)))
          (local.set $h (i32.add (local.get $h) (local.get $size)))
          (br_if $scan (i32.load offset=@sec.specialdata (local.get $t)))
          (local.set $s (local.get $t)) (local.set $n (call $secnum (local.get $t)))
          (br $step)))))
    (br $k)))
  (local.get $r))

(func $EV_DoDonut (param $l i32) (result i32) (local $n i32) (local $r i32) (local $s1 i32) (local $s2 i32) (local $s3 i32) (local $i i32)
  (local.set $n (i32.const -1))
  (block $e (loop $k
    (br_if $e (i32.lt_s (local.tee $n (call $SectorFromTag (local.get $l) (local.get $n))) (i32.const 0)))
    (local.set $s1 (call $sector (local.get $n)))
    (br_if $k (i32.load offset=@sec.specialdata (local.get $s1)))
    (local.set $r (i32.const 1))
    (local.set $s2 (call $getNextSector (call $secline (local.get $s1) (i32.const 0)) (local.get $s1)))
    (br_if $k (i32.eqz (local.get $s2)))
    (local.set $i (i32.const -1))
    (loop $scan
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br_if $k (i32.ge_s (local.get $i) (i32.load offset=@sec.linecount (local.get $s2))))
      (local.set $s3 (i32.load offset=@ln.back (call $secline (local.get $s2) (local.get $i))))
      (br_if $scan (i32.eq (local.get $s3) (local.get $s1))))
    (br_if $k (i32.eqz (local.get $s3)))
    (i32.store offset=@fm.texture (call $newfloor (local.get $s2) (i32.const @donutRaise) (i32.const 1) (i32.const 0x8000) (i32.load offset=@sec.floorheight (local.get $s3))) (i32.load offset=@sec.floorpic (local.get $s3)))
    (drop (call $newfloor (local.get $s1) (i32.const @lowerFloor) (i32.const -1) (i32.const 0x8000) (i32.load offset=@sec.floorheight (local.get $s3))))
    (br $k)))
  (local.get $r))

;; ----------------------------------------------------------- ceilings
;; slot address holding $v in a 30-entry list (0 = free slot search), or 0
(func $slot (param $list i32) (param $v i32) (result i32) (local $i i32)
  (loop $l
    (if (i32.eq (i32.load (i32.add (local.get $list) (local.get $i))) (local.get $v)) (then (return (i32.add (local.get $list) (local.get $i)))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 4))) (i32.const 120))))
  (i32.const 0))
(func $P_RemoveActiveCeiling (param $c i32) (local $a i32)
  (local.set $a (call $slot (i32.const @activeceilings) (local.get $c)))
  (if (local.get $a) (then (call $endmover (local.get $c) (i32.load offset=@cl.sector (local.get $c))) (i32.store (local.get $a) (i32.const 0)))))

(func $T_MoveCeiling (param $c i32) (local $s i32) (local $r i32) (local $ty i32) (local $dir i32)
  (local.set $s (i32.load offset=@cl.sector (local.get $c))) (local.set $ty (i32.load offset=@cl.type (local.get $c))) (local.set $dir (i32.load offset=@cl.direction (local.get $c)))
  (if (i32.eqz (local.get $dir)) (then (return)))
  (if (i32.eq (local.get $dir) (i32.const 1))
    (then (local.set $r (call $T_MovePlane (local.get $s) (i32.load offset=@cl.speed (local.get $c)) (i32.load offset=@cl.top (local.get $c)) (i32.const 0) (i32.const 1) (i32.const 1))))
    (else (local.set $r (call $T_MovePlane (local.get $s) (i32.load offset=@cl.speed (local.get $c)) (i32.load offset=@cl.bottom (local.get $c)) (i32.load offset=@cl.crush (local.get $c)) (i32.const 1) (i32.const -1)))))
  (if (i32.ne (local.get $ty) (i32.const @silentCrushAndRaise)) (then (call $movesound (local.get $s))))
  (if (i32.eq (local.get $r) (i32.const 2)) (then
    (if (i32.eq (local.get $ty) (i32.const @silentCrushAndRaise)) (then (call $secsound (local.get $s) (i32.const @sfx_pstop))))
    (if (i32.eq (local.get $dir) (i32.const 1)) (then
      (if (i32.eq (local.get $ty) (i32.const @raiseToHighest)) (then (call $P_RemoveActiveCeiling (local.get $c))))
      (if (i32.ge_s (local.get $ty) (i32.const @crushAndRaise)) (then (i32.store offset=@cl.direction (local.get $c) (i32.const -1))))
      (return)))
    (if (i32.or (i32.eq (local.get $ty) (i32.const @silentCrushAndRaise)) (i32.eq (local.get $ty) (i32.const @crushAndRaise))) (then (i32.store offset=@cl.speed (local.get $c) (i32.const 65536))))
    (if (i32.ge_s (local.get $ty) (i32.const @crushAndRaise)) (then (i32.store offset=@cl.direction (local.get $c) (i32.const 1))))
    (if (i32.or (i32.eq (local.get $ty) (i32.const @lowerAndCrush)) (i32.eq (local.get $ty) (i32.const @lowerToFloor))) (then (call $P_RemoveActiveCeiling (local.get $c))))
    (return)))
  (if (i32.and (i32.eq (local.get $r) (i32.const 1)) (i32.eq (local.get $dir) (i32.const -1))) (then
    (if (i32.or (i32.or (i32.eq (local.get $ty) (i32.const @silentCrushAndRaise)) (i32.eq (local.get $ty) (i32.const @crushAndRaise))) (i32.eq (local.get $ty) (i32.const @lowerAndCrush))) (then (i32.store offset=@cl.speed (local.get $c) (i32.const 0x2000)))))))

(func $EV_DoCeiling (param $l i32) (param $type i32) (result i32) (local $n i32) (local $r i32) (local $s i32) (local $c i32) (local $a i32) (local $i i32)
  (if (i32.ge_s (local.get $type) (i32.const @crushAndRaise)) (then
    (loop $k
      (local.set $c (i32.load offset=@activeceilings (local.get $i)))
      (if (local.get $c) (then (if (i32.and (i32.eq (i32.load offset=@cl.tag (local.get $c)) (i32.load offset=@ln.tag (local.get $l))) (i32.eqz (i32.load offset=@cl.direction (local.get $c)))) (then
        (i32.store offset=@cl.direction (local.get $c) (i32.load offset=@cl.olddir (local.get $c))) (i32.store offset=@th.func (local.get $c) (i32.const @TF_CEILING))))))
      (br_if $k (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 4))) (i32.const 120))))))
  (local.set $n (i32.const -1))
  (block $e (loop $k
    (br_if $e (i32.lt_s (local.tee $n (call $SectorFromTag (local.get $l) (local.get $n))) (i32.const 0)))
    (local.set $s (call $sector (local.get $n)))
    (br_if $k (i32.load offset=@sec.specialdata (local.get $s)))
    (local.set $r (i32.const 1))
    (local.set $c (call $newmover (i32.const @cl.SIZE) (i32.const @TF_CEILING)))
    (i32.store offset=@sec.specialdata (local.get $s) (local.get $c)) (i32.store offset=@cl.sector (local.get $c) (local.get $s))
    (i32.store offset=@cl.direction (local.get $c) (i32.const -1)) (i32.store offset=@cl.speed (local.get $c) (i32.const 65536))
    (if (i32.ge_s (local.get $type) (i32.const @crushAndRaise)) (then
      (i32.store offset=@cl.crush (local.get $c) (i32.const 1)) (i32.store offset=@cl.top (local.get $c) (i32.load offset=@sec.ceilingheight (local.get $s)))
      (if (i32.eq (local.get $type) (i32.const @fastCrushAndRaise)) (then (i32.store offset=@cl.speed (local.get $c) (i32.const 0x20000))))))
    (if (i32.eq (local.get $type) (i32.const @raiseToHighest))
      (then (i32.store offset=@cl.top (local.get $c) (call $HighestCeiling (local.get $s))) (i32.store offset=@cl.direction (local.get $c) (i32.const 1)))
      (else (i32.store offset=@cl.bottom (local.get $c) (i32.add (i32.load offset=@sec.floorheight (local.get $s)) (select (i32.const 0) (i32.const 0x80000) (i32.eq (local.get $type) (i32.const @lowerToFloor)))))))
    (i32.store offset=@cl.tag (local.get $c) (i32.load offset=@sec.tag (local.get $s))) (i32.store offset=@cl.type (local.get $c) (local.get $type))
    (local.set $a (call $slot (i32.const @activeceilings) (i32.const 0)))
    (if (local.get $a) (then (i32.store (local.get $a) (local.get $c))))
    (br $k)))
  (local.get $r))

(func $EV_CeilingCrushStop (param $l i32) (result i32) (local $i i32) (local $c i32) (local $r i32)
  (loop $k
    (local.set $c (i32.load offset=@activeceilings (local.get $i)))
    (if (local.get $c) (then (if (i32.and (i32.eq (i32.load offset=@cl.tag (local.get $c)) (i32.load offset=@ln.tag (local.get $l))) (i32.ne (i32.load offset=@cl.direction (local.get $c)) (i32.const 0))) (then
      (i32.store offset=@cl.olddir (local.get $c) (i32.load offset=@cl.direction (local.get $c))) (i32.store offset=@th.func (local.get $c) (i32.const 0)) (i32.store offset=@cl.direction (local.get $c) (i32.const 0)) (local.set $r (i32.const 1))))))
    (br_if $k (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 4))) (i32.const 120))))
  (local.get $r))

;; ----------------------------------------------------------- plats
(func $P_RemoveActivePlat (param $p i32) (local $a i32)
  (local.set $a (call $slot (i32.const @activeplats) (local.get $p)))
  (if (i32.eqz (local.get $a)) (then (call $I_Error (i64.const @'FINDPLAT') (i32.const 0))))
  (call $endmover (local.get $p) (i32.load offset=@pt.sector (local.get $p))) (i32.store (local.get $a) (i32.const 0)))
(func $platstate (param $p i32) (param $st i32) (param $snd i32)
  (i32.store offset=@pt.status (local.get $p) (local.get $st)) (call $secsound (i32.load offset=@pt.sector (local.get $p)) (local.get $snd)))
(func $T_PlatRaise (param $p i32) (local $s i32) (local $r i32) (local $ty i32) (local $st i32)
  (local.set $s (i32.load offset=@pt.sector (local.get $p))) (local.set $ty (i32.load offset=@pt.type (local.get $p))) (local.set $st (i32.load offset=@pt.status (local.get $p)))
  (if (i32.eqz (local.get $st)) (then
    (local.set $r (call $T_MovePlane (local.get $s) (i32.load offset=@pt.speed (local.get $p)) (i32.load offset=@pt.high (local.get $p)) (i32.load offset=@pt.crush (local.get $p)) (i32.const 0) (i32.const 1)))
    (if (i32.or (i32.eq (local.get $ty) (i32.const @raiseAndChange)) (i32.eq (local.get $ty) (i32.const @raiseToNearestAndChange))) (then (call $movesound (local.get $s))))
    (if (i32.and (i32.eq (local.get $r) (i32.const 1)) (i32.eqz (i32.load offset=@pt.crush (local.get $p)))) (then
      (i32.store offset=@pt.count (local.get $p) (i32.load offset=@pt.wait (local.get $p))) (call $platstate (local.get $p) (i32.const @plat_down) (i32.const @sfx_pstart)) (return)))
    (if (i32.eq (local.get $r) (i32.const 2)) (then
      (i32.store offset=@pt.count (local.get $p) (i32.load offset=@pt.wait (local.get $p))) (call $platstate (local.get $p) (i32.const @plat_waiting) (i32.const @sfx_pstop))
      (if (i32.and (i32.ne (local.get $ty) (i32.const @perpetualRaise)) (i32.or (i32.ne (local.get $ty) (i32.const @raiseToNearestAndChange)) (i32.gt_s (global.get $gameversion) (i32.const 0)))) (then (call $P_RemoveActivePlat (local.get $p))))))
    (return)))
  (if (i32.eq (local.get $st) (i32.const @plat_down)) (then
    (if (i32.eq (i32.const 2) (call $T_MovePlane (local.get $s) (i32.load offset=@pt.speed (local.get $p)) (i32.load offset=@pt.low (local.get $p)) (i32.const 0) (i32.const 0) (i32.const -1))) (then
      (i32.store offset=@pt.count (local.get $p) (i32.load offset=@pt.wait (local.get $p))) (call $platstate (local.get $p) (i32.const @plat_waiting) (i32.const @sfx_pstop))))
    (return)))
  (if (i32.eq (local.get $st) (i32.const @plat_waiting)) (then
    (i32.store offset=@pt.count (local.get $p) (i32.sub (i32.load offset=@pt.count (local.get $p)) (i32.const 1)))
    (if (i32.eqz (i32.load offset=@pt.count (local.get $p))) (then
      (call $platstate (local.get $p) (i32.ne (i32.load offset=@sec.floorheight (local.get $s)) (i32.load offset=@pt.low (local.get $p))) (i32.const @sfx_pstart)))))))

(func $EV_DoPlat (param $l i32) (param $type i32) (param $amount i32) (result i32) (local $n i32) (local $r i32) (local $s i32) (local $p i32) (local $a i32) (local $i i32) (local $h i32)
  (if (i32.eqz (local.get $type)) (then
    (loop $k
      (local.set $p (i32.load offset=@activeplats (local.get $i)))
      (if (local.get $p) (then (if (i32.and (i32.eq (i32.load offset=@pt.tag (local.get $p)) (i32.load offset=@ln.tag (local.get $l))) (i32.eq (i32.load offset=@pt.status (local.get $p)) (i32.const @plat_stasis))) (then
        (i32.store offset=@pt.status (local.get $p) (i32.load offset=@pt.oldstatus (local.get $p))) (i32.store offset=@th.func (local.get $p) (i32.const @TF_PLAT))))))
      (br_if $k (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 4))) (i32.const 120))))))
  (local.set $n (i32.const -1))
  (block $e (loop $k
    (br_if $e (i32.lt_s (local.tee $n (call $SectorFromTag (local.get $l) (local.get $n))) (i32.const 0)))
    (local.set $s (call $sector (local.get $n)))
    (br_if $k (i32.load offset=@sec.specialdata (local.get $s)))
    (local.set $r (i32.const 1))
    (local.set $h (i32.load offset=@sec.floorheight (local.get $s)))
    (local.set $p (call $newmover (i32.const @pt.SIZE) (i32.const @TF_PLAT)))
    (i32.store offset=@sec.specialdata (local.get $s) (local.get $p)) (i32.store offset=@pt.sector (local.get $p) (local.get $s))
    (i32.store offset=@pt.type (local.get $p) (local.get $type)) (i32.store offset=@pt.tag (local.get $p) (i32.load offset=@ln.tag (local.get $l)))
    (if (i32.or (i32.eq (local.get $type) (i32.const @raiseAndChange)) (i32.eq (local.get $type) (i32.const @raiseToNearestAndChange)))
      (then
        (i32.store offset=@pt.speed (local.get $p) (i32.const 0x8000))
        (i32.store offset=@sec.floorpic (local.get $s) (i32.load offset=@sec.floorpic (i32.load offset=@sd.sector (call $side (i32.load offset=@ln.side0 (local.get $l))))))
        (if (i32.eq (local.get $type) (i32.const @raiseAndChange))
          (then (i32.store offset=@pt.high (local.get $p) (i32.add (local.get $h) (i32.shl (local.get $amount) (i32.const 16)))))
          (else (i32.store offset=@pt.high (local.get $p) (call $NextHighestFloor (local.get $s) (local.get $h))) (i32.store offset=@sec.special (local.get $s) (i32.const 0))))
        (call $secsound (local.get $s) (i32.const @sfx_stnmov)))
      (else
        (i32.store offset=@pt.low (local.get $p) (call $LowestFloor (local.get $s))) (i32.store offset=@pt.high (local.get $p) (local.get $h))
        (i32.store offset=@pt.wait (local.get $p) (i32.const 105)) (i32.store offset=@pt.status (local.get $p) (i32.const @plat_down))
        (i32.store offset=@pt.speed (local.get $p) (select (i32.const 0x80000) (i32.const 0x40000) (i32.eq (local.get $type) (i32.const @blazeDWUS))))
        (if (i32.eqz (local.get $type)) (then
          (i32.store offset=@pt.speed (local.get $p) (i32.const 65536)) (i32.store offset=@pt.high (local.get $p) (call $max (call $HighestFloor (local.get $s)) (local.get $h)))
          (i32.store offset=@pt.status (local.get $p) (i32.and (call $P_Random) (i32.const 1)))))
        (call $secsound (local.get $s) (i32.const @sfx_pstart))))
    (local.set $a (call $slot (i32.const @activeplats) (i32.const 0)))
    (if (i32.eqz (local.get $a)) (then (call $I_Error (i64.const @'PLATS30') (i32.const 0))))
    (i32.store (local.get $a) (local.get $p))
    (br $k)))
  (local.get $r))

(func $EV_StopPlat (param $l i32) (local $i i32) (local $p i32)
  (loop $k
    (local.set $p (i32.load offset=@activeplats (local.get $i)))
    (if (local.get $p) (then (if (i32.and (i32.eq (i32.load offset=@pt.tag (local.get $p)) (i32.load offset=@ln.tag (local.get $l))) (i32.ne (i32.load offset=@pt.status (local.get $p)) (i32.const @plat_stasis))) (then
      (i32.store offset=@pt.oldstatus (local.get $p) (i32.load offset=@pt.status (local.get $p))) (i32.store offset=@pt.status (local.get $p) (i32.const @plat_stasis)) (i32.store offset=@th.func (local.get $p) (i32.const 0))))))
    (br_if $k (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 4))) (i32.const 120)))))

;; ----------------------------------------------------------- lights
(func $lightlevel (param $s i32) (result i32) (i32.load offset=@sec.lightlevel (local.get $s)))
(func $setlight (param $s i32) (param $v i32) (i32.store offset=@sec.lightlevel (local.get $s) (local.get $v)))
;; --count; true while still nonzero (count is the field right after the sector in every light thinker)
(func $lightwait (param $t i32) (result i32) (i32.store offset=@lf.count (local.get $t) (i32.sub (i32.load offset=@lf.count (local.get $t)) (i32.const 1))) (i32.load offset=@lf.count (local.get $t)))

(func $T_FireFlicker (param $t i32) (local $s i32) (local $a i32)
  (if (call $lightwait (local.get $t)) (then (return)))
  (local.set $s (i32.load offset=@ff.sector (local.get $t)))
  (local.set $a (i32.shl (i32.and (call $P_Random) (i32.const 3)) (i32.const 4)))
  (call $setlight (local.get $s) (if (result i32) (i32.lt_s (i32.sub (call $lightlevel (local.get $s)) (local.get $a)) (i32.load offset=@ff.minlight (local.get $t)))
    (then (i32.load offset=@ff.minlight (local.get $t))) (else (i32.sub (i32.load offset=@ff.maxlight (local.get $t)) (local.get $a)))))
  (i32.store offset=@ff.count (local.get $t) (i32.const 4)))
(func $P_SpawnFireFlicker (param $s i32) (local $t i32)
  (local.set $t (call $newmover (i32.const @ff.SIZE) (i32.const @TF_FLICKER)))
  (i32.store offset=@sec.special (local.get $s) (i32.const 0)) (i32.store offset=@ff.sector (local.get $t) (local.get $s)) (i32.store offset=@ff.count (local.get $t) (i32.const 4))
  (i32.store offset=@ff.maxlight (local.get $t) (call $lightlevel (local.get $s))) (i32.store offset=@ff.minlight (local.get $t) (i32.add (call $MinLight (local.get $s) (call $lightlevel (local.get $s))) (i32.const 16))))

(func $T_LightFlash (param $t i32) (local $s i32)
  (if (call $lightwait (local.get $t)) (then (return)))
  (local.set $s (i32.load offset=@lf.sector (local.get $t)))
  (if (i32.eq (call $lightlevel (local.get $s)) (i32.load offset=@lf.maxlight (local.get $t)))
    (then (call $setlight (local.get $s) (i32.load offset=@lf.minlight (local.get $t))) (i32.store offset=@lf.count (local.get $t) (i32.add (i32.and (call $P_Random) (i32.load offset=@lf.mintime (local.get $t))) (i32.const 1))))
    (else (call $setlight (local.get $s) (i32.load offset=@lf.maxlight (local.get $t))) (i32.store offset=@lf.count (local.get $t) (i32.add (i32.and (call $P_Random) (i32.load offset=@lf.maxtime (local.get $t))) (i32.const 1))))))
(func $P_SpawnLightFlash (param $s i32) (local $t i32)
  (local.set $t (call $newmover (i32.const @lf.SIZE) (i32.const @TF_FLASH)))
  (i32.store offset=@sec.special (local.get $s) (i32.const 0)) (i32.store offset=@lf.sector (local.get $t) (local.get $s))
  (i32.store offset=@lf.maxlight (local.get $t) (call $lightlevel (local.get $s))) (i32.store offset=@lf.minlight (local.get $t) (call $MinLight (local.get $s) (call $lightlevel (local.get $s))))
  (i32.store offset=@lf.maxtime (local.get $t) (i32.const 64)) (i32.store offset=@lf.mintime (local.get $t) (i32.const 7))
  (i32.store offset=@lf.count (local.get $t) (i32.add (i32.and (call $P_Random) (i32.const 64)) (i32.const 1))))

(func $T_StrobeFlash (param $t i32) (local $s i32)
  (if (call $lightwait (local.get $t)) (then (return)))
  (local.set $s (i32.load offset=@sb.sector (local.get $t)))
  (if (i32.eq (call $lightlevel (local.get $s)) (i32.load offset=@sb.minlight (local.get $t)))
    (then (call $setlight (local.get $s) (i32.load offset=@sb.maxlight (local.get $t))) (i32.store offset=@sb.count (local.get $t) (i32.load offset=@sb.brighttime (local.get $t))))
    (else (call $setlight (local.get $s) (i32.load offset=@sb.minlight (local.get $t))) (i32.store offset=@sb.count (local.get $t) (i32.load offset=@sb.darktime (local.get $t))))))
(func $P_SpawnStrobeFlash (param $s i32) (param $dark i32) (param $sync i32) (local $t i32)
  (local.set $t (call $newmover (i32.const @sb.SIZE) (i32.const @TF_STROBE)))
  (i32.store offset=@sb.sector (local.get $t) (local.get $s)) (i32.store offset=@sb.darktime (local.get $t) (local.get $dark)) (i32.store offset=@sb.brighttime (local.get $t) (i32.const 5))
  (i32.store offset=@sb.maxlight (local.get $t) (call $lightlevel (local.get $s))) (i32.store offset=@sb.minlight (local.get $t) (call $MinLight (local.get $s) (call $lightlevel (local.get $s))))
  (if (i32.eq (i32.load offset=@sb.minlight (local.get $t)) (i32.load offset=@sb.maxlight (local.get $t))) (then (i32.store offset=@sb.minlight (local.get $t) (i32.const 0))))
  (i32.store offset=@sec.special (local.get $s) (i32.const 0))
  (i32.store offset=@sb.count (local.get $t) (if (result i32) (local.get $sync) (then (i32.const 1)) (else (i32.add (i32.and (call $P_Random) (i32.const 7)) (i32.const 1))))))

(func $T_Glow (param $t i32) (local $s i32) (local $d i32) (local $v i32)
  (local.set $s (i32.load offset=@gw.sector (local.get $t))) (local.set $d (i32.load offset=@gw.direction (local.get $t)))
  (local.set $v (i32.add (call $lightlevel (local.get $s)) (i32.shl (local.get $d) (i32.const 3))))
  (if (select (i32.le_s (local.get $v) (i32.load offset=@gw.minlight (local.get $t))) (i32.ge_s (local.get $v) (i32.load offset=@gw.maxlight (local.get $t))) (i32.eq (local.get $d) (i32.const -1))) (then
    (local.set $v (i32.sub (local.get $v) (i32.shl (local.get $d) (i32.const 3)))) (i32.store offset=@gw.direction (local.get $t) (i32.sub (i32.const 0) (local.get $d)))))
  (call $setlight (local.get $s) (local.get $v)))
(func $P_SpawnGlowingLight (param $s i32) (local $t i32)
  (local.set $t (call $newmover (i32.const @gw.SIZE) (i32.const @TF_GLOW)))
  (i32.store offset=@gw.sector (local.get $t) (local.get $s)) (i32.store offset=@gw.maxlight (local.get $t) (call $lightlevel (local.get $s))) (i32.store offset=@gw.minlight (local.get $t) (call $MinLight (local.get $s) (call $lightlevel (local.get $s))))
  (i32.store offset=@gw.direction (local.get $t) (i32.const -1)) (i32.store offset=@sec.special (local.get $s) (i32.const 0)))

(func $EV_StartLightStrobing (param $l i32) (local $n i32)
  (local.set $n (i32.const -1))
  (block $e (loop $k
    (br_if $e (i32.lt_s (local.tee $n (call $SectorFromTag (local.get $l) (local.get $n))) (i32.const 0)))
    (br_if $k (i32.load offset=@sec.specialdata (call $sector (local.get $n))))
    (call $P_SpawnStrobeFlash (call $sector (local.get $n)) (i32.const 35) (i32.const 0)) (br $k))))
(func $EV_LightTurnOn (param $l i32) (param $bright i32) (local $n i32) (local $s i32)
  (local.set $n (i32.const -1))
  (block $e (loop $k
    (br_if $e (i32.lt_s (local.tee $n (call $SectorFromTag (local.get $l) (local.get $n))) (i32.const 0)))
    (local.set $s (call $sector (local.get $n)))
    (if (i32.eqz (local.get $bright)) (then (local.set $bright (call $surround (local.get $s) (i32.const @sec.lightlevel) (i32.const 1) (i32.const 0)))))
    (call $setlight (local.get $s) (local.get $bright)) (br $k))))
(func $EV_TurnTagLightsOff (param $l i32) (local $n i32) (local $s i32)
  (local.set $n (i32.const -1))
  (block $e (loop $k
    (br_if $e (i32.lt_s (local.tee $n (call $SectorFromTag (local.get $l) (local.get $n))) (i32.const 0)))
    (local.set $s (call $sector (local.get $n)))
    (call $setlight (local.get $s) (call $MinLight (local.get $s) (call $lightlevel (local.get $s)))) (br $k))))
