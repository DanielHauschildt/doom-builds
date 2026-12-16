\ psetup.fs - level loading (chapter 03)
0 value maplump
: maplump> ( off recsize size -- src n dest ) \ lump data, record count, zeroed runtime array
  { off rec size } maplump off + { l }
  l lumpdata l lumplen rec / dup size * 8 max xalloc ;
: s16@ ( a off -- n ) + sw@ ;
: fx16@ ( a off -- fixed ) + sw@ 16 lshift ;
: LoadBlockMap
  maplump 10 + lumpdata to blockmaplump
  blockmaplump 0 fx16@ bmaporgx ! blockmaplump 2 fx16@ bmaporgy !
  blockmaplump 4 s16@ bmapwidth ! blockmaplump 6 s16@ bmapheight !
  bmapwidth @ bmapheight @ * cells xalloc to blocklinks ;
: LoadVertexes 4 4 16 maplump> to vertexes to numvertexes { src }
  numvertexes 0 ?do src i 4 * + { s } vertexes i 16 * + { v } s 0 fx16@ v ! s 2 fx16@ v 8 + ! loop ;
: LoadSectors 8 26 sec-size maplump> to sectors to numsectors { src }
  numsectors 0 ?do src i 26 * + i sector> { s d }
    i d sec.idx !
    s 0 fx16@ d sec.floorheight ! s 2 fx16@ d sec.ceilingheight !
    s 4 + dup name8len FlatNumForName d sec.floorpic ! s 12 + dup name8len FlatNumForName d sec.ceilingpic !
    s 20 s16@ d sec.lightlevel ! s 22 s16@ d sec.special ! s 24 s16@ d sec.tag ! loop ;
: LoadSideDefs 3 30 sd-size maplump> to sides to numsides { src }
  numsides 0 ?do src i 30 * + i side> { s d }
    s 0 fx16@ d sd.textureoffset ! s 2 fx16@ d sd.rowoffset !
    s 4 + dup name8len TextureNumForName d sd.toptexture !
    s 12 + dup name8len TextureNumForName d sd.bottomtexture !
    s 20 + dup name8len TextureNumForName d sd.midtexture !
    s 28 s16@ sector> d sd.sector ! loop ;
: vert@ ( i -- x y ) 16 * vertexes + dup @ swap 8 + @ ;
: side-or-0 ( n -- sd|0 ) dup -1 = if drop 0 else side> then ;
: LoadLineDefs 2 14 li-size maplump> to lines to numlines { src }
  numlines 0 ?do src i 14 * + i line> { s d }
    i d li.idx !
    s 0 s16@ vert@ { x1 y1 } s 2 s16@ vert@ { x2 y2 }
    x1 d li.v1x ! y1 d li.v1y ! x2 d li.v2x ! y2 d li.v2y !
    x2 x1 -w y2 y1 -w { dx dy } dx d li.dx ! dy d li.dy !
    s 4 s16@ d li.flags ! s 6 s16@ d li.special ! s 8 s16@ d li.tag !
    s 10 s16@ side-or-0 d li.side0 ! s 12 s16@ dup d li.sidenum1 ! side-or-0 d li.side1 !
    dx 0= if ST_VERTICAL else dy 0= if ST_HORIZONTAL else dy dx fdiv 0> if ST_POSITIVE else ST_NEGATIVE then then then d li.slopetype !
    d li.bbox { b } y1 y2 max b ! y1 y2 min b 1 th ! x1 x2 min b 2 th ! x1 x2 max b 3 th !
    d li.side0 @ ?dup if sd.sector @ d li.frontsector ! then
    d li.side1 @ ?dup if sd.sector @ d li.backsector ! then loop ;
: LoadSubsectors 6 4 ss-size maplump> to subsectors to numsubsectors { src }
  numsubsectors 0 ?do src i 4 * + i ssec> { s d } s 0 s16@ d ss.numlines ! s 2 s16@ d ss.firstline ! loop ;
: LoadNodes 7 28 nd-size maplump> to nodes to numnodes { src }
  numnodes 0 ?do src i 28 * + i node> { s d }
    s 0 fx16@ d nd.x ! s 2 fx16@ d nd.y ! s 4 fx16@ d nd.dx ! s 6 fx16@ d nd.dy !
    8 0 do s 8 i 2* + fx16@ d nd.bbox i th ! loop
    s 24 + uw@ d nd.children ! s 26 + uw@ d nd.children 1 th ! loop ;
: LoadSegs 5 12 sg-size maplump> to segs to numsegs { src }
  numsegs 0 ?do src i 12 * + i seg> { s d }
    s 0 s16@ vert@ d sg.v1y ! d sg.v1x ! s 2 s16@ vert@ d sg.v2y ! d sg.v2x !
    s 4 + uw@ 16 lshift d sg.angle ! s 10 fx16@ d sg.offset !
    s 6 s16@ line> { l } l d sg.linedef !
    s 8 s16@ if l li.side1 @ l li.side0 @ else l li.side0 @ l li.side1 @ then { sd other }
    sd d sg.sidedef ! sd sd.sector @ d sg.frontsector !
    l li.flags @ ML_TWOSIDED and if other if other sd.sector @ d sg.backsector ! then then loop ;
create gbox 4 cells allot
: GroupLines
  numsubsectors 0 ?do i ssec> { ss } ss ss.firstline @ seg> sg.sidedef @ sd.sector @ ss ss.sector ! loop
  0 to totallines
  numlines 0 ?do i line> { l } 1 +to totallines l li.frontsector @ sec.linecount 1+!
    l li.backsector @ dup 0<> over l li.frontsector @ <> and if sec.linecount 1+! 1 +to totallines else drop then loop
  totallines 1+ cells xalloc dup to linebuffer { p }
  numsectors 0 ?do i sector> { s } s sec.linecount @ { n }
    p s sec.lines ! p n cells + to p 0 s sec.linecount ! loop
  \ filling by line index gives each sector its lines in linedef order
  numlines 0 ?do i line> { l }
    l li.frontsector @ { f } l f sec.lines @ f sec.linecount @ th ! f sec.linecount 1+!
    l li.backsector @ { b } b 0<> b f <> and if l b sec.lines @ b sec.linecount @ th ! b sec.linecount 1+! then loop
  numsectors 0 ?do i sector> { s }
    gbox ClearBox
    s sec.linecount @ 0 ?do s sec.lines @ i th @ { l }
      gbox l li.v1x @ l li.v1y @ AddToBox gbox l li.v2x @ l li.v2y @ AddToBox loop
    gbox 3 th @ gbox 2 th @ +w 2 c/ s sec.soundorg ! gbox @ gbox 1 th @ +w 2 c/ s sec.soundorg 8 + !
    s sec.blockbox { bb }
    gbox @ bmaporgy @ -w MAXRADIUS +w 23 sra bmapheight @ 1- min bb !
    gbox 1 th @ bmaporgy @ -w MAXRADIUS -w 23 sra 0 max bb 1 th !
    gbox 3 th @ bmaporgx @ -w MAXRADIUS +w 23 sra bmapwidth @ 1- min bb 3 th !
    gbox 2 th @ bmaporgx @ -w MAXRADIUS -w 23 sra 0 max bb 2 th ! loop ;
create mt-tmp mt-size allot
: doom2-thing? ( type -- f )
  dup 64 >= over 69 <= and over 88 = or over 89 = or over 71 = or swap 84 = or ;
: LoadThings
  maplump 1+ dup lumpdata swap lumplen 10 / { src n }
  n 0 ?do src i 10 * + { s }
    5 0 do s i 2* s16@ mt-tmp i th ! loop
    gamemode commercial <> mt-tmp mt.type @ doom2-thing? and if leave then
    mt-tmp SpawnMapThing loop ;
create mapname 8 allot
: maplumpname ( -- addr u )
  gamemode commercial = if
    s" MAP" mapname swap move gamemap 10 / 48 + mapname 3 + c! gamemap 10 mod 48 + mapname 4 + c! mapname 5
  else [char] E mapname c! gameepisode 48 + mapname 1+ c! [char] M mapname 2 + c! gamemap 48 + mapname 3 + c! mapname 4 then ;
defer S_Start  ' noop is S_Start
defer G_DeathMatchSpawnPlayer ( i -- )
defer level-loaded ' noop is level-loaded
: SetupLevel
  0 to totalkills 0 to totalitems 0 to totalsecret
  4 0 do i player> { p } 0 p pl.killcount ! 0 p pl.secretcount ! 0 p pl.itemcount ! loop
  1 consoleplr pl.viewz !
  S_Start
  InitThinkers
  maplumpname GetNumForName to maplump
  0 to leveltime
  LoadBlockMap LoadVertexes LoadSectors LoadSideDefs LoadLineDefs LoadSubsectors LoadNodes LoadSegs
  maplump 9 + lumpdata to rejectmatrix maplump 9 + lumplen to rejectlen
  GroupLines
  0 to bodyqueslot 0 to numdmstarts
  LoadThings
  deathmatch if 4 0 do i in-game? if 0 i player> pl.mo ! i G_DeathMatchSpawnPlayer then loop then
  0 to iquehead 0 to iquetail
  SpawnSpecials
  level-loaded ;
