\ mobj.fs -- objects: states, creation, removal, movement

defer G_PlayerReborn ( n -- )
defer P_SetupPsprites ( player -- )
defer ST_Start defer HU_Start
defer S_StopSound ( origin -- )

create action-xts NUMACTIONS cells allot  action-xts NUMACTIONS cells erase
: action-xt ( id -- xt|0 ) cells action-xts + @ ;

variable mobj-serial
: (P_SetMobjState) ( mo state -- f )
  0 { mo state cnt }
  begin
    state 0= if 0 mo m.state ! mo P_RemoveMobj false exit then
    state mo m.state !
    state st-tics @ mo m.tics !
    state st-sprite @ mo m.sprite !
    state st-frame @ mo m.frame !
    state st-action @ ?dup if action-xt ?dup if depth >r mo swap dup >r execute r> depth r> <> if cr ." action stack bad: " >name .name .s abort then drop then then
    state st-next @ to state
    cnt 1+ to cnt cnt 100000 > if s" P_SetMobjState: endless chain of states" fatal then
    mo m.tics @
  until true ;
' (P_SetMobjState) is P_SetMobjState

: (P_ExplodeMissile) ( mo -- )
  { mo }
  0 mo m.momx ! 0 mo m.momy ! 0 mo m.momz !
  mo mo m.info mi.deathstate @ P_SetMobjState drop
  mo m.tics @ P_Random 3 and - dup 1 < if drop 1 then mo m.tics !
  mo MF:missile mflag-
  mo m.info mi.deathsound @ ?dup if mo swap S_StartSound then ;
' (P_ExplodeMissile) is P_ExplodeMissile

30 units constant MAXMOVE
4096 constant STOPSPEED
$E800 constant FRICTION
: removed? ( th -- f ) th.func @ TH-REMOVED = ;

: P_XYMovement ( mo -- )
  { mo }
  mo m.momx @ 0= mo m.momy @ 0= and if
    mo MF:charging mflag? if
      mo MF:charging mflag- 0 mo m.momx ! 0 mo m.momy ! 0 mo m.momz !
      mo mo m.info mi.spawnstate @ P_SetMobjState drop then
    exit then
  mo m.player @ { player }
  mo m.momx @ MAXMOVE negate MAXMOVE clamp mo m.momx !
  mo m.momy @ MAXMOVE negate MAXMOVE clamp mo m.momy !
  mo m.momx @ mo m.momy @ { xmove ymove }
  begin
    0 0 { ptryx ptryy }
    xmove MAXMOVE 2/ > ymove MAXMOVE 2/ > or if
      mo m.x @ xmove 2 s/ + w32 to ptryx mo m.y @ ymove 2 s/ + w32 to ptryy
      xmove 2/ to xmove ymove 2/ to ymove
    else
      mo m.x @ xmove + w32 to ptryx mo m.y @ ymove + w32 to ptryy 0 to xmove 0 to ymove
    then
    mo ptryx ptryy P_TryMove 0= if
      mo m.player @ if mo P_SlideMove
      else mo MF:missile mflag? if
        ceilingline @ dup if l.backsector @ dup if sec.ceilingpic @ skyflatnum @ = else drop false then then
        if mo P_RemoveMobj exit then
        mo P_ExplodeMissile
      else 0 mo m.momx ! 0 mo m.momy ! then then
    then
    xmove 0= ymove 0= and
  until
  player if player p.cheats @ CF_NOMOMENTUM and if 0 mo m.momx ! 0 mo m.momy ! exit then then
  mo m.flags @ MF:missile MF:charging or and if exit then
  mo m.z @ mo m.floorz @ > if exit then
  mo MF:corpse mflag? if
    mo m.momx @ FRACUNIT 4 / > mo m.momx @ FRACUNIT -4 / < or
    mo m.momy @ FRACUNIT 4 / > or mo m.momy @ FRACUNIT -4 / < or if
      mo m.floorz @ mo m.subsector @ ss.sector @ sec.floorheight @ <> if exit then then
  then
  mo m.momx @ STOPSPEED negate > mo m.momx @ STOPSPEED < and
  mo m.momy @ STOPSPEED negate > and mo m.momy @ STOPSPEED < and
  player 0= if true else player p.forwardmove @ 0= player p.sidemove @ 0= and then and if
    player if player p.mo @ m.state @ S:player-chase-1 - u32 4 < if player p.mo @ S:player P_SetMobjState drop then then
    0 mo m.momx ! 0 mo m.momy !
  else
    mo m.momx @ FRICTION fixmul mo m.momx ! mo m.momy @ FRICTION fixmul mo m.momy !
  then ;

41 units constant VIEWHEIGHT
FRACUNIT constant GRAVITY
4 units constant FLOATSPEED
variable ultimate-bounce  \ true for Ultimate Doom and later
: P_ZMovement ( mo -- )
  { mo }
  mo m.player @ ?dup if mo m.z @ mo m.floorz @ < if { p }
      p p.viewheight @ mo m.floorz @ mo m.z @ - - w32 p p.viewheight !
      VIEWHEIGHT p p.viewheight @ - w32 3 sar p p.deltaviewheight !
    else drop then then
  mo m.z @ mo m.momz @ + w32 mo m.z !
  mo MF:floats mflag? mo m.target @ 0<> and if
    mo m.flags @ MF:charging MF:adjusting-height or and 0= if
      mo m.x @ mo m.target @ m.x @ - w32 mo m.y @ mo m.target @ m.y @ - w32 P_AproxDistance { dist }
      mo m.target @ m.z @ mo m.height @ 2/ + mo m.z @ - w32 { delta }
      delta 0< dist delta 3 * w32 negate w32 < and if mo m.z @ FLOATSPEED - w32 mo m.z !
      else delta 0> dist delta 3 * w32 < and if mo m.z @ FLOATSPEED + w32 mo m.z ! then then
    then
  then
  mo m.z @ mo m.floorz @ <= if
    ultimate-bounce @ if mo MF:charging mflag? if mo m.momz @ negate w32 mo m.momz ! then then
    mo m.momz @ 0< if
      mo m.player @ mo m.momz @ GRAVITY -8 * < and if
        mo m.momz @ 3 sar mo m.player @ p.deltaviewheight !
        mo sfx_oof S_StartSound then
      0 mo m.momz !
    then
    mo m.floorz @ mo m.z !
    ultimate-bounce @ 0= if mo MF:charging mflag? if mo m.momz @ negate w32 mo m.momz ! then then
    mo MF:missile mflag? mo MF:no-clipping mflag? 0= and if mo P_ExplodeMissile exit then
  else
    mo MF:no-gravity mflag? 0= if
      mo m.momz @ 0= if GRAVITY -2 * else mo m.momz @ GRAVITY - w32 then mo m.momz ! then
  then
  mo m.z @ mo m.height @ + w32 mo m.ceilingz @ > if
    mo m.momz @ 0> if 0 mo m.momz ! then
    mo m.ceilingz @ mo m.height @ - w32 mo m.z !
    mo MF:charging mflag? if mo m.momz @ negate w32 mo m.momz ! then
    mo MF:missile mflag? mo MF:no-clipping mflag? 0= and if mo P_ExplodeMissile exit then
  then ;

MININT constant ONFLOORZ
MAXINT constant ONCEILINGZ
: spawn-angle ( degrees -- angle ) 45 s/ ANG45 * u32 ;

: P_NightmareRespawn ( mobj -- )
  { mobj }
  mobj m.spx @ 16 lshift w32 mobj m.spy @ 16 lshift w32 { x y }
  mobj x y P_CheckPosition 0= if exit then
  mobj m.x @ mobj m.y @ mobj m.subsector @ ss.sector @ sec.floorheight @ MT:teleport-fog P_SpawnMobj sfx_telept S_StartSound
  x y R_PointInSubsector ss.sector @ sec.floorheight @ { fz }
  x y fz MT:teleport-fog P_SpawnMobj sfx_telept S_StartSound
  mobj m.info mi.flags @ MF:hangs-from-ceiling and if ONCEILINGZ else ONFLOORZ then { z }
  x y z mobj m.type @ P_SpawnMobj { mo }
  mobj m.spx mo m.spx 5 cells move
  mobj m.spangle @ spawn-angle mo m.angle !
  mobj m.spoptions @ 8 and if mo MF:ambush mflag+ then
  18 mo m.reactiontime !
  mobj P_RemoveMobj ;

: P_MobjThinker ( mobj -- )
  { mobj }
  mobj m.momx @ mobj m.momy @ or mobj MF:charging mflag? or if
    mobj P_XYMovement mobj removed? if exit then then
  mobj m.z @ mobj m.floorz @ <> mobj m.momz @ 0<> or if
    mobj P_ZMovement mobj removed? if exit then then
  mobj m.tics @ -1 <> if
    mobj m.tics @ 1- mobj m.tics !
    mobj m.tics @ 0= if mobj mobj m.state @ st-next @ P_SetMobjState drop then
  else
    mobj MF:counts-as-kill mflag? 0= if exit then
    respawnmonsters @ 0= if exit then
    mobj m.movecount 1+!
    mobj m.movecount @ 420 < if exit then
    leveltime @ 31 and if exit then
    P_Random 4 > if exit then
    mobj P_NightmareRespawn
  then ;

: (P_SpawnMobj) ( x y z type -- mo )
  { x y z type }
  MOBJ-SIZE alloc0 { mo }
  mobj-serial 1+! mobj-serial @ mo m.serial !
  type mi { info }
  type mo m.type ! x mo m.x ! y mo m.y !
  info mi.radius @ mo m.radius ! info mi.height @ mo m.height !
  info mi.flags @ mo m.flags ! info mi.spawnhealth @ mo m.health !
  gameskill @ 4 <> if info mi.reactiontime @ mo m.reactiontime ! then
  P_Random 4 mod mo m.lastlook !
  info mi.spawnstate @ { st }
  st mo m.state ! st st-tics @ mo m.tics ! st st-sprite @ mo m.sprite ! st st-frame @ mo m.frame !
  mo P_SetThingPosition
  mo m.subsector @ ss.sector @ dup sec.floorheight @ mo m.floorz ! sec.ceilingheight @ mo m.ceilingz !
  z ONFLOORZ = if mo m.floorz @ else z ONCEILINGZ = if mo m.ceilingz @ info mi.height @ - w32 else z then then mo m.z !
  ['] P_MobjThinker mo th.func !
  mo P_AddThinker
  mo ;
' (P_SpawnMobj) is P_SpawnMobj

\ item respawn queue
128 constant ITEMQUESIZE
create itemrespawnque ITEMQUESIZE 5 * cells allot
create itemrespawntime ITEMQUESIZE cells allot
variable iquehead variable iquetail

: (P_RemoveMobj) ( mo -- )
  { mo }
  mo MF:pickup mflag? mo MF:dropped mflag? 0= and
  mo m.type @ MT:invulnerability <> and mo m.type @ MT:partial-invisibility <> and if
    mo m.spx itemrespawnque iquehead @ 5 * cells + 5 cells move
    leveltime @ itemrespawntime iquehead @ cells + !
    iquehead @ 1+ ITEMQUESIZE 1- and iquehead !
    iquehead @ iquetail @ = if iquetail @ 1+ ITEMQUESIZE 1- and iquetail ! then
  then
  mo P_UnsetThingPosition
  mo S_StopSound
  mo P_RemoveThinker ;
' (P_RemoveMobj) is P_RemoveMobj

: find-doomednum ( num -- type|-1 )
  NUMMOBJTYPES 0 ?do dup i mi mi.doomednum @ = if drop i unloop exit then loop drop -1 ;

: P_RespawnSpecials
  deathmatch @ 2 <> if exit then
  iquehead @ iquetail @ = if exit then
  leveltime @ itemrespawntime iquetail @ cells + @ - 1050 < if exit then
  itemrespawnque iquetail @ 5 * cells + { mthing }
  mthing @ 16 lshift w32 mthing cell+ @ 16 lshift w32 { x y }
  x y x y R_PointInSubsector ss.sector @ sec.floorheight @ MT:item-fog P_SpawnMobj sfx_itmbk S_StartSound
  mthing 3 cells + @ find-doomednum dup 0< if s" P_RespawnSpecials: no type" fatal then { i }
  i mi mi.flags @ MF:hangs-from-ceiling and if ONCEILINGZ else ONFLOORZ then { z }
  x y z i P_SpawnMobj { mo }
  mthing mo m.spx 5 cells move
  mthing 2 cells + @ spawn-angle mo m.angle !
  iquetail @ 1+ ITEMQUESIZE 1- and iquetail ! ;

\ mthing = address of 5 cells: x y angle type options
: P_SpawnPlayer ( mthing -- )
  { mthing }
  mthing 3 cells + @ 1- { pn }
  pn ingame? 0= if exit then
  pn player# { p }
  p p.playerstate @ PST_REBORN = if pn G_PlayerReborn then
  mthing @ 16 lshift w32 mthing cell+ @ 16 lshift w32 ONFLOORZ MT:player P_SpawnMobj { mobj }
  pn 0> if mobj m.flags @ pn 26 lshift or mobj m.flags ! then
  mthing 2 cells + @ spawn-angle mobj m.angle !
  p mobj m.player ! p p.health @ mobj m.health !
  mobj p p.mo ! PST_LIVE p p.playerstate ! 0 p p.refire ! 0 p p.message ! 0 p p.damagecount !
  0 p p.bonuscount ! 0 p p.extralight ! 0 p p.fixedcolormap ! VIEWHEIGHT p p.viewheight !
  p P_SetupPsprites
  deathmatch @ if 6 0 do true i p p.card ! loop then
  pn consoleplayer @ = if ST_Start HU_Start then ;

: P_SpawnMapThing ( mthing -- )
  { mthing }
  mthing 3 cells + @ { type }
  type 11 = if
    deathmatch_p @ 10 < if mthing deathmatchstarts deathmatch_p @ 5 * cells + 5 cells move deathmatch_p 1+! then
    exit then
  type 0<= if exit then
  type 4 <= if
    mthing type 1- pstart# 5 cells move
    deathmatch @ 0= if mthing P_SpawnPlayer then exit then
  mthing 4 cells + @ { options }
  netgame @ 0= options 16 and 0<> and if exit then
  gameskill @ case 0 of 1 endof 4 of 4 endof -1 of 1 30 lshift endof dup 1- 1 swap lshift swap endcase { bit }
  options bit and 0= if exit then
  type find-doomednum dup 0< if s" P_SpawnMapThing: Unknown type" type fatal-n then { i }
  deathmatch @ i mi mi.flags @ MF:not-in-deathmatch and 0<> and if exit then
  nomonsters @ if i MT:lost-soul = i mi mi.flags @ MF:counts-as-kill and 0<> or if exit then then
  mthing @ 16 lshift w32 mthing cell+ @ 16 lshift w32
  i mi mi.flags @ MF:hangs-from-ceiling and if ONCEILINGZ else ONFLOORZ then i P_SpawnMobj { mobj }
  mthing mobj m.spx 5 cells move
  mobj m.tics @ 0> if P_Random mobj m.tics @ mod 1+ mobj m.tics ! then
  mobj MF:counts-as-kill mflag? if totalkills 1+! then
  mobj MF:counts-as-item mflag? if totalitems 1+! then
  mthing 2 cells + @ spawn-angle mobj m.angle !
  options 8 and if mobj MF:ambush mflag+ then ;

\ ---------- missiles ----------
: P_CheckMissileSpawn ( th -- )
  { th }
  th m.tics @ P_Random 3 and - dup 1 < if drop 1 then th m.tics !
  th m.x @ th m.momx @ 2/ + w32 th m.x !
  th m.y @ th m.momy @ 2/ + w32 th m.y !
  th m.z @ th m.momz @ 2/ + w32 th m.z !
  th th m.x @ th m.y @ P_TryMove 0= if th P_ExplodeMissile then ;

: P_SpawnMissile ( source dest type -- th )
  { source dest type }
  source m.x @ source m.y @ source m.z @ 32 units + w32 type P_SpawnMobj { th }
  th m.info mi.seesound @ ?dup if th swap S_StartSound then
  source th m.target !
  source m.x @ source m.y @ dest m.x @ dest m.y @ R_PointToAngle2 { an }
  dest MF:shadowed mflag? if an P_SubRandom 20 lshift + u32 to an then
  an th m.angle !
  th m.info mi.speed @ an >fine fcos fixmul th m.momx !
  th m.info mi.speed @ an >fine fsin fixmul th m.momy !
  dest m.x @ source m.x @ - w32 dest m.y @ source m.y @ - w32 P_AproxDistance th m.info mi.speed @ s/ 1 max { dist }
  dest m.z @ source m.z @ - w32 dist s/ th m.momz !
  th P_CheckMissileSpawn
  th ;

: P_SpawnPlayerMissile ( source type -- )
  { source type }
  source m.angle @ { an }
  source an 1024 units P_AimLineAttack { slope }
  linetarget @ 0= if
    an $4000000 a+ to an source an 1024 units P_AimLineAttack to slope
    linetarget @ 0= if an $8000000 a- to an source an 1024 units P_AimLineAttack to slope then
    linetarget @ 0= if source m.angle @ to an 0 to slope then
  then
  source m.x @ source m.y @ source m.z @ 32 units + w32 type P_SpawnMobj { th }
  th m.info mi.seesound @ ?dup if th swap S_StartSound then
  source th m.target ! an th m.angle !
  th m.info mi.speed @ an >fine fcos fixmul th m.momx !
  th m.info mi.speed @ an >fine fsin fixmul th m.momy !
  th m.info mi.speed @ slope fixmul th m.momz !
  th P_CheckMissileSpawn ;
