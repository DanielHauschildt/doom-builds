\ level.fs -- texture/flat names, map loading (p_setup), map utilities (p_maputl)

\ ---------- textures (names, sizes; composition is done by the renderer) ----------
0
fld tx.key fld tx.width fld tx.height fld tx.patchcount fld tx.def  \ def = address of texture record in lump
constant TEXTURE-SIZE
variable numtextures variable textures
: texture# ( n -- addr ) TEXTURE-SIZE * textures @ + ;
variable pnames-lump
: R_InitTextureNames
  s" PNAMES" W_CacheLumpName pnames-lump !
  s" TEXTURE1" W_CacheLumpName ( t1 )
  s" TEXTURE2" W_CheckNumForName dup 0< if drop 0 else lump-data then ( t1 t2 )
  over sl@ over if over sl@ else 0 then + dup numtextures !
  TEXTURE-SIZE * alloc0 textures !
  0 ( t1 t2 i )
  2 0 do
    i 0= if 2 pick else over then ( t1 t2 i lump )
    dup 0<> if
      dup sl@ 0 ?do ( t1 t2 n lump )
        dup 4 + i 4 * + sl@ over + ( ... texdef )
        2 pick texture# >r
        dup 8 name>key r@ tx.key !
        dup 12 + sw@ r@ tx.width !
        dup 14 + sw@ r@ tx.height !
        dup 20 + sw@ r@ tx.patchcount !
        r> tx.def !
        swap 1+ swap
      loop
    then drop
  loop drop 2drop ;
: R_CheckTextureNumForName ( a u -- n | -1 )
  over c@ [char] - = if 2drop 0 exit then
  name>key numtextures @ 0 ?do dup i texture# tx.key @ = if drop i unloop exit then loop drop -1 ;
: R_TextureNumForName ( a u -- n )
  2dup R_CheckTextureNumForName dup 0< if drop s" R_TextureNumForName: not found: " etype fatal then nip nip ;

variable firstflat variable lastflat variable numflats variable skyflatnum
: R_InitFlatNames
  s" F_START" W_GetNumForName 1+ firstflat !
  s" F_END" W_GetNumForName 1- lastflat !
  lastflat @ firstflat @ - 1+ numflats ! ;
: R_FlatNumForName ( a u -- n )
  2dup W_CheckNumForName dup 0< if drop s" R_FlatNumForName: not found: " etype fatal then nip nip
  firstflat @ - ;

\ ---------- map loading ----------
variable maplump
: maplump+ ( k -- addr size ) maplump @ + dup lump-data swap lump-size ;
: name8 ( addr -- a u ) 8 ;

: P_LoadVertexes
  4 maplump+ 4 / dup numvertexes ! VERTEX-SIZE * alloc0 vertexes !
  numvertexes @ 0 ?do dup i 4 * + dup sw@ 16 lshift i vertex# v.x ! 2 + sw@ 16 lshift i vertex# v.y ! loop drop ;

: new-degen ( x y -- addr ) MOBJ-SIZE alloc0 >r r@ m.y ! r@ m.x ! r> ;
: P_LoadSectors
  8 maplump+ 26 / dup numsectors ! SECTOR-SIZE * alloc0 sectors !
  numsectors @ 0 ?do
    i over i 26 * + i sector# >r
    dup sw@ 16 lshift r@ sec.floorheight !
    dup 2 + sw@ 16 lshift r@ sec.ceilingheight !
    dup 4 + 8 R_FlatNumForName r@ sec.floorpic !
    dup 12 + 8 R_FlatNumForName r@ sec.ceilingpic !
    dup 20 + sw@ r@ sec.lightlevel !
    dup 22 + sw@ r@ sec.special !
    24 + sw@ r@ sec.tag !
    r@ sec.index !
    0 0 new-degen r> sec.soundorg !
  loop drop ;

: P_LoadSideDefs
  3 maplump+ 30 / dup numsides ! SIDE-SIZE * alloc0 sides !
  numsides @ 0 ?do
    i over i 30 * + i side# >r
    dup sw@ 16 lshift r@ si.textureoffset !
    dup 2 + sw@ 16 lshift r@ si.rowoffset !
    dup 4 + 8 R_TextureNumForName r@ si.toptexture !
    dup 12 + 8 R_TextureNumForName r@ si.bottomtexture !
    dup 20 + 8 R_TextureNumForName r@ si.midtexture !
    28 + sw@ sector# r@ si.sector !
    r> si.index !
  loop drop ;

: P_LoadLineDefs
  2 maplump+ 14 / dup numlines ! LINE-SIZE * alloc0 lines !
  numlines @ 0 ?do
    i over i 14 * + i line# >r
    dup 4 + sw@ r@ l.flags !
    dup 6 + sw@ r@ l.special !
    dup 8 + sw@ r@ l.tag !
    dup sw@ vertex# r@ l.v1 !
    dup 2 + sw@ vertex# r@ l.v2 !
    r@ l.v2 @ v.x @ r@ l.v1 @ v.x @ - w32 r@ l.dx !
    r@ l.v2 @ v.y @ r@ l.v1 @ v.y @ - w32 r@ l.dy !
    r@ l.dx @ 0= if ST_VERTICAL else r@ l.dy @ 0= if ST_HORIZONTAL else
      r@ l.dy @ r@ l.dx @ fixdiv 0> if ST_POSITIVE else ST_NEGATIVE then then then r@ l.slopetype !
    r@ l.v1 @ v.x @ r@ l.v2 @ v.x @ 2dup min r@ l.bbleft ! max r@ l.bbright !
    r@ l.v1 @ v.y @ r@ l.v2 @ v.y @ 2dup min r@ l.bbbottom ! max r@ l.bbtop !
    dup 10 + sw@ r@ l.side0 !
    12 + sw@ r@ l.side1 !
    r@ l.side0 @ -1 = if s" line without front side" fatal then
    r@ l.side0 @ side# si.sector @ r@ l.frontsector !
    r@ l.side1 @ -1 <> if r@ l.side1 @ side# si.sector @ else 0 then r@ l.backsector !
    r> l.index !
  loop drop ;

: P_LoadSubsectors
  6 maplump+ 4 / dup numsubsectors ! SUBSECTOR-SIZE * alloc0 subsectors !
  numsubsectors @ 0 ?do
    dup i 4 * + dup sw@ i subsector# ss.numlines ! 2 + sw@ i subsector# ss.firstline !
  loop drop ;

: P_LoadNodes
  7 maplump+ 28 / dup numnodes ! NODE-SIZE * alloc0 nodes !
  numnodes @ 0 ?do
    dup i 28 * + i node# { src nd }
    12 0 do src i 2* + sw@ 16 lshift nd i cells + ! loop
    src 24 + w@ nd nd.child0 !
    src 26 + w@ nd nd.child1 !
  loop drop ;

create dummy-sector SECTOR-SIZE allot
: init-dummy-sector dummy-sector SECTOR-SIZE erase 1675863 dummy-sector sec.floorheight ! 7341812 dummy-sector sec.ceilingheight ! ;
: P_LoadSegs
  5 maplump+ 12 / dup numsegs ! SEG-SIZE * alloc0 segs !
  numsegs @ 0 ?do
    dup i 12 * + i seg# >r
    dup sw@ vertex# r@ seg.v1 !
    dup 2 + sw@ vertex# r@ seg.v2 !
    dup 4 + sw@ 16 lshift u32 r@ seg.angle !
    dup 10 + sw@ 16 lshift r@ seg.offset !
    dup 6 + sw@ line# r@ seg.linedef !
    8 + sw@ ( side )
    r@ seg.linedef @ over if l.side1 else l.side0 then @ ( side sidenum )
    dup -1 = if s" seg without side" fatal then
    side# dup r@ seg.sidedef ! si.sector @ r@ seg.frontsector !
    r@ seg.linedef @ l.flags @ ML_TWOSIDED and if
      r@ seg.linedef @ swap if l.side0 else l.side1 then @
      dup -1 = if drop dummy-sector else side# si.sector @ then
    else drop 0 then r> seg.backsector !
  loop drop ;

variable bmapcount
: P_LoadBlockMap
  10 maplump+ 2/ dup >r cells alloc0 blockmaplump !
  r> 0 ?do dup i 2* + sw@ blockmaplump @ i cells + ! loop drop
  blockmaplump @ 4 cells + blockmap !
  blockmaplump @ dup @ 16 lshift w32 bmaporgx ! dup cell+ @ 16 lshift w32 bmaporgy !
  dup 2 cells + @ bmapwidth ! 3 cells + @ bmapheight !
  bmapwidth @ bmapheight @ * dup bmapcount ! 1 max cells alloc0 blocklinks ! ;

23 constant MAPBLOCKSHIFT
32 units constant MAXRADIUS
: P_GroupLines
  numsubsectors @ 0 ?do i subsector# ss.firstline @ seg# seg.sidedef @ si.sector @ i subsector# ss.sector ! loop
  0 numlines @ 0 ?do
    i line# l.frontsector @ sec.linecount 1+! 1+
    i line# l.backsector @ ?dup if dup i line# l.frontsector @ <> if sec.linecount 1+! 1+ else drop then then
  loop dup linebuffer-count ! 1+ cells alloc0 linebuffer !
  linebuffer @ { ptr }
  numsectors @ 0 ?do
    i sector# { sec }
    ptr sec sec.lines !
    MININT MAXINT MAXINT MININT { top bottom left right }
    numlines @ 0 ?do
      i line# { li }
      li l.frontsector @ sec = li l.backsector @ sec = or if
        li ptr ! ptr cell+ to ptr
        li l.v2 @ li l.v1 @
        2 0 do { v }
          v v.x @ left < if v v.x @ to left else v v.x @ right > if v v.x @ to right then then
          v v.y @ bottom < if v v.y @ to bottom else v v.y @ top > if v v.y @ to top then then
        loop
      then
    loop
    right left + w32 2 s/ sec sec.soundorg @ m.x !
    top bottom + w32 2 s/ sec sec.soundorg @ m.y !
    top bmaporgy @ - MAXRADIUS + w32 MAPBLOCKSHIFT sar dup bmapheight @ >= if drop bmapheight @ 1- then sec sec.blockbox0 !
    bottom bmaporgy @ - MAXRADIUS - w32 MAPBLOCKSHIFT sar 0 max sec sec.blockbox1 !
    left bmaporgx @ - MAXRADIUS - w32 MAPBLOCKSHIFT sar 0 max sec sec.blockbox2 !
    right bmaporgx @ - MAXRADIUS + w32 MAPBLOCKSHIFT sar dup bmapwidth @ >= if drop bmapwidth @ 1- then sec sec.blockbox3 !
  loop ;

\ reject: pad short tables as the original reads past its end
: P_LoadReject
  9 maplump+ { addr size }
  numsectors @ dup * 7 + 8 / { need }
  need size max 32 + alloc0 rejectmatrix !
  addr rejectmatrix @ size move
  size need < if
    rejectmatrix @ size + { r }
    linebuffer-count @ 4 * 24 + r l!
    0 r 4 + l!  50 r 8 + l!  $1D4A11 r 12 + l!
  then ;

\ ---------- map utilities ----------
: P_AproxDistance ( dx dy -- d ) abs32 swap abs32 2dup < if swap then ( big small ) dup 2/ - + w32 ;
\ note: "larger + smaller - smaller/2" with signed compare
: P_PointOnLineSide ( x y line -- side )
  >r
  r@ l.dx @ 0= if drop r@ l.v1 @ v.x @ <= if r@ l.dy @ 0> else r@ l.dy @ 0< then 1 and r> drop exit then
  r@ l.dy @ 0= if nip r@ l.v1 @ v.y @ <= if r@ l.dx @ 0< else r@ l.dx @ 0> then 1 and r> drop exit then
  r@ l.v1 @ v.y @ - w32 swap r@ l.v1 @ v.x @ - w32 ( dy dx )
  r@ l.dy @ 16 sar swap fixmul ( dy left )
  swap r> l.dx @ 16 sar fixmul ( left right )
  > if 0 else 1 then ;

\ divline: x y dx dy (4 cells)
: P_PointOnDivlineSide ( x y dl -- side )
  >r
  r@ 2 cells + @ 0= if drop r@ @ <= if r@ 3 cells + @ 0> else r@ 3 cells + @ 0< then 1 and r> drop exit then
  r@ 3 cells + @ 0= if nip r@ cell+ @ <= if r@ 2 cells + @ 0< else r@ 2 cells + @ 0> then 1 and r> drop exit then
  r@ cell+ @ - w32 swap r@ @ - w32 ( dy dx )
  2dup xor r@ 2 cells + @ xor r@ 3 cells + @ xor 0< if
    nip r> 3 cells + @ xor 0< if 1 else 0 then exit then
  8 sar r@ 3 cells + @ 8 sar swap fixmul ( dy left )
  swap 8 sar r> 2 cells + @ 8 sar fixmul ( left right )
  > if 0 else 1 then ;

: P_MakeDivline ( line dl -- )
  >r dup l.v1 @ v.x @ r@ ! dup l.v1 @ v.y @ r@ cell+ ! dup l.dx @ r@ 2 cells + ! l.dy @ r> 3 cells + ! ;

\ v2 = trace, v1 = other line
: P_InterceptVector { v2 v1 -- frac }
  v1 3 cells + @ 8 sar v2 2 cells + @ fixmul  v1 2 cells + @ 8 sar v2 3 cells + @ fixmul - w32 { den }
  den 0= if 0 exit then
  v1 @ v2 @ - w32 8 sar v1 3 cells + @ fixmul
  v2 cell+ @ v1 cell+ @ - w32 8 sar v1 2 cells + @ fixmul + w32
  den fixdiv ;

variable opentop variable openbottom variable openrange variable lowfloor
: P_LineOpening ( line -- )
  dup l.side1 @ -1 = if drop 0 openrange ! exit then
  dup l.frontsector @ swap l.backsector @ ( f b )
  over sec.ceilingheight @ over sec.ceilingheight @ min opentop !
  over sec.floorheight @ over sec.floorheight @ 2dup max openbottom ! min lowfloor ! 2drop
  opentop @ openbottom @ - w32 openrange ! ;

\ subsector lookup
: R_PointOnSide ( x y node -- side )
  >r
  r@ nd.dx @ 0= if drop r@ nd.x @ <= if r@ nd.dy @ 0> else r@ nd.dy @ 0< then 1 and r> drop exit then
  r@ nd.dy @ 0= if nip r@ nd.y @ <= if r@ nd.dx @ 0< else r@ nd.dx @ 0> then 1 and r> drop exit then
  r@ nd.y @ - w32 swap r@ nd.x @ - w32 ( dy dx )
  2dup xor r@ nd.dx @ xor r@ nd.dy @ xor 0< if
    nip r> nd.dy @ xor 0< if 1 else 0 then exit then
  r@ nd.dy @ 16 sar swap fixmul ( dy left )
  swap r> nd.dx @ 16 sar fixmul ( left right )
  > if 0 else 1 then ;
$8000 constant NF_SUBSECTOR
: R_PointInSubsector ( x y -- ss )
  numnodes @ 0= if 2drop 0 subsector# exit then
  numnodes @ 1-
  begin dup NF_SUBSECTOR and 0= while
    node# >r 2dup r@ R_PointOnSide if r> nd.child1 @ else r> nd.child0 @ then
  repeat nip nip NF_SUBSECTOR invert and subsector# ;

\ blockmap links
: blockcell ( x y -- idx | -1 )
  bmaporgy @ - w32 MAPBLOCKSHIFT sar swap bmaporgx @ - w32 MAPBLOCKSHIFT sar ( by bx )
  dup 0< over bmapwidth @ >= or 2 pick 0< or 2 pick bmapheight @ >= or if 2drop -1 exit then
  swap bmapwidth @ * + dup bmapcount @ >= if drop -1 then ;
: blocklink ( idx -- addr ) cells blocklinks @ + ;

: P_UnsetThingPosition ( mo -- )
  >r
  r@ MF:not-in-sector-list mflag? 0= if
    r@ m.snext @ ?dup if r@ m.sprev @ swap m.sprev ! then
    r@ m.sprev @ ?dup if r@ m.snext @ swap m.snext !
    else r@ m.snext @ r@ m.subsector @ ss.sector @ sec.thinglist ! then
  then
  r@ MF:not-in-blockmap mflag? 0= if
    r@ m.bnext @ ?dup if r@ m.bprev @ swap m.bprev ! then
    r@ m.bprev @ ?dup if r@ m.bnext @ swap m.bnext !
    else r@ m.x @ r@ m.y @ blockcell dup 0>= if r@ m.bnext @ swap blocklink ! else drop then then
  then r> drop ;

: P_SetThingPosition ( mo -- )
  >r
  r@ m.x @ r@ m.y @ R_PointInSubsector r@ m.subsector !
  r@ MF:not-in-sector-list mflag? 0= if
    r@ m.subsector @ ss.sector @ ( sec )
    0 r@ m.sprev !
    dup sec.thinglist @ dup r@ m.snext ! ?dup if r@ swap m.sprev ! then
    r@ swap sec.thinglist !
  then
  r@ MF:not-in-blockmap mflag? 0= if
    r@ m.x @ r@ m.y @ blockcell dup 0>= if
      blocklink 0 r@ m.bprev ! dup @ dup r@ m.bnext ! ?dup if r@ swap m.bprev ! then r@ swap !
    else drop 0 r@ m.bnext ! 0 r@ m.bprev ! then
  then r> drop ;

\ iterators: xt ( line -- f ) / ( mo -- f )
: P_BlockLinesIterator ( x y xt -- f )
  >r
  dup 0< 2 pick 0< or over bmapheight @ >= or 2 pick bmapwidth @ >= or if 2drop r> drop true exit then
  bmapwidth @ * + cells blockmap @ + @ cells blockmaplump @ + ( list )
  begin dup @ -1 <> while
    dup @ line# dup l.validcount @ validcount @ = if drop else
      validcount @ over l.validcount ! r@ execute 0= if drop r> drop false exit then then
    cell+
  repeat drop r> drop true ;

: P_BlockThingsIterator ( x y xt -- f )
  >r
  dup 0< 2 pick 0< or over bmapheight @ >= or 2 pick bmapwidth @ >= or if 2drop r> drop true exit then
  bmapwidth @ * + dup bmapcount @ >= if drop r> drop true exit then blocklink @
  begin dup while
    dup r@ execute 0= if drop r> drop false exit then
    m.bnext @
  repeat drop r> drop true ;
