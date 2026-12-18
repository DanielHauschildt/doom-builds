\ r3.fs -- renderer: BSP walk, objects, walls with holes, weapon, whole view (spec 09)

: R_ClipPassWallSegment { first last -- }
  0 begin dup ss.last @ first 1- < while 1+ repeat { start }
  first start ss.first @ < if
    last start ss.first @ 1- < if first last R_StoreWallRange exit then
    first start ss.first @ 1- R_StoreWallRange
  then
  last start ss.last @ <= if exit then
  begin last start 1+ ss.first @ 1- >= while
    start ss.last @ 1+ start 1+ ss.first @ 1- R_StoreWallRange
    start 1+ to start
    last start ss.last @ <= if exit then
  repeat
  start ss.last @ 1+ last R_StoreWallRange ;

: R_AddLine { line -- }
  line to curline
  line seg.v1 @ dup v.x @ swap v.y @ R_PointToAngle { angle1 }
  line seg.v2 @ dup v.x @ swap v.y @ R_PointToAngle { angle2 }
  angle1 angle2 - u32 { span }
  span ANG180 u>= if exit then
  angle1 to rw_angle1
  angle1 viewangle - u32 to angle1 angle2 viewangle - u32 to angle2
  angle1 clipangle + u32 { tspan }
  tspan clipangle 2* u32 u> if
    tspan clipangle 2* - u32 to tspan tspan span u>= if exit then clipangle to angle1 then
  clipangle angle2 - u32 to tspan
  tspan clipangle 2* u32 u> if
    tspan clipangle 2* - u32 to tspan tspan span u>= if exit then clipangle negate u32 to angle2 then
  viewangletox angle1 ANG90 + >fine @c { x1 }
  viewangletox angle2 ANG90 + >fine @c { x2 }
  x1 x2 = if exit then
  line seg.backsector @ to backsector
  backsector 0= if x1 x2 1- R_ClipSolidWallSegment exit then
  backsector sec.ceilingheight @ frontsector sec.floorheight @ <=
  backsector sec.floorheight @ frontsector sec.ceilingheight @ >= or if
    x1 x2 1- R_ClipSolidWallSegment exit then
  backsector sec.ceilingheight @ frontsector sec.ceilingheight @ <>
  backsector sec.floorheight @ frontsector sec.floorheight @ <> or if
    x1 x2 1- R_ClipPassWallSegment exit then
  backsector sec.ceilingpic @ frontsector sec.ceilingpic @ =
  backsector sec.floorpic @ frontsector sec.floorpic @ = and
  backsector sec.lightlevel @ frontsector sec.lightlevel @ = and
  line seg.sidedef @ si.midtexture @ 0= and if exit then
  x1 x2 1- R_ClipPassWallSegment ;

\ checkcoord: boxpos -> 4 bbox indices (top=0 bottom=1 left=2 right=3)
create checkcoord
 3 , 0 , 2 , 1 ,  3 , 0 , 2 , 0 ,  3 , 1 , 2 , 0 ,  0 , 0 , 0 , 0 ,
 2 , 0 , 2 , 1 ,  0 , 0 , 0 , 0 ,  3 , 1 , 3 , 0 ,  0 , 0 , 0 , 0 ,
 2 , 0 , 3 , 1 ,  2 , 1 , 3 , 1 ,  2 , 1 , 3 , 0 ,  0 , 0 , 0 , 0 ,
: R_CheckBBox { bb -- f }
  viewx bb 2 cells + @ <= if 0 else viewx bb 3 cells + @ < if 1 else 2 then then { boxx }
  viewy bb @ >= if 0 else viewy bb cell+ @ > if 1 else 2 then then { boxy }
  boxy 2 lshift boxx + { boxpos }
  boxpos 5 = if true exit then
  boxpos 4 * cells checkcoord + { cc }
  bb cc @ @c bb cc 1 @c @c R_PointToAngle viewangle - u32 { angle1 }
  bb cc 2 @c @c bb cc 3 @c @c R_PointToAngle viewangle - u32 { angle2 }
  angle1 angle2 - u32 { span }
  span ANG180 u>= if true exit then
  angle1 clipangle + u32 { tspan }
  tspan clipangle 2* u32 u> if
    tspan clipangle 2* - u32 to tspan tspan span u>= if false exit then clipangle to angle1 then
  clipangle angle2 - u32 to tspan
  tspan clipangle 2* u32 u> if
    tspan clipangle 2* - u32 to tspan tspan span u>= if false exit then clipangle negate u32 to angle2 then
  viewangletox angle1 ANG90 + >fine @c { sx1 }
  viewangletox angle2 ANG90 + >fine @c { sx2 }
  sx1 sx2 = if false exit then
  sx2 1- to sx2
  0 begin dup ss.last @ sx2 < while 1+ repeat { start }
  sx1 start ss.first @ >= sx2 start ss.last @ <= and if false exit then
  true ;

\ ---------- objects ----------
128 constant MAXVISSPRITES
0
fld vs.x1 fld vs.x2 fld vs.gx fld vs.gy fld vs.gz fld vs.gzt fld vs.startfrac fld vs.scale
fld vs.xiscale fld vs.texturemid fld vs.patch fld vs.colormap fld vs.mobjflags
constant VS-SIZE
create vissprites MAXVISSPRITES 1+ VS-SIZE * allot
0 value vissprite_p
: R_NewVisSprite ( -- vs )
  vissprite_p vissprites MAXVISSPRITES VS-SIZE * + = if vissprite_p exit then
  vissprite_p dup VS-SIZE + to vissprite_p ;
$4000000 constant MF_TRANSSHIFT-1  \ (unused)
$C000000 constant MF_TRANSLATION
$40000 constant MF_SHADOW-FLAG
$8000 constant FF_FULLBRIGHT
$7FFF constant FF_FRAMEMASK
: R_ProjectSprite { thing -- }
  thing m.x @ viewx - w32 { tr_x } thing m.y @ viewy - w32 { tr_y }
  tr_x viewcos fixmul tr_y viewsin fixmul negate w32 - w32 { tz }
  tz 4 FRACUNIT * < if exit then
  projection tz fixdiv { xscale }
  tr_x viewsin fixmul negate w32 tr_y viewcos fixmul + w32 negate w32 { tx }
  tx abs32 tz 2 lshift w32 > if exit then
  thing m.sprite @ thing m.frame @ FF_FRAMEMASK and sprframe { fr }
  0 0 { lump flip }
  fr @ if
    thing m.x @ thing m.y @ R_PointToAngle thing m.angle @ - ANG45 2/ 9 * + u32 29 rshift { rot }
    fr rot 1+ @c to lump fr rot 9 + @c to flip
  else fr 1 @c to lump fr 9 @c to flip then
  tx spriteoffset @ lump @c - w32 to tx
  centerxfrac tx xscale fixmul + w32 16 sar { x1 }
  x1 viewwidth > if exit then
  tx spritewidth @ lump @c + w32 to tx
  centerxfrac tx xscale fixmul + w32 16 sar 1- { x2 }
  x2 0< if exit then
  R_NewVisSprite { vis }
  thing m.flags @ vis vs.mobjflags !
  xscale detailshift lshift w32 vis vs.scale !
  thing m.x @ vis vs.gx ! thing m.y @ vis vs.gy ! thing m.z @ vis vs.gz !
  thing m.z @ spritetopoffset @ lump @c + w32 vis vs.gzt !
  vis vs.gzt @ viewz - w32 vis vs.texturemid !
  x1 0 max vis vs.x1 ! x2 viewwidth 1- min vis vs.x2 !
  FRACUNIT xscale fixdiv { iscale }
  flip if spritewidth @ lump @c 1- vis vs.startfrac ! iscale negate vis vs.xiscale !
  else 0 vis vs.startfrac ! iscale vis vs.xiscale ! then
  vis vs.x1 @ x1 > if vis vs.xiscale @ vis vs.x1 @ x1 - * vis vs.startfrac +! then
  lump vis vs.patch !
  thing m.flags @ MF_SHADOW-FLAG and if 0 else
    fixedcolormap ?dup 0= if
      thing m.frame @ FF_FULLBRIGHT and if colormaps @ else
        spritelights xscale 12 detailshift - sar MAXLIGHTSCALE 1- min @c then
    then then vis vs.colormap ! ;
: R_AddSprites { sec -- }
  sec sec.validcount @ validcount @ = if exit then
  validcount @ sec sec.validcount !
  sec sec.lightlevel @ 4 rshift extralight + 0 max 15 min 48 * cells scalelight + to spritelights
  sec sec.thinglist @ begin ?dup while dup R_ProjectSprite m.snext @ repeat ;

: R_Subsector { num -- }
  num subsector# { sub }
  sub ss.sector @ to frontsector
  frontsector sec.floorheight @ viewz < if
    frontsector sec.floorheight @ frontsector sec.floorpic @ frontsector sec.lightlevel @ R_FindPlane
  else 0 then to floorplane
  frontsector sec.ceilingheight @ viewz > frontsector sec.ceilingpic @ skyflatnum @ = or if
    frontsector sec.ceilingheight @ frontsector sec.ceilingpic @ frontsector sec.lightlevel @ R_FindPlane
  else 0 then to ceilingplane
  frontsector R_AddSprites
  sub ss.numlines @ 0 ?do sub ss.firstline @ i + seg# R_AddLine loop
  newend 32 > if s" R_Subsector: too many closed areas" fatal then ;
: R_RenderBSPNode ( bspnum -- )
  dup NF_SUBSECTOR and if
    dup $FFFF = if drop 0 else NF_SUBSECTOR invert and then R_Subsector exit then
  node# { bsp }
  viewx viewy bsp R_PointOnSide { side }
  bsp nd.child0 side cells + @ recurse
  bsp nd.bb0top side 1 xor 4 * cells + R_CheckBBox if
    bsp nd.child0 side 1 xor cells + @ recurse then ;

\ ---------- drawing objects ----------
-1 value mc-limit
0 value mfloorclip 0 value mceilingclip 0 value spryscale 0 value sprtopscreen
: R_DrawMaskedColumn { column -- }
  dc_texturemid { basetexturemid }
  begin column mc-limit u< while column c@ $ff <> while
    sprtopscreen spryscale column c@ * + w32 { topscreen }
    topscreen spryscale column 1+ c@ * + w32 { bottomscreen }
    topscreen FRACUNIT + 1- w32 16 sar to dc_yl
    bottomscreen 1- w32 16 sar to dc_yh
    dc_yh mfloorclip dc_x @c >= if mfloorclip dc_x @c 1- to dc_yh then
    dc_yl mceilingclip dc_x @c <= if mceilingclip dc_x @c 1+ to dc_yl then
    dc_yl dc_yh <= if
      column 3 + to dc_source
      basetexturemid column c@ 16 lshift - w32 to dc_texturemid
      colfunc
    then
    column dup 1+ c@ + 4 + to column
  repeat then
  basetexturemid to dc_texturemid ;
: R_DrawVisSprite { vis -- }
  firstspritelump @ vis vs.patch @ + patch@ { patch }
  vis vs.colormap @ to dc_colormap
  dc_colormap 0= if ['] R_DrawFuzzColumn is colfunc
  else vis vs.mobjflags @ MF_TRANSLATION and if
    ['] R_DrawTranslatedColumn is colfunc
    translationtables 256 - vis vs.mobjflags @ MF_TRANSLATION and 18 rshift + to dc_translation
  then then
  vis vs.xiscale @ abs detailshift rshift to dc_iscale
  vis vs.texturemid @ to dc_texturemid
  vis vs.startfrac @ { frac }
  vis vs.scale @ to spryscale
  centeryfrac dc_texturemid spryscale fixmul - w32 to sprtopscreen
  vis vs.x2 @ 1+ vis vs.x1 @ ?do
    i to dc_x
    frac 16 sar { tc }
    tc 0< tc patch pw@ >= or if s" R_DrawSpriteRange: bad texturecolumn" fatal then
    patch 8 + tc 4 * + sl@ patch + R_DrawMaskedColumn
    frac vis vs.xiscale @ + to frac
  loop
  ['] R_DrawColumn is colfunc ;

: R_PointOnSegSide { x y line -- side }
  line seg.v1 @ v.x @ { lx } line seg.v1 @ v.y @ { ly }
  line seg.v2 @ v.x @ lx - w32 { ldx } line seg.v2 @ v.y @ ly - w32 { ldy }
  ldx 0= if x lx <= if ldy 0> else ldy 0< then 1 and exit then
  ldy 0= if y ly <= if ldx 0< else ldx 0> then 1 and exit then
  x lx - w32 { dx } y ly - w32 { dy }
  ldy ldx xor dx xor dy xor 0< if ldy dx xor 0< 1 and exit then
  ldy 16 sar dx fixmul { left } dy ldx 16 sar fixmul { right }
  right left < if 0 else 1 then ;

0 value ms-texnum
: R_RenderMaskedSegRange { ds x1 x2 -- }
  ds ds.curline @ to curline
  curline seg.frontsector @ to frontsector curline seg.backsector @ to backsector
  curline seg.sidedef @ si.midtexture @ texlookup to ms-texnum
  frontsector wall-lights
  ds ds.maskedtexturecol @ to maskedtexturecol
  ds ds.scalestep @ to rw_scalestep
  ds ds.scale1 @ x1 ds ds.x1 @ - rw_scalestep * + w32 to spryscale
  ds ds.sprbottomclip @ to mfloorclip ds ds.sprtopclip @ to mceilingclip
  curline seg.linedef @ l.flags @ ML_DONTPEGBOTTOM and if
    frontsector sec.floorheight @ backsector sec.floorheight @ max ms-texnum textureheight + viewz - w32
  else
    frontsector sec.ceilingheight @ backsector sec.ceilingheight @ min viewz - w32
  then curline seg.sidedef @ si.rowoffset @ + w32 to dc_texturemid
  fixedcolormap if fixedcolormap to dc_colormap then
  x2 1+ x1 ?do
    i to dc_x
    maskedtexturecol i @c 32767 <> if
      fixedcolormap 0= if
        walllights spryscale u32 12 rshift MAXLIGHTSCALE 1- min @c to dc_colormap then
      centeryfrac dc_texturemid spryscale fixmul - w32 to sprtopscreen
      spryscale udiv32 to dc_iscale
      ms-texnum maskedtexturecol i @c R_GetColumn 3 - { col }
      \ columns put together from several patches: the strips run inside the composite
      ms-texnum maskedtexturecol i @c over tx-widthmask tx@ @ and cells swap tx-collump tx@ @ + @ 0< if
        ms-texnum composite@ { base }
        col base >= if
          base ms-texnum tx-compsize tx@ @ + to mc-limit col R_DrawMaskedColumn -1 to mc-limit then
      else col R_DrawMaskedColumn then
      32767 maskedtexturecol i cells + !
    then
    spryscale rw_scalestep + w32 to spryscale
  loop ;

create clipbot 320 cells allot
create cliptop 320 cells allot
: R_DrawSprite { spr -- }
  spr vs.x2 @ 1+ spr vs.x1 @ ?do -2 clipbot i cells + ! -2 cliptop i cells + ! loop
  ds_p begin dup drawsegs > while DS-SIZE - { ds }
    ds ds.x1 @ spr vs.x2 @ > ds ds.x2 @ spr vs.x1 @ < or
    ds ds.silhouette @ 0= ds ds.maskedtexturecol @ 0= and or 0= if
      ds ds.x1 @ spr vs.x1 @ max { r1 } ds ds.x2 @ spr vs.x2 @ min { r2 }
      ds ds.scale1 @ ds ds.scale2 @ 2dup > if swap then { lowscale scale }
      scale spr vs.scale @ <
      lowscale spr vs.scale @ < spr vs.gx @ spr vs.gy @ ds ds.curline @ R_PointOnSegSide 0= and or if
        ds ds.maskedtexturecol @ if ds r1 r2 R_RenderMaskedSegRange then
      else
        ds ds.silhouette @ { sil }
        spr vs.gz @ ds ds.bsilheight @ >= if sil SIL_BOTTOM invert and to sil then
        spr vs.gzt @ ds ds.tsilheight @ <= if sil SIL_TOP invert and to sil then
        sil SIL_BOTTOM and if
          r2 1+ r1 ?do clipbot i @c -2 = if ds ds.sprbottomclip @ i @c clipbot i cells + ! then loop then
        sil SIL_TOP and if
          r2 1+ r1 ?do cliptop i @c -2 = if ds ds.sprtopclip @ i @c cliptop i cells + ! then loop then
      then
    then ds
  repeat drop
  spr vs.x2 @ 1+ spr vs.x1 @ ?do
    clipbot i @c -2 = if viewheight clipbot i cells + ! then
    cliptop i @c -2 = if -1 cliptop i cells + ! then
  loop
  clipbot to mfloorclip cliptop to mceilingclip
  spr R_DrawVisSprite ;

create vsorted MAXVISSPRITES cells allot
: R_SortVisSprites ( -- n )
  vissprite_p vissprites - VS-SIZE / { n }
  n 0 ?do vissprites i VS-SIZE * + vsorted i cells + ! loop
  \ stable insertion sort by scale, smallest first
  n 1 max 1 ?do
    vsorted i @c { v } i { k }
    begin k 0> if vsorted k 1- @c vs.scale @ v vs.scale @ > else false then while
      vsorted k 1- @c vsorted k cells + ! k 1- to k repeat
    v vsorted k cells + !
  loop n ;

create avis VS-SIZE allot
: R_DrawPSprite { psp -- }
  psp @ { st }
  st st-sprite @ st st-frame @ FF_FRAMEMASK and sprframe { fr }
  fr 1 @c { lump } fr 9 @c { flip }
  psp 2 cells + @ 160 FRACUNIT * - spriteoffset @ lump @c - w32 { tx }
  centerxfrac tx pspritescale fixmul + w32 16 sar { x1 }
  x1 viewwidth > if exit then
  tx spritewidth @ lump @c + w32 to tx
  centerxfrac tx pspritescale fixmul + w32 16 sar 1- { x2 }
  x2 0< if exit then
  avis { vis }
  0 vis vs.mobjflags !
  100 16 lshift FRACUNIT 2/ + psp 3 cells + @ spritetopoffset @ lump @c - - w32 vis vs.texturemid !
  x1 0 max vis vs.x1 ! x2 viewwidth 1- min vis vs.x2 !
  pspritescale detailshift lshift vis vs.scale !
  flip if pspriteiscale negate vis vs.xiscale ! spritewidth @ lump @c 1- vis vs.startfrac !
  else pspriteiscale vis vs.xiscale ! 0 vis vs.startfrac ! then
  vis vs.x1 @ x1 > if vis vs.xiscale @ vis vs.x1 @ x1 - * vis vs.startfrac +! then
  lump vis vs.patch !
  pw_invisibility viewplayer p.power @ dup 128 > swap 8 and or if 0 else
    fixedcolormap ?dup 0= if
      st st-frame @ FF_FULLBRIGHT and if colormaps @ else spritelights MAXLIGHTSCALE 1- @c then
    then then vis vs.colormap !
  vis R_DrawVisSprite ;
: R_DrawPlayerSprites
  viewplayer p.mo @ m.subsector @ ss.sector @ sec.lightlevel @ 4 rshift extralight + 0 max 15 min
  48 * cells scalelight + to spritelights
  screenheightarray to mfloorclip negonearray to mceilingclip
  2 0 do i viewplayer p.psp dup @ if R_DrawPSprite else drop then loop ;
: R_DrawMasked
  R_SortVisSprites 0 ?do vsorted i @c R_DrawSprite loop
  ds_p begin dup drawsegs > while DS-SIZE -
    dup ds.maskedtexturecol @ if dup dup ds.x1 @ over ds.x2 @ R_RenderMaskedSegRange then
  repeat drop
  viewangleoffset 0= if R_DrawPlayerSprites then ;

: R_SetupFrame { player -- }
  player to viewplayer
  player p.mo @ m.x @ to viewx player p.mo @ m.y @ to viewy
  player p.mo @ m.angle @ viewangleoffset + u32 to viewangle
  player p.extralight @ to extralight
  player p.viewz @ to viewz
  viewangle >fine dup fsin to viewsin fcos to viewcos
  player p.fixedcolormap @ ?dup if
    256 * colormaps @ + to fixedcolormap
    48 0 do fixedcolormap scalelightfixed i cells + ! loop
    scalelightfixed to walllights
  else 0 to fixedcolormap then
  validcount 1+! ;
: R_RenderPlayerView ( player -- )
  R_SetupFrame
  R_ClearClipSegs
  drawsegs to ds_p
  R_ClearPlanes
  vissprites to vissprite_p
  numnodes @ 1- dup 0< if drop $FFFF then R_RenderBSPNode
  R_DrawPlanes
  R_DrawMasked ;

\ ---------- init ----------
9 value setblocks 0 value setdetail true value setsizeneeded
: R_SetViewSize ( blocks detail -- ) to setdetail to setblocks true to setsizeneeded ;
: R_Init
  R_InitData R_InitLightTables
  setblocks setdetail R_ExecuteSetViewSize false to setsizeneeded ;
