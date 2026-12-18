\ enemy.fs -- monster behavior

defer EV_DoFloor ( line type -- f )
defer EV_DoDoor ( line type -- f )
create junkline LINE-SIZE allot

8 constant DI_NODIR
create xspeed 65536 , 47000 , 0 , -47000 , -65536 , -47000 , 0 , 47000 ,
create yspeed 0 , 47000 , 65536 , 47000 , 0 , -47000 , -65536 , -47000 ,
create opposite 4 , 5 , 6 , 7 , 0 , 1 , 2 , 3 , 8 ,
create diags 3 , 1 , 5 , 7 ,
: cell@ ( n tab -- v ) swap cells + @ ;
2048 units constant MISSILERANGE

\ ---------- noise ----------
variable soundtarget
: P_RecursiveSound ( sec soundblocks -- )
  { sec soundblocks }
  sec sec.validcount @ validcount @ = sec sec.soundtraversed @ soundblocks 1+ <= and if exit then
  validcount @ sec sec.validcount !
  soundblocks 1+ sec sec.soundtraversed !
  soundtarget @ sec sec.soundtarget !
  sec sec.linecount @ 0 ?do
    sec sec.lines @ i cells + @ { check }
    check l.flags @ ML_TWOSIDED and if
      check l.side1 @ -1 <> if
        check l.frontsector @ check l.backsector @ { f b }
        f sec.ceilingheight @ b sec.ceilingheight @ min f sec.floorheight @ b sec.floorheight @ max - w32 0> if
          check l.side0 @ side# si.sector @ sec = if check l.side1 @ else check l.side0 @ then side# si.sector @ { other }
          check l.flags @ ML_SOUNDBLOCK and if soundblocks 0= if other 1 recurse then
          else other soundblocks recurse then
        then
      then
    then
  loop ;
: (P_NoiseAlert) ( target emitter -- )
  swap soundtarget ! validcount 1+! m.subsector @ ss.sector @ 0 P_RecursiveSound ;
' (P_NoiseAlert) is P_NoiseAlert

\ ---------- checks ----------
: P_CheckMeleeRange ( actor -- f )
  { actor }
  actor m.target @ 0= if false exit then
  actor m.target @ { pl }
  pl m.x @ actor m.x @ - w32 pl m.y @ actor m.y @ - w32 P_AproxDistance
  MELEERANGE 20 units - pl m.info mi.radius @ + >= if false exit then
  actor pl P_CheckSight ;

: P_CheckMissileRange ( actor -- f )
  { actor }
  actor actor m.target @ P_CheckSight 0= if false exit then
  actor MF:just-hurt mflag? if actor MF:just-hurt mflag- true exit then
  actor m.reactiontime @ if false exit then
  actor m.x @ actor m.target @ m.x @ - w32 actor m.y @ actor m.target @ m.y @ - w32 P_AproxDistance 64 units - w32 { dist }
  actor m.info mi.meleestate @ 0= if dist 128 units - w32 to dist then
  dist 16 sar to dist
  actor m.type @ MT:arch-vile = if dist 896 > if false exit then then
  actor m.type @ MT:revenant = if dist 196 < if false exit then dist 2/ to dist then
  actor m.type @ dup MT:cyberdemon = over MT:spider-mastermind = or swap MT:lost-soul = or if dist 2/ to dist then
  dist 200 > if 200 to dist then
  actor m.type @ MT:cyberdemon = dist 160 > and if 160 to dist then
  P_Random dist < if false else true then ;

: P_UseSpechits ( actor -- f )
  { actor } false
  begin numspechit @ 0> while
    numspechit 1-!
    actor numspechit @ cells spechit + @ 0 P_UseSpecialLine if drop true then
  repeat -1 numspechit ! ;

: P_Move ( actor -- f )
  { actor }
  actor m.movedir @ DI_NODIR = if false exit then
  actor m.movedir @ 8 u> if s" Weird actor->movedir!" fatal then
  actor m.x @ actor m.info mi.speed @ actor m.movedir @ xspeed cell@ * + w32
  actor m.y @ actor m.info mi.speed @ actor m.movedir @ yspeed cell@ * + w32 { tryx tryy }
  actor tryx tryy P_TryMove 0= if
    actor MF:floats mflag? floatok @ and if
      actor m.z @ tmfloorz @ < if actor m.z @ FLOATSPEED + else actor m.z @ FLOATSPEED - then w32 actor m.z !
      actor MF:adjusting-height mflag+ true exit then
    numspechit @ 0= if false exit then
    DI_NODIR actor m.movedir !
    actor P_UseSpechits exit
  then
  actor MF:adjusting-height mflag-
  actor MF:floats mflag? 0= if actor m.floorz @ actor m.z ! then
  true ;

: P_TryWalk ( actor -- f )
  dup P_Move 0= if drop false exit then
  P_Random 15 and swap m.movecount ! true ;

: P_NewChaseDir ( actor -- )
  { actor }
  actor m.target @ 0= if s" P_NewChaseDir: called with no target" fatal then
  actor m.movedir @ { olddir }
  olddir opposite cell@ { turnaround }
  actor m.target @ m.x @ actor m.x @ - w32 actor m.target @ m.y @ actor m.y @ - w32 { deltax deltay }
  deltax 10 units > if 0 else deltax -10 units < if 4 else DI_NODIR then then { d1 }
  deltay -10 units < if 6 else deltay 10 units > if 2 else DI_NODIR then then { d2 }
  d1 DI_NODIR <> d2 DI_NODIR <> and if
    deltay 0< 2 and deltax 0> 1 and + diags cell@ actor m.movedir !
    actor m.movedir @ turnaround <> if actor P_TryWalk if exit then then
  then
  P_Random 200 > deltay abs32 deltax abs32 > or if d1 d2 to d1 to d2 then
  d1 turnaround = if DI_NODIR to d1 then
  d2 turnaround = if DI_NODIR to d2 then
  d1 DI_NODIR <> if d1 actor m.movedir ! actor P_TryWalk if exit then then
  d2 DI_NODIR <> if d2 actor m.movedir ! actor P_TryWalk if exit then then
  olddir DI_NODIR <> if olddir actor m.movedir ! actor P_TryWalk if exit then then
  P_Random 1 and if
    8 0 do i turnaround <> if i actor m.movedir ! actor P_TryWalk if unloop exit then then loop
  else
    0 7 do i turnaround <> if i actor m.movedir ! actor P_TryWalk if unloop exit then then -1 +loop
  then
  turnaround DI_NODIR <> if turnaround actor m.movedir ! actor P_TryWalk if exit then then
  DI_NODIR actor m.movedir ! ;

: P_LookForPlayers ( actor allaround -- f )
  { actor allaround }
  0 { c }
  actor m.lastlook @ 1- 3 and { stop }
  begin
    actor m.lastlook @ { ll }
    ll ingame? if
      c 2 = ll stop = or if false exit then
      c 1+ to c
      ll player# { player }
      player p.health @ 0> if
        actor player p.mo @ P_CheckSight if
          true
          allaround 0= if
            actor m.x @ actor m.y @ player p.mo @ m.x @ player p.mo @ m.y @ R_PointToAngle2 actor m.angle @ a- { an }
            an ANG90 > an ANG270 < and if
              player p.mo @ m.x @ actor m.x @ - w32 player p.mo @ m.y @ actor m.y @ - w32 P_AproxDistance
              MELEERANGE > if drop false then
            then
          then
          if player p.mo @ actor m.target ! true exit then
        then
      then
    then
    ll 1+ 3 and actor m.lastlook !
  again ;

\ ---------- actions ----------
: A_FaceTarget ( actor -- )
  { actor }
  actor m.target @ 0= if exit then
  actor MF:ambush mflag-
  actor m.x @ actor m.y @ actor m.target @ m.x @ actor m.target @ m.y @ R_PointToAngle2 actor m.angle !
  actor m.target @ MF:shadowed mflag? if actor m.angle @ P_SubRandom 21 lshift + u32 actor m.angle ! then ;

: see-sound ( actor -- )
  { actor }
  actor m.info mi.seesound @ ?dup if { snd }
    snd sfx_posit1 = snd sfx_posit2 = or snd sfx_posit3 = or if sfx_posit1 P_Random 3 mod + to snd
    else snd sfx_bgsit1 = snd sfx_bgsit2 = or if sfx_bgsit1 P_Random 2 mod + to snd then then
    actor m.type @ MT:spider-mastermind = actor m.type @ MT:cyberdemon = or if 0 snd S_StartSound
    else actor snd S_StartSound then
  then ;

: A_Look ( actor -- )
  { actor }
  0 actor m.threshold !
  actor m.subsector @ ss.sector @ sec.soundtarget @ { targ }
  false
  targ if targ MF:shootable mflag? if
    targ actor m.target !
    actor MF:ambush mflag? if actor actor m.target @ P_CheckSight if drop true then else drop true then
  then then
  0= if actor false P_LookForPlayers 0= if exit then then
  actor see-sound
  actor actor m.info mi.seestate @ P_SetMobjState drop ;

: A_Chase ( actor -- )
  { actor }
  actor m.reactiontime @ if actor m.reactiontime 1-! then
  actor m.threshold @ if
    actor m.target @ 0= if true else actor m.target @ m.health @ 0<= then
    if 0 actor m.threshold ! else actor m.threshold 1-! then
  then
  actor m.movedir @ 8 < if
    actor m.angle @ 7 29 lshift and actor m.angle !
    actor m.angle @ actor m.movedir @ 29 lshift - w32 { delta }
    delta 0> if actor m.angle @ ANG90 2/ a- actor m.angle !
    else delta 0< if actor m.angle @ ANG90 2/ a+ actor m.angle ! then then
  then
  actor m.target @ 0= if true else actor m.target @ MF:shootable mflag? 0= then if
    actor true P_LookForPlayers if exit then
    actor actor m.info mi.spawnstate @ P_SetMobjState drop exit then
  actor MF:just-attacked mflag? if
    actor MF:just-attacked mflag-
    gameskill @ 4 <> fastparm @ 0= and if actor P_NewChaseDir then
    exit then
  actor m.info mi.meleestate @ if actor P_CheckMeleeRange if
      actor m.info mi.attacksound @ ?dup if actor swap S_StartSound then
      actor actor m.info mi.meleestate @ P_SetMobjState drop exit then then
  actor m.info mi.missilestate @ if
    gameskill @ 4 < fastparm @ 0= and actor m.movecount @ 0<> and 0= if
      actor P_CheckMissileRange if
        actor actor m.info mi.missilestate @ P_SetMobjState drop
        actor MF:just-attacked mflag+ exit then
    then
  then
  netgame @ actor m.threshold @ 0= and if
    actor actor m.target @ P_CheckSight 0= if actor true P_LookForPlayers if exit then then then
  actor m.movecount @ 1- dup actor m.movecount ! 0< if actor P_NewChaseDir
  else actor P_Move 0= if actor P_NewChaseDir then then
  actor m.info mi.activesound @ if P_Random 3 < if actor actor m.info mi.activesound @ S_StartSound then then ;

: A_PosAttack ( actor -- )
  { actor }
  actor m.target @ 0= if exit then
  actor A_FaceTarget
  actor m.angle @ { angle }
  actor angle MISSILERANGE P_AimLineAttack { slope }
  actor sfx_pistol S_StartSound
  angle P_SubRandom 20 lshift + u32 to angle
  P_Random 5 mod 1+ 3 * { damage }
  actor angle MISSILERANGE slope damage P_LineAttack ;
: monster-bullets ( actor n -- )
  { actor n }
  actor m.target @ 0= if exit then
  actor sfx_shotgn S_StartSound
  actor A_FaceTarget
  actor m.angle @ { bangle }
  actor bangle MISSILERANGE P_AimLineAttack { slope }
  n 0 ?do
    bangle P_SubRandom 20 lshift + u32 { angle }
    P_Random 5 mod 1+ 3 * { damage }
    actor angle MISSILERANGE slope damage P_LineAttack
  loop ;
: A_SPosAttack 3 monster-bullets ;
: A_CPosAttack 1 monster-bullets ;
: refire-check ( actor n -- )
  { actor n }
  actor A_FaceTarget
  P_Random n < if exit then
  actor m.target @ 0= if true else actor m.target @ m.health @ 0<= if true else actor actor m.target @ P_CheckSight 0= then then
  if actor actor m.info mi.seestate @ P_SetMobjState drop then ;
: A_CPosRefire 40 refire-check ;
: A_SpidRefire 10 refire-check ;
: A_BspiAttack ( actor -- )
  dup m.target @ 0= if drop exit then
  dup A_FaceTarget dup m.target @ MT:arachnotron-shot P_SpawnMissile drop ;
: A_TroopAttack ( actor -- )
  { actor }
  actor m.target @ 0= if exit then
  actor A_FaceTarget
  actor P_CheckMeleeRange if
    actor sfx_claw S_StartSound
    actor m.target @ actor actor P_Random 8 mod 1+ 3 * P_DamageMobj exit then
  actor actor m.target @ MT:imp-shot P_SpawnMissile drop ;
: A_SargAttack ( actor -- )
  { actor }
  actor m.target @ 0= if exit then
  actor A_FaceTarget
  actor P_CheckMeleeRange if actor m.target @ actor actor P_Random 10 mod 1+ 4 * P_DamageMobj then ;
: A_HeadAttack ( actor -- )
  { actor }
  actor m.target @ 0= if exit then
  actor A_FaceTarget
  actor P_CheckMeleeRange if actor m.target @ actor actor P_Random 6 mod 1+ 10 * P_DamageMobj exit then
  actor actor m.target @ MT:cacodemon-shot P_SpawnMissile drop ;
: A_CyberAttack ( actor -- )
  dup m.target @ 0= if drop exit then
  dup A_FaceTarget dup m.target @ MT:rocket P_SpawnMissile drop ;
: A_BruisAttack ( actor -- )
  { actor }
  actor m.target @ 0= if exit then
  actor P_CheckMeleeRange if
    actor sfx_claw S_StartSound
    actor m.target @ actor actor P_Random 8 mod 1+ 10 * P_DamageMobj exit then
  actor actor m.target @ MT:baron-shot P_SpawnMissile drop ;
: A_SkelMissile ( actor -- )
  { actor }
  actor m.target @ 0= if exit then
  actor A_FaceTarget
  actor m.z @ 16 units + w32 actor m.z !
  actor actor m.target @ MT:revenant-missile P_SpawnMissile { mo }
  actor m.z @ 16 units - w32 actor m.z !
  mo m.x @ mo m.momx @ + w32 mo m.x !
  mo m.y @ mo m.momy @ + w32 mo m.y !
  actor m.target @ mo m.tracer ! ;
$C000000 constant TRACEANGLE
: A_Tracer ( actor -- )
  { actor }
  gametic @ 3 and if exit then
  actor m.x @ actor m.y @ actor m.z @ P_SpawnPuff
  actor m.x @ actor m.momx @ - w32 actor m.y @ actor m.momy @ - w32 actor m.z @ MT:smoke P_SpawnMobj { th }
  FRACUNIT th m.momz !
  th m.tics @ P_Random 3 and - dup 1 < if drop 1 then th m.tics !
  actor m.tracer @ { dest }
  dest 0= if exit then dest m.health @ 0<= if exit then
  actor m.x @ actor m.y @ dest m.x @ dest m.y @ R_PointToAngle2 { exact }
  exact actor m.angle @ <> if
    exact actor m.angle @ a- $80000000 > if
      actor m.angle @ TRACEANGLE a- actor m.angle !
      exact actor m.angle @ a- $80000000 < if exact actor m.angle ! then
    else
      actor m.angle @ TRACEANGLE a+ actor m.angle !
      exact actor m.angle @ a- $80000000 > if exact actor m.angle ! then
    then
  then
  actor m.angle @ >fine { ex }
  actor m.info mi.speed @ ex fcos fixmul actor m.momx !
  actor m.info mi.speed @ ex fsin fixmul actor m.momy !
  dest m.x @ actor m.x @ - w32 dest m.y @ actor m.y @ - w32 P_AproxDistance actor m.info mi.speed @ s/ 1 max { dist }
  dest m.z @ 40 units + actor m.z @ - w32 dist s/ { slope }
  slope actor m.momz @ < if actor m.momz @ FRACUNIT 8 / - else actor m.momz @ FRACUNIT 8 / + then w32 actor m.momz ! ;
: A_SkelWhoosh ( actor -- )
  dup m.target @ 0= if drop exit then dup A_FaceTarget sfx_skeswg S_StartSound ;
: A_SkelFist ( actor -- )
  { actor }
  actor m.target @ 0= if exit then
  actor A_FaceTarget
  actor P_CheckMeleeRange if
    P_Random 10 mod 1+ 6 * { damage }
    actor sfx_skepch S_StartSound
    actor m.target @ actor actor damage P_DamageMobj then ;

\ arch-vile
variable corpsehit variable viletryx variable viletryy
: PIT_VileCheck ( thing -- f )
  { thing }
  thing MF:corpse mflag? 0= if true exit then
  thing m.tics @ -1 <> if true exit then
  thing m.info mi.raisestate @ 0= if true exit then
  thing m.info mi.radius @ MT:arch-vile mi mi.radius @ + { maxdist }
  thing m.x @ viletryx @ - w32 abs32 maxdist > thing m.y @ viletryy @ - w32 abs32 maxdist > or if true exit then
  thing corpsehit !
  0 thing m.momx ! 0 thing m.momy !
  thing m.height @ 2 lshift w32 thing m.height !
  thing thing m.x @ thing m.y @ P_CheckPosition { check }
  thing m.height @ 2 sar thing m.height !
  check 0= ;
: A_VileChase ( actor -- )
  { actor }
  actor m.movedir @ DI_NODIR <> if
    actor m.x @ actor m.info mi.speed @ actor m.movedir @ xspeed cell@ * + w32 viletryx !
    actor m.y @ actor m.info mi.speed @ actor m.movedir @ yspeed cell@ * + w32 viletryy !
    viletryx @ MAXRADIUS 2* - mapblk-x viletryx @ MAXRADIUS 2* + mapblk-x
    viletryy @ MAXRADIUS 2* - mapblk-y viletryy @ MAXRADIUS 2* + mapblk-y
    ['] PIT_VileCheck blocks-things 0= if
      actor m.target @ { temp }
      corpsehit @ actor m.target ! actor A_FaceTarget temp actor m.target !
      actor S:arch-vile-heal-1 P_SetMobjState drop
      corpsehit @ { ch }
      ch sfx_slop S_StartSound
      ch m.info { info }
      ch info mi.raisestate @ P_SetMobjState drop
      ch m.height @ 2 lshift w32 ch m.height !
      info mi.flags @ ch m.flags !
      info mi.spawnhealth @ ch m.health !
      0 ch m.target !
      exit
    then
  then
  actor A_Chase ;
: A_VileStart ( actor -- ) sfx_vilatk S_StartSound ;
: A_Fire ( actor -- )
  { actor }
  actor m.tracer @ { dest }
  dest 0= if exit then
  actor m.target @ 0= if exit then
  actor m.target @ dest P_CheckSight 0= if exit then
  dest m.angle @ >fine { an }
  actor P_UnsetThingPosition
  dest m.x @ 24 units an fcos fixmul + w32 actor m.x !
  dest m.y @ 24 units an fsin fixmul + w32 actor m.y !
  dest m.z @ actor m.z !
  actor P_SetThingPosition ;
: A_StartFire ( actor -- ) dup sfx_flamst S_StartSound A_Fire ;
: A_FireCrackle ( actor -- ) dup sfx_flame S_StartSound A_Fire ;
: A_VileTarget ( actor -- )
  { actor }
  actor m.target @ 0= if exit then
  actor A_FaceTarget
  actor m.target @ { t }
  t m.x @ t m.x @ t m.z @ MT:arch-vile-fire P_SpawnMobj { fog }
  fog actor m.tracer ! actor fog m.target ! t fog m.tracer !
  fog A_Fire ;
: A_VileAttack ( actor -- )
  { actor }
  actor m.target @ 0= if exit then
  actor A_FaceTarget
  actor actor m.target @ P_CheckSight 0= if exit then
  actor sfx_barexp S_StartSound
  actor m.target @ actor actor 20 P_DamageMobj
  1000 units actor m.target @ m.info mi.mass @ s/ actor m.target @ m.momz !
  actor m.angle @ >fine { an }
  actor m.tracer @ { fire }
  fire 0= if exit then
  actor m.target @ m.x @ 24 units an fcos fixmul - w32 fire m.x !
  actor m.target @ m.y @ 24 units an fsin fixmul - w32 fire m.y !
  fire fire m.target @ 70 P_RadiusAttack ;

\ mancubus
ANG90 8 / constant FATSPREAD
: fat-target ( actor -- t ) m.target @ ?dup 0= if dummymo then ;
: fat-turn ( mo delta -- ) { mo d } mo m.angle @ d + u32 dup mo m.angle ! >fine { an }
  mo m.info mi.speed @ an fcos fixmul mo m.momx ! mo m.info mi.speed @ an fsin fixmul mo m.momy ! ;
: A_FatRaise ( actor -- ) dup A_FaceTarget sfx_manatk S_StartSound ;
: A_FatAttack1 ( actor -- )
  { actor } actor A_FaceTarget
  actor m.angle @ FATSPREAD a+ actor m.angle !
  actor actor fat-target MT:mancubus-shot P_SpawnMissile drop
  actor actor fat-target MT:mancubus-shot P_SpawnMissile FATSPREAD fat-turn ;
: A_FatAttack2 ( actor -- )
  { actor } actor A_FaceTarget
  actor m.angle @ FATSPREAD a- actor m.angle !
  actor actor fat-target MT:mancubus-shot P_SpawnMissile drop
  actor actor fat-target MT:mancubus-shot P_SpawnMissile FATSPREAD 2* negate fat-turn ;
: A_FatAttack3 ( actor -- )
  { actor } actor A_FaceTarget
  actor actor fat-target MT:mancubus-shot P_SpawnMissile FATSPREAD 2/ negate fat-turn
  actor actor fat-target MT:mancubus-shot P_SpawnMissile FATSPREAD 2/ fat-turn ;

\ lost soul and pain elemental
20 units constant SKULLSPEED
: A_SkullAttack ( actor -- )
  { actor }
  actor m.target @ 0= if exit then
  actor m.target @ { dest }
  actor MF:charging mflag+
  actor actor m.info mi.attacksound @ S_StartSound
  actor A_FaceTarget
  actor m.angle @ >fine { an }
  SKULLSPEED an fcos fixmul actor m.momx !
  SKULLSPEED an fsin fixmul actor m.momy !
  dest m.x @ actor m.x @ - w32 dest m.y @ actor m.y @ - w32 P_AproxDistance SKULLSPEED s/ 1 max { dist }
  dest m.z @ dest m.height @ 2/ + actor m.z @ - w32 dist s/ actor m.momz ! ;
: is-mobj-thinker? ( th -- f ) th.func @ ['] P_MobjThinker = ;
: A_PainShootSkull ( actor angle -- )
  { actor angle }
  0 thinkercap th.next @ begin dup thinkercap <> while
    dup is-mobj-thinker? if dup m.type @ MT:lost-soul = if swap 1+ swap then then th.next @ repeat drop
  20 > if exit then
  angle >fine { an }
  4 units 3 actor m.info mi.radius @ MT:lost-soul mi mi.radius @ + * 2 s/ + w32 { prestep }
  actor m.x @ prestep an fcos fixmul + w32 actor m.y @ prestep an fsin fixmul + w32
  actor m.z @ 8 units + w32 MT:lost-soul P_SpawnMobj { newmobj }
  newmobj newmobj m.x @ newmobj m.y @ P_TryMove 0= if newmobj actor actor 10000 P_DamageMobj exit then
  actor m.target @ newmobj m.target !
  newmobj A_SkullAttack ;
: A_PainAttack ( actor -- ) dup m.target @ 0= if drop exit then dup A_FaceTarget dup m.angle @ A_PainShootSkull ;
: A_Fall ( actor -- ) MF:solid mflag- ;
: A_PainDie ( actor -- )
  dup A_Fall
  dup dup m.angle @ ANG90 a+ A_PainShootSkull
  dup dup m.angle @ ANG180 a+ A_PainShootSkull
  dup m.angle @ ANG270 a+ A_PainShootSkull ;

\ sounds
: A_Scream ( actor -- )
  { actor }
  actor m.info mi.deathsound @ { snd }
  snd 0= if exit then
  snd sfx_podth1 = snd sfx_podth2 = or snd sfx_podth3 = or if sfx_podth1 P_Random 3 mod + to snd
  else snd sfx_bgdth1 = snd sfx_bgdth2 = or if sfx_bgdth1 P_Random 2 mod + to snd then then
  actor m.type @ MT:spider-mastermind = actor m.type @ MT:cyberdemon = or if 0 snd S_StartSound
  else actor snd S_StartSound then ;
: A_XScream ( actor -- ) sfx_slop S_StartSound ;
: A_Pain ( actor -- ) dup m.info mi.painsound @ ?dup if S_StartSound else drop then ;
: A_Explode ( actor -- ) dup m.target @ 128 P_RadiusAttack ;
: A_PlayerScream ( mo -- )
  sfx_pldeth commercial? 2 pick m.health @ -50 < and if drop sfx_pdiehi then S_StartSound ;
: A_Hoof ( mo -- ) dup sfx_hoof S_StartSound A_Chase ;
: A_Metal ( mo -- ) dup sfx_metal S_StartSound A_Chase ;
: A_BabyMetal ( mo -- ) dup sfx_bspwlk S_StartSound A_Chase ;

\ bosses
: any-other-alive? ( mo -- f ) \ another object of same type with health > 0
  { mo }
  thinkercap th.next @ begin dup thinkercap <> while
    dup is-mobj-thinker? if dup mo <> over m.type @ mo m.type @ = and over m.health @ 0> and if drop true exit then then
    th.next @ repeat drop false ;
: junk-tag ( tag -- line ) junkline LINE-SIZE erase junkline l.tag ! junkline ;
: A_BossDeath ( mo -- )
  { mo }
  mo m.type @ { t }
  commercial? if
    gamemap @ 7 <> if exit then
    t MT:mancubus <> t MT:arachnotron <> and if exit then
  else
    gameversion @ exe_ultimate < if
      gamemap @ 8 <> if exit then
      t MT:baron = gameepisode @ 1 <> and if exit then
      t MT:baron <> t MT:cyberdemon <> and t MT:spider-mastermind <> and t MT:mancubus <> and t MT:arachnotron <> and if exit then
    else
      gameepisode @ case
        1 of gamemap @ 8 <> t MT:baron <> or if exit then endof
        2 of gamemap @ 8 <> t MT:cyberdemon <> or if exit then endof
        3 of gamemap @ 8 <> t MT:spider-mastermind <> or if exit then endof
        4 of gamemap @ 6 = if t MT:cyberdemon <> if exit then
             else gamemap @ 8 = if t MT:spider-mastermind <> if exit then else exit then then endof
        gamemap @ 8 <> if drop exit then
      endcase
    then
  then
  false 4 0 do i ingame? if i player# p.health @ 0> if drop true leave then then loop
  0= if exit then
  mo any-other-alive? if exit then
  commercial? if
    gamemap @ 7 = if
      t MT:mancubus = if 666 junk-tag 1 EV_DoFloor drop exit then
      t MT:arachnotron = if 667 junk-tag 5 EV_DoFloor drop exit then
    then
  else
    gameepisode @ 1 = if 666 junk-tag 1 EV_DoFloor drop exit then
    gameepisode @ 4 = if
      gamemap @ 6 = if 666 junk-tag 6 EV_DoDoor drop exit then
      gamemap @ 8 = if 666 junk-tag 1 EV_DoFloor drop exit then
    then
  then
  G_ExitLevel ;
: A_KeenDie ( mo -- )
  dup A_Fall
  any-other-alive? if exit then
  666 junk-tag 3 EV_DoDoor drop ;

create braintargets 1024 cells allot
variable numbraintargets variable braintargeton variable brain-easy
: A_BrainAwake ( mo -- )
  drop 0 numbraintargets ! 0 braintargeton !
  thinkercap th.next @ begin dup thinkercap <> while
    dup is-mobj-thinker? if dup m.type @ MT:cube-target = if
      dup braintargets numbraintargets @ cells + ! numbraintargets 1+! then then
    th.next @ repeat drop
  0 sfx_bossit S_StartSound ;
: A_BrainPain ( mo -- ) drop 0 sfx_bospn S_StartSound ;
: brain-rocket ( x y -- )
  128 P_Random 2* FRACUNIT * + w32 MT:rocket P_SpawnMobj { th }
  P_Random 512 * th m.momz !
  th S:icon-explosion-1 P_SetMobjState drop
  th m.tics @ P_Random 7 and - dup 1 < if drop 1 then th m.tics ! ;
: A_BrainScream ( mo -- )
  { mo }
  mo m.x @ 196 units - w32 { x }
  begin x mo m.x @ 320 units + w32 < while
    x mo m.y @ 320 units - w32 brain-rocket
    x 8 units + w32 to x
  repeat
  0 sfx_bosdth S_StartSound ;
: A_BrainExplode ( mo -- )
  { mo }
  mo m.x @ P_SubRandom 2048 * + w32 mo m.y @ brain-rocket ;
: A_BrainDie ( mo -- ) drop G_ExitLevel ;
: A_BrainSpit ( mo -- )
  { mo }
  brain-easy @ 1 xor brain-easy !
  gameskill @ 1 <= brain-easy @ 0= and if exit then
  numbraintargets @ 0= if exit then
  braintargets braintargeton @ cells + @ { targ }
  braintargeton @ 1+ numbraintargets @ mod braintargeton !
  mo targ MT:spawn-cube P_SpawnMissile { newmobj }
  targ newmobj m.target !
  newmobj m.momy @ ?dup if newmobj m.state @ st-tics @ ?dup if
    >r targ m.y @ mo m.y @ - w32 swap s/ r> s/ newmobj m.reactiontime !
    else drop then then
  0 sfx_bospit S_StartSound ;
: A_SpawnFly ( mo -- )
  { mo }
  mo m.reactiontime @ 1- dup mo m.reactiontime ! if exit then
  mo m.target @ ?dup 0= if dummymo then { targ }
  targ m.x @ targ m.y @ targ m.z @ MT:spawn-fire P_SpawnMobj sfx_telept S_StartSound
  P_Random { r }
  r 50 < if MT:imp else r 90 < if MT:demon else r 120 < if MT:spectre else r 130 < if MT:pain-elemental else
  r 160 < if MT:cacodemon else r 162 < if MT:arch-vile else r 172 < if MT:revenant else r 192 < if MT:arachnotron else
  r 222 < if MT:mancubus else r 246 < if MT:hell-knight else MT:baron
  then then then then then then then then then then { type }
  targ m.x @ targ m.y @ targ m.z @ type P_SpawnMobj { newmobj }
  newmobj true P_LookForPlayers if newmobj newmobj m.info mi.seestate @ P_SetMobjState drop then
  newmobj newmobj m.x @ newmobj m.y @ P_TeleportMove drop
  mo P_RemoveMobj ;
: A_SpawnSound ( mo -- ) dup sfx_boscub S_StartSound A_SpawnFly ;
