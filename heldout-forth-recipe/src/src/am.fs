\ am.fs -- automap (spec 10 §3)

variable am-scale variable am-iscale variable min-scale 344064 constant MAX-SCALE
variable m_x variable m_y variable m_w variable m_h
variable min_x variable min_y variable max_x variable max_y
variable followplayer true followplayer ! variable am-grid false am-grid ! variable am-cheating 0 am-cheating !
variable am-lastlevel -1 am-lastlevel ! variable am-lastepisode -1 am-lastepisode !
variable oldloc-x variable oldloc-y
variable am-zoom FRACUNIT am-zoom !        \ mtof zoom multiplier while a zoom key is held
variable am-plr
create am-marks 20 cells allot variable am-markpointnum
: FTOM ( pix -- units ) 16 lshift w32 am-iscale @ fixmul ;
: MTOF ( units -- pix ) am-scale @ fixmul 16 sar ;
: CXMTOF ( x -- col ) m_x @ - w32 MTOF ;
: CYMTOF ( y -- row ) m_y @ - w32 MTOF 168 swap - ;
: am-set-scale ( s -- ) dup am-scale ! FRACUNIT swap fixdiv am-iscale ! ;
: AM_findMinMaxBoundaries
  MAXINT min_x ! MAXINT min_y ! MAXINT negate max_x ! MAXINT negate max_y !
  numvertexes @ 0 ?do i vertex# { v }
    v v.x @ min_x @ < if v v.x @ min_x ! else v v.x @ max_x @ > if v v.x @ max_x ! then then
    v v.y @ min_y @ < if v v.y @ min_y ! else v v.y @ max_y @ > if v v.y @ max_y ! then then
  loop
  320 units max_x @ min_x @ - w32 fixdiv 168 units max_y @ min_y @ - w32 fixdiv min min-scale ! ;
: AM_changeWindowLoc ( dx dy -- )
  2dup or if false followplayer ! MAXINT oldloc-x ! then
  m_y +! m_x +!
  m_x @ m_w @ 2/ + max_x @ > if max_x @ m_w @ 2/ - m_x ! else
    m_x @ m_w @ 2/ + min_x @ < if min_x @ m_w @ 2/ - m_x ! then then
  m_y @ m_h @ 2/ + max_y @ > if max_y @ m_h @ 2/ - m_y ! else
    m_y @ m_h @ 2/ + min_y @ < if min_y @ m_h @ 2/ - m_y ! then then ;
: am-player ( -- p )
  consoleplayer @ ingame? if consoleplayer @ else 0 begin dup ingame? 0= over 3 < and while 1+ repeat then player# ;
: AM_Start
  gamemap @ am-lastlevel @ <> gameepisode @ am-lastepisode @ <> or if
    am-marks 20 cells -1 fill 0 am-markpointnum !
    AM_findMinMaxBoundaries
    min-scale @ 45875 fixdiv dup MAX-SCALE > if drop min-scale @ then am-set-scale
    gamemap @ am-lastlevel ! gameepisode @ am-lastepisode ! then
  true automapactive ! MAXINT oldloc-x ! FRACUNIT am-zoom !
  320 FTOM m_w ! 168 FTOM m_h !
  am-player dup am-plr ! p.mo @ dup m.x @ m_w @ 2/ - m_x ! m.y @ m_h @ 2/ - m_y !
  0 0 AM_changeWindowLoc
  true st-firsttime ! ;
: (AM_Stop) false automapactive ! ;
' (AM_Stop) is AM_Stop
: am-rescale ( newscale -- )
  m_x @ m_w @ 2/ + m_x ! m_y @ m_h @ 2/ + m_y !
  am-set-scale 320 FTOM m_w ! 168 FTOM m_h !
  m_x @ m_w @ 2/ - m_x ! m_y @ m_h @ 2/ - m_y ! ;
: (AM_Ticker)
  automapactive @ 0= if exit then
  followplayer @ if am-plr @ p.mo @ { mo }
    mo m.x @ oldloc-x @ <> mo m.y @ oldloc-y @ <> or if
      mo m.x @ MTOF FTOM m_w @ 2/ - m_x ! mo m.y @ MTOF FTOM m_h @ 2/ - m_y !
      mo m.x @ oldloc-x ! mo m.y @ oldloc-y ! then then
  am-zoom @ FRACUNIT <> if
    am-scale @ am-zoom @ fixmul min-scale @ max MAX-SCALE min am-rescale then ;
' (AM_Ticker) is AM_Ticker

\ ---------- drawing ----------
: am-pix ( col row color -- ) >r 320 * + screen + r> swap c! ;
: am-fline { x0 y0 x1 y1 color -- }
  x1 x0 - { dx } y1 y0 - { dy }
  dx abs 2* { ax } dy abs 2* { ay }
  dx 0< if -1 else 1 then { sx } dy 0< if -1 else 1 then { sy }
  x0 y0 { x y }
  ax ay > if
    ay ax 2/ - { d }
    begin x y color am-pix x x1 = 0= while
      d 0>= if y sy + to y d ax - to d then
      x sx + to x d ay + to d
    repeat
  else
    ax ay 2/ - { d }
    begin x y color am-pix y y1 = 0= while
      d 0>= if x sx + to x d ay - to d then
      y sy + to y d ax + to d
    repeat
  then ;
: outcode { col row -- code }
  0 row 0< if 1 or then row 168 >= if 2 or then col 0< if 8 or then col 320 >= if 4 or then ;
: AM_drawMline { ax ay bx by color -- }
  ay m_y @ m_h @ + > by m_y @ m_h @ + > and if exit then
  ay m_y @ < by m_y @ < and if exit then
  ax m_x @ m_w @ + > bx m_x @ m_w @ + > and if exit then
  ax m_x @ < bx m_x @ < and if exit then
  ax CXMTOF ay CYMTOF bx CXMTOF by CYMTOF { x1 y1 x2 y2 }
  x1 y1 outcode x2 y2 outcode { o1 o2 }
  o1 o2 and if exit then
  begin o1 o2 or while
    o1 if o1 else o2 then { out }
    0 0 { nx ny }
    out 1 and if x2 x1 - y1 * y1 y2 - s/ x1 + to nx 0 to ny
    else out 2 and if x2 x1 - y1 168 - * y1 y2 - s/ x1 + to nx 167 to ny
    else out 4 and if y2 y1 - 319 x1 - * x2 x1 - s/ y1 + to ny 319 to nx
    else y2 y1 - 0 x1 - * x2 x1 - s/ y1 + to ny 0 to nx then then then
    out o1 = if nx to x1 ny to y1 x1 y1 outcode to o1 else nx to x2 ny to y2 x2 y2 outcode to o2 then
    o1 o2 and if exit then
  repeat
  x1 y1 x2 y2 color am-fline ;
: AM_drawGrid
  m_x @ m_x @ bmaporgx @ - w32 128 units smod ?dup if 128 units swap - + then { x }
  begin x m_x @ m_w @ + < while x m_y @ x m_y @ m_h @ + 104 AM_drawMline x 128 units + to x repeat
  m_y @ m_y @ bmaporgy @ - w32 128 units smod ?dup if 128 units swap - + then { y }
  begin y m_y @ m_h @ + < while m_x @ y m_x @ m_w @ + y 104 AM_drawMline y 128 units + to y repeat ;
: line-color ( line -- c|-1 )
  { l }
  am-cheating @ 0= if
    l l.flags @ ML_DONTDRAW and if -1 exit then
    l l.flags @ ML_MAPPED and 0= if pw_allmap am-plr @ p.power @ if 99 else -1 then exit then
  then
  l l.backsector @ 0= if 176 exit then
  l l.special @ 39 = if 184 exit then
  l l.flags @ ML_SECRET and if 176 exit then
  l l.frontsector @ sec.floorheight @ l l.backsector @ sec.floorheight @ <> if 64 exit then
  l l.frontsector @ sec.ceilingheight @ l l.backsector @ sec.ceilingheight @ <> if 231 exit then
  am-cheating @ if 96 else -1 then ;
: AM_drawWalls
  numlines @ 0 ?do i line# { l } l line-color dup 0>= if { c }
      l l.v1 @ dup v.x @ swap v.y @ l l.v2 @ dup v.x @ swap v.y @ c AM_drawMline
    else drop then loop ;
create arrow-shape
 -1048576 , 0 , 1198372 , 0 ,  1198372 , 0 , 599186 , 299593 ,  1198372 , 0 , 599186 , -299593 ,
 -1048576 , 0 , -1348168 , 299593 ,  -1048576 , 0 , -1348168 , -299593 ,
 -748983 , 0 , -1048576 , 299593 ,  -748983 , 0 , -1048576 , -299593 ,
create cheat-arrow
 -1048576 , 0 , 1198372 , 0 ,  1198372 , 0 , 599186 , 199728 ,  1198372 , 0 , 599186 , -199728 ,
 -1048576 , 0 , -1348168 , 199728 ,  -1048576 , 0 , -1348168 , -199728 ,
 -748983 , 0 , -1048576 , 199728 ,  -748983 , 0 , -1048576 , -199728 ,  -599186 , 0 , -599186 , -199728 ,
 -599186 , -199728 , -399458 , -199728 ,  -399458 , -199728 , -399458 , 299593 ,
 -199728 , 0 , -199728 , -199728 ,  -199728 , -199728 , 0 , -199728 ,  0 , -199728 , 0 , 299593 ,
 199728 , 299593 , 199728 , -171196 ,  199728 , -171196 , 237177 , -208645 ,  237177 , -208645 , 319565 , -171196 ,
create thing-shape -524288 , -734000 , 1048576 , 0 ,  1048576 , 0 , -524288 , 734000 ,  -524288 , 734000 , -524288 , -734000 ,
: rot-pt ( x y angle -- x' y' )
  ?dup 0= if exit then { x y a }
  x a angcos fixmul y a angsin fixmul - w32  x a angsin fixmul y a angcos fixmul + w32 ;
: draw-shape { shape n ang ox oy color -- }
  n 0 ?do
    shape i 4 * cells + { s }
    s @ s cell+ @ ang rot-pt oy + w32 swap ox + w32 swap
    s 2 cells + @ s 3 cells + @ ang rot-pt oy + w32 swap ox + w32 swap
    color AM_drawMline
  loop ;
create am-colors 112 , 96 , 64 , 176 ,
: AM_drawPlayers
  netgame @ 0= if
    am-plr @ p.mo @ { mo }
    am-cheating @ if cheat-arrow 16 else arrow-shape 7 then mo m.angle @ mo m.x @ mo m.y @ 209 draw-shape exit then
  4 0 do i ingame? if
      deathmatch @ singledemo @ 0= and i consoleplayer @ <> and 0= if
        i player# { p }
        pw_invisibility p p.power @ if 246 else i cells am-colors + @ then { c }
        arrow-shape 7 p p.mo @ m.angle @ p p.mo @ m.x @ p p.mo @ m.y @ c draw-shape
      then then loop ;
: AM_drawThings
  numsectors @ 0 ?do i sector# sec.thinglist @ begin ?dup while
      >r thing-shape 3 r@ m.angle @ r@ m.x @ r@ m.y @ 112 draw-shape r> m.snext @ repeat loop ;
: AM_drawMarks
  10 0 do am-marks i 2* cells + @ -1 <> if
      am-marks i 2* cells + @ CXMTOF am-marks i 2* 1+ cells + @ CYMTOF { cx cy }
      cx 0 316 within cy 0 163 within and if cx cy s" AMMNUM" i 0 <# #s #> s+ V_DrawPatchName then
    then loop ;
: (AM_Drawer)
  automapactive @ 0= if exit then
  screen 320 168 * erase
  am-grid @ if AM_drawGrid then
  AM_drawWalls AM_drawPlayers
  am-cheating @ 2 = if AM_drawThings then
  96 screen 84 320 * + 160 + c!
  AM_drawMarks ;
' (AM_Drawer) is AM_Drawer
: am-toggle
  gamestate @ GS_LEVEL <> if exit then
  automapactive @ if false automapactive ! true viewactive !
  else false viewactive ! AM_Start then ;

