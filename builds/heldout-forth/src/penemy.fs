\ penemy.fs - monster AI and actions (chapter 06)
defer EV_DoDoor ( line type -- f )
defer EV_DoFloor ( line type -- f )
8 constant DI_NODIR
create xspeed FRACUNIT , 47000 , 0 , -47000 , FRACUNIT negate , -47000 , 0 , 47000 ,
create yspeed 0 , 47000 , FRACUNIT , 47000 , 0 , -47000 , FRACUNIT negate , -47000 ,
create opposite 4 , 5 , 6 , 7 , 0 , 1 , 2 , 3 , 8 ,
create diags 3 , 1 , 5 , 7 ,

0 value soundtarget
: RecursiveSound { sec blocks -- }
  sec sec.validcount @ validcount = sec sec.soundtraversed @ blocks 1+ <= and if exit then
  validcount sec sec.validcount ! blocks 1+ sec sec.soundtraversed ! soundtarget sec sec.soundtarget !
  sec sec.linecount @ 0 ?do
    sec sec.lines @ i th @ { ck }
    ck li.flags @ ML_TWOSIDED and if
      ck LineOpening
      openrange 0> if
        ck li.side0 @ sd.sector @ sec = if ck li.side1 @ else ck li.side0 @ then sd.sector @ { other }
        ck li.flags @ ML_SOUNDBLOCK and if blocks 0= if other 1 recurse then
        else other blocks recurse then then then loop ;
: (NoiseAlert) ( target emitter -- )
  swap to soundtarget 1 +to validcount mo.subsector @ ss.sector @ 0 RecursiveSound ;
' (NoiseAlert) is NoiseAlert

: dist-to { a b -- d } a mo.x @ b mo.x @ -w a mo.y @ b mo.y @ -w AproxDistance ;
: CheckMeleeRange { ac -- f }
  ac mo.target @ { pl } pl 0= if false exit then
  pl ac dist-to
  gameversion exe_doom_1_5 < if MELEERANGE else MELEERANGE 20 FRACUNIT * - pl mo.info @ mi.radius @ + then
  >= if false exit then
  ac pl CheckSight ;
: CheckMissileRange { ac -- f }
  ac mo.target @ { tg }
  ac tg CheckSight 0= if false exit then
  ac mo.flags @ MF_JUSTHIT and if MF_JUSTHIT ac mo.flags off! true exit then
  ac mo.reactiontime @ if false exit then
  ac tg dist-to 64 FRACUNIT * -w { dist }
  ac mo.info @ mi.meleestate @ 0= if dist 128 FRACUNIT * -w to dist then
  dist 16 sra to dist
  ac mo.type @ { ty }
  ty MT_VILE = if dist 14 64 * > if false exit then then
  ty MT_UNDEAD = if dist 196 < if false exit then dist 1 sra to dist then
  ty MT_CYBORG = ty MT_SPIDER = or ty MT_SKULL = or if dist 1 sra to dist then
  dist 200 min to dist
  ty MT_CYBORG = if dist 160 min to dist then
  P_Random dist >= ;

: P_Move { ac -- f }
  ac mo.movedir @ { dir }
  dir DI_NODIR = if false exit then
  dir 8 u>= if s" Weird actor->movedir!" fatal then
  ac mo.info @ mi.speed @ { sp }
  ac ac mo.x @ sp xspeed dir th @ *w +w ac mo.y @ sp yspeed dir th @ *w +w TryMove 0= if
    ac mo.flags @ MF_FLOAT and floatok and if
      ac mo.z @ tmfloorz < if 4 else -4 then FRACUNIT * ac mo.z +w!
      MF_INFLOAT ac mo.flags on! true exit then
    numspechit @ 0= if false exit then
    DI_NODIR ac mo.movedir !
    false { good }
    begin numspechit @ -1 numspechit +! while
      ac spechit numspechit @ th @ 0 UseSpecialLine if true to good then repeat
    good exit then
  MF_INFLOAT ac mo.flags off!
  ac mo.flags @ MF_FLOAT and 0= if ac mo.floorz @ ac mo.z ! then true ;
: TryWalk { ac -- f } ac P_Move if P_Random 15 and ac mo.movecount ! true else false then ;
: try-dir ( ac dir -- f ) over mo.movedir ! TryWalk ;
: NewChaseDir { ac -- }
  ac mo.target @ { tg }
  tg 0= if s" P_NewChaseDir: called with no target" fatal then
  ac mo.movedir @ { olddir } opposite olddir th @ { turn }
  tg mo.x @ ac mo.x @ -w tg mo.y @ ac mo.y @ -w { dx dy }
  dx 10 FRACUNIT * > if 0 else dx -10 FRACUNIT * < if 4 else DI_NODIR then then
  dy -10 FRACUNIT * < if 6 else dy 10 FRACUNIT * > if 2 else DI_NODIR then then { d1 d2 }
  d1 DI_NODIR <> d2 DI_NODIR <> and if
    diags dy 0< 2 and dx 0> 1 and + th @ dup ac mo.movedir !
    turn <> if ac TryWalk if exit then then then
  P_Random 200 > dy abs32 dx abs32 > or if d1 d2 to d1 to d2 then
  d1 turn = if DI_NODIR to d1 then
  d2 turn = if DI_NODIR to d2 then
  d1 DI_NODIR <> if ac d1 try-dir if exit then then
  d2 DI_NODIR <> if ac d2 try-dir if exit then then
  olddir DI_NODIR <> if ac olddir try-dir if exit then then
  P_Random 1 and if
    8 0 do i turn <> if ac i try-dir if unloop exit then then loop
  else
    8 0 do 7 i - turn <> if ac 7 i - try-dir if unloop exit then then loop then
  turn DI_NODIR <> if ac turn try-dir if exit then then
  DI_NODIR ac mo.movedir ! ;

: LookForPlayers { ac allaround -- f }
  0 ac mo.lastlook @ 1- 3 and { c stop }
  begin
    ac mo.lastlook @ in-game? if
      c 1+ to c  c 3 = ac mo.lastlook @ stop = or if false exit then
      ac mo.lastlook @ player> { pl }
      pl pl.health @ 0> if ac pl pl.mo @ CheckSight if
        allaround if true else
          ac mo.x @ ac mo.y @ pl pl.mo @ mo.x @ pl pl.mo @ mo.y @ PointToAngle2 ac mo.angle @ -a { an }
          an ANG90 > an ANG270 < and if pl pl.mo @ ac dist-to MELEERANGE <= else true then then
        if pl pl.mo @ ac mo.target ! true exit then then then then
    ac mo.lastlook @ 1+ 3 and ac mo.lastlook !
  again ;
li-size 8 / cell-array junk
: A_Fall ( mo -- ) MF_SOLID swap mo.flags off! ;
: others-dead? { mo -- f } \ no living mobj of the same type besides mo
  thinkercap t.next @ begin dup thinkercap <> while
    dup mobj? if dup mo <> if dup mo.type @ mo mo.type @ = if dup mo.health @ 0> if drop false exit then then then then
    t.next @ repeat drop true ;
3 constant door-open 6 constant door-blazeOpen
: A_KeenDie { mo -- }
  mo A_Fall mo others-dead? 0= if exit then
  666 junk li.tag ! junk door-open EV_DoDoor drop ;
: rnd-sound ( snd -- snd' ) \ randomised see/death sounds
  case
    sfx_posit1 of sfx_posit1 P_Random 3 mod + endof
    sfx_posit2 of sfx_posit1 P_Random 3 mod + endof
    sfx_posit3 of sfx_posit1 P_Random 3 mod + endof
    sfx_bgsit1 of sfx_bgsit1 P_Random 2 mod + endof
    sfx_bgsit2 of sfx_bgsit1 P_Random 2 mod + endof
    sfx_podth1 of sfx_podth1 P_Random 3 mod + endof
    sfx_podth2 of sfx_podth1 P_Random 3 mod + endof
    sfx_podth3 of sfx_podth1 P_Random 3 mod + endof
    sfx_bgdth1 of sfx_bgdth1 P_Random 2 mod + endof
    sfx_bgdth2 of sfx_bgdth1 P_Random 2 mod + endof
    dup endcase ;
: boss-sound { mo snd -- }
  mo mo.type @ dup MT_SPIDER = swap MT_CYBORG = or if 0 else mo mo.x then snd S_StartSound ;
: A_Look { ac -- }
  0 ac mo.threshold !
  ac mo.subsector @ ss.sector @ sec.soundtarget @ { targ }
  false targ if targ mo.flags @ MF_SHOOTABLE and if drop
    targ ac mo.target !
    ac mo.flags @ MF_AMBUSH and if ac targ CheckSight else true then then then
  0= if ac false LookForPlayers 0= if exit then then
  ac mo.info @ mi.seesound @ ?dup if rnd-sound ac swap boss-sound then
  ac ac mo.info @ mi.seestate @ setstate ;
: A_Chase { ac -- }
  ac mo.info @ { mi }
  ac mo.reactiontime @ if ac mo.reactiontime 1-! then
  ac mo.threshold @ if
    ac mo.target @ dup if mo.health @ 0<= else drop true then V12? 0= and
    if 0 ac mo.threshold ! else ac mo.threshold 1-! then then
  ac mo.movedir @ 8 < if
    ac mo.angle @ $E0000000 and dup ac mo.angle !
    ac mo.movedir @ 29 lshift -a s32 { delta }
    delta 0> if ac mo.angle @ ANG45 -a ac mo.angle !
    else delta 0< if ac mo.angle @ ANG45 +a ac mo.angle ! then then then
  ac mo.target @ dup if mo.flags @ MF_SHOOTABLE and then 0= if
    ac true LookForPlayers if exit then
    ac mi mi.spawnstate @ setstate exit then
  ac mo.flags @ MF_JUSTATTACKED and if
    MF_JUSTATTACKED ac mo.flags off!
    gameskill sk_nightmare <> fastparm 0= and if ac NewChaseDir then exit then
  mi mi.meleestate @ if ac CheckMeleeRange if
    mi mi.attacksound @ ?dup if ac swap S_StartMo then
    ac mi mi.meleestate @ setstate exit then then
  mi mi.missilestate @ if
    gameskill sk_nightmare < fastparm 0= and ac mo.movecount @ 0<> and 0= if
      ac CheckMissileRange if
        ac mi mi.missilestate @ setstate
        MF_JUSTATTACKED ac mo.flags on! exit then then then
  netgame ac mo.threshold @ 0= and if ac ac mo.target @ CheckSight 0= if
    ac true LookForPlayers if exit then then then
  ac mo.movecount 1-!
  ac mo.movecount @ 0< if true else ac P_Move 0= then if ac NewChaseDir then
  mi mi.activesound @ if P_Random 3 < if ac mi mi.activesound @ S_StartMo then then ;
: A_Hoof ( mo -- ) dup sfx_hoof S_StartMo A_Chase ;
: A_Metal ( mo -- ) dup sfx_metal S_StartMo A_Chase ;
: A_BabyMetal ( mo -- ) dup sfx_bspwlk S_StartMo A_Chase ;

: A_FaceTarget { ac -- }
  ac mo.target @ { tg } tg 0= if exit then
  MF_AMBUSH ac mo.flags off!
  ac mo.x @ ac mo.y @ tg mo.x @ tg mo.y @ PointToAngle2
  tg mo.flags @ MF_SHADOW and if P_SubRandom 21 lshift +a then ac mo.angle ! ;
: has-target ]] dup mo.target @ 0= if drop exit then [[ ; immediate
: bullet { ac ang slope -- } \ one monster pellet: spread first, then damage
  ang P_SubRandom 20 lshift +a { an }
  P_Random 5 mod 1+ 3 * { dm }
  ac an MISSILERANGE slope dm LineAttack ;
: aim ( ac -- slope ) dup mo.angle @ MISSILERANGE AimLineAttack ;
: A_PosAttack ( ac -- ) has-target { ac }
  ac A_FaceTarget ac aim { slope } ac sfx_pistol S_StartMo ac ac mo.angle @ slope bullet ;
: A_SPosAttack ( ac -- ) has-target { ac }
  ac sfx_shotgn S_StartMo ac A_FaceTarget ac mo.angle @ { ang } ac aim { slope }
  3 0 do ac ang slope bullet loop ;
: A_CPosAttack ( ac -- ) has-target { ac }
  ac sfx_shotgn S_StartMo ac A_FaceTarget ac mo.angle @ { ang } ac ang ac aim bullet ;
: refire { ac chance -- }
  ac A_FaceTarget P_Random chance < if exit then
  ac mo.target @ { tg }
  tg if tg mo.health @ 0> if ac tg CheckSight if exit then then then
  ac ac mo.info @ mi.seestate @ setstate ;
: A_CPosRefire 40 refire ;
: A_SpidRefire 10 refire ;
: shoot-at { ac type -- } ac ac mo.target @ type SpawnMissile drop ;
: hurt-target { ac dmg -- } ac mo.target @ ac ac dmg DamageMobj ;
: A_BspiAttack ( ac -- ) has-target dup A_FaceTarget MT_ARACHPLAZ shoot-at ;
: A_CyberAttack ( ac -- ) has-target dup A_FaceTarget MT_ROCKET shoot-at ;
: A_TroopAttack ( ac -- ) has-target { ac }
  ac A_FaceTarget
  ac CheckMeleeRange if ac sfx_claw S_StartMo ac P_Random 8 mod 1+ 3 * hurt-target exit then
  ac MT_TROOPSHOT shoot-at ;
: A_SargAttack ( ac -- ) has-target { ac }
  ac A_FaceTarget
  V12? if ac ac mo.angle @ MELEERANGE 0 P_Random 10 mod 1+ 4 * LineAttack exit then
  ac CheckMeleeRange if ac P_Random 10 mod 1+ 4 * hurt-target then ;
: A_HeadAttack ( ac -- ) has-target { ac }
  ac A_FaceTarget
  ac CheckMeleeRange if ac P_Random 6 mod 1+ 10 * hurt-target exit then
  ac MT_HEADSHOT shoot-at ;
: A_BruisAttack ( ac -- ) has-target { ac }
  ac CheckMeleeRange if ac sfx_claw S_StartMo ac P_Random 8 mod 1+ 10 * hurt-target exit then
  ac MT_BRUISERSHOT shoot-at ;
: A_SkelMissile ( ac -- ) has-target { ac }
  ac A_FaceTarget
  16 FRACUNIT * ac mo.z +w!
  ac ac mo.target @ MT_TRACER SpawnMissile { m }
  -16 FRACUNIT * ac mo.z +w!
  m mo.momx @ m mo.x +w! m mo.momy @ m mo.y +w!
  ac mo.target @ m mo.tracer ! ;
$0C000000 constant TRACEANGLE
: A_Tracer { ac -- }
  gametic 3 and if exit then
  ac mo.x @ ac mo.y @ ac mo.z @ SpawnPuff
  ac mo.x @ ac mo.momx @ -w ac mo.y @ ac mo.momy @ -w ac mo.z @ MT_SMOKE SpawnMobj { th }
  FRACUNIT th mo.momz ! P_Random 3 and negate th mo.tics +! th clamp-tics
  ac mo.tracer @ { dest }
  dest 0= if exit then dest mo.health @ 0<= if exit then
  ac mo.x @ ac mo.y @ dest mo.x @ dest mo.y @ PointToAngle2 { exact }
  exact ac mo.angle @ <> if
    exact ac mo.angle @ -a $80000000 > if
      ac mo.angle @ TRACEANGLE -a ac mo.angle !
      exact ac mo.angle @ -a $80000000 < if exact ac mo.angle ! then
    else
      ac mo.angle @ TRACEANGLE +a ac mo.angle !
      exact ac mo.angle @ -a $80000000 > if exact ac mo.angle ! then then then
  ac launch
  dest ac dist-to ac mo.info @ mi.speed @ c/ 1 max { dist }
  dest mo.z @ 40 FRACUNIT * +w ac mo.z @ -w dist c/
  ac mo.momz @ < if FRACUNIT 8 / negate else FRACUNIT 8 / then ac mo.momz +w! ;
: A_SkelWhoosh ( ac -- ) has-target dup A_FaceTarget sfx_skeswg S_StartMo ;
: A_SkelFist ( ac -- ) has-target { ac }
  ac A_FaceTarget
  ac CheckMeleeRange if P_Random 10 mod 1+ 6 * { dm } ac sfx_skepch S_StartMo ac dm hurt-target then ;

\ ---- arch-vile ----
0 value corpsehit 0 value viletryx 0 value viletryy
: PIT_VileCheck { th -- f }
  th mo.flags @ MF_CORPSE and 0= if true exit then
  th mo.tics @ -1 <> if true exit then
  th mo.info @ mi.raisestate @ 0= if true exit then
  th mo.info @ mi.radius @ MT_VILE info> mi.radius @ + { md }
  th mo.x @ viletryx -w abs32 md > th mo.y @ viletryy -w abs32 md > or if true exit then
  th to corpsehit 0 th mo.momx ! 0 th mo.momy !
  th mo.height @ 2 lshift s32 th mo.height !
  th th mo.x @ th mo.y @ CheckPosition
  th mo.height @ 2 sra th mo.height !
  0= ;
: A_VileChase { ac -- }
  ac mo.movedir @ { dir }
  dir DI_NODIR <> if
    ac mo.info @ mi.speed @ { sp }
    ac mo.x @ sp xspeed dir th @ *w +w to viletryx ac mo.y @ sp yspeed dir th @ *w +w to viletryy
    viletryx bmaporgx @ -w MAXRADIUS 2* -w 23 sra viletryx bmaporgx @ -w MAXRADIUS 2* +w 23 sra
    viletryy bmaporgy @ -w MAXRADIUS 2* -w 23 sra viletryy bmaporgy @ -w MAXRADIUS 2* +w 23 sra { xl xh yl yh }
    xh 1+ xl +do yh 1+ yl +do
      j i ['] PIT_VileCheck BlockThingsIterator 0= if
        unloop unloop
        ac mo.target @ { tmp } corpsehit ac mo.target ! ac A_FaceTarget tmp ac mo.target !
        ac S_VILE_HEAL1 setstate
        corpsehit { co } co sfx_slop S_StartMo
        co mo.info @ { info }
        co info mi.raisestate @ setstate
        co mo.height @ 2 lshift s32 co mo.height !
        info mi.flags @ co mo.flags ! info mi.spawnhealth @ co mo.health ! 0 co mo.target !
        exit then loop loop then
  ac A_Chase ;
: A_VileStart ( ac -- ) sfx_vilatk S_StartMo ;
: place-fire { fire x y z -- }
  fire UnsetThingPosition x fire mo.x ! y fire mo.y ! z fire mo.z ! fire SetThingPosition ;
24 FRACUNIT * constant FIREDIST
: A_Fire { ac -- }
  ac mo.tracer @ { dest } dest 0= if exit then
  ac mo.target @ dest CheckSight 0= if exit then
  dest mo.angle @ { an }
  ac dest mo.x @ FIREDIST an finecos fmul +w dest mo.y @ FIREDIST an finesin fmul +w dest mo.z @ place-fire ;
: A_StartFire ( ac -- ) dup sfx_flamst S_StartMo A_Fire ;
: A_FireCrackle ( ac -- ) dup sfx_flame S_StartMo A_Fire ;
: A_VileTarget ( ac -- ) has-target { ac }
  ac A_FaceTarget ac mo.target @ { tg }
  tg mo.x @ tg mo.x @ tg mo.z @ MT_FIRE SpawnMobj { fog }
  fog ac mo.tracer ! ac fog mo.target ! tg fog mo.tracer ! fog A_Fire ;
: A_VileAttack ( ac -- ) has-target { ac }
  ac A_FaceTarget ac mo.target @ { tg }
  ac tg CheckSight 0= if exit then
  ac sfx_barexp S_StartMo
  tg ac ac 20 DamageMobj
  1000 FRACUNIT * tg mo.info @ mi.mass @ c/ tg mo.momz !
  ac mo.angle @ { an } ac mo.tracer @ { fire } fire 0= if exit then
  tg mo.x @ FIREDIST an finecos fmul -w fire mo.x ! tg mo.y @ FIREDIST an finesin fmul -w fire mo.y !
  fire ac 70 RadiusAttack ;

\ ---- mancubus ----
$08000000 constant FATSPREAD
: A_FatRaise ( ac -- ) dup A_FaceTarget sfx_manatk S_StartMo ;
: fatshot { ac da -- } ac ac mo.target @ MT_FATSHOT SpawnMissile { m } m mo.angle @ da +a m mo.angle ! m launch ;
: turnby { ac da -- } ac mo.angle @ da +a ac mo.angle ! ;
: A_FatAttack1 { ac -- } ac A_FaceTarget ac FATSPREAD turnby ac MT_FATSHOT shoot-at ac FATSPREAD fatshot ;
: A_FatAttack2 { ac -- } ac A_FaceTarget ac FATSPREAD negate turnby ac MT_FATSHOT shoot-at ac FATSPREAD -2 * fatshot ;
: A_FatAttack3 { ac -- } ac A_FaceTarget ac FATSPREAD 2/ negate fatshot ac FATSPREAD 2/ fatshot ;

\ ---- lost souls, pain elementals ----
20 FRACUNIT * constant SKULLSPEED
: A_SkullAttack ( ac -- ) has-target { ac }
  ac mo.target @ { dest }
  MF_SKULLFLY ac mo.flags on! ac ac mo.info @ mi.attacksound @ S_StartMo ac A_FaceTarget
  ac mo.angle @ { an }
  SKULLSPEED an finecos fmul ac mo.momx ! SKULLSPEED an finesin fmul ac mo.momy !
  dest ac dist-to SKULLSPEED c/ 1 max { dist }
  dest mo.z @ dest mo.height @ 1 sra +w ac mo.z @ -w dist c/ ac mo.momz ! ;
: PainShootSkull { ac an -- }
  0 thinkercap t.next @ begin dup thinkercap <> while
    dup mobj? if dup mo.type @ MT_SKULL = if swap 1+ swap then then t.next @ repeat drop
  20 > if exit then
  4 FRACUNIT * ac mo.info @ mi.radius @ MT_SKULL info> mi.radius @ + 3 * 2 c/ + { pre }
  ac mo.x @ pre an finecos fmul +w ac mo.y @ pre an finesin fmul +w ac mo.z @ 8 FRACUNIT * +w
  MT_SKULL SpawnMobj { m }
  m m mo.x @ m mo.y @ TryMove 0= if m ac ac 10000 DamageMobj exit then
  ac mo.target @ m mo.target ! m A_SkullAttack ;
: A_PainAttack ( ac -- ) has-target dup A_FaceTarget dup mo.angle @ PainShootSkull ;
: A_PainDie { ac -- } ac A_Fall
  ac ac mo.angle @ ANG90 +a PainShootSkull ac ac mo.angle @ ANG180 +a PainShootSkull
  ac ac mo.angle @ ANG270 +a PainShootSkull ;

\ ---- death and misc ----
: A_Scream { ac -- } ac mo.info @ mi.deathsound @ ?dup if rnd-sound ac swap boss-sound then ;
: A_XScream ( ac -- ) sfx_slop S_StartMo ;
: A_Pain { ac -- } ac mo.info @ mi.painsound @ ?dup if ac swap S_StartMo then ;
: A_Explode { th -- } th th mo.target @ 128 RadiusAttack ;
: A_PlayerScream { mo -- }
  mo gamemode commercial = mo mo.health @ -50 < and if sfx_pdiehi else sfx_pldeth then S_StartMo ;
1 constant fl-lowerFloorToLowest 5 constant fl-raiseToTexture
: CheckBossEnd { ty -- f }
  gameversion exe_ultimate < if gamemap 8 = ty MT_BRUISER = gameepisode 1 <> and 0= and exit then
  gameepisode case
    1 of gamemap 8 = ty MT_BRUISER = and endof
    2 of gamemap 8 = ty MT_CYBORG = and endof
    3 of gamemap 8 = ty MT_SPIDER = and endof
    4 of gamemap 6 = ty MT_CYBORG = and gamemap 8 = ty MT_SPIDER = and or endof
    drop gamemap 8 = 0 endcase ;
: A_BossDeath { mo -- }
  mo mo.type @ { ty }
  gamemode commercial = if
    gamemap 7 <> if exit then
    ty MT_FATSO <> ty MT_BABY <> and if exit then
  else ty CheckBossEnd 0= if exit then then
  false 4 0 do i in-game? if i player> pl.health @ 0> or then loop 0= if exit then
  mo others-dead? 0= if exit then
  666 junk li.tag !
  gamemode commercial = if
    ty MT_FATSO = if junk fl-lowerFloorToLowest EV_DoFloor drop exit then
    667 junk li.tag ! junk fl-raiseToTexture EV_DoFloor drop exit then
  gameepisode 1 = if junk fl-lowerFloorToLowest EV_DoFloor drop exit then
  gameepisode 4 = if
    gamemap 6 = if junk door-blazeOpen EV_DoDoor drop exit then
    gamemap 8 = if junk fl-lowerFloorToLowest EV_DoFloor drop exit then then
  G_ExitLevel ;

\ ---- icon of sin ----
256 cell-array braintargets 0 value numbraintargets 0 value braintargeton 0 value brain-easy
: A_BrainAwake ( mo -- ) drop
  0 to numbraintargets 0 to braintargeton
  thinkercap t.next @ begin dup thinkercap <> while
    dup mobj? if dup mo.type @ MT_BOSSTARGET = numbraintargets 256 < and if
      dup braintargets numbraintargets th ! 1 +to numbraintargets then then t.next @ repeat drop
  0 sfx_bossit S_StartSound ;
: A_BrainPain ( mo -- ) drop 0 sfx_bospn S_StartSound ;
: brain-rocket { x y -- }
  128 P_Random 2* FRACUNIT * + { z }
  x y z MT_ROCKET SpawnMobj { th }
  P_Random 512 * th mo.momz ! th S_BRAINEXPLODE1 setstate
  P_Random 7 and negate th mo.tics +! th clamp-tics ;
: A_BrainScream { mo -- }
  mo mo.x @ 196 FRACUNIT * - begin dup mo mo.x @ 320 FRACUNIT * + < while
    dup mo mo.y @ 320 FRACUNIT * -w brain-rocket 8 FRACUNIT * + repeat drop
  0 sfx_bosdth S_StartSound ;
: A_BrainExplode { mo -- } P_SubRandom 2048 * mo mo.x @ +w mo mo.y @ brain-rocket ;
: A_BrainDie ( mo -- ) drop G_ExitLevel ;
: A_BrainSpit { mo -- }
  brain-easy 1 xor to brain-easy
  gameskill sk_easy <= brain-easy 0= and if exit then
  numbraintargets 0= if exit then
  braintargets braintargeton th @ { targ }
  braintargeton 1+ numbraintargets mod to braintargeton
  mo targ MT_SPAWNSHOT SpawnMissile { m }
  targ m mo.target !
  targ mo.y @ mo mo.y @ -w m mo.momy @ c/ m mo.state @ st.tics @ c/ m mo.reactiontime !
  0 sfx_bospit S_StartSound ;
: A_SpawnFly { mo -- }
  mo mo.reactiontime 1-! mo mo.reactiontime @ if exit then
  mo mo.target @ { targ }
  targ mo.x @ targ mo.y @ targ mo.z @ MT_SPAWNFIRE SpawnMobj sfx_telept S_StartMo
  P_Random { r }
  r 50 < if MT_TROOP else r 90 < if MT_SERGEANT else r 120 < if MT_SHADOWS else r 130 < if MT_PAIN else
  r 160 < if MT_HEAD else r 162 < if MT_VILE else r 172 < if MT_UNDEAD else r 192 < if MT_BABY else
  r 222 < if MT_FATSO else r 246 < if MT_KNIGHT else MT_BRUISER
  then then then then then then then then then then { ty }
  targ mo.x @ targ mo.y @ targ mo.z @ ty SpawnMobj { m }
  m true LookForPlayers if m m mo.info @ mi.seestate @ setstate then
  m m mo.x @ m mo.y @ TeleportMove drop
  mo RemoveMobj ;
: A_SpawnSound ( mo -- ) dup sfx_boscub S_StartMo A_SpawnFly ;
