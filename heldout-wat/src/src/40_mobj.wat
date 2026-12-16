;; ===================================================================
;; Thinkers and map objects (p_tick.c, p_mobj.c)
;; ===================================================================
(global $respawnmonsters (mut i32) (i32.const 0))
(global $pausedflag (mut i32) (i32.const 0))

(func $P_InitThinkers
  (i32.store offset=@th.prev (i32.const @thinkercap) (i32.const @thinkercap)) (i32.store offset=@th.next (i32.const @thinkercap) (i32.const @thinkercap)))
(func $P_AddThinker (param $t i32) (param $fn i32) (local $p i32)
  (i32.store offset=@th.func (local.get $t) (local.get $fn)) (i32.store offset=@th.kind (local.get $t) (local.get $fn))
  (local.set $p (i32.load offset=@th.prev (i32.const @thinkercap)))
  (i32.store offset=@th.next (local.get $p) (local.get $t)) (i32.store offset=@th.next (local.get $t) (i32.const @thinkercap))
  (i32.store offset=@th.prev (local.get $t) (local.get $p)) (i32.store offset=@th.prev (i32.const @thinkercap) (local.get $t)))
(func $P_RemoveThinker (param $t i32) (i32.store offset=@th.func (local.get $t) (i32.const -1)))

(func $P_RunThinkers (local $t i32) (local $f i32) (local $n i32) (local $p i32)
  (local.set $t (i32.load offset=@th.next (i32.const @thinkercap)))
  (block $e (loop $l
    (br_if $e (i32.eq (local.get $t) (i32.const @thinkercap)))
    (local.set $f (i32.load offset=@th.func (local.get $t)))
    (if (i32.eq (local.get $f) (i32.const -1)) (then
      (local.set $n (i32.load offset=@th.next (local.get $t))) (local.set $p (i32.load offset=@th.prev (local.get $t)))
      (i32.store offset=@th.prev (local.get $n) (local.get $p)) (i32.store offset=@th.next (local.get $p) (local.get $n)))
    (else (if (local.get $f) (then (call_indirect (type $thinkfn) (local.get $t) (i32.add (local.get $f) (i32.const @TF_BASE)))))))
    (local.set $t (i32.load offset=@th.next (local.get $t)))
    (br $l))))

(func $P_Ticker (local $i i32)
  (if (global.get $pausedflag) (then (return)))
  (if (i32.and (i32.and (i32.eqz (global.get $netgame)) (global.get $menuactive)) (i32.and (i32.eqz (global.get $demoplayback))
      (i32.ne (i32.load offset=@pl.viewz (call $player (global.get $consoleplayer))) (i32.const 1)))) (then (return)))
  (loop $l
    (if (i32.load offset=@playeringame (i32.shl (local.get $i) (i32.const 2))) (then (call $P_PlayerThink (call $player (local.get $i)))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))
  (call $P_RunThinkers)
  (call $P_UpdateSpecials)
  (call $P_RespawnSpecials)
  (global.set $leveltime (i32.add (global.get $leveltime) (i32.const 1))))

(func $state (param $n i32) (result i32) (i32.add (i32.const @states) (i32.mul (local.get $n) (i32.const @st.SIZE))))
(func $stopmom (param $m i32)
  (i32.store offset=@mo.momx (local.get $m) (i32.const 0)) (i32.store offset=@mo.momy (local.get $m) (i32.const 0)) (i32.store offset=@mo.momz (local.get $m) (i32.const 0)))
(func $setflag (param $m i32) (param $f i32)
  (i32.store offset=@mo.flags (local.get $m) (i32.or (i32.load offset=@mo.flags (local.get $m)) (local.get $f))))
(func $clrflag (param $m i32) (param $f i32)
  (i32.store offset=@mo.flags (local.get $m) (i32.and (i32.load offset=@mo.flags (local.get $m)) (i32.xor (local.get $f) (i32.const -1)))))
(func $flag (param $m i32) (param $f i32) (result i32) (i32.and (i32.load offset=@mo.flags (local.get $m)) (local.get $f)))

(func $setstatefields (param $m i32) (param $n i32) (param $st i32)
  (i32.store offset=@mo.state (local.get $m) (local.get $n))
  (i32.store offset=@mo.tics (local.get $m) (i32.load offset=@st.tics (local.get $st)))
  (i32.store offset=@mo.sprite (local.get $m) (i32.load offset=@st.sprite (local.get $st)))
  (i32.store offset=@mo.frame (local.get $m) (i32.load offset=@st.frame (local.get $st))))

(func $P_SetMobjState (param $m i32) (param $n i32) (result i32) (local $st i32)
  (loop $l
    (if (i32.eqz (local.get $n)) (then
      (i32.store offset=@mo.state (local.get $m) (i32.const 0))
      (call $P_RemoveMobj (local.get $m))
      (return (i32.const 0))))
    (local.set $st (call $state (local.get $n)))
    (call $setstatefields (local.get $m) (local.get $n) (local.get $st))
    (if (i32.load offset=@st.action (local.get $st)) (then
      (call_indirect (type $action) (local.get $m) (i32.const 0) (i32.load offset=@st.action (local.get $st)))))
    (local.set $n (i32.load offset=@st.next (local.get $st)))
    (br_if $l (i32.eqz (i32.load offset=@mo.tics (local.get $m)))))
  (i32.const 1))

;; tics -= P_Random()&3, at least 1
(func $randtics (param $m i32) (local $t i32)
  (local.set $t (i32.sub (i32.load offset=@mo.tics (local.get $m)) (i32.and (call $P_Random) (i32.const 3))))
  (i32.store offset=@mo.tics (local.get $m) (select (i32.const 1) (local.get $t) (i32.lt_s (local.get $t) (i32.const 1)))))

(func $P_ExplodeMissile (param $m i32)
  (call $stopmom (local.get $m))
  (drop (call $P_SetMobjState (local.get $m) (i32.load offset=@mi.deathstate (i32.load offset=@mo.info (local.get $m)))))
  (call $randtics (local.get $m))
  (call $clrflag (local.get $m) (i32.const @MF_MISSILE))
  (if (i32.load offset=@mi.deathsound (i32.load offset=@mo.info (local.get $m)))
    (then (call $S_StartSound (local.get $m) (i32.load offset=@mi.deathsound (i32.load offset=@mo.info (local.get $m)))))))

(func $P_MobjThinker (param $m i32)
  (if (i32.or (i32.or (i32.load offset=@mo.momx (local.get $m)) (i32.load offset=@mo.momy (local.get $m))) (call $flag (local.get $m) (i32.const @MF_SKULLFLY))) (then
    (call $P_XYMovement (local.get $m))
    (if (i32.eq (i32.load offset=@mo.func (local.get $m)) (i32.const -1)) (then (return)))))
  (if (i32.or (i32.ne (i32.load offset=@mo.z (local.get $m)) (i32.load offset=@mo.floorz (local.get $m))) (i32.load offset=@mo.momz (local.get $m))) (then
    (call $P_ZMovement (local.get $m))
    (if (i32.eq (i32.load offset=@mo.func (local.get $m)) (i32.const -1)) (then (return)))))
  (if (i32.ne (i32.load offset=@mo.tics (local.get $m)) (i32.const -1)) (then
    (i32.store offset=@mo.tics (local.get $m) (i32.sub (i32.load offset=@mo.tics (local.get $m)) (i32.const 1)))
    (if (i32.eqz (i32.load offset=@mo.tics (local.get $m))) (then
      (drop (call $P_SetMobjState (local.get $m) (i32.load offset=@st.next (call $state (i32.load offset=@mo.state (local.get $m))))))))
    (return)))
  (if (i32.eqz (call $flag (local.get $m) (i32.const @MF_COUNTKILL))) (then (return)))
  (if (i32.eqz (global.get $respawnmonsters)) (then (return)))
  (i32.store offset=@mo.movecount (local.get $m) (i32.add (i32.load offset=@mo.movecount (local.get $m)) (i32.const 1)))
  (if (i32.lt_s (i32.load offset=@mo.movecount (local.get $m)) (i32.const 420)) (then (return)))
  (if (i32.and (global.get $leveltime) (i32.const 31)) (then (return)))
  (if (i32.gt_s (call $P_Random) (i32.const 4)) (then (return)))
  (call $P_NightmareRespawn (local.get $m)))

(func $clamp (param $v i32) (param $lim i32) (result i32)
  (call $max (i32.sub (i32.const 0) (local.get $lim)) (call $min (local.get $v) (local.get $lim))))

(func $P_XYMovement (param $m i32) (local $p i32) (local $xm i32) (local $ym i32) (local $x i32) (local $y i32) (local $s i32)
  (if (i32.eqz (i32.or (i32.load offset=@mo.momx (local.get $m)) (i32.load offset=@mo.momy (local.get $m)))) (then
    (if (call $flag (local.get $m) (i32.const @MF_SKULLFLY)) (then
      (call $clrflag (local.get $m) (i32.const @MF_SKULLFLY))
      (call $stopmom (local.get $m))
      (drop (call $P_SetMobjState (local.get $m) (i32.load offset=@mi.spawnstate (i32.load offset=@mo.info (local.get $m)))))))
    (return)))
  (local.set $p (i32.load offset=@mo.player (local.get $m)))
  (local.set $xm (call $clamp (i32.load offset=@mo.momx (local.get $m)) (i32.const @MAXMOVE)))
  (local.set $ym (call $clamp (i32.load offset=@mo.momy (local.get $m)) (i32.const @MAXMOVE)))
  (i32.store offset=@mo.momx (local.get $m) (local.get $xm)) (i32.store offset=@mo.momy (local.get $m) (local.get $ym))
  (loop $l
    (if (i32.or (i32.gt_s (local.get $xm) (i32.const @HALFMOVE)) (i32.gt_s (local.get $ym) (i32.const @HALFMOVE)))
      (then
        (local.set $x (i32.add (i32.load offset=@mo.x (local.get $m)) (i32.div_s (local.get $xm) (i32.const 2))))
        (local.set $y (i32.add (i32.load offset=@mo.y (local.get $m)) (i32.div_s (local.get $ym) (i32.const 2))))
        (local.set $xm (i32.shr_s (local.get $xm) (i32.const 1))) (local.set $ym (i32.shr_s (local.get $ym) (i32.const 1))))
      (else
        (local.set $x (i32.add (i32.load offset=@mo.x (local.get $m)) (local.get $xm)))
        (local.set $y (i32.add (i32.load offset=@mo.y (local.get $m)) (local.get $ym)))
        (local.set $xm (i32.const 0)) (local.set $ym (i32.const 0))))
    (if (i32.eqz (call $P_TryMove (local.get $m) (local.get $x) (local.get $y))) (then
      (if (i32.load offset=@mo.player (local.get $m)) (then (call $P_SlideMove (local.get $m)))
      (else (if (call $flag (local.get $m) (i32.const @MF_MISSILE)) (then
        (if (global.get $ceilingline) (then
          (local.set $s (i32.load offset=@ln.back (global.get $ceilingline)))
          (if (local.get $s) (then
            (if (i32.eq (i32.load offset=@sec.ceilingpic (local.get $s)) (global.get $skyflatnum)) (then
              (call $P_RemoveMobj (local.get $m)) (return)))))))
        (call $P_ExplodeMissile (local.get $m)))
      (else (i32.store offset=@mo.momx (local.get $m) (i32.const 0)) (i32.store offset=@mo.momy (local.get $m) (i32.const 0))))))))
    (br_if $l (i32.or (local.get $xm) (local.get $ym))))
  (if (local.get $p) (then (if (i32.and (i32.load offset=@pl.cheats (local.get $p)) (i32.const 4)) (then
    (i32.store offset=@mo.momx (local.get $m) (i32.const 0)) (i32.store offset=@mo.momy (local.get $m) (i32.const 0)) (return)))))
  (if (call $flag (local.get $m) (i32.const 0x1010000)) (then (return)))      ;; missile | skullfly
  (if (i32.gt_s (i32.load offset=@mo.z (local.get $m)) (i32.load offset=@mo.floorz (local.get $m))) (then (return)))
  (local.set $xm (i32.load offset=@mo.momx (local.get $m))) (local.set $ym (i32.load offset=@mo.momy (local.get $m)))
  (if (call $flag (local.get $m) (i32.const @MF_CORPSE)) (then
    (if (i32.or (i32.gt_s (call $abs (local.get $xm)) (i32.const 0x4000)) (i32.gt_s (call $abs (local.get $ym)) (i32.const 0x4000))) (then
      (if (i32.ne (i32.load offset=@mo.floorz (local.get $m)) (i32.load offset=@sec.floorheight (i32.load offset=@ss.sector (i32.load offset=@mo.subsector (local.get $m)))))
        (then (return)))))))
  (if (i32.and (i32.lt_s (call $abs (local.get $xm)) (i32.const @STOPSPEED)) (i32.lt_s (call $abs (local.get $ym)) (i32.const @STOPSPEED))) (then
    (if (i32.eqz (local.get $p)) (then
      (i32.store offset=@mo.momx (local.get $m) (i32.const 0)) (i32.store offset=@mo.momy (local.get $m) (i32.const 0)) (return)))
    (if (i32.eqz (i32.or (i32.load offset=@pl.fwd (local.get $p)) (i32.load offset=@pl.side (local.get $p)))) (then
      (if (i32.lt_u (i32.sub (i32.load offset=@mo.state (i32.load offset=@pl.mo (local.get $p))) (i32.const @S_PLAY_RUN1)) (i32.const 4))
        (then (drop (call $P_SetMobjState (i32.load offset=@pl.mo (local.get $p)) (i32.const @S_PLAY)))))
      (i32.store offset=@mo.momx (local.get $m) (i32.const 0)) (i32.store offset=@mo.momy (local.get $m) (i32.const 0)) (return)))))
  (i32.store offset=@mo.momx (local.get $m) (call $FixedMul (local.get $xm) (i32.const @FRICTION)))
  (i32.store offset=@mo.momy (local.get $m) (call $FixedMul (local.get $ym) (i32.const @FRICTION))))

(func $negmomz (param $m i32) (i32.store offset=@mo.momz (local.get $m) (i32.sub (i32.const 0) (i32.load offset=@mo.momz (local.get $m)))))

(func $P_ZMovement (param $m i32) (local $p i32) (local $t i32) (local $d i32) (local $dz i32) (local $skull i32) (local $ult i32)
  (local.set $p (i32.load offset=@mo.player (local.get $m)))
  (if (i32.and (i32.ne (local.get $p) (i32.const 0)) (i32.lt_s (i32.load offset=@mo.z (local.get $m)) (i32.load offset=@mo.floorz (local.get $m)))) (then
    (i32.store offset=@pl.viewheight (local.get $p) (i32.sub (i32.load offset=@pl.viewheight (local.get $p)) (i32.sub (i32.load offset=@mo.floorz (local.get $m)) (i32.load offset=@mo.z (local.get $m)))))
    (i32.store offset=@pl.deltaviewheight (local.get $p) (i32.shr_s (i32.sub (i32.const @VIEWHEIGHT) (i32.load offset=@pl.viewheight (local.get $p))) (i32.const 3)))))
  (i32.store offset=@mo.z (local.get $m) (i32.add (i32.load offset=@mo.z (local.get $m)) (i32.load offset=@mo.momz (local.get $m))))
  (local.set $t (i32.load offset=@mo.target (local.get $m)))
  (if (i32.and (i32.ne (local.get $t) (i32.const 0)) (i32.eq (call $flag (local.get $m) (i32.const 0x1204000)) (i32.const @MF_FLOAT))) (then ;; float, not skullfly/infloat
    (local.set $d (call $P_AproxDistance (i32.sub (i32.load offset=@mo.x (local.get $m)) (i32.load offset=@mo.x (local.get $t))) (i32.sub (i32.load offset=@mo.y (local.get $m)) (i32.load offset=@mo.y (local.get $t)))))
    (local.set $dz (i32.sub (i32.add (i32.load offset=@mo.z (local.get $t)) (i32.shr_s (i32.load offset=@mo.height (local.get $m)) (i32.const 1))) (i32.load offset=@mo.z (local.get $m))))
    (if (i32.and (i32.lt_s (local.get $dz) (i32.const 0)) (i32.lt_s (local.get $d) (i32.sub (i32.const 0) (i32.mul (local.get $dz) (i32.const 3)))))
      (then (i32.store offset=@mo.z (local.get $m) (i32.sub (i32.load offset=@mo.z (local.get $m)) (i32.const 0x40000))))
      (else (if (i32.and (i32.gt_s (local.get $dz) (i32.const 0)) (i32.lt_s (local.get $d) (i32.mul (local.get $dz) (i32.const 3))))
        (then (i32.store offset=@mo.z (local.get $m) (i32.add (i32.load offset=@mo.z (local.get $m)) (i32.const 0x40000)))))))))
  (local.set $skull (call $flag (local.get $m) (i32.const @MF_SKULLFLY)))
  (local.set $ult (i32.ge_s (global.get $gameversion) (i32.const @exe_ultimate)))
  (if (i32.le_s (i32.load offset=@mo.z (local.get $m)) (i32.load offset=@mo.floorz (local.get $m)))
    (then
      (if (i32.and (i32.ne (local.get $skull) (i32.const 0)) (local.get $ult)) (then (call $negmomz (local.get $m))))
      (if (i32.lt_s (i32.load offset=@mo.momz (local.get $m)) (i32.const 0)) (then
        (if (i32.and (i32.ne (local.get $p) (i32.const 0)) (i32.lt_s (i32.load offset=@mo.momz (local.get $m)) (i32.const -0x80000))) (then
          (i32.store offset=@pl.deltaviewheight (local.get $p) (i32.shr_s (i32.load offset=@mo.momz (local.get $m)) (i32.const 3)))
          (call $S_StartSound (local.get $m) (i32.const @sfx_oof))))
        (i32.store offset=@mo.momz (local.get $m) (i32.const 0))))
      (i32.store offset=@mo.z (local.get $m) (i32.load offset=@mo.floorz (local.get $m)))
      (if (i32.and (i32.ne (local.get $skull) (i32.const 0)) (i32.eqz (local.get $ult))) (then (call $negmomz (local.get $m))))
      (if (i32.eq (call $flag (local.get $m) (i32.const 0x11000)) (i32.const @MF_MISSILE)) (then (call $P_ExplodeMissile (local.get $m)) (return))))
    (else (if (i32.eqz (call $flag (local.get $m) (i32.const @MF_NOGRAVITY))) (then
      (i32.store offset=@mo.momz (local.get $m) (select (i32.const -0x20000) (i32.sub (i32.load offset=@mo.momz (local.get $m)) (i32.const 65536)) (i32.eqz (i32.load offset=@mo.momz (local.get $m)))))))))
  (if (i32.gt_s (i32.add (i32.load offset=@mo.z (local.get $m)) (i32.load offset=@mo.height (local.get $m))) (i32.load offset=@mo.ceilingz (local.get $m))) (then
    (if (i32.gt_s (i32.load offset=@mo.momz (local.get $m)) (i32.const 0)) (then (i32.store offset=@mo.momz (local.get $m) (i32.const 0))))
    (i32.store offset=@mo.z (local.get $m) (i32.sub (i32.load offset=@mo.ceilingz (local.get $m)) (i32.load offset=@mo.height (local.get $m))))
    (if (local.get $skull) (then (call $negmomz (local.get $m))))
    (if (i32.eq (call $flag (local.get $m) (i32.const 0x11000)) (i32.const @MF_MISSILE)) (then (call $P_ExplodeMissile (local.get $m)))))))

(func $copyspawnpoint (param $m i32) (param $src i32) (memory.copy (i32.add (local.get $m) (i32.const @mo.spx)) (local.get $src) (i32.const 20)))

(func $P_NightmareRespawn (param $m i32) (local $x i32) (local $y i32) (local $n i32) (local $s i32)
  (local.set $x (i32.shl (i32.load offset=@mo.spx (local.get $m)) (i32.const 16))) (local.set $y (i32.shl (i32.load offset=@mo.spy (local.get $m)) (i32.const 16)))
  (if (i32.eqz (call $P_CheckPosition (local.get $m) (local.get $x) (local.get $y))) (then (return)))
  (call $S_StartSound (call $P_SpawnMobj (i32.load offset=@mo.x (local.get $m)) (i32.load offset=@mo.y (local.get $m))
    (i32.load offset=@sec.floorheight (i32.load offset=@ss.sector (i32.load offset=@mo.subsector (local.get $m)))) (i32.const @MT_TFOG)) (i32.const @sfx_telept))
  (local.set $s (i32.load offset=@ss.sector (call $R_PointInSubsector (local.get $x) (local.get $y))))
  (call $S_StartSound (call $P_SpawnMobj (local.get $x) (local.get $y) (i32.load offset=@sec.floorheight (local.get $s)) (i32.const @MT_TFOG)) (i32.const @sfx_telept))
  (local.set $n (call $P_SpawnMobj (local.get $x) (local.get $y)
    (select (i32.const @ONCEILINGZ) (i32.const @ONFLOORZ) (i32.and (i32.load offset=@mi.flags (i32.load offset=@mo.info (local.get $m))) (i32.const @MF_SPAWNCEILING)))
    (i32.load offset=@mo.type (local.get $m))))
  (call $copyspawnpoint (local.get $n) (i32.add (local.get $m) (i32.const @mo.spx)))
  (i32.store offset=@mo.angle (local.get $n) (call $DegAngle (i32.load offset=@mo.spangle (local.get $m))))
  (if (i32.and (i32.load offset=@mo.spoptions (local.get $m)) (i32.const 8)) (then (call $setflag (local.get $n) (i32.const @MF_AMBUSH))))
  (i32.store offset=@mo.reactiontime (local.get $n) (i32.const 18))
  (call $P_RemoveMobj (local.get $m)))

(func $P_SpawnMobj (param $x i32) (param $y i32) (param $z i32) (param $type i32) (result i32) (local $m i32) (local $i i32) (local $s i32)
  (local.set $m (call $alloc (i32.const @mo.SIZE)))
  (local.set $i (i32.add (i32.const @mobjinfo) (i32.mul (local.get $type) (i32.const @mi.SIZE))))
  (i32.store offset=@mo.type (local.get $m) (local.get $type)) (i32.store offset=@mo.info (local.get $m) (local.get $i))
  (i32.store offset=@mo.x (local.get $m) (local.get $x)) (i32.store offset=@mo.y (local.get $m) (local.get $y))
  (i32.store offset=@mo.radius (local.get $m) (i32.load offset=@mi.radius (local.get $i))) (i32.store offset=@mo.height (local.get $m) (i32.load offset=@mi.height (local.get $i)))
  (i32.store offset=@mo.flags (local.get $m) (i32.load offset=@mi.flags (local.get $i))) (i32.store offset=@mo.health (local.get $m) (i32.load offset=@mi.spawnhealth (local.get $i)))
  (if (i32.ne (global.get $gameskill) (i32.const @sk_nightmare)) (then (i32.store offset=@mo.reactiontime (local.get $m) (i32.load offset=@mi.reactiontime (local.get $i)))))
  (i32.store offset=@mo.lastlook (local.get $m) (i32.and (call $P_Random) (i32.const 3)))
  (call $setstatefields (local.get $m) (i32.load offset=@mi.spawnstate (local.get $i)) (call $state (i32.load offset=@mi.spawnstate (local.get $i))))
  (call $P_SetThingPosition (local.get $m))
  (local.set $s (i32.load offset=@ss.sector (i32.load offset=@mo.subsector (local.get $m))))
  (i32.store offset=@mo.floorz (local.get $m) (i32.load offset=@sec.floorheight (local.get $s)))
  (i32.store offset=@mo.ceilingz (local.get $m) (i32.load offset=@sec.ceilingheight (local.get $s)))
  (if (i32.eq (local.get $z) (i32.const @ONFLOORZ)) (then (local.set $z (i32.load offset=@mo.floorz (local.get $m))))
  (else (if (i32.eq (local.get $z) (i32.const @ONCEILINGZ)) (then (local.set $z (i32.sub (i32.load offset=@mo.ceilingz (local.get $m)) (i32.load offset=@mi.height (local.get $i))))))))
  (i32.store offset=@mo.z (local.get $m) (local.get $z))
  (call $P_AddThinker (local.get $m) (i32.const @TF_MOBJ))
  (local.get $m))

(func $P_RemoveMobj (param $m i32)
  (if (i32.and (i32.eq (call $flag (local.get $m) (i32.const 0x20001)) (i32.const @MF_SPECIAL))
      (i32.and (i32.ne (i32.load offset=@mo.type (local.get $m)) (i32.const @MT_INV)) (i32.ne (i32.load offset=@mo.type (local.get $m)) (i32.const @MT_INS)))) (then
    (memory.copy (i32.add (i32.const @itemresp) (i32.mul (global.get $iquehead) (i32.const 20))) (i32.add (local.get $m) (i32.const @mo.spx)) (i32.const 20))
    (i32.store offset=@itemresptime (i32.shl (global.get $iquehead) (i32.const 2)) (global.get $leveltime))
    (global.set $iquehead (i32.and (i32.add (global.get $iquehead) (i32.const 1)) (i32.const 127)))
    (if (i32.eq (global.get $iquehead) (global.get $iquetail)) (then (global.set $iquetail (i32.and (i32.add (global.get $iquetail) (i32.const 1)) (i32.const 127)))))))
  (call $P_UnsetThingPosition (local.get $m))
  (call $S_StopSound (local.get $m))
  (call $P_RemoveThinker (local.get $m)))

(func $findtype (param $num i32) (result i32) (local $i i32)
  (block $e (loop $l (br_if $e (i32.ge_s (local.get $i) (i32.const 137)))
    (br_if $e (i32.eq (i32.load offset=@mobjinfo (i32.mul (local.get $i) (i32.const @mi.SIZE))) (local.get $num)))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
  (local.get $i))

(func $P_RespawnSpecials (local $t i32) (local $x i32) (local $y i32) (local $m i32) (local $i i32)
  (if (i32.or (i32.ne (global.get $deathmatch) (i32.const 2)) (i32.eq (global.get $iquehead) (global.get $iquetail))) (then (return)))
  (if (i32.lt_s (i32.sub (global.get $leveltime) (i32.load offset=@itemresptime (i32.shl (global.get $iquetail) (i32.const 2)))) (i32.const 1050)) (then (return)))
  (local.set $t (i32.add (i32.const @itemresp) (i32.mul (global.get $iquetail) (i32.const 20))))
  (local.set $x (i32.shl (i32.load (local.get $t)) (i32.const 16))) (local.set $y (i32.shl (i32.load offset=4 (local.get $t)) (i32.const 16)))
  (call $S_StartSound (call $P_SpawnMobj (local.get $x) (local.get $y)
    (i32.load offset=@sec.floorheight (i32.load offset=@ss.sector (call $R_PointInSubsector (local.get $x) (local.get $y)))) (i32.const @MT_IFOG)) (i32.const @sfx_itmbk))
  (local.set $i (call $findtype (i32.load offset=12 (local.get $t))))
  (if (i32.lt_s (local.get $i) (i32.const 137)) (then
    (local.set $m (call $P_SpawnMobj (local.get $x) (local.get $y)
      (select (i32.const @ONCEILINGZ) (i32.const @ONFLOORZ) (i32.and (i32.load offset=@mobjinfo.flags (i32.mul (local.get $i) (i32.const @mi.SIZE))) (i32.const @MF_SPAWNCEILING))) (local.get $i)))
    (call $copyspawnpoint (local.get $m) (local.get $t))
    (i32.store offset=@mo.angle (local.get $m) (call $DegAngle (i32.load offset=8 (local.get $t))))))
  (global.set $iquetail (i32.and (i32.add (global.get $iquetail) (i32.const 1)) (i32.const 127))))

(func $P_SpawnPlayer (param $mt i32) (local $n i32) (local $p i32) (local $m i32) (local $i i32)
  (local.set $n (i32.sub (i32.load offset=12 (local.get $mt)) (i32.const 1)))
  (if (i32.ge_u (local.get $n) (i32.const 4)) (then (return)))
  (if (i32.eqz (i32.load offset=@playeringame (i32.shl (local.get $n) (i32.const 2)))) (then (return)))
  (local.set $p (call $player (local.get $n)))
  (if (i32.eq (i32.load offset=@pl.playerstate (local.get $p)) (i32.const @PST_REBORN)) (then (call $G_PlayerReborn (local.get $p))))
  (local.set $m (call $P_SpawnMobj (i32.shl (i32.load (local.get $mt)) (i32.const 16)) (i32.shl (i32.load offset=4 (local.get $mt)) (i32.const 16)) (i32.const @ONFLOORZ) (i32.const @MT_PLAYER)))
  (call $setflag (local.get $m) (i32.shl (local.get $n) (i32.const @MF_TRANSSHIFT)))
  (i32.store offset=@mo.angle (local.get $m) (call $DegAngle (i32.load offset=8 (local.get $mt))))
  (i32.store offset=@mo.player (local.get $m) (local.get $p))
  (i32.store offset=@mo.health (local.get $m) (i32.load offset=@pl.health (local.get $p)))
  (i32.store offset=@pl.mo (local.get $p) (local.get $m))
  (i32.store offset=@pl.playerstate (local.get $p) (i32.const @PST_LIVE))
  (i32.store offset=@pl.refire (local.get $p) (i32.const 0)) (i32.store offset=@pl.message (local.get $p) (i32.const 0))
  (i32.store offset=@pl.damagecount (local.get $p) (i32.const 0)) (i32.store offset=@pl.bonuscount (local.get $p) (i32.const 0))
  (i32.store offset=@pl.extralight (local.get $p) (i32.const 0)) (i32.store offset=@pl.fixedcolormap (local.get $p) (i32.const 0))
  (i32.store offset=@pl.viewheight (local.get $p) (i32.const @VIEWHEIGHT))
  (call $P_SetupPsprites (local.get $p))
  (if (global.get $deathmatch) (then (loop $l
    (i32.store offset=@pl.cards (i32.add (local.get $p) (i32.shl (local.get $i) (i32.const 2))) (i32.const 1))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 6))))))
  (if (i32.eq (local.get $n) (global.get $consoleplayer)) (then (call $ST_Start) (call $HU_Start))))

(func $P_SpawnMapThing (param $mt i32) (local $type i32) (local $i i32) (local $inf i32) (local $m i32) (local $bit i32)
  (local.set $type (i32.load offset=12 (local.get $mt)))
  (if (i32.eq (local.get $type) (i32.const 11)) (then
    (if (i32.lt_s (global.get $numdmstarts) (i32.const 10)) (then
      (memory.copy (i32.add (i32.const @dmstarts) (i32.mul (global.get $numdmstarts) (i32.const 20))) (local.get $mt) (i32.const 20))
      (global.set $numdmstarts (i32.add (global.get $numdmstarts) (i32.const 1)))))
    (return)))
  (if (i32.le_s (local.get $type) (i32.const 4)) (then
    (if (i32.le_s (local.get $type) (i32.const 0)) (then (return)))
    (memory.copy (i32.add (i32.const @playerstarts) (i32.mul (i32.sub (local.get $type) (i32.const 1)) (i32.const 20))) (local.get $mt) (i32.const 20))
    (if (i32.eqz (global.get $deathmatch)) (then (call $P_SpawnPlayer (local.get $mt))))
    (return)))
  (if (i32.and (i32.eqz (global.get $netgame)) (i32.ne (i32.and (i32.load offset=16 (local.get $mt)) (i32.const 16)) (i32.const 0))) (then (return)))
  (local.set $bit (i32.shl (i32.const 1) (call $max (i32.const 0) (call $min (i32.const 2) (i32.sub (global.get $gameskill) (i32.const 1))))))
  (if (i32.eqz (i32.and (i32.load offset=16 (local.get $mt)) (local.get $bit))) (then (return)))
  (local.set $i (call $findtype (local.get $type)))
  (if (i32.ge_s (local.get $i) (i32.const 137)) (then (call $I_Error (i64.const @'THINGTYP') (local.get $type))))
  (local.set $inf (i32.load offset=@mobjinfo.flags (i32.mul (local.get $i) (i32.const @mi.SIZE))))
  (if (i32.and (i32.ne (global.get $deathmatch) (i32.const 0)) (i32.ne (i32.and (local.get $inf) (i32.const @MF_NOTDMATCH)) (i32.const 0))) (then (return)))
  (if (i32.and (i32.ne (global.get $nomonsters) (i32.const 0)) (i32.or (i32.eq (local.get $i) (i32.const @MT_SKULL)) (i32.ne (i32.and (local.get $inf) (i32.const @MF_COUNTKILL)) (i32.const 0)))) (then (return)))
  (local.set $m (call $P_SpawnMobj (i32.shl (i32.load (local.get $mt)) (i32.const 16)) (i32.shl (i32.load offset=4 (local.get $mt)) (i32.const 16))
    (select (i32.const @ONCEILINGZ) (i32.const @ONFLOORZ) (i32.and (local.get $inf) (i32.const @MF_SPAWNCEILING))) (local.get $i)))
  (call $copyspawnpoint (local.get $m) (local.get $mt))
  (if (i32.gt_s (i32.load offset=@mo.tics (local.get $m)) (i32.const 0)) (then
    (i32.store offset=@mo.tics (local.get $m) (i32.add (i32.const 1) (i32.rem_s (call $P_Random) (i32.load offset=@mo.tics (local.get $m)))))))
  (if (i32.and (local.get $inf) (i32.const @MF_COUNTKILL)) (then (global.set $totalkills (i32.add (global.get $totalkills) (i32.const 1)))))
  (if (i32.and (local.get $inf) (i32.const @MF_COUNTITEM)) (then (global.set $totalitems (i32.add (global.get $totalitems) (i32.const 1)))))
  (i32.store offset=@mo.angle (local.get $m) (call $DegAngle (i32.load offset=8 (local.get $mt))))
  (if (i32.and (i32.load offset=16 (local.get $mt)) (i32.const 8)) (then (call $setflag (local.get $m) (i32.const @MF_AMBUSH)))))

(func $P_SpawnPuff (param $x i32) (param $y i32) (param $z i32) (local $m i32)
  (local.set $z (i32.add (local.get $z) (i32.shl (call $P_SubRandom) (i32.const 10))))
  (local.set $m (call $P_SpawnMobj (local.get $x) (local.get $y) (local.get $z) (i32.const @MT_PUFF)))
  (i32.store offset=@mo.momz (local.get $m) (i32.const 65536))
  (call $randtics (local.get $m))
  (if (i32.eq (global.get $attackrange) (i32.const @MELEERANGE)) (then (drop (call $P_SetMobjState (local.get $m) (i32.const @S_PUFF3))))))

(func $P_SpawnBlood (param $x i32) (param $y i32) (param $z i32) (param $damage i32) (local $m i32)
  (local.set $z (i32.add (local.get $z) (i32.shl (call $P_SubRandom) (i32.const 10))))
  (local.set $m (call $P_SpawnMobj (local.get $x) (local.get $y) (local.get $z) (i32.const @MT_BLOOD)))
  (i32.store offset=@mo.momz (local.get $m) (i32.const 0x20000))
  (call $randtics (local.get $m))
  (if (i32.lt_s (local.get $damage) (i32.const 9)) (then (drop (call $P_SetMobjState (local.get $m) (i32.const @S_BLOOD3))))
  (else (if (i32.le_s (local.get $damage) (i32.const 12)) (then (drop (call $P_SetMobjState (local.get $m) (i32.const @S_BLOOD2))))))))

(func $P_CheckMissileSpawn (param $m i32)
  (call $randtics (local.get $m))
  (i32.store offset=@mo.x (local.get $m) (i32.add (i32.load offset=@mo.x (local.get $m)) (i32.shr_s (i32.load offset=@mo.momx (local.get $m)) (i32.const 1))))
  (i32.store offset=@mo.y (local.get $m) (i32.add (i32.load offset=@mo.y (local.get $m)) (i32.shr_s (i32.load offset=@mo.momy (local.get $m)) (i32.const 1))))
  (i32.store offset=@mo.z (local.get $m) (i32.add (i32.load offset=@mo.z (local.get $m)) (i32.shr_s (i32.load offset=@mo.momz (local.get $m)) (i32.const 1))))
  (if (i32.eqz (call $P_TryMove (local.get $m) (i32.load offset=@mo.x (local.get $m)) (i32.load offset=@mo.y (local.get $m)))) (then (call $P_ExplodeMissile (local.get $m)))))

(func $missilemom (param $m i32) (param $an i32) (local $sp i32)
  (local.set $sp (i32.load offset=@mi.speed (i32.load offset=@mo.info (local.get $m))))
  (i32.store offset=@mo.angle (local.get $m) (local.get $an))
  (i32.store offset=@mo.momx (local.get $m) (call $FixedMul (local.get $sp) (call $cos (i32.shr_u (local.get $an) (i32.const 19)))))
  (i32.store offset=@mo.momy (local.get $m) (call $FixedMul (local.get $sp) (call $sin (i32.shr_u (local.get $an) (i32.const 19))))))

(func $newmissile (param $src i32) (param $type i32) (result i32) (local $m i32) (local $s i32)
  (local.set $m (call $P_SpawnMobj (i32.load offset=@mo.x (local.get $src)) (i32.load offset=@mo.y (local.get $src)) (i32.add (i32.load offset=@mo.z (local.get $src)) (i32.const 0x200000)) (local.get $type)))
  (local.set $s (i32.load offset=@mi.seesound (i32.load offset=@mo.info (local.get $m))))
  (if (local.get $s) (then (call $S_StartSound (local.get $m) (local.get $s))))
  (i32.store offset=@mo.target (local.get $m) (local.get $src))
  (local.get $m))

(func $P_SpawnMissile (param $src i32) (param $dest i32) (param $type i32) (result i32) (local $m i32) (local $an i32) (local $d i32)
  (local.set $m (call $newmissile (local.get $src) (local.get $type)))
  (local.set $an (call $PointToAngle (i32.load offset=@mo.x (local.get $src)) (i32.load offset=@mo.y (local.get $src)) (i32.load offset=@mo.x (local.get $dest)) (i32.load offset=@mo.y (local.get $dest))))
  (if (call $flag (local.get $dest) (i32.const @MF_SHADOW)) (then (local.set $an (i32.add (local.get $an) (i32.shl (call $P_SubRandom) (i32.const 20))))))
  (call $missilemom (local.get $m) (local.get $an))
  (local.set $d (i32.div_s (call $P_AproxDistance (i32.sub (i32.load offset=@mo.x (local.get $dest)) (i32.load offset=@mo.x (local.get $src))) (i32.sub (i32.load offset=@mo.y (local.get $dest)) (i32.load offset=@mo.y (local.get $src))))
    (i32.load offset=@mi.speed (i32.load offset=@mo.info (local.get $m)))))
  (if (i32.lt_s (local.get $d) (i32.const 1)) (then (local.set $d (i32.const 1))))
  (i32.store offset=@mo.momz (local.get $m) (i32.div_s (i32.sub (i32.load offset=@mo.z (local.get $dest)) (i32.load offset=@mo.z (local.get $src))) (local.get $d)))
  (call $P_CheckMissileSpawn (local.get $m))
  (local.get $m))

(func $P_SpawnPlayerMissile (param $src i32) (param $type i32) (local $m i32) (local $an i32) (local $sl i32)
  (local.set $an (i32.load offset=@mo.angle (local.get $src)))
  (local.set $sl (call $P_AimLineAttack (local.get $src) (local.get $an) (i32.const 0x4000000)))
  (if (i32.eqz (global.get $linetarget)) (then
    (local.set $an (i32.add (local.get $an) (i32.const 0x4000000)))
    (local.set $sl (call $P_AimLineAttack (local.get $src) (local.get $an) (i32.const 0x4000000)))
    (if (i32.eqz (global.get $linetarget)) (then
      (local.set $an (i32.sub (local.get $an) (i32.const 0x8000000)))
      (local.set $sl (call $P_AimLineAttack (local.get $src) (local.get $an) (i32.const 0x4000000)))
      (if (i32.eqz (global.get $linetarget)) (then (local.set $an (i32.load offset=@mo.angle (local.get $src))) (local.set $sl (i32.const 0))))))))
  (local.set $m (call $newmissile (local.get $src) (local.get $type)))
  (call $missilemom (local.get $m) (local.get $an))
  (i32.store offset=@mo.momz (local.get $m) (call $FixedMul (i32.load offset=@mi.speed (i32.load offset=@mo.info (local.get $m))) (local.get $sl)))
  (call $P_CheckMissileSpawn (local.get $m)))
