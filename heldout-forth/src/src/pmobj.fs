\ pmobj.fs - map objects (chapter 04)
defer SpawnPlayer ( mt -- )
defer BringUpPsprites ( pl -- )

: (SetMobjState) { mo si -- flag }
  begin
    si 0= if 0 mo mo.state ! mo RemoveMobj false exit then
    si state> { st }
    st mo mo.state ! st st.tics @ mo mo.tics ! st st.sprite @ mo mo.sprite ! st st.frame @ mo mo.frame !
    st st.action @ ?dup if mo swap execute then
    st st.next @ to si
    mo mo.tics @
  until true ;
' (SetMobjState) is SetMobjState
: setstate ( mo si -- ) SetMobjState drop ;
: clamp-tics ( mo -- ) mo.tics dup @ 1 < if 1 swap ! else drop then ;

: ExplodeMissile { mo -- }
  0 mo mo.momx ! 0 mo mo.momy ! 0 mo mo.momz !
  mo mo mo.info @ mi.deathstate @ setstate
  P_Random 3 and negate mo mo.tics +! mo clamp-tics
  MF_MISSILE mo mo.flags off!
  mo mo.info @ mi.deathsound @ ?dup if mo swap S_StartMo then ;

\ item respawn queue
128 constant ITEMQUESIZE
create itemque ITEMQUESIZE mt-size * allot  ITEMQUESIZE cell-array itemtime
0 value iquehead 0 value iquetail
: (RemoveMobj) { mo -- }
  mo mo.flags @ [ MF_SPECIAL MF_DROPPED or ] literal and MF_SPECIAL =
  mo mo.type @ MT_INV <> and mo mo.type @ MT_INS <> and if
    mo mo.spawnpoint itemque iquehead mt-size * + mt-size move
    leveltime itemtime iquehead th !
    iquehead 1+ ITEMQUESIZE 1- and to iquehead
    iquehead iquetail = if iquetail 1+ ITEMQUESIZE 1- and to iquetail then then
  mo UnsetThingPosition
  mo mo.x S_StopSound
  mo RemoveThinker ;
' (RemoveMobj) is RemoveMobj

: XYfriction { mo -- }
  mo mo.player @ { pl }
  pl if pl pl.cheats @ CF_NOMOMENTUM and if 0 mo mo.momx ! 0 mo mo.momy ! exit then then
  mo mo.flags @ [ MF_MISSILE MF_SKULLFLY or ] literal and if exit then
  mo mo.z @ mo mo.floorz @ > if exit then
  mo mo.momx @ mo mo.momy @ { mx my }
  mo mo.flags @ MF_CORPSE and if
    mx FRACUNIT 4 / > mx FRACUNIT 4 / negate < or my FRACUNIT 4 / > or my FRACUNIT 4 / negate < or if
      mo mo.floorz @ mo mo.subsector @ ss.sector @ sec.floorheight @ <> if exit then then then
  mx -$1000 > mx $1000 < and my -$1000 > and my $1000 < and
  pl if pl pl.forwardmove @ 0= pl pl.sidemove @ 0= and and then if
    pl if pl pl.mo @ mo.state @ ?dup if st.idx @ S_PLAY_RUN1 - 4 u< if pl pl.mo @ S_PLAY setstate then then then
    0 mo mo.momx ! 0 mo mo.momy !
  else
    mo mo.momx @ $E800 fmul mo mo.momx ! mo mo.momy @ $E800 fmul mo mo.momy !
  then ;
: clampmove ( n -- n ) MAXMOVE min MAXMOVE negate max ;
: XYMovement { mo -- }
  mo mo.momx @ 0= mo mo.momy @ 0= and if
    mo mo.flags @ MF_SKULLFLY and if
      MF_SKULLFLY mo mo.flags off!
      0 mo mo.momx ! 0 mo mo.momy ! 0 mo mo.momz !
      mo mo mo.info @ mi.spawnstate @ setstate then
    exit then
  mo mo.momx @ clampmove dup mo mo.momx ! mo mo.momy @ clampmove dup mo mo.momy ! { xmove ymove }
  begin
    xmove [ MAXMOVE 2/ ] literal > ymove [ MAXMOVE 2/ ] literal > or if
      mo mo.x @ xmove 2 c/ +w mo mo.y @ ymove 2 c/ +w
      xmove 1 sra to xmove ymove 1 sra to ymove
    else mo mo.x @ xmove +w mo mo.y @ ymove +w 0 to xmove 0 to ymove then { tx ty }
    mo tx ty TryMove 0= if
      mo mo.player @ if mo SlideMove
      else mo mo.flags @ MF_MISSILE and if
        ceilingline if ceilingline li.backsector @ ?dup if sec.ceilingpic @ skyflatnum = if
          mo RemoveMobj exit then then then
        mo ExplodeMissile
      else 0 mo mo.momx ! 0 mo mo.momy ! then then then
  xmove 0= ymove 0= and until
  mo XYfriction ;

: ZMovement { mo -- }
  mo mo.player @ { pl }
  pl if mo mo.z @ mo mo.floorz @ < if
    mo mo.floorz @ mo mo.z @ -w negate pl pl.viewheight +w!
    EYEHEIGHT pl pl.viewheight @ -w 3 sra pl pl.deltaviewheight ! then then
  mo mo.momz @ mo mo.z +w!
  mo mo.flags @ MF_FLOAT and if mo mo.target @ ?dup if { tg }
    mo mo.flags @ [ MF_SKULLFLY MF_INFLOAT or ] literal and 0= if
      mo mo.x @ tg mo.x @ -w mo mo.y @ tg mo.y @ -w AproxDistance { dist }
      tg mo.z @ mo mo.height @ 1 sra +w mo mo.z @ -w { delta }
      delta 0< dist delta 3 *w negw < and if -4 FRACUNIT * mo mo.z +w!
      else delta 0> dist delta 3 *w < and if 4 FRACUNIT * mo mo.z +w! then then then then then
  gameversion exe_ultimate >= { bounce }
  mo mo.z @ mo mo.floorz @ <= if
    bounce mo mo.flags @ MF_SKULLFLY and 0<> and if mo mo.momz @ negw mo mo.momz ! then
    mo mo.momz @ 0< if
      pl if mo mo.momz @ -8 FRACUNIT * < if
        mo mo.momz @ 3 sra pl pl.deltaviewheight ! mo sfx_oof S_StartMo then then
      0 mo mo.momz ! then
    mo mo.floorz @ mo mo.z !
    bounce 0= mo mo.flags @ MF_SKULLFLY and 0<> and if mo mo.momz @ negw mo mo.momz ! then
    mo mo.flags @ [ MF_MISSILE MF_NOCLIP or ] literal and MF_MISSILE = if mo ExplodeMissile exit then
  else mo mo.flags @ MF_NOGRAVITY and 0= if
    mo mo.momz @ 0= if -2 FRACUNIT * mo mo.momz ! else FRACUNIT negate mo mo.momz +w! then then then
  mo mo.z @ mo mo.height @ +w mo mo.ceilingz @ > if
    mo mo.momz @ 0> if 0 mo mo.momz ! then
    mo mo.ceilingz @ mo mo.height @ -w mo mo.z !
    mo mo.flags @ MF_SKULLFLY and if mo mo.momz @ negw mo mo.momz ! then
    mo mo.flags @ [ MF_MISSILE MF_NOCLIP or ] literal and MF_MISSILE = if mo ExplodeMissile then then ;

defer NightmareRespawn ( mo -- )
: MobjThinker { mo -- }
  mo mo.momx @ mo mo.momy @ or mo mo.flags @ MF_SKULLFLY and or if
    mo XYMovement mo t.func @ -1 = if exit then then
  mo mo.z @ mo mo.floorz @ <> mo mo.momz @ or if
    mo ZMovement mo t.func @ -1 = if exit then then
  mo mo.tics @ -1 <> if
    mo mo.tics 1-!
    mo mo.tics @ 0= if mo mo mo.state @ st.next @ setstate then
  else
    mo mo.flags @ MF_COUNTKILL and 0= if exit then
    respawnmonsters 0= if exit then
    mo mo.movecount 1+!
    mo mo.movecount @ 12 35 * < if exit then
    leveltime 31 and if exit then
    P_Random 4 > if exit then
    mo NightmareRespawn then ;

: (SpawnMobj) { x y z type -- mo }
  mo-size zalloc { mo } type info> { mi }
  type mo mo.type ! mi mo mo.info ! x mo mo.x ! y mo mo.y !
  mi mi.radius @ mo mo.radius ! mi mi.height @ mo mo.height !
  mi mi.flags @ mo mo.flags ! mi mi.spawnhealth @ mo mo.health !
  gameskill sk_nightmare <> if mi mi.reactiontime @ mo mo.reactiontime ! then
  P_Random 3 and mo mo.lastlook !
  mi mi.spawnstate @ state> { st }
  st mo mo.state ! st st.tics @ mo mo.tics ! st st.sprite @ mo mo.sprite ! st st.frame @ mo mo.frame !
  mo SetThingPosition
  mo mo.subsector @ ss.sector @ { sec }
  sec sec.floorheight @ mo mo.floorz ! sec sec.ceilingheight @ mo mo.ceilingz !
  z ONFLOORZ = if mo mo.floorz @ else z ONCEILINGZ = if mo mo.ceilingz @ mi mi.height @ -w else z then then mo mo.z !
  ['] MobjThinker mo t.func !
  mo AddThinker mo ;
' (SpawnMobj) is SpawnMobj

: mtangle ( deg -- angle ) 45 c/ ANG45 * u32 ;
: spawnz ( mi -- z ) mi.flags @ MF_SPAWNCEILING and if ONCEILINGZ else ONFLOORZ then ;
: mt>xy { mt -- x y } mt mt.x @ 16 lshift s32 mt mt.y @ 16 lshift s32 ;
: floor-at ( x y -- z ) PointInSubsector ss.sector @ sec.floorheight @ ;
: (NightmareRespawn) { mob -- }
  mob mo.spawnpoint { mt } mt mt>xy { x y }
  mob x y CheckPosition 0= if exit then
  mob mo.x @ mob mo.y @ mob mo.subsector @ ss.sector @ sec.floorheight @ MT_TFOG SpawnMobj sfx_telept S_StartMo
  x y 2dup floor-at MT_TFOG SpawnMobj sfx_telept S_StartMo
  x y mob mo.info @ spawnz mob mo.type @ SpawnMobj { mo }
  mt mo mo.spawnpoint mt-size move
  mt mt.angle @ mtangle mo mo.angle !
  mt mt.options @ 8 and if MF_AMBUSH mo mo.flags on! then
  18 mo mo.reactiontime !
  mob RemoveMobj ;
' (NightmareRespawn) is NightmareRespawn

: type-for-ednum ( n -- type | -1 )
  NUMMOBJTYPES 0 do i info> mi.doomednum @ over = if drop i unloop exit then loop drop -1 ;
: RespawnSpecials
  deathmatch 2 <> if exit then
  iquehead iquetail = if exit then
  leveltime itemtime iquetail th @ - 30 35 * < if exit then
  itemque iquetail mt-size * + { mt } mt mt>xy { x y }
  x y 2dup floor-at MT_IFOG SpawnMobj sfx_itmbk S_StartMo
  mt mt.type @ type-for-ednum { ty }
  ty 0>= if
    x y ty info> spawnz ty SpawnMobj { mo }
    mt mo mo.spawnpoint mt-size move  mt mt.angle @ mtangle mo mo.angle ! then
  iquetail 1+ ITEMQUESIZE 1- and to iquetail ;

: SpawnMapThing { mt -- }
  mt mt.type @ 11 = if
    numdmstarts 10 < if mt deathmatchstarts numdmstarts mt-size * + mt-size move 1 +to numdmstarts then exit then
  mt mt.type @ 4 <= if
    mt mt.type @ 1 >= if
      mt playerstarts mt mt.type @ 1- mt-size * + mt-size move
      deathmatch 0= if mt SpawnPlayer then then exit then
  netgame 0= mt mt.options @ 16 and and if exit then
  gameskill sk_baby = if 1 else gameskill sk_nightmare = if 4 else 1 gameskill 1- lshift then then
  mt mt.options @ and 0= if exit then
  mt mt.type @ type-for-ednum { ty }
  ty -1 = if ." P_SpawnMapThing: Unknown type " mt mt.type @ . cr 1 (bye) then
  ty info> { mi }
  deathmatch mi mi.flags @ MF_NOTDMATCH and 0<> and if exit then
  nomonsters ty MT_SKULL = mi mi.flags @ MF_COUNTKILL and 0<> or and if exit then
  mt mt>xy mi spawnz ty SpawnMobj { mo }
  mt mo mo.spawnpoint mt-size move
  mo mo.tics @ 0> if P_Random mo mo.tics @ mod 1+ mo mo.tics ! then
  mo mo.flags @ MF_COUNTKILL and if 1 +to totalkills then
  mo mo.flags @ MF_COUNTITEM and if 1 +to totalitems then
  mt mt.angle @ mtangle mo mo.angle !
  mt mt.options @ 8 and if MF_AMBUSH mo mo.flags on! then ;

: (SpawnPuff) { x y z -- }
  P_SubRandom 10 lshift z +w to z
  x y z MT_PUFF SpawnMobj { th }
  FRACUNIT th mo.momz !
  P_Random 3 and negate th mo.tics +! th clamp-tics
  attackrange MELEERANGE = if th S_PUFF3 setstate then ;
' (SpawnPuff) is SpawnPuff
: (SpawnBlood) { x y z damage -- }
  P_SubRandom 10 lshift z +w to z
  x y z MT_BLOOD SpawnMobj { th }
  2 FRACUNIT * th mo.momz !
  P_Random 3 and negate th mo.tics +! th clamp-tics
  damage 9 < if th S_BLOOD3 setstate else damage 12 <= if th S_BLOOD2 setstate then then ;
' (SpawnBlood) is SpawnBlood
: CheckMissileSpawn { th -- }
  P_Random 3 and negate th mo.tics +! th clamp-tics
  th mo.momx @ 1 sra th mo.x +w! th mo.momy @ 1 sra th mo.y +w! th mo.momz @ 1 sra th mo.z +w!
  th th mo.x @ th mo.y @ TryMove 0= if th ExplodeMissile then ;
: launch { th -- } \ momx/momy from angle and info speed
  th mo.info @ mi.speed @ { sp } th mo.angle @ { an }
  sp an finecos fmul th mo.momx ! sp an finesin fmul th mo.momy ! ;
: see-sound { th -- } th mo.info @ mi.seesound @ ?dup if th swap S_StartMo then ;
: SpawnMissile { src dest type -- th }
  src mo.x @ src mo.y @ src mo.z @ 32 FRACUNIT * +w type SpawnMobj { th }
  th see-sound  src th mo.target !
  src mo.x @ src mo.y @ dest mo.x @ dest mo.y @ PointToAngle2
  dest mo.flags @ MF_SHADOW and if P_SubRandom 20 lshift +a then th mo.angle !
  th launch
  dest mo.x @ src mo.x @ -w dest mo.y @ src mo.y @ -w AproxDistance th mo.info @ mi.speed @ c/ 1 max { dist }
  dest mo.z @ src mo.z @ -w dist c/ th mo.momz !
  th CheckMissileSpawn th ;
1024 FRACUNIT * constant AIMRANGE
: SpawnPlayerMissile { src type -- }
  src mo.angle @ { an }
  src an AIMRANGE AimLineAttack { slope }
  linetarget 0= if
    an 1 26 lshift +a to an src an AIMRANGE AimLineAttack to slope
    linetarget 0= if
      an 2 26 lshift -a to an src an AIMRANGE AimLineAttack to slope
      linetarget 0= if src mo.angle @ to an 0 to slope then then then
  src mo.x @ src mo.y @ src mo.z @ 32 FRACUNIT * +w type SpawnMobj { th }
  th see-sound src th mo.target ! an th mo.angle ! th launch
  th mo.info @ mi.speed @ slope fmul th mo.momz !
  th CheckMissileSpawn ;
