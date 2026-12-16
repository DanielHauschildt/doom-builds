\ pmaputl.fs - geometry helpers, block iterators, path traversal (chapter 05)
0 value opentop 0 value openbottom 0 value openrange 0 value lowfloor
variable bslope

: PointOnLineSide { x y li -- side }
  li li.dx @ 0= if x li li.v1x @ <= if li li.dy @ 0> else li li.dy @ 0< then negate exit then
  li li.dy @ 0= if y li li.v1y @ <= if li li.dx @ 0< else li li.dx @ 0> then negate exit then
  li li.dy @ 16 sra x li li.v1x @ -w fmul
  y li li.v1y @ -w li li.dx @ 16 sra fmul
  > 1+ ;                       \ right < left -> 0

: BoxOnLineSide { box li -- side }
  li li.slopetype @ case
    ST_HORIZONTAL of box @ li li.v1y @ > 1 and box 1 th @ li li.v1y @ > 1 and
      li li.dx @ 0< if 1 xor swap 1 xor swap then endof
    ST_VERTICAL of box 3 th @ li li.v1x @ < 1 and box 2 th @ li li.v1x @ < 1 and
      li li.dy @ 0< if 1 xor swap 1 xor swap then endof
    ST_POSITIVE of box 2 th @ box @ li PointOnLineSide box 3 th @ box 1 th @ li PointOnLineSide endof
    drop box 3 th @ box @ li PointOnLineSide box 2 th @ box 1 th @ li PointOnLineSide 0
  endcase
  over = if else drop -1 then ;

\ divlines: x y dx dy (also the first four cells of a node)
0 fld dl.x fld dl.y fld dl.dx fld dl.dy constant dl-size
create trace dl-size allot
: PointOnDivlineSide { x y dl -- side }
  dl dl.dx @ { ldx } dl dl.dy @ { ldy }
  ldx 0= if x dl dl.x @ <= if ldy 0> else ldy 0< then negate exit then
  ldy 0= if y dl dl.y @ <= if ldx 0< else ldx 0> then negate exit then
  x dl dl.x @ -w y dl dl.y @ -w { dx dy }
  ldy ldx xor dx xor dy xor 0< if ldy dx xor 0< negate exit then
  ldy 8 sra dx 8 sra fmul  dy 8 sra ldx 8 sra fmul  > 1+ ;
: PointOnSide { x y dl -- side } \ R_PointOnSide for nodes
  dl dl.dx @ { ldx } dl dl.dy @ { ldy }
  ldx 0= if x dl dl.x @ <= if ldy 0> else ldy 0< then negate exit then
  ldy 0= if y dl dl.y @ <= if ldx 0< else ldx 0> then negate exit then
  x dl dl.x @ -w y dl dl.y @ -w { dx dy }
  ldy ldx xor dx xor dy xor 0< if ldy dx xor 0< negate exit then
  ldy 16 sra dx fmul  dy ldx 16 sra fmul  > 1+ ;
: InterceptVector { v2 v1 -- frac }
  v1 dl.dy @ 8 sra v2 dl.dx @ fmul v1 dl.dx @ 8 sra v2 dl.dy @ fmul -w { den }
  den 0= if 0 exit then
  v1 dl.x @ v2 dl.x @ -w 8 sra v1 dl.dy @ fmul
  v2 dl.y @ v1 dl.y @ -w 8 sra v1 dl.dx @ fmul +w den fdiv ;
: LineOpening { li -- }
  li li.sidenum1 @ -1 = if 0 to openrange exit then
  li li.frontsector @ li li.backsector @ { f b }
  f sec.ceilingheight @ b sec.ceilingheight @ min to opentop
  f sec.floorheight @ b sec.floorheight @ 2dup > if swap then to openbottom to lowfloor
  opentop openbottom -w to openrange ;
: PointInSubsector { x y -- ss }
  numnodes 0= if subsectors exit then
  numnodes 1- begin dup $8000 and 0= while
    node> x y 2 pick PointOnSide cells + nd.children @ repeat
  $7fff and ssec> ;

\ ---- thing links ----
: blockcell ( x y -- addr | 0 )
  bmaporgy @ -w 23 sra swap bmaporgx @ -w 23 sra { by bx }
  bx 0< by 0< or bx bmapwidth @ >= or by bmapheight @ >= or if 0 exit then
  by bmapwidth @ * bx + cells blocklinks + ;
: UnsetThingPosition { m -- }
  m mo.flags @ MF_NOSECTOR and 0= if
    m mo.snext @ if m mo.sprev @ m mo.snext @ mo.sprev ! then
    m mo.sprev @ if m mo.snext @ m mo.sprev @ mo.snext !
    else m mo.snext @ m mo.subsector @ ss.sector @ sec.thinglist ! then then
  m mo.flags @ MF_NOBLOCKMAP and 0= if
    m mo.bnext @ if m mo.bprev @ m mo.bnext @ mo.bprev ! then
    m mo.bprev @ if m mo.bnext @ m mo.bprev @ mo.bnext !
    else m mo.x @ m mo.y @ blockcell ?dup if m mo.bnext @ swap ! then then then ;
: SetThingPosition { m -- }
  m mo.x @ m mo.y @ PointInSubsector { ss }  ss m mo.subsector !
  m mo.flags @ MF_NOSECTOR and 0= if
    ss ss.sector @ sec.thinglist { head }
    0 m mo.sprev ! head @ m mo.snext !
    head @ if m head @ mo.sprev ! then m head ! then
  m mo.flags @ MF_NOBLOCKMAP and 0= if
    m mo.x @ m mo.y @ blockcell dup if { link }
      0 m mo.bprev ! link @ m mo.bnext ! link @ if m link @ mo.bprev ! then m link !
    else drop 0 m mo.bnext ! 0 m mo.bprev ! then then ;

: off-map? { bx by -- f } bx 0< by 0< or bx bmapwidth @ >= or by bmapheight @ >= or ;
: BlockLinesIterator { bx by xt -- flag }
  bx by off-map? if true exit then
  blockmaplump dup by bmapwidth @ * bx + 4 + 2* + sw@ 2* +
  begin dup sw@ dup -1 <> while line> ( list ld )
    dup li.validcount @ validcount = if drop else
      validcount over li.validcount !
      xt execute 0= if drop false exit then then
    2 + repeat 2drop true ;
: BlockThingsIterator { bx by xt -- flag }
  bx by off-map? if true exit then
  by bmapwidth @ * bx + cells blocklinks + @
  begin dup while dup xt execute 0= if drop false exit then mo.bnext @ repeat drop true ;

\ ---- intercepts ----
0 fld in.frac fld in.isaline fld in.d constant in-size
8192 constant max-intercepts
create intercepts max-intercepts in-size * allot
0 value numintercepts 0 value earlyout
: ps! { v off -- } \ write an int16 of the playerstarts array, off in shorts
  v 16 lshift s32 16 sra playerstarts off 5 / mt-size * + off 5 mod th ! ;
: overrun-write { loc v -- } \ InterceptsOverrun memory map (quirk 7)
  loc case
    12 of v to lowfloor endof
    16 of v to openbottom endof
    20 of v to opentop endof
    24 of v to openrange endof
    160 of v bslope ! endof
    220 of v bmapwidth ! endof
    228 of v bmaporgx ! endof
    232 of v bmaporgy ! endof
    240 of v bmapheight ! endof
    loc 176 >= loc 216 < and if loc 176 - 2/ { o } v o ps! v 16 sra o 1+ ps! then
  endcase ;
: add-intercept { frac isline d -- }
  numintercepts max-intercepts >= if s" too many intercepts" fatal then
  intercepts numintercepts in-size * + { in }
  frac in in.frac ! isline in in.isaline ! d in in.d !
  numintercepts 128 > if numintercepts 129 - 12 * { loc }
    loc frac overrun-write loc 4 + isline 1 and overrun-write loc 8 + 0 overrun-write then
  1 +to numintercepts ;
create idl dl-size allot
: PIT_AddLineIntercepts { ld -- flag }
  trace dl.dx @ abs 16 FRACUNIT * > trace dl.dy @ abs 16 FRACUNIT * > or if
    ld li.v1x @ ld li.v1y @ trace PointOnDivlineSide ld li.v2x @ ld li.v2y @ trace PointOnDivlineSide
  else
    trace dl.x @ trace dl.y @ ld PointOnLineSide
    trace dl.x @ trace dl.dx @ +w trace dl.y @ trace dl.dy @ +w ld PointOnLineSide
  then = if true exit then
  ld li.v1x @ idl dl.x ! ld li.v1y @ idl dl.y ! ld li.dx @ idl dl.dx ! ld li.dy @ idl dl.dy !
  trace idl InterceptVector { frac }
  frac 0< if true exit then
  earlyout frac FRACUNIT < and ld li.backsector @ 0= and if false exit then
  frac true ld add-intercept true ;
: PIT_AddThingIntercepts { th -- flag }
  th mo.radius @ { r }  th mo.x @ r -w th mo.x @ r +w { x1 x2 }
  trace dl.dx @ trace dl.dy @ xor 0> if th mo.y @ r +w th mo.y @ r -w else th mo.y @ r -w th mo.y @ r +w then { y1 y2 }
  x1 y1 trace PointOnDivlineSide x2 y2 trace PointOnDivlineSide = if true exit then
  x1 idl dl.x ! y1 idl dl.y ! x2 x1 -w idl dl.dx ! y2 y1 -w idl dl.dy !
  trace idl InterceptVector { frac }
  frac 0< if true exit then
  frac false th add-intercept true ;
: TraverseIntercepts { func maxfrac -- flag }
  numintercepts { count } 0 { in }
  count 0 ?do
    MAXINT intercepts numintercepts in-size * bounds ?do
      i in.frac @ 2dup > if nip i to in else drop then in-size +loop
    maxfrac > if true unloop exit then
    in func execute 0= if false unloop exit then
    MAXINT in in.frac !
  loop true ;
1 constant PT_ADDLINES 2 constant PT_ADDTHINGS 4 constant PT_EARLYOUT
: PathTraverse { x1 y1 x2 y2 flags trav -- flag }
  flags PT_EARLYOUT and to earlyout
  1 +to validcount  0 to numintercepts
  x1 bmaporgx @ -w $7fffff and 0= if x1 FRACUNIT +w to x1 then
  y1 bmaporgy @ -w $7fffff and 0= if y1 FRACUNIT +w to y1 then
  x1 trace dl.x ! y1 trace dl.y ! x2 x1 -w trace dl.dx ! y2 y1 -w trace dl.dy !
  x1 bmaporgx @ -w to x1 y1 bmaporgy @ -w to y1 x1 23 sra y1 23 sra { xt1 yt1 }
  x2 bmaporgx @ -w to x2 y2 bmaporgy @ -w to y2 x2 23 sra y2 23 sra { xt2 yt2 }
  xt2 xt1 > if 1 FRACUNIT x1 7 sra $ffff and - y2 y1 -w x2 x1 -w abs32 fdiv
  else xt2 xt1 < if -1 x1 7 sra $ffff and y2 y1 -w x2 x1 -w abs32 fdiv
  else 0 FRACUNIT 256 FRACUNIT * then then { mapxstep partial ystep }
  y1 7 sra partial ystep fmul +w { yintercept }
  yt2 yt1 > if 1 FRACUNIT y1 7 sra $ffff and - x2 x1 -w y2 y1 -w abs32 fdiv
  else yt2 yt1 < if -1 y1 7 sra $ffff and x2 x1 -w y2 y1 -w abs32 fdiv
  else 0 FRACUNIT 256 FRACUNIT * then then { mapystep partial2 xstep }
  x1 7 sra partial2 xstep fmul +w { xintercept }
  xt1 yt1 { mapx mapy }
  64 0 do
    flags PT_ADDLINES and if mapx mapy ['] PIT_AddLineIntercepts BlockLinesIterator 0= if false unloop exit then then
    flags PT_ADDTHINGS and if mapx mapy ['] PIT_AddThingIntercepts BlockThingsIterator 0= if false unloop exit then then
    mapx xt2 = mapy yt2 = and if leave then
    yintercept 16 sra mapy = if yintercept ystep +w to yintercept mapx mapxstep + to mapx
    else xintercept 16 sra mapx = if xintercept xstep +w to xintercept mapy mapystep + to mapy then then
  loop
  trav FRACUNIT TraverseIntercepts ;
