\ sight.fs -- line of sight through the BSP tree

variable sightzstart variable s-topslope variable s-bottomslope
create strace 4 cells allot   \ x y dx dy
variable t2x variable t2y
create sdivl 4 cells allot

\ divline record: x y dx dy (nodes have the same first 4 fields)
: P_DivlineSide ( x y dl -- 0|1|2 )
  { x y dl }
  dl 2 cells + @ 0= if
    x dl @ = if 2 exit then
    x dl @ <= if dl 3 cells + @ 0> 1 and else dl 3 cells + @ 0< 1 and then exit then
  dl 3 cells + @ 0= if
    x dl cell+ @ = if 2 exit then
    y dl cell+ @ <= if dl 2 cells + @ 0< 1 and else dl 2 cells + @ 0> 1 and then exit then
  x dl @ - w32 y dl cell+ @ - w32 { dx dy }
  dl 3 cells + @ 16 sar dx 16 sar * w32 { left }
  dy 16 sar dl 2 cells + @ 16 sar * w32 { right }
  right left < if 0 exit then
  left right = if 2 exit then 1 ;

: P_CrossSubsector ( num -- f )
  subsector# { sub }
  sub ss.firstline @ seg# { seg }
  sub ss.numlines @ 0 ?do
    seg i SEG-SIZE * + { sg }
    sg seg.linedef @ { line }
    line l.validcount @ validcount @ <> if
      validcount @ line l.validcount !
      line l.v1 @ line l.v2 @ { v1 v2 }
      v1 v.x @ v1 v.y @ strace P_DivlineSide v2 v.x @ v2 v.y @ strace P_DivlineSide <> if
        v1 v.x @ sdivl ! v1 v.y @ sdivl cell+ !
        v2 v.x @ v1 v.x @ - w32 sdivl 2 cells + ! v2 v.y @ v1 v.y @ - w32 sdivl 3 cells + !
        strace @ strace cell+ @ sdivl P_DivlineSide t2x @ t2y @ sdivl P_DivlineSide <> if
          line l.flags @ ML_TWOSIDED and 0= line l.side1 @ -1 = or if unloop false exit then
          sg seg.frontsector @ sg seg.backsector @ { front back }
          front sec.floorheight @ back sec.floorheight @ = front sec.ceilingheight @ back sec.ceilingheight @ = and 0= if
            front sec.ceilingheight @ back sec.ceilingheight @ min { otop }
            front sec.floorheight @ back sec.floorheight @ max { obottom }
            obottom otop >= if unloop false exit then
            strace sdivl P_InterceptVector { frac }
            front sec.floorheight @ back sec.floorheight @ <> if
              obottom sightzstart @ - w32 frac fixdiv dup s-bottomslope @ > if s-bottomslope ! else drop then then
            front sec.ceilingheight @ back sec.ceilingheight @ <> if
              otop sightzstart @ - w32 frac fixdiv dup s-topslope @ < if s-topslope ! else drop then then
            s-topslope @ s-bottomslope @ <= if unloop false exit then
          then
        then
      then
    then
  loop true ;

: P_CrossBSPNode ( bspnum -- f )
  dup NF_SUBSECTOR and if
    dup -1 = if drop 0 else NF_SUBSECTOR invert and then P_CrossSubsector exit then
  node# { bsp }
  strace @ strace cell+ @ bsp P_DivlineSide dup 2 = if drop 0 then { side }
  side if bsp nd.child1 @ else bsp nd.child0 @ then recurse 0= if false exit then
  t2x @ t2y @ bsp P_DivlineSide side = if true exit then
  side if bsp nd.child0 @ else bsp nd.child1 @ then recurse ;

: (P_CheckSight) ( t1 t2 -- f )
  { t1 t2 }
  t1 m.subsector @ ss.sector @ sec.index @ numsectors @ * t2 m.subsector @ ss.sector @ sec.index @ + { pnum }
  pnum 3 rshift rejectmatrix @ + c@ 1 pnum 7 and lshift and if false exit then
  validcount 1+!
  t1 m.z @ t1 m.height @ + w32 t1 m.height @ 2 sar - w32 sightzstart !
  t2 m.z @ t2 m.height @ + w32 sightzstart @ - w32 s-topslope !
  t2 m.z @ sightzstart @ - w32 s-bottomslope !
  t1 m.x @ strace ! t1 m.y @ strace cell+ !
  t2 m.x @ t2x ! t2 m.y @ t2y !
  t2 m.x @ t1 m.x @ - w32 strace 2 cells + ! t2 m.y @ t1 m.y @ - w32 strace 3 cells + !
  numnodes @ 1- dup 0< if drop -1 then P_CrossBSPNode ;
' (P_CheckSight) is P_CheckSight
