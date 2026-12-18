\ r2.fs -- renderer: drawing planes, walls, BSP walk, objects, weapon (spec 09)

: R_MapPlane { y x1 x2 -- }
  0 { distance }
  planeheight cachedheight y @c <> if
    planeheight cachedheight y cells + !
    planeheight yslope y @c fixmul dup to distance cacheddistance y cells + !
    distance basexscale fixmul dup to ds_xstep cachedxstep y cells + !
    distance baseyscale fixmul dup to ds_ystep cachedystep y cells + !
  else
    cacheddistance y @c to distance cachedxstep y @c to ds_xstep cachedystep y @c to ds_ystep
  then
  distance distscale x1 @c fixmul { length }
  viewangle xtoviewangle x1 @c + u32 >fine { a }
  viewx a fcos length fixmul + w32 to ds_xfrac
  viewy negate a fsin length fixmul - w32 to ds_yfrac
  fixedcolormap if fixedcolormap else
    distance u32 20 rshift MAXLIGHTZ 1- min cells planezlight + @ then to ds_colormap
  y to ds_y x1 to ds_x1 x2 to ds_x2 R_DrawSpan ;
: R_MakeSpans { x t1 b1 t2 b2 -- }
  begin t1 t2 < t1 b1 <= and while t1 spanstart t1 @c x 1- R_MapPlane t1 1+ to t1 repeat
  begin b1 b2 > b1 t1 >= and while b1 spanstart b1 @c x 1- R_MapPlane b1 1- to b1 repeat
  begin t2 t1 < t2 b2 <= and while x spanstart t2 cells + ! t2 1+ to t2 repeat
  begin b2 b1 > b2 t2 >= and while x spanstart b2 cells + ! b2 1- to b2 repeat ;
: R_DrawPlanes
  lastopening openings - 1 cells / MAXOPENINGS > if s" R_DrawPlanes: opening overflow" fatal then
  lastvisplane visplanes ?do
    i { pl }
    pl vp.minx @ pl vp.maxx @ <= if
      pl vp.picnum @ skyflatnum @ = if
        pspriteiscale detailshift rshift to dc_iscale colormaps @ to dc_colormap
        skytexturemid to dc_texturemid
        pl vp.maxx @ 1+ pl vp.minx @ ?do
          i pl vp.top @ to dc_yl i pl vp.bottom @ to dc_yh
          dc_yl dc_yh <= if
            i to dc_x
            skytexture viewangle xtoviewangle i @c + u32 22 rshift R_GetColumn to dc_source
            R_DrawColumn
          then
        loop
      else
        firstflat @ flattranslation @ pl vp.picnum @ @c + lump-data to ds_source
        pl vp.height @ viewz - w32 abs32 to planeheight
        pl vp.light @ 4 rshift extralight + 0 max 15 min 128 * cells zlight + to planezlight
        $ff pl vp.maxx @ 1+ pl vp.top ! $ff pl vp.minx @ 1- pl vp.top !
        pl vp.maxx @ 2 + pl vp.minx @ ?do
          i  i 1- pl vp.top @ i 1- pl vp.bottom @ i pl vp.top @ i pl vp.bottom @ R_MakeSpans
        loop
      then
    then
  VP-SIZE +loop ;

\ ---------- draw segs ----------
256 constant MAXDRAWSEGS
0
fld ds.curline fld ds.x1 fld ds.x2 fld ds.scale1 fld ds.scale2 fld ds.scalestep fld ds.silhouette
fld ds.bsilheight fld ds.tsilheight fld ds.sprtopclip fld ds.sprbottomclip fld ds.maskedtexturecol
constant DS-SIZE
create drawsegs MAXDRAWSEGS 1+ DS-SIZE * allot
0 value ds_p
1 constant SIL_BOTTOM 2 constant SIL_TOP 3 constant SIL_BOTH

0 value curline 0 value sidedef 0 value linedef 0 value frontsector 0 value backsector
0 value rw_x 0 value rw_stopx 0 value rw_centerangle 0 value rw_offset 0 value rw_distance
0 value rw_scale 0 value rw_scalestep 0 value rw_midtexturemid 0 value rw_toptexturemid
0 value rw_bottomtexturemid 0 value rw_normalangle 0 value rw_angle1
0 value worldtop 0 value worldbottom 0 value worldhigh 0 value worldlow
0 value pixhigh 0 value pixlow 0 value pixhighstep 0 value pixlowstep
0 value topfrac 0 value topstep 0 value bottomfrac 0 value bottomstep
0 value maskedtexturecol 0 value segtextured 0 value markfloor 0 value markceiling
0 value maskedtexture 0 value toptexture 0 value bottomtexture 0 value midtexture

: R_ScaleFromGlobalAngle ( visangle -- scale )
  dup viewangle - ANG90 + u32 >fine fsin { sinea }
  rw_normalangle - ANG90 + u32 >fine fsin { sineb }
  projection sineb fixmul detailshift lshift w32 { num }
  rw_distance sinea fixmul { den }
  den num 16 sar > if
    num den fixdiv dup 64 FRACUNIT * > if drop 64 FRACUNIT * else 256 max then
  else 64 FRACUNIT * then ;
: texlookup ( side-field-value -- tex ) cells texturetranslation @ + @ ;
: wall-lights ( sector -- )
  sec.lightlevel @ 4 rshift extralight + { ln }
  curline seg.v1 @ v.y @ curline seg.v2 @ v.y @ = if ln 1- to ln else
    curline seg.v1 @ v.x @ curline seg.v2 @ v.x @ = if ln 1+ to ln then then
  ln 0 max 15 min 48 * cells scalelight + to walllights ;
: fc ( arr x -- addr ) cells + ;
: udiv32 ( n -- q ) u32 ?dup 0= if MAXINT exit then >r $FFFFFFFF 0 r> um/mod nip w32 ;
: R_RenderSegLoop
  0 0 0 0 0 { yl yh top bottom texturecolumn }
  begin rw_x rw_stopx < while
    topfrac 4095 + w32 12 sar ceilingclip rw_x @c 1+ max to yl
    markceiling if
      ceilingclip rw_x @c 1+ to top yl 1- floorclip rw_x @c 1- min to bottom
      top bottom <= if top rw_x ceilingplane vp.top ! bottom rw_x ceilingplane vp.bottom ! then
    then
    bottomfrac 12 sar floorclip rw_x @c 1- min to yh
    markfloor if
      yh 1+ ceilingclip rw_x @c 1+ max to top floorclip rw_x @c 1- to bottom
      top bottom <= if top rw_x floorplane vp.top ! bottom rw_x floorplane vp.bottom ! then
    then
    segtextured if
      rw_centerangle xtoviewangle rw_x @c + u32 >fine ftan rw_distance fixmul
      rw_offset swap - w32 16 sar to texturecolumn
      rw_scale u32 12 rshift MAXLIGHTSCALE 1- min cells walllights + @ to dc_colormap
      rw_x to dc_x rw_scale udiv32 to dc_iscale
    then
    midtexture if
      yl to dc_yl yh to dc_yh rw_midtexturemid to dc_texturemid
      midtexture texturecolumn R_GetColumn to dc_source colfunc
      viewheight ceilingclip rw_x fc ! -1 floorclip rw_x fc !
    else
      toptexture if
        pixhigh 12 sar floorclip rw_x @c 1- min { mid }
        pixhigh pixhighstep + w32 to pixhigh
        mid yl >= if
          yl to dc_yl mid to dc_yh rw_toptexturemid to dc_texturemid
          toptexture texturecolumn R_GetColumn to dc_source colfunc
          mid w16 ceilingclip rw_x fc !
        else yl 1- w16 ceilingclip rw_x fc ! then
      else markceiling if yl 1- w16 ceilingclip rw_x fc ! then then
      bottomtexture if
        pixlow 4095 + w32 12 sar ceilingclip rw_x @c 1+ max { mid }
        pixlow pixlowstep + w32 to pixlow
        mid yh <= if
          mid to dc_yl yh to dc_yh rw_bottomtexturemid to dc_texturemid
          bottomtexture texturecolumn R_GetColumn to dc_source colfunc
          mid w16 floorclip rw_x fc !
        else yh 1+ w16 floorclip rw_x fc ! then
      else markfloor if yh 1+ w16 floorclip rw_x fc ! then then
      maskedtexture if texturecolumn w16 maskedtexturecol rw_x fc ! then
    then
    rw_scale rw_scalestep + w32 to rw_scale
    topfrac topstep + w32 to topfrac
    bottomfrac bottomstep + w32 to bottomfrac
    rw_x 1+ to rw_x
  repeat ;

: R_StoreWallRange { start stop -- }
  ds_p drawsegs MAXDRAWSEGS DS-SIZE * + = if exit then
  curline seg.sidedef @ to sidedef curline seg.linedef @ to linedef
  linedef l.flags @ ML_MAPPED or linedef l.flags !
  curline seg.angle @ ANG90 + u32 to rw_normalangle
  rw_normalangle rw_angle1 - w32 abs u32 ANG90 min { offsetangle }
  ANG90 offsetangle - u32 { distangle }
  curline seg.v1 @ dup v.x @ swap v.y @ R_PointToDist { hyp }
  hyp distangle >fine fsin fixmul to rw_distance
  start dup ds_p ds.x1 ! to rw_x stop ds_p ds.x2 ! curline ds_p ds.curline ! stop 1+ to rw_stopx
  viewangle xtoviewangle start @c + u32 R_ScaleFromGlobalAngle dup to rw_scale ds_p ds.scale1 !
  stop start > if
    viewangle xtoviewangle stop @c + u32 R_ScaleFromGlobalAngle ds_p ds.scale2 !
    ds_p ds.scale2 @ rw_scale - w32 stop start - s/ dup to rw_scalestep ds_p ds.scalestep !
  else ds_p ds.scale1 @ ds_p ds.scale2 ! then
  frontsector sec.ceilingheight @ viewz - w32 to worldtop
  frontsector sec.floorheight @ viewz - w32 to worldbottom
  0 to midtexture 0 to toptexture 0 to bottomtexture 0 to maskedtexture 0 ds_p ds.maskedtexturecol !
  backsector 0= if
    sidedef si.midtexture @ texlookup to midtexture
    true to markfloor true to markceiling
    linedef l.flags @ ML_DONTPEGBOTTOM and if
      frontsector sec.floorheight @ sidedef si.midtexture @ textureheight + viewz - w32
    else worldtop then
    sidedef si.rowoffset @ + w32 to rw_midtexturemid
    SIL_BOTH ds_p ds.silhouette ! screenheightarray ds_p ds.sprtopclip ! negonearray ds_p ds.sprbottomclip !
    MAXINT ds_p ds.bsilheight ! MININT ds_p ds.tsilheight !
  else
    0 ds_p ds.sprtopclip ! 0 ds_p ds.sprbottomclip ! 0 ds_p ds.silhouette !
    frontsector sec.floorheight @ backsector sec.floorheight @ > if
      SIL_BOTTOM ds_p ds.silhouette ! frontsector sec.floorheight @ ds_p ds.bsilheight !
    else backsector sec.floorheight @ viewz > if
      SIL_BOTTOM ds_p ds.silhouette ! MAXINT ds_p ds.bsilheight ! then then
    frontsector sec.ceilingheight @ backsector sec.ceilingheight @ < if
      ds_p ds.silhouette @ SIL_TOP or ds_p ds.silhouette ! frontsector sec.ceilingheight @ ds_p ds.tsilheight !
    else backsector sec.ceilingheight @ viewz < if
      ds_p ds.silhouette @ SIL_TOP or ds_p ds.silhouette ! MININT ds_p ds.tsilheight ! then then
    backsector sec.ceilingheight @ frontsector sec.floorheight @ <= if
      negonearray ds_p ds.sprbottomclip ! MAXINT ds_p ds.bsilheight !
      ds_p ds.silhouette @ SIL_BOTTOM or ds_p ds.silhouette ! then
    backsector sec.floorheight @ frontsector sec.ceilingheight @ >= if
      screenheightarray ds_p ds.sprtopclip ! MININT ds_p ds.tsilheight !
      ds_p ds.silhouette @ SIL_TOP or ds_p ds.silhouette ! then
    backsector sec.ceilingheight @ viewz - w32 to worldhigh
    backsector sec.floorheight @ viewz - w32 to worldlow
    frontsector sec.ceilingpic @ skyflatnum @ = backsector sec.ceilingpic @ skyflatnum @ = and if
      worldhigh to worldtop then
    worldlow worldbottom <> backsector sec.floorpic @ frontsector sec.floorpic @ <> or
    backsector sec.lightlevel @ frontsector sec.lightlevel @ <> or to markfloor
    worldhigh worldtop <> backsector sec.ceilingpic @ frontsector sec.ceilingpic @ <> or
    backsector sec.lightlevel @ frontsector sec.lightlevel @ <> or to markceiling
    backsector sec.ceilingheight @ frontsector sec.floorheight @ <=
    backsector sec.floorheight @ frontsector sec.ceilingheight @ >= or if
      true to markceiling true to markfloor then
    worldhigh worldtop < if
      sidedef si.toptexture @ texlookup to toptexture
      linedef l.flags @ ML_DONTPEGTOP and if worldtop else
        backsector sec.ceilingheight @ sidedef si.toptexture @ textureheight + viewz - w32 then
      to rw_toptexturemid
    then
    worldlow worldbottom > if
      sidedef si.bottomtexture @ texlookup to bottomtexture
      linedef l.flags @ ML_DONTPEGBOTTOM and if worldtop else worldlow then to rw_bottomtexturemid
    then
    rw_toptexturemid sidedef si.rowoffset @ + w32 to rw_toptexturemid
    rw_bottomtexturemid sidedef si.rowoffset @ + w32 to rw_bottomtexturemid
    sidedef si.midtexture @ if
      true to maskedtexture
      lastopening rw_x cells - dup to maskedtexturecol ds_p ds.maskedtexturecol !
      lastopening rw_stopx rw_x - cells + to lastopening
    then
  then
  midtexture toptexture or bottomtexture or maskedtexture or to segtextured
  segtextured if
    rw_normalangle rw_angle1 - u32 { oa }
    oa ANG180 u> if oa negate u32 to oa then
    oa ANG90 u> if ANG90 to oa then
    hyp oa >fine fsin fixmul to rw_offset
    rw_normalangle rw_angle1 - u32 ANG180 u< if rw_offset negate w32 to rw_offset then
    rw_offset sidedef si.textureoffset @ + curline seg.offset @ + w32 to rw_offset
    ANG90 viewangle + rw_normalangle - u32 to rw_centerangle
    fixedcolormap 0= if frontsector wall-lights then
  then
  frontsector sec.floorheight @ viewz >= if false to markfloor then
  frontsector sec.ceilingheight @ viewz <= frontsector sec.ceilingpic @ skyflatnum @ <> and if
    false to markceiling then
  worldtop 4 sar to worldtop worldbottom 4 sar to worldbottom
  rw_scalestep worldtop fixmul negate w32 to topstep
  centeryfrac 4 sar worldtop rw_scale fixmul - w32 to topfrac
  rw_scalestep worldbottom fixmul negate w32 to bottomstep
  centeryfrac 4 sar worldbottom rw_scale fixmul - w32 to bottomfrac
  backsector if
    worldhigh 4 sar to worldhigh worldlow 4 sar to worldlow
    worldhigh worldtop < if
      centeryfrac 4 sar worldhigh rw_scale fixmul - w32 to pixhigh
      rw_scalestep worldhigh fixmul negate w32 to pixhighstep then
    worldlow worldbottom > if
      centeryfrac 4 sar worldlow rw_scale fixmul - w32 to pixlow
      rw_scalestep worldlow fixmul negate w32 to pixlowstep then
  then
  markceiling if ceilingplane rw_x rw_stopx 1- R_CheckPlane to ceilingplane then
  markfloor if floorplane rw_x rw_stopx 1- R_CheckPlane to floorplane then
  R_RenderSegLoop
  ds_p ds.silhouette @ SIL_TOP and maskedtexture or ds_p ds.sprtopclip @ 0= and if
    ceilingclip start cells + lastopening rw_stopx start - cells move
    lastopening start cells - ds_p ds.sprtopclip !
    lastopening rw_stopx start - cells + to lastopening then
  ds_p ds.silhouette @ SIL_BOTTOM and maskedtexture or ds_p ds.sprbottomclip @ 0= and if
    floorclip start cells + lastopening rw_stopx start - cells move
    lastopening start cells - ds_p ds.sprbottomclip !
    lastopening rw_stopx start - cells + to lastopening then
  maskedtexture ds_p ds.silhouette @ SIL_TOP and 0= and if
    ds_p ds.silhouette @ SIL_TOP or ds_p ds.silhouette ! MININT ds_p ds.tsilheight ! then
  maskedtexture ds_p ds.silhouette @ SIL_BOTTOM and 0= and if
    ds_p ds.silhouette @ SIL_BOTTOM or ds_p ds.silhouette ! MAXINT ds_p ds.bsilheight ! then
  ds_p DS-SIZE + to ds_p ;

\ ---------- BSP ----------
create solidsegs 512 cells allot
0 value newend   \ index into solidsegs (pairs)
: ss.first ( i -- addr ) 2* cells solidsegs + ;
: ss.last ( i -- addr ) 2* 1+ cells solidsegs + ;
: R_ClearClipSegs
  -2147483647 0 ss.first ! -1 0 ss.last !
  viewwidth 1 ss.first ! 2147483647 1 ss.last ! 2 to newend ;
: R_ClipSolidWallSegment { first last -- }
  0 begin dup ss.last @ first 1- < while 1+ repeat { start }
  first start ss.first @ < if
    last start ss.first @ 1- < if
      first last R_StoreWallRange
      newend { next } newend 1+ to newend
      begin next start <> while next 1- ss.first @ next ss.first ! next 1- ss.last @ next ss.last ! next 1- to next repeat
      first next ss.first ! last next ss.last ! exit
    then
    first start ss.first @ 1- R_StoreWallRange first start ss.first !
  then
  last start ss.last @ <= if exit then
  start false { next done }
  begin done 0= last next 1+ ss.first @ 1- >= and while
    next ss.last @ 1+ next 1+ ss.first @ 1- R_StoreWallRange
    next 1+ to next
    last next ss.last @ <= if next ss.last @ start ss.last ! true to done then
  repeat
  done 0= if next ss.last @ 1+ last R_StoreWallRange last start ss.last ! then
  next start = if exit then
  begin next newend <> next 1+ to next while
    start 1+ to start next ss.first @ start ss.first ! next ss.last @ start ss.last !
  repeat start 1+ to newend ;
