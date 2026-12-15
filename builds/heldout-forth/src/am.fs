\ am.fs - automap (chapter 10.3)
0 value m_x 0 value m_y 0 value m_w 0 value m_h 0 value m_x2 0 value m_y2
0 value old_mx 0 value old_my 0 value old_mw 0 value old_mh
13107 value scale_mtof 0 value scale_ftom 0 value min_scale 0 value max_scale
0 value min_x 0 value min_y 0 value max_x 0 value max_y
0 value pan_x 0 value pan_y FRACUNIT value mtof_zoom FRACUNIT value ftom_zoom
true value followplayer 0 value am-grid 0 value am-cheat 0 value bigstate
MAXINT value oldloc_x 0 value oldloc_y 0 value lastlevel 0 value lastepisode true value am-stopped
0 value amplr
10 cell-array mark_x 10 cell-array mark_y 0 value marknum
320 constant f_w 168 constant f_h
: MTOF ( x -- n ) scale_mtof fmul 16 sra ;   : FTOM ( n -- x ) 16 lshift scale_ftom fmul ;
: CXMTOF ( x -- n ) m_x -w MTOF ;            : CYMTOF ( y -- n ) m_y -w MTOF f_h swap - ;
: set-x2 m_x m_w +w to m_x2 m_y m_h +w to m_y2 ;
: new-ftom FRACUNIT scale_mtof fdiv to scale_ftom ;
: activateNewScale
  m_x m_w 2 c/ +w to m_x m_y m_h 2 c/ +w to m_y f_w FTOM to m_w f_h FTOM to m_h
  m_x m_w 2 c/ -w to m_x m_y m_h 2 c/ -w to m_y set-x2 ;
: minOut min_scale to scale_mtof new-ftom activateNewScale ;
: maxOut max_scale to scale_mtof new-ftom activateNewScale ;
: changeWindowLoc
  pan_x pan_y or if false to followplayer MAXINT to oldloc_x then
  m_x pan_x +w to m_x m_y pan_y +w to m_y
  m_w 2 c/ m_h 2 c/ { hw hh }
  m_x hw +w max_x > if max_x hw -w to m_x else m_x hw +w min_x < if min_x hw -w to m_x then then
  m_y hh +w max_y > if max_y hh -w to m_y else m_y hh +w min_y < if min_y hh -w to m_y then then set-x2 ;
: clear-marks 10 0 do -1 mark_x i th ! loop 0 to marknum ;
: findBounds
  MAXINT to min_x MAXINT to min_y MAXINT negate to max_x MAXINT negate to max_y
  numvertexes 0 do vertexes i 16 * + dup @ swap 8 + @ { x y }
    x min_x < if x to min_x else x max_x > if x to max_x then then
    y min_y < if y to min_y else y max_y > if y to max_y then then loop
  f_w 16 lshift max_x min_x -w fdiv f_h 16 lshift max_y min_y -w fdiv min to min_scale 344064 to max_scale ;
: AM_LevelInit
  clear-marks findBounds min_scale 45875 fdiv dup max_scale > if drop min_scale then to scale_mtof new-ftom ;
: AM_Start
  am-stopped 0= if AM_Stop then false to am-stopped
  lastlevel gamemap <> lastepisode gameepisode <> or if AM_LevelInit gamemap to lastlevel gameepisode to lastepisode then
  true to automapactive MAXINT to oldloc_x 0 to pan_x 0 to pan_y FRACUNIT to mtof_zoom FRACUNIT to ftom_zoom
  f_w FTOM to m_w f_h FTOM to m_h consoleplr to amplr
  amplr pl.mo @ mo.x @ m_w 2 c/ -w to m_x amplr pl.mo @ mo.y @ m_h 2 c/ -w to m_y changeWindowLoc
  m_x to old_mx m_y to old_my m_w to old_mw m_h to old_mh
  true to st_firsttime ;
:noname false to automapactive true to am-stopped ; is AM_Stop
: saveScale m_x to old_mx m_y to old_my m_w to old_mw m_h to old_mh ;
: restoreScale
  old_mw to m_w old_mh to m_h
  followplayer if amplr pl.mo @ mo.x @ m_w 2 c/ -w to m_x amplr pl.mo @ mo.y @ m_h 2 c/ -w to m_y
  else old_mx to m_x old_my to m_y then set-x2
  f_w 16 lshift m_w fdiv to scale_mtof new-ftom ;
:noname
  automapactive 0= if exit then
  followplayer if amplr pl.mo @ { m } oldloc_x m mo.x @ <> oldloc_y m mo.y @ <> or if
    m mo.x @ MTOF FTOM m_w 2 c/ -w to m_x m mo.y @ MTOF FTOM m_h 2 c/ -w to m_y set-x2
    m mo.x @ to oldloc_x m mo.y @ to oldloc_y then then
  ftom_zoom FRACUNIT <> if
    scale_mtof mtof_zoom fmul to scale_mtof new-ftom
    scale_mtof min_scale < if minOut else scale_mtof max_scale > if maxOut else activateNewScale then then then
  pan_x pan_y or if changeWindowLoc then ; is AM_Ticker

\ ---- lines ----
: plot ( x y color -- ) -rot 320 * + 0 screen + c! ;
: on-frame? ( x y -- f ) f_h u< swap f_w u< and ;
: fline { ax ay bx by color -- }
  ax ay on-frame? bx by on-frame? and 0= if exit then
  bx ax - by ay - { dx dy } dx abs 2* dy abs 2* { aax aay }
  dx 0< if -1 else 1 then dy 0< if -1 else 1 then { sx sy }
  aax aay > if aay aax 2/ - { d }
    begin ax ay color plot ax bx <> while d 0>= if ay sy + to ay d aax - to d then ax sx + to ax d aay + to d repeat
  else aax aay 2/ - { d }
    begin ax ay color plot ay by <> while d 0>= if ax sx + to ax d aay - to d then ay sy + to ay d aax + to d repeat then ;
: outcode { x y -- c }
  y 0< if 8 else y f_h >= if 4 else 0 then then x 0< if 1 else x f_w >= if 2 else 0 then then or ;
: mapcode { x y -- c }
  y m_y2 > if 8 else y m_y < if 4 else 0 then then x m_x < if 1 else x m_x2 > if 2 else 0 then then or ;
: mline { ax ay bx by color -- }
  ax ay mapcode bx by mapcode and if exit then
  ax CXMTOF to ax ay CYMTOF to ay bx CXMTOF to bx by CYMTOF to by
  ax ay outcode bx by outcode { o1 o2 }
  o1 o2 and if exit then
  begin o1 o2 or while
    o1 ?dup 0= if o2 then { out } bx ax - by ay - { dx dy }
    out 8 and if ax dx ay * dy negate c/ + 0 else
    out 4 and if ax dx ay f_h - * dy negate c/ + f_h 1- else
    out 2 and if f_w 1- ay dy f_w 1- ax - * dx c/ + else
    0 ay dy ax negate * dx c/ + then then then { tx ty }
    out o1 = if tx to ax ty to ay ax ay outcode to o1 else tx to bx ty to by bx by outcode to o2 then
    o1 o2 and if exit then
  repeat ax ay bx by color fline ;
: grid-start { from org -- s } from org -w 128 FRACUNIT * cmod { r } r if from 128 FRACUNIT * r - +w else from then ;
: drawGrid
  m_x bmaporgx @ grid-start begin dup m_x m_w +w < while dup m_y 2dup m_h +w 104 mline 128 FRACUNIT * +w repeat drop
  m_y bmaporgy @ grid-start begin dup m_y m_h +w < while m_x over m_x m_w +w over 104 mline 128 FRACUNIT * +w repeat drop ;
: line-color { li -- color | -1 }
  li li.flags @ { fl } li li.frontsector @ li li.backsector @ { f b }
  am-cheat 0<> fl ML_MAPPED and 0<> or if
    fl ML_DONTDRAW and 0<> am-cheat 0= and if -1 exit then
    b 0= if 176 exit then li li.special @ 39 = if 184 exit then fl ML_SECRET and if 176 exit then
    b sec.floorheight @ f sec.floorheight @ <> if 64 exit then b sec.ceilingheight @ f sec.ceilingheight @ <> if 231 exit then
    am-cheat if 96 else -1 then
  else amplr pl.powers pw_allmap th @ 0<> fl ML_DONTDRAW and 0= and if 99 else -1 then then ;
: drawWalls numlines 0 do i line> { li } li line-color dup -1 <> if { c } li li.v1x @ li li.v1y @ li li.v2x @ li li.v2y @ c mline else drop then loop ;
create arrow  7 , -1048576 , 0 , 1198372 , 0 ,  1198372 , 0 , 599186 , 299593 ,  1198372 , 0 , 599186 , -299593 ,
  -1048576 , 0 , -1348168 , 299593 ,  -1048576 , 0 , -1348168 , -299593 ,  -748983 , 0 , -1048576 , 299593 ,  -748983 , 0 , -1048576 , -299593 ,
create cheatarrow 16 , -1048576 , 0 , 1198372 , 0 ,  1198372 , 0 , 599186 , 199728 ,  1198372 , 0 , 599186 , -199728 ,
  -1048576 , 0 , -1348168 , 199728 ,  -1048576 , 0 , -1348168 , -199728 ,  -748983 , 0 , -1048576 , 199728 ,  -748983 , 0 , -1048576 , -199728 ,
  -599186 , 0 , -599186 , -199728 ,  -599186 , -199728 , -399458 , -199728 ,  -399458 , -199728 , -399458 , 299593 ,
  -199728 , 0 , -199728 , -199728 ,  -199728 , -199728 , 0 , -199728 ,  0 , -199728 , 0 , 299593 ,
  199728 , 299593 , 199728 , -171196 ,  199728 , -171196 , 237177 , -208645 ,  237177 , -208645 , 319565 , -171196 ,
create triangle 3 , -524288 , -734000 , 1048576 , 0 ,  1048576 , 0 , -524288 , 734000 ,  -524288 , 734000 , -524288 , -734000 ,
: rot-pt { px py an x y -- x' y' }
  px an finecos fmul py an finesin fmul -w x +w px an finesin fmul py an finecos fmul +w y +w ;
: lineChar { shape an color x y -- }
  shape @ 0 do shape cell+ i 4 * th { s }
    s @ s 1 th @ an x y rot-pt s 2 th @ s 3 th @ an x y rot-pt color mline loop ;
create amcolors 112 , 96 , 64 , 176 ,
: drawPlayers
  netgame 0= if am-cheat if cheatarrow else arrow then amplr pl.mo @ { m } m mo.angle @ 209 m mo.x @ m mo.y @ lineChar exit then
  4 0 do i player> { p } deathmatch singledemo 0= and p amplr <> and 0= i in-game? and if
    arrow p pl.mo @ { m } m mo.angle @ p pl.powers pw_invisibility th @ if 246 else amcolors i th @ then m mo.x @ m mo.y @ lineChar then loop ;
: drawThings numsectors 0 do i sector> sec.thinglist @ begin dup while { m } triangle m mo.angle @ 112 m mo.x @ m mo.y @ lineChar m mo.snext @ repeat drop loop ;
: drawMarks 10 0 do mark_x i th @ -1 <> if mark_x i th @ CXMTOF mark_y i th @ CYMTOF { x y }
  x 0>= x f_w 5 - <= and y 0>= and y f_h 6 - <= and if x y 0 s" AMMNUM" l$ i l+n lpatch DrawPatch then then loop ;
:noname 0 screen f_w f_h * erase am-grid if drawGrid then drawWalls drawPlayers am-cheat 2 = if drawThings then
  96 0 screen 27040 + c! drawMarks ; is AM_Drawer
