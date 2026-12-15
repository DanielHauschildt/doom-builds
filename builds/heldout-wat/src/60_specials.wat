;; ===================================================================
;; Line and sector specials: triggers, switches, teleport (p_spec, p_switch, p_telept)
;; ===================================================================
;; one record per line special: trigger (1=W1 2=WR 3=S1 4=SR), action, type argument, amount
(data (i32.const @linespecials)
  "\00\00\00\00" ;; 0: -
  "\00\00\00\00" ;; 1: manual door
  "\01\01\03\00" ;; 2: W1 door 3
  "\01\01\02\00" ;; 3: W1 door 2
  "\01\01\00\00" ;; 4: W1 door
  "\01\02\03\00" ;; 5: W1 floor 3
  "\01\03\04\00" ;; 6: W1 ceiling 4
  "\03\05\00\00" ;; 7: S1 stairs
  "\01\05\00\00" ;; 8: W1 stairs
  "\03\0c\00\00" ;; 9: S1 donut
  "\01\04\01\00" ;; 10: W1 plat 1
  "\03\0d\00\00" ;; 11: S1 exit
  "\01\06\00\00" ;; 12: W1 light on
  "\01\06\ff\00" ;; 13: W1 light on 255
  "\03\04\02\20" ;; 14: S1 plat 2
  "\03\04\02\18" ;; 15: S1 plat 2
  "\01\01\01\00" ;; 16: W1 door 1
  "\01\07\00\00" ;; 17: W1 strobe
  "\03\02\04\00" ;; 18: S1 floor 4
  "\01\02\00\00" ;; 19: W1 floor
  "\03\04\03\00" ;; 20: S1 plat 3
  "\03\04\01\00" ;; 21: S1 plat 1
  "\01\04\03\00" ;; 22: W1 plat 3
  "\03\02\01\00" ;; 23: S1 floor 1
  "\00\00\00\00" ;; 24: gun
  "\01\03\03\00" ;; 25: W1 ceiling 3
  "\00\00\00\00" ;; 26: manual door, blue
  "\00\00\00\00" ;; 27: manual door, yellow
  "\00\00\00\00" ;; 28: manual door, red
  "\03\01\00\00" ;; 29: S1 door
  "\01\02\05\00" ;; 30: W1 floor 5
  "\00\00\00\00" ;; 31: manual open
  "\00\00\00\00" ;; 32: manual open, blue
  "\00\00\00\00" ;; 33: manual open, red
  "\00\00\00\00" ;; 34: manual open, yellow
  "\01\06\23\00" ;; 35: W1 light on 35
  "\01\02\02\00" ;; 36: W1 floor 2
  "\01\02\06\00" ;; 37: W1 floor 6
  "\01\02\01\00" ;; 38: W1 floor 1
  "\01\09\00\00" ;; 39: W1 teleport
  "\01\10\00\00" ;; 40: W1 ceiling+floor
  "\03\03\00\00" ;; 41: S1 ceiling
  "\04\01\02\00" ;; 42: SR door 2
  "\04\03\00\00" ;; 43: SR ceiling
  "\01\03\02\00" ;; 44: W1 ceiling 2
  "\04\02\00\00" ;; 45: SR floor
  "\00\00\00\00" ;; 46: gun
  "\00\00\00\00" ;; 47: gun
  "\00\00\00\00" ;; 48: scroll
  "\03\03\03\00" ;; 49: S1 ceiling 3
  "\03\01\02\00" ;; 50: S1 door 2
  "\03\0e\00\00" ;; 51: S1 secret exit
  "\02\0d\00\00" ;; 52: WR exit
  "\01\04\00\00" ;; 53: W1 plat
  "\01\0a\00\00" ;; 54: W1 stop plat
  "\03\02\09\00" ;; 55: S1 floor 9
  "\01\02\09\00" ;; 56: W1 floor 9
  "\01\0b\00\00" ;; 57: W1 stop crusher
  "\01\02\07\00" ;; 58: W1 floor 7
  "\01\02\08\00" ;; 59: W1 floor 8
  "\04\02\01\00" ;; 60: SR floor 1
  "\04\01\03\00" ;; 61: SR door 3
  "\04\04\01\00" ;; 62: SR plat 1
  "\04\01\00\00" ;; 63: SR door
  "\04\02\03\00" ;; 64: SR floor 3
  "\04\02\09\00" ;; 65: SR floor 9
  "\04\04\02\18" ;; 66: SR plat 2
  "\04\04\02\20" ;; 67: SR plat 2
  "\04\04\03\00" ;; 68: SR plat 3
  "\04\02\04\00" ;; 69: SR floor 4
  "\04\02\02\00" ;; 70: SR floor 2
  "\03\02\02\00" ;; 71: S1 floor 2
  "\02\03\02\00" ;; 72: WR ceiling 2
  "\02\03\03\00" ;; 73: WR ceiling 3
  "\02\0b\00\00" ;; 74: WR stop crusher
  "\02\01\02\00" ;; 75: WR door 2
  "\02\01\01\00" ;; 76: WR door 1
  "\02\03\04\00" ;; 77: WR ceiling 4
  "\00\00\00\00" ;; 78: -
  "\02\06\23\00" ;; 79: WR light on 35
  "\02\06\00\00" ;; 80: WR light on
  "\02\06\ff\00" ;; 81: WR light on 255
  "\02\02\01\00" ;; 82: WR floor 1
  "\02\02\00\00" ;; 83: WR floor
  "\02\02\06\00" ;; 84: WR floor 6
  "\00\00\00\00" ;; 85: -
  "\02\01\03\00" ;; 86: WR door 3
  "\02\04\00\00" ;; 87: WR plat
  "\02\04\01\00" ;; 88: WR plat 1
  "\02\0a\00\00" ;; 89: WR stop plat
  "\02\01\00\00" ;; 90: WR door
  "\02\02\03\00" ;; 91: WR floor 3
  "\02\02\07\00" ;; 92: WR floor 7
  "\02\02\08\00" ;; 93: WR floor 8
  "\02\02\09\00" ;; 94: WR floor 9
  "\02\04\03\00" ;; 95: WR plat 3
  "\02\02\05\00" ;; 96: WR floor 5
  "\02\09\00\00" ;; 97: WR teleport
  "\02\02\02\00" ;; 98: WR floor 2
  "\04\0f\06\00" ;; 99: SR locked door 6
  "\01\05\01\00" ;; 100: W1 stairs 1
  "\03\02\03\00" ;; 101: S1 floor 3
  "\03\02\00\00" ;; 102: S1 floor
  "\03\01\03\00" ;; 103: S1 door 3
  "\01\08\00\00" ;; 104: W1 lights off
  "\02\01\05\00" ;; 105: WR door 5
  "\02\01\06\00" ;; 106: WR door 6
  "\02\01\07\00" ;; 107: WR door 7
  "\01\01\05\00" ;; 108: W1 door 5
  "\01\01\06\00" ;; 109: W1 door 6
  "\01\01\07\00" ;; 110: W1 door 7
  "\03\01\05\00" ;; 111: S1 door 5
  "\03\01\06\00" ;; 112: S1 door 6
  "\03\01\07\00" ;; 113: S1 door 7
  "\04\01\05\00" ;; 114: SR door 5
  "\04\01\06\00" ;; 115: SR door 6
  "\04\01\07\00" ;; 116: SR door 7
  "\00\00\00\00" ;; 117: manual blaze
  "\00\00\00\00" ;; 118: manual blaze open
  "\01\02\04\00" ;; 119: W1 floor 4
  "\02\04\04\00" ;; 120: WR plat 4
  "\01\04\04\00" ;; 121: W1 plat 4
  "\03\04\04\00" ;; 122: S1 plat 4
  "\04\04\04\00" ;; 123: SR plat 4
  "\02\0e\00\00" ;; 124: WR secret exit
  "\01\09\00\00" ;; 125: W1 teleport
  "\02\09\00\00" ;; 126: WR teleport
  "\03\05\01\00" ;; 127: S1 stairs 1
  "\02\02\04\00" ;; 128: WR floor 4
  "\02\02\0a\00" ;; 129: WR floor 10
  "\01\02\0a\00" ;; 130: W1 floor 10
  "\03\02\0a\00" ;; 131: S1 floor 10
  "\04\02\0a\00" ;; 132: SR floor 10
  "\03\0f\06\00" ;; 133: S1 locked door 6
  "\04\0f\06\00" ;; 134: SR locked door 6
  "\03\0f\06\00" ;; 135: S1 locked door 6
  "\04\0f\06\00" ;; 136: SR locked door 6
  "\03\0f\06\00" ;; 137: S1 locked door 6
  "\04\06\ff\00" ;; 138: SR light on 255
  "\04\06\23\00" ;; 139: SR light on 35
  "\03\02\0c\00" ;; 140: S1 floor 12
  "\01\03\05\00" ;; 141: W1 ceiling 5
)
(global $numswitches (mut i32) (i32.const 0)) (global $numanims (mut i32) (i32.const 0)) (global $numscrollers (mut i32) (i32.const 0))

;; ----------------------------------------------------------- sector searches
(func $getNextSector (param $l i32) (param $s i32) (result i32)
  (if (i32.eqz (i32.and (i32.load offset=@ln.flags (local.get $l)) (i32.const @ML_TWOSIDED))) (then (return (i32.const 0))))
  (if (i32.eq (i32.load offset=@ln.front (local.get $l)) (local.get $s)) (then (return (i32.load offset=@ln.back (local.get $l)))))
  (i32.load offset=@ln.front (local.get $l)))
;; i-th line of a sector
(func $secline (param $s i32) (param $i i32) (result i32) (i32.load (i32.add (i32.load offset=@sec.lines (local.get $s)) (i32.shl (local.get $i) (i32.const 2)))))

;; fold over neighbours: field at byte offset $f, $want 0 = minimum, 1 = maximum, start value $v
(func $surround (param $s i32) (param $f i32) (param $want i32) (param $v i32) (result i32) (local $i i32) (local $n i32) (local $o i32) (local $h i32)
  (local.set $n (i32.load offset=@sec.linecount (local.get $s)))
  (block $e (loop $l (br_if $e (i32.ge_s (local.get $i) (local.get $n)))
    (local.set $o (call $getNextSector (call $secline (local.get $s) (local.get $i)) (local.get $s)))
    (if (local.get $o) (then
      (local.set $h (i32.load (i32.add (local.get $o) (local.get $f))))
      (local.set $v (if (result i32) (local.get $want) (then (call $max (local.get $v) (local.get $h))) (else (call $min (local.get $v) (local.get $h)))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
  (local.get $v))
(func $LowestFloor (param $s i32) (result i32) (call $surround (local.get $s) (i32.const @sec.floorheight) (i32.const 0) (i32.load offset=@sec.floorheight (local.get $s))))
(func $HighestFloor (param $s i32) (result i32) (call $surround (local.get $s) (i32.const @sec.floorheight) (i32.const 1) (i32.const 0xFE0C0000)))
(func $LowestCeiling (param $s i32) (result i32) (call $surround (local.get $s) (i32.const @sec.ceilingheight) (i32.const 0) (i32.const @MAXINT)))
(func $HighestCeiling (param $s i32) (result i32) (call $surround (local.get $s) (i32.const @sec.ceilingheight) (i32.const 1) (i32.const 0)))
(func $MinLight (param $s i32) (param $max i32) (result i32) (call $surround (local.get $s) (i32.const @sec.lightlevel) (i32.const 0) (local.get $max)))

(func $NextHighestFloor (param $s i32) (param $cur i32) (result i32) (local $h i32) (local $i i32) (local $o i32) (local $f i32) (local $height i32) (local $min i32)
  (local.set $height (local.get $cur)) (local.set $min (i32.const @MAXINT))
  (block $e (loop $l (br_if $e (i32.ge_s (local.get $i) (i32.load offset=@sec.linecount (local.get $s))))
    (local.set $o (call $getNextSector (call $secline (local.get $s) (local.get $i)) (local.get $s)))
    (if (local.get $o) (then
      (local.set $f (i32.load offset=@sec.floorheight (local.get $o)))
      (if (i32.gt_s (local.get $f) (local.get $height)) (then
        (if (i32.eq (local.get $h) (i32.const 21)) (then (local.set $height (local.get $f))))
        (if (i32.ge_s (local.get $h) (i32.const 22)) (then (call $I_Error (i64.const @'ADJOIN22') (call $secnum (local.get $s)))))
        (local.set $h (i32.add (local.get $h) (i32.const 1)))
        (local.set $min (call $min (local.get $min) (local.get $f)))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
  (if (i32.eqz (local.get $h)) (then (return (select (i32.const 0) (local.get $cur) (i32.lt_s (global.get $gameversion) (i32.const @exe_doom_1_5))))))
  (local.get $min))

(func $SectorFromTag (param $line i32) (param $start i32) (result i32) (local $s i32)
  (loop $l
    (local.set $start (i32.add (local.get $start) (i32.const 1)))
    (if (i32.ge_s (local.get $start) (global.get $numsectors)) (then (return (i32.const -1))))
    (br_if $l (i32.ne (i32.load offset=@sec.tag (call $sector (local.get $start))) (i32.load offset=@ln.tag (local.get $line)))))
  (local.get $start))
(func $secsound (param $s i32) (param $snd i32) (call $S_StartSound (i32.add (local.get $s) (i32.const @sec.soundorg)) (local.get $snd)))

;; ----------------------------------------------------------- dispatch
;; runs a table action; returns the EV_ function's success value
(func $DoSpecial (param $l i32) (param $side i32) (param $t i32) (param $act i32) (param $arg i32) (param $amount i32) (result i32)
  (block $cf (block $locked (block $sexit (block $exit (block $donut (block $cstop (block $pstop (block $tele (block $loff (block $strobe
  (block $light (block $stairs (block $plat (block $ceil (block $floor (block $door (block $none
    (br_table $none $door $floor $ceil $plat $stairs $light $strobe $loff $tele $pstop $cstop $donut $exit $sexit $locked $cf (local.get $act)))
    (return (i32.const 0)))
    (return (call $EV_DoDoor (local.get $l) (local.get $arg))))
    (return (call $EV_DoFloor (local.get $l) (local.get $arg))))
    (return (call $EV_DoCeiling (local.get $l) (local.get $arg))))
    (return (call $EV_DoPlat (local.get $l) (local.get $arg) (local.get $amount))))
    (return (call $EV_BuildStairs (local.get $l) (local.get $arg))))
    (call $EV_LightTurnOn (local.get $l) (local.get $arg)) (return (i32.const 1)))
    (call $EV_StartLightStrobing (local.get $l)) (return (i32.const 1)))
    (call $EV_TurnTagLightsOff (local.get $l)) (return (i32.const 1)))
    (return (call $EV_Teleport (local.get $l) (local.get $side) (local.get $t))))
    (call $EV_StopPlat (local.get $l)) (return (i32.const 1)))
    (return (call $EV_CeilingCrushStop (local.get $l))))
    (return (call $EV_DoDonut (local.get $l))))
    (call $G_ExitLevel) (return (i32.const 1)))
    (call $G_SecretExitLevel) (return (i32.const 1)))
    (return (call $EV_DoLockedDoor (local.get $l) (local.get $arg) (local.get $t))))
  (drop (call $EV_DoCeiling (local.get $l) (i32.const @raiseToHighest)))
  (call $EV_DoFloor (local.get $l) (i32.const @lowerFloorToLowest)))

(func $runspecial (param $l i32) (param $side i32) (param $t i32) (param $r i32) (result i32)
  (call $DoSpecial (local.get $l) (local.get $side) (local.get $t) (i32.load8_u offset=1 (local.get $r)) (i32.load8_u offset=2 (local.get $r)) (i32.load8_u offset=3 (local.get $r))))
(func $specialrec (param $n i32) (result i32)
  (if (i32.ge_u (local.get $n) (i32.const 142)) (then (return (i32.const @linespecials))))
  (i32.add (i32.const @linespecials) (i32.shl (local.get $n) (i32.const 2))))

(func $P_CrossSpecialLine (param $l i32) (param $side i32) (param $t i32) (local $sp i32) (local $ty i32) (local $r i32)
  (local.set $sp (i32.load offset=@ln.special (local.get $l))) (local.set $ty (i32.load offset=@mo.type (local.get $t)))
  (if (i32.eqz (global.get $gameversion))
    (then (if (i32.and (i32.gt_s (local.get $sp) (i32.const 98)) (i32.ne (local.get $sp) (i32.const 104))) (then (return))))
    (else (if (i32.eqz (i32.load offset=@mo.player (local.get $t))) (then
      (if (i32.or (i32.or (i32.or (i32.eq (local.get $ty) (i32.const @MT_ROCKET)) (i32.eq (local.get $ty) (i32.const @MT_PLASMA))) (i32.or (i32.eq (local.get $ty) (i32.const @MT_BFG)) (i32.eq (local.get $ty) (i32.const @MT_TROOPSHOT))))
         (i32.or (i32.eq (local.get $ty) (i32.const @MT_HEADSHOT)) (i32.eq (local.get $ty) (i32.const @MT_BRUISERSHOT)))) (then (return)))))))
  (if (i32.load offset=@mo.player (local.get $t))
    (then (if (i32.or (i32.eq (local.get $sp) (i32.const 125)) (i32.eq (local.get $sp) (i32.const 126))) (then (return))))
    (else (if (i32.eqz (i32.or (i32.or (i32.or (i32.eq (local.get $sp) (i32.const 39)) (i32.eq (local.get $sp) (i32.const 97))) (i32.or (i32.eq (local.get $sp) (i32.const 125)) (i32.eq (local.get $sp) (i32.const 126))))
        (i32.or (i32.or (i32.eq (local.get $sp) (i32.const 4)) (i32.eq (local.get $sp) (i32.const 10))) (i32.eq (local.get $sp) (i32.const 88))))) (then (return)))))
  (local.set $r (call $specialrec (local.get $sp)))
  (if (i32.gt_u (i32.sub (i32.load8_u (local.get $r)) (i32.const 1)) (i32.const 1)) (then (return)))
  (drop (call $runspecial (local.get $l) (local.get $side) (local.get $t) (local.get $r)))
  (if (i32.eq (i32.load8_u (local.get $r)) (i32.const 1)) (then (i32.store offset=@ln.special (local.get $l) (i32.const 0)))))

(func $P_UseSpecialLine (param $t i32) (param $l i32) (param $side i32) (result i32) (local $sp i32) (local $r i32)
  (local.set $sp (i32.load offset=@ln.special (local.get $l)))
  (if (local.get $side) (then (return (i32.eq (local.get $sp) (i32.const 124)))))
  (if (i32.eqz (i32.load offset=@mo.player (local.get $t))) (then
    (if (i32.and (i32.load offset=@ln.flags (local.get $l)) (i32.const @ML_SECRET)) (then (return (i32.const 0))))
    (if (i32.eqz (i32.or (i32.eq (local.get $sp) (i32.const 1)) (i32.lt_u (i32.sub (local.get $sp) (i32.const 32)) (i32.const 3)))) (then (return (i32.const 0))))))
  (if (i32.or (i32.or (i32.eq (local.get $sp) (i32.const 1)) (i32.lt_u (i32.sub (local.get $sp) (i32.const 26)) (i32.const 3)))
       (i32.or (i32.lt_u (i32.sub (local.get $sp) (i32.const 31)) (i32.const 4)) (i32.lt_u (i32.sub (local.get $sp) (i32.const 117)) (i32.const 2)))) (then
    (call $EV_VerticalDoor (local.get $l) (local.get $t)) (return (i32.const 1))))
  (local.set $r (call $specialrec (local.get $sp)))
  (if (i32.ge_u (i32.load8_u (local.get $r)) (i32.const 3)) (then
    (if (call $runspecial (local.get $l) (i32.const 0) (local.get $t) (local.get $r))
      (then (call $P_ChangeSwitchTexture (local.get $l) (i32.eq (i32.load8_u (local.get $r)) (i32.const 4)))))))
  (i32.const 1))

(func $P_ShootSpecialLine (param $t i32) (param $l i32) (local $sp i32)
  (local.set $sp (i32.load offset=@ln.special (local.get $l)))
  (if (i32.and (i32.eqz (i32.load offset=@mo.player (local.get $t))) (i32.ne (local.get $sp) (i32.const 46))) (then (return)))
  (if (i32.eq (local.get $sp) (i32.const 24)) (then (drop (call $EV_DoFloor (local.get $l) (i32.const @raiseFloor))) (call $P_ChangeSwitchTexture (local.get $l) (i32.const 0)) (return)))
  (if (i32.eq (local.get $sp) (i32.const 46)) (then (drop (call $EV_DoDoor (local.get $l) (i32.const @door_open))) (call $P_ChangeSwitchTexture (local.get $l) (i32.const 1)) (return)))
  (if (i32.eq (local.get $sp) (i32.const 47)) (then (drop (call $EV_DoPlat (local.get $l) (i32.const @raiseToNearestAndChange) (i32.const 0))) (call $P_ChangeSwitchTexture (local.get $l) (i32.const 0)))))

(func $P_PlayerInSpecialSector (param $p i32) (local $m i32) (local $s i32) (local $sp i32) (local $suit i32) (local $tick i32)
  (local.set $m (i32.load offset=@pl.mo (local.get $p)))
  (local.set $s (i32.load offset=@ss.sector (i32.load offset=@mo.subsector (local.get $m))))
  (if (i32.ne (i32.load offset=@mo.z (local.get $m)) (i32.load offset=@sec.floorheight (local.get $s))) (then (return)))
  (local.set $sp (i32.load offset=@sec.special (local.get $s))) (local.set $suit (call $power (local.get $p) (i32.const @pw_ironfeet)))
  (local.set $tick (i32.eqz (i32.and (global.get $leveltime) (i32.const 31))))
  (if (i32.or (i32.eq (local.get $sp) (i32.const 5)) (i32.eq (local.get $sp) (i32.const 7))) (then
    (if (i32.and (i32.eqz (local.get $suit)) (local.get $tick)) (then
      (call $P_DamageMobj (local.get $m) (i32.const 0) (i32.const 0) (select (i32.const 10) (i32.const 5) (i32.eq (local.get $sp) (i32.const 5)))))) (return)))
  (if (i32.or (i32.eq (local.get $sp) (i32.const 4)) (i32.eq (local.get $sp) (i32.const 16))) (then
    (if (if (result i32) (local.get $suit) (then (i32.lt_s (call $P_Random) (i32.const 5))) (else (i32.const 1))) (then
      (if (local.get $tick) (then (call $P_DamageMobj (local.get $m) (i32.const 0) (i32.const 0) (i32.const 20)))))) (return)))
  (if (i32.eq (local.get $sp) (i32.const 9)) (then
    (i32.store offset=@pl.secretcount (local.get $p) (i32.add (i32.load offset=@pl.secretcount (local.get $p)) (i32.const 1)))
    (i32.store offset=@sec.special (local.get $s) (i32.const 0)) (return)))
  (if (i32.eq (local.get $sp) (i32.const 11)) (then
    (i32.store offset=@pl.cheats (local.get $p) (i32.and (i32.load offset=@pl.cheats (local.get $p)) (i32.const -3)))
    (if (local.get $tick) (then (call $P_DamageMobj (local.get $m) (i32.const 0) (i32.const 0) (i32.const 20))))
    (if (i32.le_s (i32.load offset=@pl.health (local.get $p)) (i32.const 10)) (then (call $G_ExitLevel))) (return)))
  (call $I_Error (i64.const @'SECTORSP') (local.get $sp)))

;; ----------------------------------------------------------- switches
(func $P_InitSwitchList (local $i i32) (local $p i32) (local $ep i32) (local $n i32)
  (local.set $ep (i32.const 1))
  (if (i32.or (i32.eq (global.get $gamemode) (i32.const @registered)) (i32.eq (global.get $gamemode) (i32.const @retail))) (then (local.set $ep (i32.const 2))))
  (if (i32.eq (global.get $gamemode) (i32.const @commercial)) (then (local.set $ep (i32.const 3))))
  (loop $l
    (local.set $p (i32.add (i32.const @switches) (i32.mul (local.get $i) (i32.const 20))))
    (if (i32.le_s (i32.load offset=16 (local.get $p)) (local.get $ep)) (then
      (i32.store offset=@switchlist (i32.shl (local.get $n) (i32.const 2)) (call $R_TextureNum (i64.load (local.get $p))))
      (i32.store offset=@switchlist (i32.shl (i32.add (local.get $n) (i32.const 1)) (i32.const 2)) (call $R_TextureNum (i64.load offset=8 (local.get $p))))
      (local.set $n (i32.add (local.get $n) (i32.const 2)))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const @NUMSWITCHDEFS))))
  (global.set $numswitches (local.get $n)))

(func $P_StartButton (param $l i32) (param $where i32) (param $tex i32) (local $b i32) (local $i i32)
  (local.set $b (i32.const @buttonlist))
  (loop $k
    (if (i32.and (i32.ne (i32.load offset=@bt.timer (local.get $b)) (i32.const 0)) (i32.eq (i32.load (local.get $b)) (local.get $l))) (then (return)))
    (local.set $b (i32.add (local.get $b) (i32.const @bt.SIZE)))
    (br_if $k (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 16))))
  (local.set $b (i32.const @buttonlist)) (local.set $i (i32.const 0))
  (loop $k
    (if (i32.eqz (i32.load offset=@bt.timer (local.get $b))) (then
      (i32.store (local.get $b) (local.get $l)) (i32.store offset=@bt.where (local.get $b) (local.get $where))
      (i32.store offset=@bt.texture (local.get $b) (local.get $tex)) (i32.store offset=@bt.timer (local.get $b) (i32.const 35))
      (i32.store offset=@bt.soundorg (local.get $b) (i32.add (i32.load offset=@ln.front (local.get $l)) (i32.const @sec.soundorg)))
      (return)))
    (local.set $b (i32.add (local.get $b) (i32.const @bt.SIZE)))
    (br_if $k (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 16))))
  (call $I_Error (i64.const @'NOBUTTON') (i32.const 0)))

;; where = byte offset of the texture field in the side (top, mid, bottom)
(func $tryswitch (param $l i32) (param $sd i32) (param $i i32) (param $where i32) (param $again i32) (result i32) (local $t i32)
  (local.set $t (i32.load offset=@switchlist (i32.shl (local.get $i) (i32.const 2))))
  (if (i32.ne (i32.load (i32.add (local.get $sd) (local.get $where))) (local.get $t)) (then (return (i32.const 0))))
  (call $S_StartSound (i32.load offset=@bt.soundorg (i32.const @buttonlist)) (i32.const @sfx_swtchn))
  (i32.store (i32.add (local.get $sd) (local.get $where)) (i32.load offset=@switchlist (i32.shl (i32.xor (local.get $i) (i32.const 1)) (i32.const 2))))
  (if (local.get $again) (then (call $P_StartButton (local.get $l) (local.get $where) (local.get $t))))
  (i32.const 1))
(func $P_ChangeSwitchTexture (param $l i32) (param $again i32) (local $i i32) (local $sd i32)
  (if (i32.eqz (local.get $again)) (then (i32.store offset=@ln.special (local.get $l) (i32.const 0))))
  (local.set $sd (call $side (i32.load offset=@ln.side0 (local.get $l))))
  (block $e (loop $k (br_if $e (i32.ge_s (local.get $i) (global.get $numswitches)))
    (if (call $tryswitch (local.get $l) (local.get $sd) (local.get $i) (i32.const @sd.top) (local.get $again)) (then (return)))
    (if (call $tryswitch (local.get $l) (local.get $sd) (local.get $i) (i32.const @sd.mid) (local.get $again)) (then (return)))
    (if (call $tryswitch (local.get $l) (local.get $sd) (local.get $i) (i32.const @sd.bottom) (local.get $again)) (then (return)))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $k))))

;; ----------------------------------------------------------- animations, per-tic specials
(func $P_InitPicAnims (local $i i32) (local $p i32) (local $a i32) (local $pic i32) (local $base i32)
  (loop $l
    (local.set $p (i32.add (i32.const @animdefs) (i32.mul (local.get $i) (i32.const 24))))
    (block $skip
      (if (i32.load (local.get $p))
        (then
          (br_if $skip (i32.eq (call $R_CheckTextureNum (i64.load offset=12 align=4 (local.get $p))) (i32.const -1)))
          (local.set $pic (call $R_TextureNum (i64.load offset=4 align=4 (local.get $p)))) (local.set $base (call $R_TextureNum (i64.load offset=12 align=4 (local.get $p)))))
        (else
          (br_if $skip (i32.eq (call $W_CheckNum (i64.load offset=12 align=4 (local.get $p))) (i32.const -1)))
          (local.set $pic (call $R_FlatNum (i64.load offset=4 align=4 (local.get $p)))) (local.set $base (call $R_FlatNum (i64.load offset=12 align=4 (local.get $p))))))
      (local.set $a (i32.add (i32.const @anims) (i32.mul (global.get $numanims) (i32.const @an.SIZE))))
      (i32.store (local.get $a) (i32.load (local.get $p))) (i32.store offset=@an.picnum (local.get $a) (local.get $pic)) (i32.store offset=@an.basepic (local.get $a) (local.get $base))
      (i32.store offset=@an.numpics (local.get $a) (i32.add (i32.sub (local.get $pic) (local.get $base)) (i32.const 1)))
      (i32.store offset=@an.speed (local.get $a) (i32.load offset=20 (local.get $p)))
      (if (i32.lt_s (i32.load offset=@an.numpics (local.get $a)) (i32.const 2)) (then (call $I_Error (i64.const @'BADCYCLE') (local.get $i))))
      (global.set $numanims (i32.add (global.get $numanims) (i32.const 1))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const @NUMANIMDEFS)))))

(func $P_UpdateSpecials (local $i i32) (local $a i32) (local $j i32) (local $n i32) (local $t i32) (local $b i32)
  (block $e (loop $l (br_if $e (i32.ge_s (local.get $i) (global.get $numanims)))
    (local.set $a (i32.add (i32.const @anims) (i32.mul (local.get $i) (i32.const @an.SIZE))))
    (local.set $j (i32.load offset=@an.basepic (local.get $a))) (local.set $n (i32.add (local.get $j) (i32.load offset=@an.numpics (local.get $a))))
    (local.set $t (select (global.get $texturetranslation) (global.get $flattranslation) (i32.load (local.get $a))))
    (loop $k
      (i32.store (i32.add (local.get $t) (i32.shl (local.get $j) (i32.const 2)))
        (i32.add (i32.load offset=@an.basepic (local.get $a)) (i32.rem_s (i32.add (i32.div_s (global.get $leveltime) (i32.load offset=@an.speed (local.get $a))) (local.get $j)) (i32.load offset=@an.numpics (local.get $a)))))
      (br_if $k (i32.lt_s (local.tee $j (i32.add (local.get $j) (i32.const 1))) (local.get $n))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
  (local.set $i (i32.const 0))
  (block $e (loop $l (br_if $e (i32.ge_s (local.get $i) (global.get $numscrollers)))
    (local.set $a (i32.load offset=@scrollers (i32.shl (local.get $i) (i32.const 2))))
    (if (i32.eq (i32.load offset=@ln.special (local.get $a)) (i32.const 48)) (then
      (local.set $a (call $side (i32.load offset=@ln.side0 (local.get $a))))
      (i32.store offset=@sd.texoff (local.get $a) (i32.add (i32.load offset=@sd.texoff (local.get $a)) (i32.const 65536)))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
  (local.set $i (i32.const 0))
  (loop $l
    (local.set $b (i32.add (i32.const @buttonlist) (i32.mul (local.get $i) (i32.const @bt.SIZE))))
    (if (i32.load offset=@bt.timer (local.get $b)) (then
      (if (i32.eqz (call $countdown (i32.add (local.get $b) (i32.const @bt.timer)))) (then
        (i32.store (i32.add (call $side (i32.load offset=@ln.side0 (i32.load (local.get $b)))) (i32.load offset=@bt.where (local.get $b))) (i32.load offset=@bt.texture (local.get $b)))
        (call $S_StartSound (i32.add (i32.const @buttonorg) (i32.shl (local.get $i) (i32.const 6))) (i32.const @sfx_swtchn))
        (memory.fill (local.get $b) (i32.const 0) (i32.const @bt.SIZE))))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 16)))))

(func $P_SpawnSpecials (local $i i32) (local $s i32) (local $sp i32)
  (block $e (loop $l (br_if $e (i32.ge_s (local.get $i) (global.get $numsectors)))
    (local.set $s (call $sector (local.get $i))) (local.set $sp (i32.load offset=@sec.special (local.get $s)))
    (if (i32.eq (local.get $sp) (i32.const 1)) (then (call $P_SpawnLightFlash (local.get $s))))
    (if (i32.eq (local.get $sp) (i32.const 2)) (then (call $P_SpawnStrobeFlash (local.get $s) (i32.const 15) (i32.const 0))))
    (if (i32.eq (local.get $sp) (i32.const 3)) (then (call $P_SpawnStrobeFlash (local.get $s) (i32.const 35) (i32.const 0))))
    (if (i32.eq (local.get $sp) (i32.const 4)) (then (call $P_SpawnStrobeFlash (local.get $s) (i32.const 15) (i32.const 0)) (i32.store offset=@sec.special (local.get $s) (i32.const 4))))
    (if (i32.eq (local.get $sp) (i32.const 8)) (then (call $P_SpawnGlowingLight (local.get $s))))
    (if (i32.eq (local.get $sp) (i32.const 9)) (then (global.set $totalsecret (i32.add (global.get $totalsecret) (i32.const 1)))))
    (if (i32.eq (local.get $sp) (i32.const 10)) (then (call $P_SpawnDoorCloseIn30 (local.get $s))))
    (if (i32.eq (local.get $sp) (i32.const 12)) (then (call $P_SpawnStrobeFlash (local.get $s) (i32.const 35) (i32.const 1))))
    (if (i32.eq (local.get $sp) (i32.const 13)) (then (call $P_SpawnStrobeFlash (local.get $s) (i32.const 15) (i32.const 1))))
    (if (i32.eq (local.get $sp) (i32.const 14)) (then (call $P_SpawnDoorRaiseIn5Mins (local.get $s))))
    (if (i32.and (i32.eq (local.get $sp) (i32.const 17)) (i32.gt_s (global.get $gameversion) (i32.const 0))) (then (call $P_SpawnFireFlicker (local.get $s))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
  (global.set $numscrollers (i32.const 0)) (local.set $i (i32.const 0))
  (block $e (loop $l (br_if $e (i32.ge_s (local.get $i) (global.get $numlines)))
    (local.set $s (call $line (local.get $i)))
    (if (i32.eq (i32.load offset=@ln.special (local.get $s)) (i32.const 48)) (then
      (if (i32.ge_s (global.get $numscrollers) (i32.const 64)) (then (call $I_Error (i64.const @'SCROLL64') (i32.const 0))))
      (i32.store offset=@scrollers (i32.shl (global.get $numscrollers) (i32.const 2)) (local.get $s))
      (global.set $numscrollers (i32.add (global.get $numscrollers) (i32.const 1)))))
    (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
  (memory.fill (i32.const @activeceilings) (i32.const 0) (i32.const 120)) (memory.fill (i32.const @activeplats) (i32.const 0) (i32.const 120))
  (memory.fill (i32.const @buttonlist) (i32.const 0) (i32.mul (i32.const 16) (i32.const @bt.SIZE))))

;; ----------------------------------------------------------- teleport
(func $EV_Teleport (param $l i32) (param $side i32) (param $t i32) (result i32) (local $s i32) (local $m i32) (local $x i32) (local $y i32) (local $z i32) (local $an i32) (local $p i32) (local $n i32)
  (if (i32.or (call $flag (local.get $t) (i32.const @MF_MISSILE)) (i32.eq (local.get $side) (i32.const 1))) (then (return (i32.const 0))))
  (local.set $n (i32.const -1))
  (block $e (loop $k
    (br_if $e (i32.lt_s (local.tee $n (call $SectorFromTag (local.get $l) (local.get $n))) (i32.const 0)))
    (local.set $s (call $sector (local.get $n)))
    (local.set $m (i32.load offset=@th.next (i32.const @thinkercap)))
    (block $e2 (loop $k2 (br_if $e2 (i32.eq (local.get $m) (i32.const @thinkercap)))
      (if (i32.eq (i32.load offset=@th.func (local.get $m)) (i32.const @TF_MOBJ)) (then
        (if (i32.eq (i32.load offset=@mo.type (local.get $m)) (i32.const @MT_TELEPORTMAN)) (then
          (if (i32.eq (i32.load offset=@ss.sector (i32.load offset=@mo.subsector (local.get $m))) (local.get $s)) (then
            (local.set $x (i32.load offset=@mo.x (local.get $t))) (local.set $y (i32.load offset=@mo.y (local.get $t))) (local.set $z (i32.load offset=@mo.z (local.get $t)))
            (if (i32.eqz (call $P_TeleportMove (local.get $t) (i32.load offset=@mo.x (local.get $m)) (i32.load offset=@mo.y (local.get $m)))) (then (return (i32.const 0))))
            (if (i32.ne (global.get $gameversion) (i32.const @exe_final)) (then (i32.store offset=@mo.z (local.get $t) (i32.load offset=@mo.floorz (local.get $t)))))
            (local.set $p (i32.load offset=@mo.player (local.get $t)))
            (if (local.get $p) (then (i32.store offset=@pl.viewz (local.get $p) (i32.add (i32.load offset=@mo.z (local.get $t)) (i32.load offset=@pl.viewheight (local.get $p))))))
            (call $S_StartSound (call $P_SpawnMobj (local.get $x) (local.get $y) (local.get $z) (i32.const @MT_TFOG)) (i32.const @sfx_telept))
            (local.set $an (i32.shr_u (i32.load offset=@mo.angle (local.get $m)) (i32.const 19)))
            (call $S_StartSound (call $P_SpawnMobj (i32.add (i32.load offset=@mo.x (local.get $m)) (i32.mul (i32.const 20) (call $cos (local.get $an)))) (i32.add (i32.load offset=@mo.y (local.get $m)) (i32.mul (i32.const 20) (call $sin (local.get $an)))) (i32.load offset=@mo.z (local.get $t)) (i32.const @MT_TFOG)) (i32.const @sfx_telept))
            (if (local.get $p) (then (i32.store offset=@mo.reactiontime (local.get $t) (i32.const 18))))
            (i32.store offset=@mo.angle (local.get $t) (i32.load offset=@mo.angle (local.get $m)))
            (call $stopmom (local.get $t))
            (return (i32.const 1))))))))
      (local.set $m (i32.load offset=@th.next (local.get $m))) (br $k2)))
    (br $k)))
  (i32.const 0))
