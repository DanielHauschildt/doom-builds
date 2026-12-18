\ map.fs -- position checks, moves, slides, traces, aiming, shooting, use, blasts, sector changes

\ ---------- results that later rules read ----------
variable tmthing variable tmflags variable tmx variable tmy
create tmbbox 4 cells allot   \ top bottom left right
: tmtop tmbbox ; : tmbottom tmbbox cell+ ; : tmleft tmbbox 2 cells + ; : tmright tmbbox 3 cells + ;
variable tmfloorz variable tmceilingz variable tmdropoffz
variable ceilingline variable floatok
variable numspechit
4096 constant MAXSPECHIT
create spechit MAXSPECHIT cells allot
variable crushchange variable nofit variable in-changesector
variable linetarget variable attackrange variable shootthing variable shootz variable la_damage variable aimslope
variable topslope variable bottomslope
variable bulletslope   \ player's gun aim (p_pspr), overwritten by intercept overflow
create dummymo MOBJ-SIZE allot  dummymo MOBJ-SIZE erase

: mo-box ( mo x y -- ) \ set tmbbox for mo at x y
  rot m.radius @ { r }
  dup r + w32 tmtop ! r - w32 tmbottom ! dup r + w32 tmright ! r - w32 tmleft ! ;

: mapblk-x ( x -- bx ) bmaporgx @ - w32 MAPBLOCKSHIFT sar ;
: mapblk-y ( y -- by ) bmaporgy @ - w32 MAPBLOCKSHIFT sar ;

\ iterate cells xl..xh (outer) yl..yh (inner) with things iterator; returns false if stopped
: blocks-things ( xl xh yl yh xt -- f )
  { xl xh yl yh xt }
  xh 1+ xl ?do yh 1+ yl ?do j i xt P_BlockThingsIterator 0= if unloop unloop false exit then loop loop true ;
: blocks-lines ( xl xh yl yh xt -- f )
  { xl xh yl yh xt }
  xh 1+ xl ?do yh 1+ yl ?do j i xt P_BlockLinesIterator 0= if unloop unloop false exit then loop loop true ;

\ ---------- box vs line ----------
: P_BoxOnLineSide ( line -- side|-1 )
  { ld }
  ld l.slopetype @ case
    ST_HORIZONTAL of tmtop @ ld l.v1 @ v.y @ > 1 and tmbottom @ ld l.v1 @ v.y @ > 1 and
       ld l.dx @ 0< if 1 xor swap 1 xor swap then endof
    ST_VERTICAL of tmright @ ld l.v1 @ v.x @ < 1 and tmleft @ ld l.v1 @ v.x @ < 1 and
       ld l.dy @ 0< if 1 xor swap 1 xor swap then endof
    ST_POSITIVE of tmleft @ tmtop @ ld P_PointOnLineSide tmright @ tmbottom @ ld P_PointOnLineSide endof
    ST_NEGATIVE of tmright @ tmtop @ ld P_PointOnLineSide tmleft @ tmbottom @ ld P_PointOnLineSide endof
  endcase
  over = if else drop -1 then ;

\ ---------- teleport placement ----------
: PIT_StompThing ( mo -- f )
  { thing }
  thing MF:shootable mflag? 0= if true exit then
  thing m.radius @ tmthing @ m.radius @ + { blockdist }
  thing m.x @ tmx @ - w32 abs32 blockdist >= thing m.y @ tmy @ - w32 abs32 blockdist >= or if true exit then
  thing tmthing @ = if true exit then
  tmthing @ m.player @ 0= gamemap @ 30 <> and if false exit then
  thing tmthing @ tmthing @ 10000 P_DamageMobj true ;

: set-tm-start ( thing x y -- )
  { thing x y }
  thing tmthing ! thing m.flags @ tmflags ! x tmx ! y tmy !
  thing x y mo-box
  x y R_PointInSubsector ss.sector @ { sec }
  0 ceilingline !
  sec sec.floorheight @ dup tmfloorz ! tmdropoffz !
  sec sec.ceilingheight @ tmceilingz !
  validcount 1+! 0 numspechit ! ;

: P_TeleportMove ( thing x y -- f )
  { thing x y }
  thing x y set-tm-start
  tmleft @ MAXRADIUS - mapblk-x tmright @ MAXRADIUS + mapblk-x
  tmbottom @ MAXRADIUS - mapblk-y tmtop @ MAXRADIUS + mapblk-y ['] PIT_StompThing blocks-things 0= if false exit then
  thing P_UnsetThingPosition
  tmfloorz @ thing m.floorz ! tmceilingz @ thing m.ceilingz ! x thing m.x ! y thing m.y !
  thing P_SetThingPosition true ;

\ ---------- position check ----------
: add-spechit ( line -- )
  { ld }
  numspechit @ MAXSPECHIT >= if exit then
  ld numspechit @ cells spechit + !
  numspechit @ 8 >= if
    $01C09C98 ld l.index @ 62 * + w32 { v }
    numspechit @ case
      8 of v tmtop ! endof
      9 of v tmbottom ! endof
      10 of v tmleft ! endof
      11 of v tmright ! endof
      12 of in-changesector @ if true crushchange ! then endof
      13 of in-changesector @ if false nofit ! then endof
    endcase
  then
  numspechit 1+! ;

: PIT_CheckLine ( line -- f )
  { ld }
  tmright @ ld l.bbleft @ <= tmleft @ ld l.bbright @ >= or
  tmtop @ ld l.bbbottom @ <= or tmbottom @ ld l.bbtop @ >= or if true exit then
  ld P_BoxOnLineSide -1 <> if true exit then
  ld l.backsector @ 0= if false exit then
  tmthing @ MF:missile mflag? 0= if
    ld l.flags @ ML_BLOCKING and if false exit then
    tmthing @ m.player @ 0= ld l.flags @ ML_BLOCKMONSTERS and 0<> and if false exit then
  then
  ld P_LineOpening
  opentop @ tmceilingz @ < if opentop @ tmceilingz ! ld ceilingline ! then
  openbottom @ tmfloorz @ > if openbottom @ tmfloorz ! then
  lowfloor @ tmdropoffz @ < if lowfloor @ tmdropoffz ! then
  ld l.special @ if ld add-spechit then
  true ;

: PIT_CheckThing ( mo -- f )
  { thing }
  thing m.flags @ MF:solid MF:pickup or MF:shootable or and 0= if true exit then
  thing m.radius @ tmthing @ m.radius @ + { blockdist }
  thing m.x @ tmx @ - w32 abs32 blockdist >= thing m.y @ tmy @ - w32 abs32 blockdist >= or if true exit then
  thing tmthing @ = if true exit then
  tmthing @ MF:charging mflag? if
    P_Random 8 mod 1+ tmthing @ m.info mi.damage @ * { damage }
    thing tmthing @ tmthing @ damage P_DamageMobj
    tmthing @ MF:charging mflag-
    0 tmthing @ m.momx ! 0 tmthing @ m.momy ! 0 tmthing @ m.momz !
    tmthing @ dup m.info mi.spawnstate @ P_SetMobjState drop
    false exit then
  tmthing @ MF:missile mflag? if
    tmthing @ m.z @ thing m.z @ thing m.height @ + w32 > if true exit then
    tmthing @ m.z @ tmthing @ m.height @ + w32 thing m.z @ < if true exit then
    tmthing @ m.target @ ?dup if { tgt }
      tgt m.type @ thing m.type @ =
      tgt m.type @ MT:hell-knight = thing m.type @ MT:baron = and or
      tgt m.type @ MT:baron = thing m.type @ MT:hell-knight = and or if
        thing tgt = if true exit then
        thing m.type @ MT:player <> if false exit then
      then
    then
    thing MF:shootable mflag? 0= if thing MF:solid mflag? 0= exit then
    P_Random 8 mod 1+ tmthing @ m.info mi.damage @ * { damage }
    thing tmthing @ tmthing @ m.target @ damage P_DamageMobj
    false exit then
  thing MF:pickup mflag? if
    thing MF:solid mflag? { solid }
    tmflags @ MF:picks-up-items and if thing tmthing @ P_TouchSpecialThing then
    solid 0= exit then
  thing MF:solid mflag? 0= ;

: P_CheckPosition ( thing x y -- f )
  { thing x y }
  thing x y set-tm-start
  tmflags @ MF:no-clipping and if true exit then
  tmleft @ MAXRADIUS - mapblk-x tmright @ MAXRADIUS + mapblk-x
  tmbottom @ MAXRADIUS - mapblk-y tmtop @ MAXRADIUS + mapblk-y ['] PIT_CheckThing blocks-things 0= if false exit then
  tmleft @ mapblk-x tmright @ mapblk-x tmbottom @ mapblk-y tmtop @ mapblk-y
  ['] PIT_CheckLine blocks-lines ;

: P_TryMove ( thing x y -- f )
  { thing x y }
  false floatok !
  thing x y P_CheckPosition 0= if false exit then
  thing MF:no-clipping mflag? 0= if
    tmceilingz @ tmfloorz @ - w32 thing m.height @ < if false exit then
    true floatok !
    thing MF:teleporting mflag? 0= if
      tmceilingz @ thing m.z @ - w32 thing m.height @ < if false exit then
      tmfloorz @ thing m.z @ - w32 24 units > if false exit then
    then
    thing m.flags @ MF:crosses-ledges MF:floats or and 0= if
      tmfloorz @ tmdropoffz @ - w32 24 units > if false exit then then
  then
  thing P_UnsetThingPosition
  thing m.x @ thing m.y @ { oldx oldy }
  tmfloorz @ thing m.floorz ! tmceilingz @ thing m.ceilingz ! x thing m.x ! y thing m.y !
  thing P_SetThingPosition
  thing m.flags @ MF:teleporting MF:no-clipping or and 0= if
    begin numspechit @ 0> while
      numspechit 1-!
      numspechit @ cells spechit + @ { ld }
      thing m.x @ thing m.y @ ld P_PointOnLineSide
      oldx oldy ld P_PointOnLineSide { oldside }
      oldside <> if ld l.special @ if ld l.index @ oldside thing P_CrossSpecialLine then then
    repeat
    -1 numspechit !
  then true ;

: P_ThingHeightClip ( thing -- f )
  { thing }
  thing m.z @ thing m.floorz @ = { onfloor }
  thing thing m.x @ thing m.y @ P_CheckPosition drop
  tmfloorz @ thing m.floorz ! tmceilingz @ thing m.ceilingz !
  onfloor if thing m.floorz @ thing m.z !
  else thing m.z @ thing m.height @ + w32 thing m.ceilingz @ > if
      thing m.ceilingz @ thing m.height @ - w32 thing m.z ! then then
  thing m.ceilingz @ thing m.floorz @ - w32 thing m.height @ >= ;

\ ---------- traces ----------
create trace 4 cells allot   \ x y dx dy
variable intercepts variable intercept-max variable intercept-n
1024 intercept-max !  intercept-max @ 3 * cells allocate throw intercepts !
: icpt ( n -- addr ) 3 * cells intercepts @ + ;   \ frac isaline ptr

: intercept-overflow ( frac kind -- )
  { frac kind }
  intercept-n @ case
    131 of kind openbottom ! endof
    143 of kind bulletslope ! endof
    145 of frac w16 0 pstart# 2 cells + ! frac 16 sar w16 0 pstart# 3 cells + ! kind 0 pstart# 4 cells + !
           0 1 pstart# ! endof
    146 of frac w16 1 pstart# 3 cells + ! frac 16 sar w16 1 pstart# 4 cells + !
           kind 2 pstart# ! 0 2 pstart# cell+ ! endof
    147 of frac w16 2 pstart# 4 cells + !
           frac 16 sar w16 3 pstart# ! kind 3 pstart# cell+ ! 0 3 pstart# 2 cells + ! endof
    148 of kind bmapwidth ! endof
    149 of frac bmaporgx ! kind bmaporgy ! endof
    150 of frac bmapheight ! endof
  endcase ;

: add-intercept ( frac isaline ptr -- )
  intercept-n @ intercept-max @ >= if
    intercept-max @ 2* intercept-max ! intercepts @ intercept-max @ 3 * cells resize throw intercepts ! then
  intercept-n @ icpt >r r@ 2 cells + ! r@ cell+ ! r> ! intercept-n 1+!
  intercept-n @ 130 > if intercept-n @ 1- icpt dup @ swap cell+ @ 1 and intercept-overflow then ;

create dl 4 cells allot
: PIT_AddLineIntercepts ( line -- f )
  { ld }
  trace 2 cells + @ 16 units > trace 3 cells + @ 16 units > or
  trace 2 cells + @ -16 units < or trace 3 cells + @ -16 units < or if
    ld l.v1 @ v.x @ ld l.v1 @ v.y @ trace P_PointOnDivlineSide
    ld l.v2 @ v.x @ ld l.v2 @ v.y @ trace P_PointOnDivlineSide
  else
    trace @ trace cell+ @ ld P_PointOnLineSide
    trace @ trace 2 cells + @ + w32 trace cell+ @ trace 3 cells + @ + w32 ld P_PointOnLineSide
  then
  = if true exit then
  ld dl P_MakeDivline
  trace dl P_InterceptVector { frac }
  frac 0< if true exit then
  frac 1 ld add-intercept true ;

: PIT_AddThingIntercepts ( mo -- f )
  { thing }
  trace 2 cells + @ trace 3 cells + @ xor 0> { tracepositive }
  thing m.x @ thing m.y @ thing m.radius @ { x y r }
  tracepositive if x r - w32 y r + w32 x r + w32 y r - w32
  else x r - w32 y r - w32 x r + w32 y r + w32 then { x1 y1 x2 y2 }
  x1 y1 trace P_PointOnDivlineSide x2 y2 trace P_PointOnDivlineSide = if true exit then
  x1 dl ! y1 dl cell+ ! x2 x1 - w32 dl 2 cells + ! y2 y1 - w32 dl 3 cells + !
  trace dl P_InterceptVector { frac }
  frac 0< if true exit then
  frac 0 thing add-intercept true ;

: P_TraverseIntercepts ( xt maxfrac -- f )
  { xt maxfrac }
  intercept-n @ 0 ?do
    MAXINT 0 { dist in }
    intercept-n @ 0 ?do i icpt @ dist < if i icpt @ to dist i icpt to in then loop
    dist maxfrac > if unloop true exit then
    depth >r in xt execute depth 1- r> <> if cr ." traverse stack bad " xt >name .name .s abort then 0= if unloop false exit then
    MAXINT in !
  loop true ;

1 constant PT_ADDLINES 2 constant PT_ADDTHINGS
: P_PathTraverse ( x1 y1 x2 y2 flags xt -- f )
  { x1 y1 x2 y2 flags xt }
  validcount 1+!
  0 intercept-n !
  x1 bmaporgx @ - w32 128 units 1- and 0= if x1 FRACUNIT + w32 to x1 then
  y1 bmaporgy @ - w32 128 units 1- and 0= if y1 FRACUNIT + w32 to y1 then
  x1 trace ! y1 trace cell+ ! x2 x1 - w32 trace 2 cells + ! y2 y1 - w32 trace 3 cells + !
  x1 bmaporgx @ - w32 to x1  y1 bmaporgy @ - w32 to y1
  x1 MAPBLOCKSHIFT sar y1 MAPBLOCKSHIFT sar { xt1 yt1 }
  x2 bmaporgx @ - w32 to x2  y2 bmaporgy @ - w32 to y2
  x2 MAPBLOCKSHIFT sar y2 MAPBLOCKSHIFT sar { xt2 yt2 }
  0 0 0 0 0 0 { mapxstep mapystep partial xstep ystep xintercept }
  xt2 xt1 > if 1 to mapxstep FRACUNIT x1 7 sar FRACUNIT 1- and - to partial y2 y1 - w32 x2 x1 - w32 abs32 fixdiv to ystep
  else xt2 xt1 < if -1 to mapxstep x1 7 sar FRACUNIT 1- and to partial y2 y1 - w32 x2 x1 - w32 abs32 fixdiv to ystep
  else 0 to mapxstep FRACUNIT to partial 256 units to ystep then then
  y1 7 sar partial ystep fixmul + w32 { yintercept }
  yt2 yt1 > if 1 to mapystep FRACUNIT y1 7 sar FRACUNIT 1- and - to partial x2 x1 - w32 y2 y1 - w32 abs32 fixdiv to xstep
  else yt2 yt1 < if -1 to mapystep y1 7 sar FRACUNIT 1- and to partial x2 x1 - w32 y2 y1 - w32 abs32 fixdiv to xstep
  else 0 to mapystep FRACUNIT to partial 256 units to xstep then then
  x1 7 sar partial xstep fixmul + w32 to xintercept
  xt1 yt1 { mapx mapy }
  64 0 do
    flags PT_ADDLINES and if mapx mapy ['] PIT_AddLineIntercepts P_BlockLinesIterator 0= if unloop false exit then then
    flags PT_ADDTHINGS and if mapx mapy ['] PIT_AddThingIntercepts P_BlockThingsIterator 0= if unloop false exit then then
    mapx xt2 = mapy yt2 = and if leave then
    yintercept 16 sar mapy = if yintercept ystep + w32 to yintercept mapx mapxstep + to mapx
    else xintercept 16 sar mapx = if xintercept xstep + w32 to xintercept mapy mapystep + to mapy then then
  loop
  xt FRACUNIT P_TraverseIntercepts ;

\ ---------- sliding ----------
variable slidemo variable bestslidefrac variable secondslidefrac variable bestslideline variable secondslideline
variable tmxmove variable tmymove
: P_HitSlideLine ( line -- )
  { ld }
  ld l.slopetype @ ST_HORIZONTAL = if 0 tmymove ! exit then
  ld l.slopetype @ ST_VERTICAL = if 0 tmxmove ! exit then
  slidemo @ m.x @ slidemo @ m.y @ ld P_PointOnLineSide { side }
  0 0 ld l.dx @ ld l.dy @ R_PointToAngle2 { lineangle }
  side 1 = if lineangle ANG180 a+ to lineangle then
  0 0 tmxmove @ tmymove @ R_PointToAngle2 { moveangle }
  moveangle lineangle a- { deltaangle }
  deltaangle ANG180 > if deltaangle ANG180 a+ to deltaangle then
  tmxmove @ tmymove @ P_AproxDistance deltaangle >fine fcos fixmul { newlen }
  newlen lineangle >fine fcos fixmul tmxmove !
  newlen lineangle >fine fsin fixmul tmymove ! ;

: slide-blocking ( in -- f )
  dup @ bestslidefrac @ < if
    bestslidefrac @ secondslidefrac ! bestslideline @ secondslideline !
    dup @ bestslidefrac ! dup 2 cells + @ bestslideline ! then drop false ;
: PTR_SlideTraverse ( in -- f )
  { in }
  in cell+ @ 0= if s" PTR_SlideTraverse: not a line?" fatal then
  in 2 cells + @ { li }
  li l.flags @ ML_TWOSIDED and 0= if
    slidemo @ m.x @ slidemo @ m.y @ li P_PointOnLineSide if true exit then
    in slide-blocking exit then
  li P_LineOpening
  openrange @ slidemo @ m.height @ < if in slide-blocking exit then
  opentop @ slidemo @ m.z @ - w32 slidemo @ m.height @ < if in slide-blocking exit then
  openbottom @ slidemo @ m.z @ - w32 24 units > if in slide-blocking exit then
  true ;

: stairstep ( mo -- )
  { mo } mo mo m.x @ mo m.y @ mo m.momy @ + w32 P_TryMove 0= if
    mo mo m.x @ mo m.momx @ + w32 mo m.y @ P_TryMove drop then ;
: P_SlideMove ( mo -- )
  { mo }
  mo slidemo !
  0 { hitcount }
  begin
    hitcount 1+ to hitcount
    hitcount 3 = if mo stairstep exit then
    mo m.x @ mo m.y @ mo m.radius @ { x y r }
    mo m.momx @ 0> if x r + w32 x r - w32 else x r - w32 x r + w32 then { leadx trailx }
    mo m.momy @ 0> if y r + w32 y r - w32 else y r - w32 y r + w32 then { leady traily }
    FRACUNIT 1+ bestslidefrac !
    leadx leady leadx mo m.momx @ + w32 leady mo m.momy @ + w32 PT_ADDLINES ['] PTR_SlideTraverse P_PathTraverse drop
    trailx leady trailx mo m.momx @ + w32 leady mo m.momy @ + w32 PT_ADDLINES ['] PTR_SlideTraverse P_PathTraverse drop
    leadx traily leadx mo m.momx @ + w32 traily mo m.momy @ + w32 PT_ADDLINES ['] PTR_SlideTraverse P_PathTraverse drop
    bestslidefrac @ FRACUNIT 1+ = if mo stairstep exit then
    bestslidefrac @ $800 - bestslidefrac !
    bestslidefrac @ 0> if
      mo m.momx @ bestslidefrac @ fixmul mo m.momy @ bestslidefrac @ fixmul { newx newy }
      mo mo m.x @ newx + w32 mo m.y @ newy + w32 P_TryMove 0= if mo stairstep exit then
    then
    FRACUNIT bestslidefrac @ $800 + - w32 bestslidefrac !
    bestslidefrac @ FRACUNIT > if FRACUNIT bestslidefrac ! then
    bestslidefrac @ 0<= if exit then
    mo m.momx @ bestslidefrac @ fixmul tmxmove !
    mo m.momy @ bestslidefrac @ fixmul tmymove !
    bestslideline @ P_HitSlideLine
    tmxmove @ mo m.momx ! tmymove @ mo m.momy !
    mo mo m.x @ tmxmove @ + w32 mo m.y @ tmymove @ + w32 P_TryMove
  until ;

\ ---------- puffs and blood ----------
64 units constant MELEERANGE
: P_SpawnPuff ( x y z -- )
  P_SubRandom 10 lshift + w32 MT:bullet-puff P_SpawnMobj { th }
  FRACUNIT th m.momz !
  th m.tics @ P_Random 3 and - dup 1 < if drop 1 then th m.tics !
  attackrange @ MELEERANGE = if th S:bullet-puff-3 P_SetMobjState drop then ;
: P_SpawnBlood ( x y z damage -- )
  { damage }
  P_SubRandom 10 lshift + w32 MT:blood P_SpawnMobj { th }
  2 units th m.momz !
  th m.tics @ P_Random 3 and - dup 1 < if drop 1 then th m.tics !
  damage 12 <= damage 9 >= and if th S:blood-2 P_SetMobjState drop
  else damage 9 < if th S:blood-3 P_SetMobjState drop then then ;

\ ---------- aiming and shooting ----------
variable skyflat-for-shots
: line-backsec-diff ( li -- floordiff ceildiff )
  dup l.backsector @ 0= if drop true true exit then
  dup l.frontsector @ sec.floorheight @ over l.backsector @ sec.floorheight @ <>
  swap dup l.frontsector @ sec.ceilingheight @ swap l.backsector @ sec.ceilingheight @ <> ;

: PTR_AimTraverse ( in -- f )
  { in }
  in cell+ @ if
    in 2 cells + @ { li }
    li l.flags @ ML_TWOSIDED and 0= if false exit then
    li P_LineOpening
    openbottom @ opentop @ >= if false exit then
    attackrange @ in @ fixmul { dist }
    li line-backsec-diff { fd cd }
    fd if openbottom @ shootz @ - w32 dist fixdiv dup bottomslope @ > if bottomslope ! else drop then then
    cd if opentop @ shootz @ - w32 dist fixdiv dup topslope @ < if topslope ! else drop then then
    topslope @ bottomslope @ <= if false exit then
    true exit then
  in 2 cells + @ { th }
  th shootthing @ = if true exit then
  th MF:shootable mflag? 0= if true exit then
  attackrange @ in @ fixmul { dist }
  th m.z @ th m.height @ + w32 shootz @ - w32 dist fixdiv { thingtopslope }
  thingtopslope bottomslope @ < if true exit then
  th m.z @ shootz @ - w32 dist fixdiv { thingbottomslope }
  thingbottomslope topslope @ > if true exit then
  thingtopslope topslope @ > if topslope @ to thingtopslope then
  thingbottomslope bottomslope @ < if bottomslope @ to thingbottomslope then
  thingtopslope thingbottomslope + 2 s/ aimslope !
  th linetarget !
  false ;

: trace-point ( frac -- x y ) dup trace 2 cells + @ swap fixmul trace @ + w32 swap trace 3 cells + @ swap fixmul trace cell+ @ + w32 ;

: PTR_ShootTraverse ( in -- f )
  { in }
  in cell+ @ if
    in 2 cells + @ { li }
    li l.special @ if shootthing @ li P_ShootSpecialLine then
    li l.flags @ ML_TWOSIDED and if
      li P_LineOpening
      attackrange @ in @ fixmul { dist }
      li line-backsec-diff { fd cd }
      false
      fd if openbottom @ shootz @ - w32 dist fixdiv aimslope @ > or then
      dup 0= cd and if opentop @ shootz @ - w32 dist fixdiv aimslope @ < or then
      0= if true exit then
    then
    \ hit line
    in @ 4 units attackrange @ fixdiv - w32 { frac }
    frac trace-point { x y }
    shootz @ aimslope @ frac attackrange @ fixmul fixmul + w32 { z }
    li l.frontsector @ sec.ceilingpic @ skyflatnum @ = if
      z li l.frontsector @ sec.ceilingheight @ > if false exit then
      li l.backsector @ ?dup if sec.ceilingpic @ skyflatnum @ = if false exit then then
    then
    x y z P_SpawnPuff false exit then
  in 2 cells + @ { th }
  th shootthing @ = if true exit then
  th MF:shootable mflag? 0= if true exit then
  attackrange @ in @ fixmul { dist }
  th m.z @ th m.height @ + w32 shootz @ - w32 dist fixdiv aimslope @ < if true exit then
  th m.z @ shootz @ - w32 dist fixdiv aimslope @ > if true exit then
  in @ 10 units attackrange @ fixdiv - w32 { frac }
  frac trace-point { x y }
  shootz @ aimslope @ frac attackrange @ fixmul fixmul + w32 { z }
  th MF:no-blood mflag? if x y z P_SpawnPuff else x y z la_damage @ P_SpawnBlood then
  la_damage @ if th shootthing @ shootthing @ la_damage @ P_DamageMobj then
  false ;

: trace-end ( t1 angle distance -- x2 y2 )
  { t1 angle distance }
  distance 16 sar angle >fine fcos * w32 t1 m.x @ + w32
  distance 16 sar angle >fine fsin * w32 t1 m.y @ + w32 ;
: P_AimLineAttack ( t1 angle distance -- slope )
  { t1 angle distance }
  t1 0= if dummymo to t1 then
  t1 shootthing !
  t1 angle distance trace-end { x2 y2 }
  t1 m.z @ t1 m.height @ 2/ + 8 units + w32 shootz !
  40960 topslope ! -40960 bottomslope !
  distance attackrange ! 0 linetarget !
  t1 m.x @ t1 m.y @ x2 y2 PT_ADDLINES PT_ADDTHINGS or ['] PTR_AimTraverse P_PathTraverse drop
  linetarget @ if aimslope @ else 0 then ;
: P_LineAttack ( t1 angle distance slope damage -- )
  { t1 angle distance slope damage }
  t1 shootthing ! damage la_damage !
  t1 angle distance trace-end { x2 y2 }
  t1 m.z @ t1 m.height @ 2/ + 8 units + w32 shootz !
  distance attackrange ! slope aimslope !
  t1 m.x @ t1 m.y @ x2 y2 PT_ADDLINES PT_ADDTHINGS or ['] PTR_ShootTraverse P_PathTraverse drop ;

\ ---------- use ----------
variable usething
: PTR_UseTraverse ( in -- f )
  2 cells + @ { li }
  li l.special @ 0= if
    li P_LineOpening
    openrange @ 0<= if usething @ sfx_noway S_StartSound false exit then
    true exit then
  usething @ m.x @ usething @ m.y @ li P_PointOnLineSide 1 = 1 and { side }
  usething @ li side P_UseSpecialLine drop false ;
: P_UseLines ( player -- )
  p.mo @ { mo }
  mo usething !
  mo mo m.angle @ 64 units trace-end { x2 y2 }
  mo m.x @ mo m.y @ x2 y2 PT_ADDLINES ['] PTR_UseTraverse P_PathTraverse drop ;

\ ---------- blasts ----------
variable bombsource variable bombspot variable bombdamage
: PIT_RadiusAttack ( mo -- f )
  { thing }
  thing MF:shootable mflag? 0= if true exit then
  thing m.type @ MT:cyberdemon = thing m.type @ MT:spider-mastermind = or if true exit then
  thing m.x @ bombspot @ m.x @ - w32 abs32 thing m.y @ bombspot @ m.y @ - w32 abs32 max
  thing m.radius @ - w32 16 sar 0 max { dist }
  dist bombdamage @ >= if true exit then
  thing bombspot @ P_CheckSight if thing bombspot @ bombsource @ bombdamage @ dist - P_DamageMobj then
  true ;
: P_RadiusAttack ( spot source damage -- )
  { spot source damage }
  damage 16 lshift w32 { dist }
  spot m.y @ dist + w32 mapblk-y spot m.y @ dist - w32 mapblk-y { yh yl }
  spot m.x @ dist + w32 mapblk-x spot m.x @ dist - w32 mapblk-x { xh xl }
  spot bombspot ! source bombsource ! damage bombdamage !
  yh 1+ yl ?do xh 1+ xl ?do i j ['] PIT_RadiusAttack P_BlockThingsIterator drop loop loop ;

\ ---------- sector height changes ----------
: PIT_ChangeSector ( mo -- f )
  { thing }
  thing P_ThingHeightClip if true exit then
  thing m.health @ 0<= if
    thing S:crushed-remains P_SetMobjState drop
    thing MF:solid mflag- 0 thing m.height ! 0 thing m.radius ! true exit then
  thing MF:dropped mflag? if thing P_RemoveMobj true exit then
  thing MF:shootable mflag? 0= if true exit then
  true nofit !
  crushchange @ leveltime @ 3 and 0= and if
    thing 0 0 10 P_DamageMobj
    thing m.x @ thing m.y @ thing m.z @ thing m.height @ 2 s/ + w32 MT:blood P_SpawnMobj { mo }
    P_SubRandom 12 lshift w32 mo m.momx !
    P_SubRandom 12 lshift w32 mo m.momy !
  then true ;
: (P_ChangeSector) ( sector crunch -- f )
  { sector crunch }
  false nofit ! crunch crushchange ! true in-changesector !
  sector sec.blockbox3 @ 1+ sector sec.blockbox2 @ ?do
    sector sec.blockbox0 @ 1+ sector sec.blockbox1 @ ?do
      j i ['] PIT_ChangeSector P_BlockThingsIterator drop
    loop loop
  false in-changesector !
  nofit @ ;
' (P_ChangeSector) is P_ChangeSector
