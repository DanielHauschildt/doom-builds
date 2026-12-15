\ pmap.fs - position checks, movement, sliding, hitscan, use, radius attack, crushing, sight (ch. 05)
defer DamageMobj ( target inflictor source damage -- )
defer SetMobjState ( mo stateidx -- flag )
defer SpawnMobj ( x y z type -- mo )
defer RemoveMobj ( mo -- )
defer TouchSpecialThing ( special toucher -- )
defer CrossSpecialLine ( line side thing -- )
defer UseSpecialLine ( thing line side -- flag )
defer ShootSpecialLine ( thing line -- )
defer SpawnPuff ( x y z -- )
defer SpawnBlood ( x y z damage -- )

0 value tmthing 0 value tmflags 0 value tmx 0 value tmy
create tmbbox 4 cells allot
0 value tmfloorz 0 value tmceilingz 0 value tmdropoffz
0 value ceilingline 0 value floatok
1024 cell-array spechit  variable numspechit
0 value crushchange 0 value nofit

: in-reach? { th -- f } \ both axes closer than the sum of radii
  th mo.radius @ tmthing mo.radius @ +w { bd }
  th mo.x @ tmx -w abs32 bd < if th mo.y @ tmy -w abs32 bd < else false then ;
: PIT_CheckThing { th -- flag }
  th mo.flags @ [ MF_SOLID MF_SPECIAL or MF_SHOOTABLE or ] literal and 0= if true exit then
  th in-reach? 0= if true exit then
  th tmthing = if true exit then
  tmthing mo.flags @ { tf }
  tf MF_SKULLFLY and if
    P_Random 8 mod 1+ tmthing mo.info @ mi.damage @ * { damage }
    th tmthing tmthing damage DamageMobj
    MF_SKULLFLY tmthing mo.flags off!
    0 tmthing mo.momx ! 0 tmthing mo.momy ! 0 tmthing mo.momz !
    tmthing dup mo.info @ mi.spawnstate @ SetMobjState drop false exit then
  tf MF_MISSILE and if
    tmthing mo.z @ th mo.z @ th mo.height @ +w > if true exit then
    tmthing mo.z @ tmthing mo.height @ +w th mo.z @ < if true exit then
    tmthing mo.target @ ?dup if { tg }
      tg mo.type @ th mo.type @ =
      tg mo.type @ MT_KNIGHT = th mo.type @ MT_BRUISER = and or
      tg mo.type @ MT_BRUISER = th mo.type @ MT_KNIGHT = and or if
        th tg = if true exit then
        th mo.type @ MT_PLAYER <> if false exit then then then
    th mo.flags @ MF_SHOOTABLE and 0= if th mo.flags @ MF_SOLID and 0= exit then
    P_Random 8 mod 1+ tmthing mo.info @ mi.damage @ * { damage }
    th tmthing tmthing mo.target @ damage DamageMobj false exit then
  th mo.flags @ MF_SPECIAL and if
    th mo.flags @ MF_SOLID and { solid }
    tmflags MF_PICKUP and if th tmthing TouchSpecialThing then
    solid 0= exit then
  th mo.flags @ MF_SOLID and 0= ;

: add-spechit { ld -- }
  numspechit @ 1023 > if s" too many special lines" fatal then
  ld spechit numspechit @ th !  1 numspechit +!
  numspechit @ dup 9 >= swap 14 <= and if
    ld li.idx @ $3E * $01C09C98 + s32 { v }
    numspechit @ case
      13 of v to crushchange endof
      14 of v to nofit endof
      v tmbbox 2 pick 9 - th !
    endcase then ;
: PIT_CheckLine { ld -- flag }
  ld li.bbox { b }
  tmbbox 3 th @ b 2 th @ <= if true exit then
  tmbbox 2 th @ b 3 th @ >= if true exit then
  tmbbox @ b 1 th @ <= if true exit then
  tmbbox 1 th @ b @ >= if true exit then
  tmbbox ld BoxOnLineSide -1 <> if true exit then
  ld li.backsector @ 0= if false exit then
  tmthing mo.flags @ MF_MISSILE and 0= if
    ld li.flags @ ML_BLOCKING and if false exit then
    tmthing mo.player @ 0= if ld li.flags @ ML_BLOCKMONSTERS and if false exit then then then
  ld LineOpening
  opentop tmceilingz < if opentop to tmceilingz ld to ceilingline then
  openbottom tmfloorz > if openbottom to tmfloorz then
  lowfloor tmdropoffz < if lowfloor to tmdropoffz then
  ld li.special @ if ld add-spechit then true ;
: tm-setup { th x y -- }
  th to tmthing th mo.flags @ to tmflags x to tmx y to tmy
  th mo.radius @ { r }
  y r +w tmbbox ! y r -w tmbbox 1 [] ! x r -w tmbbox 2 [] ! x r +w tmbbox 3 [] !
  x y PointInSubsector ss.sector @ { sec }
  0 to ceilingline
  sec sec.floorheight @ dup to tmfloorz to tmdropoffz
  sec sec.ceilingheight @ to tmceilingz
  1 +to validcount 0 numspechit ! ;
: things-range ( -- yh yl xh xl )
  tmbbox @ bmaporgy @ -w MAXRADIUS +w 23 sra  tmbbox 1 th @ bmaporgy @ -w MAXRADIUS -w 23 sra
  tmbbox 3 th @ bmaporgx @ -w MAXRADIUS +w 23 sra  tmbbox 2 th @ bmaporgx @ -w MAXRADIUS -w 23 sra ;
: CheckPosition { th x y -- flag }
  th x y tm-setup
  tmflags MF_NOCLIP and if true exit then
  things-range { yh yl xh xl }
  xh 1+ xl +do yh 1+ yl +do
    j i ['] PIT_CheckThing BlockThingsIterator 0= if false unloop unloop exit then loop loop
  tmbbox @ bmaporgy @ -w 23 sra to yh tmbbox 1 [] @ bmaporgy @ -w 23 sra to yl
  tmbbox 3 [] @ bmaporgx @ -w 23 sra to xh tmbbox 2 [] @ bmaporgx @ -w 23 sra to xl
  xh 1+ xl +do yh 1+ yl +do
    j i ['] PIT_CheckLine BlockLinesIterator 0= if false unloop unloop exit then loop loop
  true ;
: TryMove { th x y -- flag }
  false to floatok
  th x y CheckPosition 0= if false exit then
  th mo.flags @ { fl }
  fl MF_NOCLIP and 0= if
    tmceilingz tmfloorz -w th mo.height @ < if false exit then
    true to floatok
    fl MF_TELEPORT and 0= if
      tmceilingz th mo.z @ -w th mo.height @ < if false exit then
      tmfloorz th mo.z @ -w 24 FRACUNIT * > if false exit then then
    fl [ MF_DROPOFF MF_FLOAT or ] literal and 0= if
      tmfloorz tmdropoffz -w 24 FRACUNIT * > if false exit then then then
  th UnsetThingPosition
  th mo.x @ th mo.y @ { oldx oldy }
  tmfloorz th mo.floorz ! tmceilingz th mo.ceilingz ! x th mo.x ! y th mo.y !
  th SetThingPosition
  th mo.flags @ [ MF_TELEPORT MF_NOCLIP or ] literal and 0= if
    begin numspechit @ -1 numspechit +! while
      spechit numspechit @ [] @ { ld }
      th mo.x @ th mo.y @ ld PointOnLineSide { side }
      oldx oldy ld PointOnLineSide { oldside }
      side oldside <> ld li.special @ 0<> and if ld oldside th CrossSpecialLine then
    repeat then true ;
: ThingHeightClip { th -- fits }
  th mo.z @ th mo.floorz @ = { onfloor }
  th th mo.x @ th mo.y @ CheckPosition drop
  tmfloorz th mo.floorz ! tmceilingz th mo.ceilingz !
  onfloor if th mo.floorz @ th mo.z !
  else th mo.z @ th mo.height @ +w th mo.ceilingz @ > if th mo.ceilingz @ th mo.height @ -w th mo.z ! then then
  th mo.ceilingz @ th mo.floorz @ -w th mo.height @ >= ;
: PIT_StompThing { th -- flag }
  th mo.flags @ MF_SHOOTABLE and 0= if true exit then
  th in-reach? 0= if true exit then
  th tmthing = if true exit then
  tmthing mo.player @ 0= gamemap 30 <> and if false exit then
  th tmthing tmthing 10000 DamageMobj true ;
: TeleportMove { th x y -- flag }
  th x y tm-setup
  things-range { yh yl xh xl }
  xh 1+ xl +do yh 1+ yl +do
    j i ['] PIT_StompThing BlockThingsIterator 0= if false unloop unloop exit then loop loop
  th UnsetThingPosition
  tmfloorz th mo.floorz ! tmceilingz th mo.ceilingz ! x th mo.x ! y th mo.y !
  th SetThingPosition true ;

\ ---- sliding ----
0 value bestslidefrac 0 value bestslideline 0 value slidemo 0 value tmxmove 0 value tmymove
: HitSlideLine { ld -- }
  ld li.slopetype @ ST_HORIZONTAL = if 0 to tmymove exit then
  ld li.slopetype @ ST_VERTICAL = if 0 to tmxmove exit then
  slidemo mo.x @ slidemo mo.y @ ld PointOnLineSide { side }
  0 0 ld li.dx @ ld li.dy @ PointToAngle2 side 1 = if ANG180 +a then { la }
  0 0 tmxmove tmymove PointToAngle2 la -a { da }
  da ANG180 > if da ANG180 +a to da then
  tmxmove tmymove AproxDistance da finecos fmul { newlen }
  newlen la finecos fmul to tmxmove newlen la finesin fmul to tmymove ;
: PTR_SlideTraverse { in -- flag }
  in in.d @ { li }
  li li.flags @ ML_TWOSIDED and 0= if
    slidemo mo.x @ slidemo mo.y @ li PointOnLineSide if true exit then
  else
    li LineOpening
    openrange slidemo mo.height @ <
    opentop slidemo mo.z @ -w slidemo mo.height @ < or
    openbottom slidemo mo.z @ -w 24 FRACUNIT * > or 0= if true exit then
  then
  in in.frac @ bestslidefrac < if in in.frac @ to bestslidefrac li to bestslideline then false ;
: stairstep { m -- }
  m m mo.x @ m mo.y @ m mo.momy @ +w TryMove 0= if
    m m mo.x @ m mo.momx @ +w m mo.y @ TryMove drop then ;
: slidetrace { m x y -- }
  x y x m mo.momx @ +w y m mo.momy @ +w PT_ADDLINES ['] PTR_SlideTraverse PathTraverse drop ;
: SlideMove { m -- }
  m to slidemo 0 { hits }
  begin
    hits 1+ to hits
    hits 3 = if m stairstep exit then
    m mo.radius @ { r }
    m mo.x @ r +w m mo.x @ r -w m mo.momx @ 0> 0= if swap then { leadx trailx }
    m mo.y @ r +w m mo.y @ r -w m mo.momy @ 0> 0= if swap then { leady traily }
    FRACUNIT 1+ to bestslidefrac
    m leadx leady slidetrace m trailx leady slidetrace m leadx traily slidetrace
    bestslidefrac FRACUNIT 1+ = if m stairstep exit then
    bestslidefrac $800 - to bestslidefrac
    bestslidefrac 0> if
      m m mo.x @ m mo.momx @ bestslidefrac fmul +w m mo.y @ m mo.momy @ bestslidefrac fmul +w
      TryMove 0= if m stairstep exit then then
    FRACUNIT bestslidefrac $800 + - FRACUNIT min to bestslidefrac
    bestslidefrac 0<= if exit then
    m mo.momx @ bestslidefrac fmul to tmxmove m mo.momy @ bestslidefrac fmul to tmymove
    bestslideline HitSlideLine
    tmxmove m mo.momx ! tmymove m mo.momy !
    m m mo.x @ tmxmove +w m mo.y @ tmymove +w TryMove
  until ;

\ ---- hitscan ----
0 value linetarget 0 value shootthing 0 value shootz 0 value la_damage 0 value attackrange 0 value aimslope
0 value topslope 0 value bottomslope
: PTR_AimTraverse { in -- flag }
  attackrange in in.frac @ fmul { dist }
  in in.isaline @ if
    in in.d @ { li }
    li li.flags @ ML_TWOSIDED and 0= if false exit then
    li LineOpening
    openbottom opentop >= if false exit then
    li li.frontsector @ li li.backsector @ { f b }
    f sec.floorheight @ b sec.floorheight @ <> if
      openbottom shootz -w dist fdiv bottomslope max to bottomslope then
    f sec.ceilingheight @ b sec.ceilingheight @ <> if
      opentop shootz -w dist fdiv topslope min to topslope then
    topslope bottomslope > exit then
  in in.d @ { th }
  th shootthing = if true exit then
  th mo.flags @ MF_SHOOTABLE and 0= if true exit then
  th mo.z @ th mo.height @ +w shootz -w dist fdiv { tt }
  tt bottomslope < if true exit then
  th mo.z @ shootz -w dist fdiv { tb }
  tb topslope > if true exit then
  tt topslope min tb bottomslope max +w 2 c/ to aimslope
  th to linetarget false ;
: shoot-setup { t1 angle distance -- x1 y1 x2 y2 }
  t1 to shootthing
  t1 mo.z @ t1 mo.height @ 1 sra +w 8 FRACUNIT * +w to shootz
  distance to attackrange
  t1 mo.x @ t1 mo.y @
  over distance 16 sra angle finecos *w +w over distance 16 sra angle finesin *w +w ;
: AimLineAttack ( t1 angle distance -- slope )
  40960 to topslope -40960 to bottomslope 0 to linetarget
  shoot-setup [ PT_ADDLINES PT_ADDTHINGS or ] literal ['] PTR_AimTraverse PathTraverse drop
  linetarget if aimslope else 0 then ;
: hitpoint { in back -- x y z }
  in in.frac @ back attackrange fdiv -w { frac }
  trace dl.x @ trace dl.dx @ frac fmul +w
  trace dl.y @ trace dl.dy @ frac fmul +w
  shootz aimslope frac attackrange fmul fmul +w ;
: shot-hits-line? { li dist -- f }
  li li.flags @ ML_TWOSIDED and 0= if true exit then
  li LineOpening
  li li.frontsector @ li li.backsector @ { f b }
  f sec.floorheight @ b sec.floorheight @ <> if openbottom shootz -w dist fdiv aimslope > if true exit then then
  f sec.ceilingheight @ b sec.ceilingheight @ <> if opentop shootz -w dist fdiv aimslope < if true exit then then
  false ;
: PTR_ShootTraverse { in -- flag }
  in in.isaline @ if
    in in.d @ { li }
    li li.special @ if shootthing li ShootSpecialLine then
    li attackrange in in.frac @ fmul shot-hits-line? 0= if true exit then
    in 4 FRACUNIT * hitpoint { x y z }
    li li.frontsector @ sec.ceilingpic @ skyflatnum = if
      z li li.frontsector @ sec.ceilingheight @ > if false exit then
      li li.backsector @ ?dup if sec.ceilingpic @ skyflatnum = if false exit then then then
    x y z SpawnPuff false exit then
  in in.d @ { th }
  th shootthing = if true exit then
  th mo.flags @ MF_SHOOTABLE and 0= if true exit then
  attackrange in in.frac @ fmul { dist }
  th mo.z @ th mo.height @ +w shootz -w dist fdiv aimslope < if true exit then
  th mo.z @ shootz -w dist fdiv aimslope > if true exit then
  in 10 FRACUNIT * hitpoint
  th mo.flags @ MF_NOBLOOD and if SpawnPuff else la_damage SpawnBlood then
  la_damage if th shootthing shootthing la_damage DamageMobj then false ;
: LineAttack { t1 angle distance slope damage -- }
  damage to la_damage slope to aimslope
  t1 angle distance shoot-setup [ PT_ADDLINES PT_ADDTHINGS or ] literal ['] PTR_ShootTraverse PathTraverse drop ;

\ ---- use ----
0 value usething
: PTR_UseTraverse { in -- flag }
  in in.d @ { li }
  li li.special @ 0= if
    li LineOpening
    openrange 0<= if usething sfx_noway S_StartMo false exit then true exit then
  usething li usething mo.x @ usething mo.y @ li PointOnLineSide UseSpecialLine drop false ;
: UseLines { pl -- }
  pl pl.mo @ dup to usething { m }
  m mo.angle @ { a }
  m mo.x @ m mo.y @ m mo.x @ 64 a finecos * +w m mo.y @ 64 a finesin * +w
  PT_ADDLINES ['] PTR_UseTraverse PathTraverse drop ;

\ ---- sight ----
0 value sightzstart 0 value t2x 0 value t2y
create strace dl-size allot  create divl dl-size allot
: DivlineSide { x y nd -- side }
  nd dl.dx @ { ndx } nd dl.dy @ { ndy }
  ndx 0= if x nd dl.x @ = if 2 exit then x nd dl.x @ <= if ndy 0> else ndy 0< then negate exit then
  ndy 0= if x nd dl.y @ = if 2 exit then y nd dl.y @ <= if ndx 0< else ndx 0> then negate exit then
  ndy 16 sra x nd dl.x @ -w 16 sra *w { left }
  y nd dl.y @ -w 16 sra ndx 16 sra *w { right }
  right left < if 0 else left right = if 2 else 1 then then ;
: CrossSubsector { ss -- flag }
  ss ss.firstline @ { first }
  first ss ss.numlines @ + first ?do
    i seg> { sg } sg sg.linedef @ { line }
    line li.validcount @ validcount <> if
      validcount line li.validcount !
      line li.v1x @ line li.v1y @ strace DivlineSide line li.v2x @ line li.v2y @ strace DivlineSide <> if
        line li.v1x @ divl dl.x ! line li.v1y @ divl dl.y !
        line li.dx @ divl dl.dx ! line li.dy @ divl dl.dy !
        strace dl.x @ strace dl.y @ divl DivlineSide t2x t2y divl DivlineSide <> if
          line li.flags @ ML_TWOSIDED and 0= if false unloop exit then
          sg sg.frontsector @ sg sg.backsector @ { f b }
          f sec.floorheight @ b sec.floorheight @ = f sec.ceilingheight @ b sec.ceilingheight @ = and 0= if
            f sec.ceilingheight @ b sec.ceilingheight @ min f sec.floorheight @ b sec.floorheight @ max { otop obot }
            obot otop >= if false unloop exit then
            strace divl InterceptVector { frac }
            f sec.floorheight @ b sec.floorheight @ <> if
              obot sightzstart -w frac fdiv bottomslope max to bottomslope then
            f sec.ceilingheight @ b sec.ceilingheight @ <> if
              otop sightzstart -w frac fdiv topslope min to topslope then
            topslope bottomslope <= if false unloop exit then
          then then then then
  loop true ;
: CrossBSPNode { num -- flag }
  num $8000 and if num -1 = if 0 else num $7fff and then ssec> CrossSubsector exit then
  num node> { bsp }
  strace dl.x @ strace dl.y @ bsp DivlineSide dup 2 = if drop 0 then { side }
  bsp nd.children side th @ recurse 0= if false exit then
  side t2x t2y bsp DivlineSide = if true exit then
  bsp nd.children side 1 xor th @ recurse ;
: CheckSight { t1 t2 -- flag }
  t1 mo.subsector @ ss.sector @ sec.idx @ numsectors * t2 mo.subsector @ ss.sector @ sec.idx @ + { pnum }
  pnum 3 rshift rejectlen < if
    rejectmatrix pnum 3 rshift + c@ 1 pnum 7 and lshift and if false exit then then
  1 +to validcount
  t1 mo.z @ t1 mo.height @ +w t1 mo.height @ 2 sra -w to sightzstart
  t2 mo.z @ t2 mo.height @ +w sightzstart -w to topslope
  t2 mo.z @ sightzstart -w to bottomslope
  t1 mo.x @ strace dl.x ! t1 mo.y @ strace dl.y !
  t2 mo.x @ t1 mo.x @ -w strace dl.dx ! t2 mo.y @ t1 mo.y @ -w strace dl.dy !
  t2 mo.x @ to t2x t2 mo.y @ to t2y
  numnodes 1- CrossBSPNode ;

\ ---- radius attack ----
0 value bombspot 0 value bombsource 0 value bombdamage
: PIT_RadiusAttack { th -- flag }
  th mo.flags @ MF_SHOOTABLE and 0= if true exit then
  th mo.type @ dup MT_CYBORG = swap MT_SPIDER = or if true exit then
  th mo.x @ bombspot mo.x @ -w abs32 th mo.y @ bombspot mo.y @ -w abs32 max
  th mo.radius @ -w 16 sra 0 max { dist }
  dist bombdamage >= if true exit then
  th bombspot CheckSight if th bombspot bombsource bombdamage dist - DamageMobj then true ;
: RadiusAttack { spot source damage -- }
  damage 16 lshift s32 { dist }
  spot mo.y @ dist +w bmaporgy @ -w 23 sra spot mo.y @ dist -w bmaporgy @ -w 23 sra
  spot mo.x @ dist +w bmaporgx @ -w 23 sra spot mo.x @ dist -w bmaporgx @ -w 23 sra { yh yl xh xl }
  spot to bombspot source to bombsource damage to bombdamage
  yh 1+ yl +do xh 1+ xl +do i j ['] PIT_RadiusAttack BlockThingsIterator drop loop loop ;

\ ---- sector height changes ----
: PIT_ChangeSector { th -- flag }
  th ThingHeightClip if true exit then
  th mo.health @ 0<= if
    th S_GIBS SetMobjState drop
    V12? 0= if MF_SOLID th mo.flags off! then
    0 th mo.height ! 0 th mo.radius ! true exit then
  th mo.flags @ MF_DROPPED and if th RemoveMobj true exit then
  th mo.flags @ MF_SHOOTABLE and 0= if true exit then
  true to nofit
  crushchange 0<> leveltime 3 and 0= and if
    th 0 0 10 DamageMobj
    th mo.x @ th mo.y @ th mo.z @ th mo.height @ 2 c/ +w MT_BLOOD SpawnMobj { m }
    P_SubRandom 12 lshift m mo.momx ! P_SubRandom 12 lshift m mo.momy ! then true ;
: ChangeSector { sec crunch -- nofit }
  false to nofit crunch to crushchange
  sec sec.blockbox { bb }
  bb 3 th @ 1+ bb 2 th @ +do bb @ 1+ bb 1 th @ +do
    j i ['] PIT_ChangeSector BlockThingsIterator drop loop loop nofit ;
