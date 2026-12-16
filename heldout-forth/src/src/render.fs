\ render.fs - BSP traversal, walls, planes, things (chapter 09 sections 6-11)
0 value viewx 0 value viewy 0 value viewz 0 value viewangle 0 value viewsin 0 value viewcos
0 value viewplayer 0 value extralight 0 value fixedcolormap 0 value framecount
0 value sscount

\ ---- geometry helpers ----
: PointToAngle ( x y -- angle ) 2>r viewx viewy 2r> PointToAngle2 ;
: PointToDist { x y -- d }
  x viewx -w abs32 y viewy -w abs32 2dup < if swap then { dx dy }
  dx 0= if 0 exit then
  dy dx fdiv 5 sra cells tantoangle + @ ANG90 +a 19 rshift cells finesine + @ dx swap fdiv ;
0 value rw_normalangle 0 value rw_distance 0 value rw_angle1
: ScaleFromGlobalAngle { va -- scale }
  ANG90 va viewangle -a +a finesin  ANG90 va rw_normalangle -a +a finesin { sinea sineb }
  projection sineb fmul detailshift lshift s32  rw_distance sinea fmul { num den }
  den num 16 sra > if num den fdiv 64 FRACUNIT * min 256 max else 64 FRACUNIT * then ;
create sidedl 4 cells allot
: PointOnSegSide { x y sg -- side }
  sg sg.v1x @ sidedl ! sg sg.v1y @ sidedl 1 th !
  sg sg.v2x @ sg sg.v1x @ -w sidedl 2 th ! sg sg.v2y @ sg sg.v1y @ -w sidedl 3 th !
  x y sidedl PointOnSide ;

\ ---- planes ----
0 fld vp.height fld vp.picnum fld vp.light fld vp.minx fld vp.maxx 328 + dup constant vp.bot0 328 + constant vp-size
: vp.top ( vp -- addr ) ]] 48 + [[ ; immediate      \ byte arrays [-1..320], pads included: 5 cells, then 2 x 328 bytes
: vp.bottom ( vp -- addr ) ]] 376 + [[ ; immediate
1024 constant maxplanes
create visplanes maxplanes vp-size * allot visplanes maxplanes vp-size * erase
0 value lastvisplane
: vp> ( i -- vp ) vp-size * visplanes + ;
320 64 * constant MAXOPENINGS
create openings MAXOPENINGS 4 * cells allot 0 value lastopening
320 cell-array floorclip 320 cell-array ceilingclip
200 cell-array cachedheight 200 cell-array cacheddistance 200 cell-array cachedxstep 200 cell-array cachedystep
200 cell-array spanstart
0 value basexscale 0 value baseyscale 0 value floorplane 0 value ceilingplane
: ClearPlanes
  viewwidth 0 do viewheight floorclip i th ! -1 ceilingclip i th ! loop
  0 to lastvisplane 0 to lastopening cachedheight 200 cells erase
  viewangle ANG90 -a { a }
  a finecos centerxfrac fdiv to basexscale a finesin centerxfrac fdiv negw to baseyscale ;
: new-plane { h pic light mn mx -- vp }
  lastvisplane maxplanes >= if s" R_DrawPlanes: visplane overflow" fatal then
  lastvisplane vp> { vp } 1 +to lastvisplane
  h vp vp.height ! pic vp vp.picnum ! light vp vp.light ! mn vp vp.minx ! mx vp vp.maxx !
  vp vp.top 320 255 fill vp ;
: FindPlane { h pic light -- vp }
  pic skyflatnum = if 0 to h 0 to light then
  lastvisplane 0 ?do i vp> { vp }
    h vp vp.height @ = if pic vp vp.picnum @ = if light vp vp.light @ = if vp unloop exit then then then loop
  lastvisplane 128 = if s" R_FindPlane: no more visplanes" fatal then
  h pic light 320 -1 new-plane ;
: CheckPlane { pl start stop -- vp }
  start pl vp.minx @ < if pl vp.minx @ start else start pl vp.minx @ then { intrl unionl }
  stop pl vp.maxx @ > if pl vp.maxx @ stop else stop pl vp.maxx @ then { intrh unionh }
  intrl begin dup intrh <= if pl vp.top over + c@ 255 = else false then while 1+ repeat
  intrh > if unionl pl vp.minx ! unionh pl vp.maxx ! pl exit then
  pl vp.height @ pl vp.picnum @ pl vp.light @ start stop new-plane ;

\ ---- walls ----
0 fld ds.x1 fld ds.x2 fld ds.scale1 fld ds.scale2 fld ds.scalestep fld ds.curline fld ds.silhouette
  fld ds.bsil fld ds.tsil fld ds.topclip fld ds.botclip fld ds.masked constant ds-size
256 constant MAXDRAWSEGS
create drawsegs MAXDRAWSEGS ds-size * allot 0 value numds
: ds> ( i -- ds ) ds-size * drawsegs + ;
0 value curline 0 value frontsector 0 value backsector
0 value rw_x 0 value rw_stopx 0 value rw_scale 0 value rw_scalestep 0 value rw_centerangle 0 value rw_offset
0 value rw_midtexturemid 0 value rw_toptexturemid 0 value rw_bottomtexturemid
0 value worldtop 0 value worldbottom 0 value worldhigh 0 value worldlow
0 value topfrac 0 value topstep 0 value bottomfrac 0 value bottomstep
0 value pixhigh 0 value pixhighstep 0 value pixlow 0 value pixlowstep
0 value segtextured 0 value markfloor 0 value markceiling 0 value maskedtexture
0 value toptexture 0 value bottomtexture 0 value midtexture 0 value walllights 0 value maskedtexturecol
: iscale-of ( scale -- iscale ) u32 $ffffffff swap / s32 ;
variable s16tmp
: ->s16 ( n -- n ) s16tmp w! s16tmp sw@ ;
: RenderSegLoop
  rw_x { x }
  begin x rw_stopx < while
    ceilingclip x th floorclip x th { cc fc }
    topfrac 4095 + 12 sra cc @ 1+ max { yl }
    markceiling if
      cc @ 1+ yl 1- fc @ 1- min { top bot }
      top bot <= if top ceilingplane vp.top x + c! bot ceilingplane vp.bottom x + c! then then
    bottomfrac 12 sra fc @ 1- min { yh }
    markfloor if
      yh 1+ cc @ 1+ max fc @ 1- { top bot }
      top bot <= if top floorplane vp.top x + c! bot floorplane vp.bottom x + c! then then
    0 { texcol }
    segtextured if
      rw_centerangle xtoviewangle x th @ +a 19 rshift { an }
      rw_offset finetangent an th @ rw_distance fmul -w 16 sra to texcol
      walllights rw_scale 12 rshift 47 min 0 max th @ to dc_colormap
      x to dc_x rw_scale iscale-of to dc_iscale then
    midtexture if
      yl to dc_yl yh to dc_yh rw_midtexturemid to dc_texturemid
      midtexture texcol GetColumn to dc_source basecol
      viewheight cc ! -1 fc !
    else
      toptexture if
        pixhigh 12 sra pixhigh pixhighstep +w to pixhigh fc @ 1- min { mid }
        mid yl >= if
          yl to dc_yl mid to dc_yh rw_toptexturemid to dc_texturemid
          toptexture texcol GetColumn to dc_source basecol mid cc !
        else yl 1- cc ! then
      else markceiling if yl 1- cc ! then then
      bottomtexture if
        pixlow 4095 + 12 sra pixlow pixlowstep +w to pixlow cc @ 1+ max { mid }
        mid yh <= if
          mid to dc_yl yh to dc_yh rw_bottomtexturemid to dc_texturemid
          bottomtexture texcol GetColumn to dc_source basecol mid fc !
        else yh 1+ fc ! then
      else markfloor if yh 1+ fc ! then then
      maskedtexture if texcol ->s16 maskedtexturecol x th ! then then
    rw_scale rw_scalestep +w to rw_scale topfrac topstep +w to topfrac bottomfrac bottomstep +w to bottomfrac
    x 1+ to x repeat
  x to rw_x ;
: light-row ( lightlevel -- row ) 4 sra extralight + ;
: scalelight-row ( n -- addr ) 0 15 clampi 48 * cells scalelight + ;
: fakecontrast ( n sg -- n' ) { sg }
  sg sg.v1y @ sg sg.v2y @ = if 1- else sg sg.v1x @ sg sg.v2x @ = if 1+ then then ;
: save-clip { src start -- ref } \ snapshot a clip array into the openings pool
  src start th openings lastopening th rw_stopx start - dup >r cells move
  openings lastopening start - th r> +to lastopening ;
: StoreWallRange { start stop -- }
  numds MAXDRAWSEGS = if exit then
  numds ds> { ds }
  curline sg.sidedef @ curline sg.linedef @ { sd ld }
  ML_MAPPED ld li.flags on!
  curline sg.angle @ ANG90 +a to rw_normalangle
  rw_normalangle rw_angle1 -a s32 abs u32 ANG90 min ANG90 swap - { distangle }
  curline sg.v1x @ curline sg.v1y @ PointToDist { hyp }
  hyp distangle finesin fmul to rw_distance
  start dup ds ds.x1 ! to rw_x stop ds ds.x2 ! curline ds ds.curline ! stop 1+ to rw_stopx
  viewangle xtoviewangle start th @ +a ScaleFromGlobalAngle dup ds ds.scale1 ! to rw_scale
  stop start > if
    viewangle xtoviewangle stop th @ +a ScaleFromGlobalAngle dup ds ds.scale2 !
    rw_scale -w stop start - c/ dup ds ds.scalestep ! to rw_scalestep
  else rw_scale ds ds.scale2 ! then
  frontsector backsector { f b }
  f sec.ceilingheight @ viewz -w to worldtop f sec.floorheight @ viewz -w to worldbottom
  0 to midtexture 0 to toptexture 0 to bottomtexture 0 to maskedtexture 0 ds ds.masked !
  b 0= if
    texturetranslation sd sd.midtexture @ th @ to midtexture
    true to markfloor true to markceiling
    ld li.flags @ ML_DONTPEGBOTTOM and if f sec.floorheight @ sd sd.midtexture @ textureheight +w viewz -w
    else worldtop then sd sd.rowoffset @ +w to rw_midtexturemid
    3 ds ds.silhouette ! screenheightarray ds ds.topclip ! negonearray ds ds.botclip !
    MAXINT ds ds.bsil ! MININT ds ds.tsil !
  else
    0 ds ds.topclip ! 0 ds ds.botclip ! 0 { sil }
    f sec.floorheight @ f sec.ceilingheight @ b sec.floorheight @ b sec.ceilingheight @ { ff fc bf bc }
    ff bf > if 1 to sil ff ds ds.bsil ! else bf viewz > if 1 to sil MAXINT ds ds.bsil ! then then
    fc bc < if sil 2 or to sil fc ds ds.tsil ! else bc viewz < if sil 2 or to sil MININT ds ds.tsil ! then then
    bc ff <= if negonearray ds ds.botclip ! MAXINT ds ds.bsil ! sil 1 or to sil then
    bf fc >= if screenheightarray ds ds.topclip ! MININT ds ds.tsil ! sil 2 or to sil then
    sil ds ds.silhouette !
    bc viewz -w to worldhigh bf viewz -w to worldlow
    f sec.ceilingpic @ skyflatnum = b sec.ceilingpic @ skyflatnum = and if worldhigh to worldtop then
    b sec.lightlevel @ f sec.lightlevel @ <> { ldiff }
    worldlow worldbottom <> b sec.floorpic @ f sec.floorpic @ <> or ldiff or to markfloor
    worldhigh worldtop <> b sec.ceilingpic @ f sec.ceilingpic @ <> or ldiff or to markceiling
    bc ff <= bf fc >= or if true to markceiling true to markfloor then
    worldhigh worldtop < if
      texturetranslation sd sd.toptexture @ th @ to toptexture
      ld li.flags @ ML_DONTPEGTOP and if worldtop else bc sd sd.toptexture @ textureheight +w viewz -w then to rw_toptexturemid then
    worldlow worldbottom > if
      texturetranslation sd sd.bottomtexture @ th @ to bottomtexture
      ld li.flags @ ML_DONTPEGBOTTOM and if worldtop else worldlow then to rw_bottomtexturemid then
    rw_toptexturemid sd sd.rowoffset @ +w to rw_toptexturemid
    rw_bottomtexturemid sd sd.rowoffset @ +w to rw_bottomtexturemid
    sd sd.midtexture @ if
      true to maskedtexture
      openings lastopening rw_x - th dup to maskedtexturecol ds ds.masked !
      rw_stopx rw_x - +to lastopening then
  then
  midtexture toptexture or bottomtexture or maskedtexture or to segtextured
  segtextured if
    rw_normalangle rw_angle1 -a { oa }
    oa ANG180 > if 0 oa -a else oa then ANG90 min { oc }
    hyp oc finesin fmul oa ANG180 < if negw then
    sd sd.textureoffset @ +w curline sg.offset @ +w to rw_offset
    ANG90 viewangle +a rw_normalangle -a to rw_centerangle
    fixedcolormap 0= if
      f sec.lightlevel @ light-row curline fakecontrast scalelight-row to walllights
    else scalelightfixed to walllights then then
  f sec.floorheight @ viewz >= if false to markfloor then
  f sec.ceilingheight @ viewz <= f sec.ceilingpic @ skyflatnum <> and if false to markceiling then
  worldtop 4 sra to worldtop worldbottom 4 sra to worldbottom
  centeryfrac 4 sra { cy4 }
  rw_scalestep worldtop fmul negw to topstep  cy4 worldtop rw_scale fmul -w to topfrac
  rw_scalestep worldbottom fmul negw to bottomstep  cy4 worldbottom rw_scale fmul -w to bottomfrac
  b if
    worldhigh 4 sra to worldhigh worldlow 4 sra to worldlow
    worldhigh worldtop < if cy4 worldhigh rw_scale fmul -w to pixhigh rw_scalestep worldhigh fmul negw to pixhighstep then
    worldlow worldbottom > if cy4 worldlow rw_scale fmul -w to pixlow rw_scalestep worldlow fmul negw to pixlowstep then then
  markceiling if ceilingplane rw_x rw_stopx 1- CheckPlane to ceilingplane then
  markfloor if floorplane rw_x rw_stopx 1- CheckPlane to floorplane then
  RenderSegLoop
  ds ds.silhouette @ 2 and maskedtexture or ds ds.topclip @ 0= and if ceilingclip start save-clip ds ds.topclip ! then
  ds ds.silhouette @ 1 and maskedtexture or ds ds.botclip @ 0= and if floorclip start save-clip ds ds.botclip ! then
  maskedtexture if
    ds ds.silhouette @ 2 and 0= if 2 ds ds.silhouette on! MININT ds ds.tsil ! then
    ds ds.silhouette @ 1 and 0= if 1 ds ds.silhouette on! MAXINT ds ds.bsil ! then then
  lastopening MAXOPENINGS 3 * > if s" R_DrawPlanes: opening overflow" fatal then
  1 +to numds ;

\ ---- occlusion list: {first,last} cell pairs ----
create solidsegs 1400 2* cells allot 0 value newend
: sfirst ]] 4 lshift solidsegs + [[ ; immediate
: slast ]] 4 lshift solidsegs + cell+ [[ ; immediate
: ss! { first last n -- } first n sfirst ! last n slast ! ;
: ClearClipSegs -$7fffffff -1 0 ss!  viewwidth $7fffffff 1 ss!  2 to newend ;
: seg-start ( first -- start ) 1- 0 begin 2dup slast @ > while 1+ repeat nip ;
: ClipSolidWallSegment { first last -- }
  first seg-start { start }
  first start sfirst @ < if
    last start sfirst @ 1- < if
      first last StoreWallRange
      start sfirst start 1+ sfirst newend start - 16 * move  1 +to newend
      first last start ss! exit then
    first start sfirst @ 1- StoreWallRange
    first start sfirst ! then
  last start slast @ <= if exit then
  start { next }
  begin last next 1+ sfirst @ 1- >= while
    next slast @ 1+ next 1+ sfirst @ 1- StoreWallRange
    next 1+ to next
    last next slast @ <= if
      next slast @ start slast !
      true
    else false then
  until
  else
    next slast @ 1+ last StoreWallRange last start slast !
  then
  next start = if exit then
  begin next newend <> next 1+ to next while
    start 1+ to start next sfirst start sfirst 16 move repeat
  start 1+ to newend ;
: ClipPassWallSegment { first last -- }
  first seg-start { start }
  first start sfirst @ < if
    last start sfirst @ 1- < if first last StoreWallRange exit then
    first start sfirst @ 1- StoreWallRange then
  last start slast @ <= if exit then
  begin last start 1+ sfirst @ 1- >= while
    start slast @ 1+ start 1+ sfirst @ 1- StoreWallRange
    start 1+ to start
    last start slast @ <= if exit then repeat
  start slast @ 1+ last StoreWallRange ;

\ ---- BSP ----
0 value cx1 0 value cx2
: clip-angles { a1 a2 -- f } \ view angles -> columns cx1,cx2; false when outside the view
  a1 a2 -a { span } a1 viewangle -a a2 viewangle -a { b1 b2 }
  clipangle 2* u32 { ca2 }
  b1 clipangle +a dup ca2 > if ca2 -a span >= if false exit then clipangle to b1 else drop then
  clipangle b2 -a dup ca2 > if ca2 -a span >= if false exit then 0 clipangle -a to b2 else drop then
  b1 ANG90 +a 19 rshift viewangletox swap th @ to cx1
  b2 ANG90 +a 19 rshift viewangletox swap th @ to cx2
  cx1 cx2 <> ;
: AddLine { sg -- }
  sg to curline
  sg sg.v1x @ sg sg.v1y @ PointToAngle sg sg.v2x @ sg sg.v2y @ PointToAngle { a1 a2 }
  a1 a2 -a ANG180 >= if exit then
  a1 to rw_angle1
  a1 a2 clip-angles 0= if exit then
  sg sg.backsector @ dup to backsector frontsector { b f }
  b 0= if cx1 cx2 1- ClipSolidWallSegment exit then
  b sec.ceilingheight @ f sec.floorheight @ <= b sec.floorheight @ f sec.ceilingheight @ >= or if
    cx1 cx2 1- ClipSolidWallSegment exit then
  b sec.ceilingheight @ f sec.ceilingheight @ = b sec.floorheight @ f sec.floorheight @ = and if
    b sec.ceilingpic @ f sec.ceilingpic @ = b sec.floorpic @ f sec.floorpic @ = and
    b sec.lightlevel @ f sec.lightlevel @ = and sg sg.sidedef @ sd.midtexture @ 0= and if exit then then
  cx1 cx2 1- ClipPassWallSegment ;
create checkcoord 3 c, 0 c, 2 c, 1 c, 3 c, 0 c, 2 c, 0 c, 3 c, 1 c, 2 c, 0 c, 0 , -4 allot
  2 c, 0 c, 2 c, 1 c, 0 c, 0 c, 0 c, 0 c, 3 c, 1 c, 3 c, 0 c, 0 c, 0 c, 0 c, 0 c,
  2 c, 0 c, 3 c, 1 c, 2 c, 1 c, 3 c, 1 c, 2 c, 1 c, 3 c, 0 c, 0 c, 0 c, 0 c, 0 c,
: CheckBBox { box -- f }
  viewx box 2 th @ <= if 0 else viewx box 3 th @ < if 1 else 2 then then
  viewy box @ >= if 0 else viewy box 1 th @ > if 4 else 8 then then + { pos }
  pos 5 = if true exit then
  checkcoord pos 4 * + { cc }
  box cc c@ th @ box cc 1+ c@ th @ PointToAngle box cc 2 + c@ th @ box cc 3 + c@ th @ PointToAngle { a1 a2 }
  a1 a2 -a ANG180 >= if true exit then
  a1 a2 clip-angles 0= if false exit then
  cx2 1- { sx2 }
  0 begin dup slast @ sx2 < while 1+ repeat { s }
  cx1 s sfirst @ >= sx2 s slast @ <= and 0= ;

\ ---- things ----
0 fld vs.x1 fld vs.x2 fld vs.gx fld vs.gy fld vs.gz fld vs.gzt fld vs.startfrac fld vs.scale fld vs.xiscale
  fld vs.texturemid fld vs.patch fld vs.colormap fld vs.flags fld vs.done constant vs-size
create vissprites 129 vs-size * allot 0 value numvs  \ entry 128 = overflow sprite
create psvis vs-size allot
0 value spritelights
: vs> ( i -- vs ) vs-size * vissprites + ;
: sprite-frame { spr frame -- sf }
  frame $7fff and { fr }
  spr NUMSPRITES u>= if s" R_ProjectSprite: invalid sprite number" fatal then
  fr spritedefs spr 2* th @ >= if s" R_ProjectSprite: invalid sprite frame" fatal then
  spritedefs spr 2* 1+ th @ fr sf-size * + ;
: sprite-patch ( lump -- patch ) firstspritelump + patch ;
: set-span { vis x1 x2 flip patch isc -- } \ common end of R_ProjectSprite and R_DrawPSprite
  x1 0 max vis vs.x1 ! x2 viewwidth 1- min vis vs.x2 !
  flip if patch pt.width 16 lshift 1- isc negw else 0 isc then { sf xi }
  vis vs.x1 @ x1 > if sf xi vis vs.x1 @ x1 - *w +w to sf then
  sf vis vs.startfrac ! xi vis vs.xiscale ! patch vis vs.patch ! ;
: ProjectSprite { mo -- }
  mo mo.x @ viewx -w mo mo.y @ viewy -w { trx try }
  trx viewcos fmul try viewsin fmul negw -w { tz }
  tz 4 FRACUNIT * < if exit then
  projection tz fdiv { xscale }
  try viewcos fmul trx viewsin fmul negw +w negw { tx }
  tx abs32 tz 2 lshift s32 > if exit then
  mo mo.sprite @ mo mo.frame @ sprite-frame { sf }
  sf sf.rotate @ if
    mo mo.x @ mo mo.y @ PointToAngle mo mo.angle @ -a ANG45 2/ 9 * +a 29 rshift else 0 then { rot1 }
  sf sf.lump rot1 th @ sprite-patch sf sf.flip rot1 th @ { p flip }
  tx p pt.left 16 lshift -w to tx
  centerxfrac tx xscale fmul +w 16 sra { x1 }
  x1 viewwidth > if exit then
  centerxfrac tx p pt.width 16 lshift +w xscale fmul +w 16 sra 1- { x2 }
  x2 0< if exit then
  numvs vs> { vis } numvs 128 < if 1 +to numvs then
  mo mo.flags @ vis vs.flags ! xscale detailshift lshift s32 vis vs.scale !
  mo mo.x @ vis vs.gx ! mo mo.y @ vis vs.gy ! mo mo.z @ vis vs.gz !
  mo mo.z @ p pt.top 16 lshift +w dup vis vs.gzt ! viewz -w vis vs.texturemid !
  vis x1 x2 flip p FRACUNIT xscale fdiv set-span
  mo mo.flags @ MF_SHADOW and if 0 else fixedcolormap if fixedcolormap else
    mo mo.frame @ $8000 and if colormaps else
      spritelights xscale 12 detailshift - rshift 47 min th @ then then then vis vs.colormap ! ;
: AddSprites { sec -- }
  sec sec.validcount @ validcount = if exit then
  validcount sec sec.validcount !
  sec sec.lightlevel @ light-row scalelight-row to spritelights
  sec sec.thinglist @ begin dup while dup ProjectSprite mo.snext @ repeat drop ;
: RSubsector { num -- }
  1 +to sscount
  num ssec> { ss } ss ss.sector @ dup to frontsector { f }
  f sec.floorheight @ viewz < if f sec.floorheight @ f sec.floorpic @ f sec.lightlevel @ FindPlane else 0 then to floorplane
  f sec.ceilingheight @ viewz > f sec.ceilingpic @ skyflatnum = or if
    f sec.ceilingheight @ f sec.ceilingpic @ f sec.lightlevel @ FindPlane else 0 then to ceilingplane
  f AddSprites
  ss ss.firstline @ ss ss.numlines @ over + swap ?do i seg> AddLine loop ;
: RenderBSPNode { num -- }
  num $8000 and if num -1 = if 0 else num $7fff and then RSubsector exit then
  num node> { nd }
  viewx viewy nd PointOnSide { side }
  nd nd.children side th @ recurse
  nd nd.bbox side 1 xor 4 * th CheckBBox if nd nd.children side 1 xor th @ recurse then ;

\ ---- drawing planes ----
0 value planeheight 0 value planezlight
: MapPlane { y x1 x2 -- }
  planeheight cachedheight y th @ <> if
    planeheight cachedheight y th !
    planeheight yslope y th @ fmul dup cacheddistance y th !
    dup basexscale fmul cachedxstep y th ! baseyscale fmul cachedystep y th ! then
  cacheddistance y th @ { dist }
  cachedxstep y th @ to ds_xstep cachedystep y th @ to ds_ystep
  dist distscale x1 th @ fmul { len }
  viewangle xtoviewangle x1 th @ +a { an }
  viewx an finecos len fmul +w to ds_xfrac
  viewy negw an finesin len fmul -w to ds_yfrac
  fixedcolormap ?dup 0= if planezlight dist 20 rshift 127 min th @ then to ds_colormap
  y to ds_y x1 to ds_x1 x2 to ds_x2
  detailshift if DrawSpanLow else DrawSpan then ;
: MakeSpans { x t1 b1 t2 b2 -- }
  begin t1 t2 < t1 b1 <= and while t1 spanstart t1 th @ x 1- MapPlane t1 1+ to t1 repeat
  begin b1 b2 > b1 t1 >= and while b1 spanstart b1 th @ x 1- MapPlane b1 1- to b1 repeat
  begin t2 t1 < t2 b2 <= and while x spanstart t2 th ! t2 1+ to t2 repeat
  begin b2 b1 > b2 t2 >= and while x spanstart b2 th ! b2 1- to b2 repeat ;
: DrawSkyPlane { pl -- }
  pspriteiscale detailshift rshift to dc_iscale colormaps to dc_colormap 100 FRACUNIT * to dc_texturemid
  pl vp.maxx @ 1+ pl vp.minx @ do
    pl vp.top i + c@ to dc_yl pl vp.bottom i + c@ to dc_yh
    dc_yl dc_yh <= if
      i to dc_x skytexture viewangle xtoviewangle i th @ +a 22 rshift GetColumn to dc_source basecol then loop ;
: DrawFlatPlane { pl -- }
  flattranslation pl vp.picnum @ th @ firstflat + lumpdata to ds_source
  pl vp.height @ viewz -w abs32 to planeheight
  pl vp.light @ light-row 0 15 clampi 128 * cells zlight + to planezlight
  pl vp.top pl vp.bottom { t b }
  255 t pl vp.maxx @ 1+ + c! 255 t pl vp.minx @ 1- + c!
  pl vp.maxx @ 2 + pl vp.minx @ do
    i t i 1- + c@ b i 1- + c@ t i + c@ b i + c@ MakeSpans loop ;
: DrawPlanes
  lastvisplane 128 > if s" R_DrawPlanes: visplane overflow" fatal then
  lastopening MAXOPENINGS > if s" R_DrawPlanes: opening overflow" fatal then
  lastvisplane 0 ?do i vp> { pl }
    pl vp.minx @ pl vp.maxx @ <= if
      pl vp.picnum @ skyflatnum = if pl DrawSkyPlane else pl DrawFlatPlane then then loop ;

\ ---- masked drawing ----
0 value sprtopscreen 0 value spryscale 0 value mfloorclip 0 value mceilingclip 0 value postlimit
: DrawMaskedColumn { p -- }
  dc_texturemid { base1 }
  begin p postlimit u< if p c@ 255 <> else false then while
    p c@ p 1+ c@ { td len }
    sprtopscreen spryscale td * +w { topscreen }
    topscreen spryscale len * +w { bottomscreen }
    topscreen $ffff +w 16 sra mceilingclip dc_x th @ 1+ max to dc_yl
    bottomscreen 1 -w 16 sra mfloorclip dc_x th @ 1- min to dc_yh
    dc_yl dc_yh <= if p 3 + to dc_source base1 td 16 lshift -w to dc_texturemid colfunc then
    p len + 4 + to p repeat
  base1 to dc_texturemid ;
: RenderMaskedSegRange { ds x1 x2 -- }
  ds ds.curline @ { sg } sg sg.frontsector @ sg sg.backsector @ { f b }
  texturetranslation sg sg.sidedef @ sd.midtexture @ th @ { tex }
  f sec.lightlevel @ light-row sg fakecontrast scalelight-row to walllights
  ds ds.masked @ { mtc } ds ds.scalestep @ { step }
  ds ds.scale1 @ x1 ds ds.x1 @ - step *w +w to spryscale
  ds ds.botclip @ to mfloorclip ds ds.topclip @ to mceilingclip
  sg sg.linedef @ li.flags @ ML_DONTPEGBOTTOM and if
    f sec.floorheight @ b sec.floorheight @ max tex textureheight +w viewz -w
  else f sec.ceilingheight @ b sec.ceilingheight @ min viewz -w then
  sg sg.sidedef @ sd.rowoffset @ +w to dc_texturemid
  fixedcolormap if fixedcolormap to dc_colormap then
  x2 1+ x1 ?do
    mtc i th @ dup $7fff <> if { tc }
      i to dc_x
      fixedcolormap 0= if walllights spryscale 12 rshift 47 min th @ to dc_colormap then
      centeryfrac dc_texturemid spryscale fmul -w to sprtopscreen
      spryscale iscale-of to dc_iscale
      tex tc GetColumn 3 - { col }
      \ composite columns are raw pixels read as posts: never leave the block
      tex tex> tx.compsize @ col over u< col tex tex> tx.composite @ 3 - u>= and 0= if drop -1 then to postlimit
      col DrawMaskedColumn
      $7fff mtc i th !
    else drop then
    spryscale step +w to spryscale loop ;
: DrawVisSprite { vis -- }
  vis vs.patch @ { p } -1 to postlimit
  vis vs.colormap @ dup to dc_colormap 0= if 1 to colmode else
    vis vs.flags @ $0c000000 and ?dup if 26 rshift 1- 256 * translationtables + to dc_translation 2 to colmode then then
  vis vs.xiscale @ abs32 detailshift rshift to dc_iscale
  vis vs.texturemid @ to dc_texturemid vis vs.scale @ to spryscale
  centeryfrac dc_texturemid spryscale fmul -w to sprtopscreen
  vis vs.startfrac @
  vis vs.x2 @ 1+ vis vs.x1 @ +do
    dup 16 sra { tc }
    tc p pt.width u>= if s" R_DrawSpriteRange: bad texturecolumn" fatal then
    i to dc_x p tc pt.col DrawMaskedColumn
    vis vs.xiscale @ +w loop drop
  0 to colmode ;
320 cell-array clipbot 320 cell-array cliptop
: DrawSprite { spr -- }
  spr vs.x1 @ spr vs.x2 @ { sx1 sx2 }
  sx2 1+ sx1 +do -2 clipbot i th ! -2 cliptop i th ! loop
  spr vs.scale @ { sc }
  numds begin dup while 1- dup ds> { ds }
    ds ds.x1 @ sx2 > ds ds.x2 @ sx1 < or ds ds.silhouette @ 0= ds ds.masked @ 0= and or 0= if
      ds ds.x1 @ sx1 max ds ds.x2 @ sx2 min { r1 r2 }
      ds ds.scale1 @ ds ds.scale2 @ 2dup max { hi } min { lo }
      hi sc < if true else lo sc < if spr vs.gx @ spr vs.gy @ ds ds.curline @ PointOnSegSide 0= else false then then
      if ds ds.masked @ if ds r1 r2 RenderMaskedSegRange then
      else
        ds ds.silhouette @
        spr vs.gz @ ds ds.bsil @ >= if 1 invert and then
        spr vs.gzt @ ds ds.tsil @ <= if 2 invert and then { sil }
        sil 1 and if ds ds.botclip @ { bc } r2 1+ r1 +do clipbot i th dup @ -2 = if bc i th @ swap ! else drop then loop then
        sil 2 and if ds ds.topclip @ { tc } r2 1+ r1 +do cliptop i th dup @ -2 = if tc i th @ swap ! else drop then loop then
      then then
  repeat drop
  sx2 1+ sx1 +do
    clipbot i th dup @ -2 = if viewheight swap ! else drop then
    cliptop i th dup @ -2 = if -1 swap ! else drop then loop
  clipbot to mfloorclip cliptop to mceilingclip
  spr DrawVisSprite ;
: next-sprite ( -- vs|0 ) \ remaining sprite with the strictly smallest scale
  0 MAXINT numvs 0 ?do i vs> { v } v vs.done @ 0= if v vs.scale @ over < if 2drop v v vs.scale @ then then loop drop ;
: DrawPSprite { psp -- }
  psp psp.state @ { st }
  st st.sprite @ st st.frame @ sprite-frame { sf }
  sf sf.lump @ sprite-patch sf sf.flip @ { p flip }
  psp psp.sx @ 160 FRACUNIT * -w p pt.left 16 lshift -w { tx }
  centerxfrac tx pspritescale fmul +w 16 sra { x1 }
  x1 viewwidth > if exit then
  centerxfrac tx p pt.width 16 lshift +w pspritescale fmul +w 16 sra 1- { x2 }
  x2 0< if exit then
  psvis { vis }
  0 vis vs.flags !
  100 FRACUNIT * $8000 + psp psp.sy @ p pt.top 16 lshift -w -w vis vs.texturemid !
  pspritescale detailshift lshift vis vs.scale !
  vis x1 x2 flip p pspriteiscale set-span
  viewplayer pl.powers pw_invisibility th @ { inv }
  inv 128 > inv 8 and or if 0 else fixedcolormap if fixedcolormap else
    st st.frame @ $8000 and if colormaps else spritelights 47 th @ then then then vis vs.colormap !
  vis DrawVisSprite ;
: DrawPlayerSprites
  viewplayer pl.mo @ mo.subsector @ ss.sector @ sec.lightlevel @ light-row scalelight-row to spritelights
  screenheightarray to mfloorclip negonearray to mceilingclip
  2 0 do viewplayer i psprite dup psp.state @ if DrawPSprite else drop then loop ;
: DrawMasked
  numvs 0 ?do 0 i vs> vs.done ! loop
  begin next-sprite dup while 1 over vs.done ! DrawSprite repeat drop
  numds begin dup while 1- dup ds> dup ds.masked @ if dup ds.x1 @ over ds.x2 @ RenderMaskedSegRange else drop then repeat drop
  DrawPlayerSprites ;

: SetupFrame { pl -- }
  pl to viewplayer pl pl.mo @ { mo }
  mo mo.x @ to viewx mo mo.y @ to viewy mo mo.angle @ to viewangle
  pl pl.extralight @ to extralight pl pl.viewz @ to viewz
  viewangle finesin to viewsin viewangle finecos to viewcos 0 to sscount
  pl pl.fixedcolormap @ ?dup if 256 * colormaps + dup to fixedcolormap
    48 0 do dup scalelightfixed i th ! loop drop scalelightfixed to walllights else 0 to fixedcolormap then
  1 +to framecount 1 +to validcount ;
: RenderPlayerView ( pl -- )
  SetupFrame ClearClipSegs 0 to numds ClearPlanes 0 to numvs
  numnodes 1- RenderBSPNode
  DrawPlanes DrawMasked ;
: init-render
  s" COLORMAP" CacheName drop to colormaps
  InitLightTables InitTranslationTables screenblocks detaillevel SetViewSize ;
