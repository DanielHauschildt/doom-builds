\ r.fs -- software renderer (spec 09)

0 value viewwidth 0 value viewheight 0 value scaledviewwidth 0 value detailshift
0 value viewwindowx 0 value viewwindowy
0 value centerx 0 value centery 0 value centerxfrac 0 value centeryfrac 0 value projection
0 value pspritescale 0 value pspriteiscale
create ylookup 200 cells allot
create columnofs 320 cells allot
create viewangletox 4096 cells allot
create xtoviewangle 321 cells allot
0 value clipangle
create yslope 200 cells allot
create distscale 320 cells allot
create negonearray 320 cells allot
create screenheightarray 320 cells allot
create scalelight 16 48 * cells allot
create zlight 16 128 * cells allot
create scalelightfixed 48 cells allot
48 constant MAXLIGHTSCALE 128 constant MAXLIGHTZ

0 value viewx 0 value viewy 0 value viewz 0 value viewangle 0 value viewsin 0 value viewcos
0 value extralight 0 value fixedcolormap 0 value viewplayer 0 value viewangleoffset
0 value walllights 0 value spritelights
0 value skytexture 0 value skytexturemid

: @c ( arr i -- v ) cells + @ ;

\ ---------- column and span drawers ----------
0 value dc_x 0 value dc_yl 0 value dc_yh 0 value dc_iscale 0 value dc_texturemid
0 value dc_source 0 value dc_colormap 0 value dc_translation
: col-check dc_x 320 >= dc_yl 0< or dc_yh 200 >= or if s" R_DrawColumn: bad range" fatal then ;
: col-dest ( -- addr ) ylookup dc_yl @c columnofs dc_x @c + ;
: R_DrawColumn
  dc_yh dc_yl - 0< if exit then col-check
  col-dest dc_texturemid dc_yl centery - dc_iscale * + ( dest frac )
  dc_source dc_colormap dc_iscale { src cm step }
  detailshift if
    dc_yh 1+ dc_yl do
      dup 16 rshift 127 and src + c@ cm + c@ 2 pick 2dup c! 1+ c!
      step + swap 320 + swap
    loop
  else
    dc_yh 1+ dc_yl do
      dup 16 rshift 127 and src + c@ cm + c@ 2 pick c!
      step + swap 320 + swap
    loop
  then 2drop ;
: R_DrawTranslatedColumn
  dc_yh dc_yl - 0< if exit then col-check
  col-dest dc_texturemid dc_yl centery - dc_iscale * + ( dest frac )
  dc_yh 1+ dc_yl do
    dup w32 16 sar dc_source + c@ dc_translation + c@ dc_colormap + c@ 2 pick
    detailshift if 2dup c! 1+ c! else c! then
    dc_iscale + swap 320 + swap
  loop 2drop ;
create fuzzoffset
 1 , -1 , 1 , -1 , 1 , 1 , -1 , 1 , 1 , -1 ,
 1 , 1 , 1 , -1 , 1 , 1 , 1 , -1 , -1 , -1 ,
 -1 , 1 , -1 , -1 , 1 , 1 , 1 , 1 , -1 , 1 ,
 -1 , 1 , 1 , -1 , -1 , 1 , 1 , -1 , -1 , -1 ,
 -1 , 1 , 1 , 1 , 1 , -1 , 1 , 1 , -1 , 1 ,
variable fuzzpos 0 fuzzpos !
: fuzz1 ( dest off -- ) over + c@ colormaps @ 6 256 * + + c@ swap c! ;
: R_DrawFuzzColumn
  dc_yl 0= if 1 to dc_yl then
  dc_yh viewheight 1- = if viewheight 2 - to dc_yh then
  dc_yh dc_yl - 0< if exit then col-check
  col-dest
  dc_yh 1+ dc_yl do
    fuzzoffset fuzzpos @ @c 320 * { off }
    dup off fuzz1
    detailshift if dup 1+ off fuzz1 then
    fuzzpos @ 1+ dup 50 = if drop 0 then fuzzpos !
    320 +
  loop drop ;
defer colfunc ' R_DrawColumn is colfunc

0 value ds_y 0 value ds_x1 0 value ds_x2 0 value ds_colormap 0 value ds_source
0 value ds_xfrac 0 value ds_yfrac 0 value ds_xstep 0 value ds_ystep
: pack ( a b -- p ) 6 sar $FFFF and swap 6 sar $FFFF and 16 lshift or ;
: R_DrawSpan
  ds_xfrac ds_yfrac pack ds_xstep ds_ystep pack { pos step }
  ds_source ds_colormap { src cm }
  ylookup ds_y @c columnofs ds_x1 @c +
  detailshift if
    ds_x2 1+ ds_x1 ?do
      pos 26 rshift pos 4 rshift $FC0 and + src + c@ cm + c@ over 2dup c! 1+ c!
      pos step + u32 to pos 2 +
    loop
  else
    ds_x2 1+ ds_x1 ?do
      pos 26 rshift pos 4 rshift $FC0 and + src + c@ cm + c@ over c!
      pos step + u32 to pos 1+
    loop
  then drop ;

\ ---------- view setup ----------
: R_InitTextureMapping
  centerxfrac 3072 ftan fixdiv { focal }
  4096 0 do
    i ftan { t }
    t FRACUNIT 2* > if -1 else t FRACUNIT 2* negate < if viewwidth 1+ else
      t focal fixmul centerxfrac swap - FRACUNIT + 1- 16 sar -1 max viewwidth 1+ min then then
    viewangletox i cells + !
  loop
  viewwidth 1+ 0 do
    0 begin viewangletox over @c i > while 1+ repeat
    ANGLETOFINESHIFT lshift ANG90 - u32 xtoviewangle i cells + !
  loop
  4096 0 do
    viewangletox i @c dup -1 = if drop 0 viewangletox i cells + ! else
      viewwidth 1+ = if viewwidth viewangletox i cells + ! then then
  loop
  xtoviewangle @ to clipangle ;
: R_ExecuteSetViewSize ( blocks detail -- )
  to detailshift
  dup 11 = if drop 320 to scaledviewwidth 200 to viewheight
  else dup 32 * to scaledviewwidth 168 * 10 / -8 and to viewheight then
  scaledviewwidth detailshift rshift to viewwidth
  viewheight 2/ to centery viewwidth 2/ to centerx
  centerx 16 lshift to centerxfrac centery 16 lshift to centeryfrac centerxfrac to projection
  320 scaledviewwidth - 2/ to viewwindowx
  scaledviewwidth 320 = if 0 else 168 viewheight - 2/ then to viewwindowy
  200 0 do screen i viewwindowy + 320 * + ylookup i cells + ! loop
  320 0 do viewwindowx i detailshift lshift + columnofs i cells + ! loop
  R_InitTextureMapping
  FRACUNIT viewwidth * 320 / to pspritescale
  FRACUNIT 320 * viewwidth / to pspriteiscale
  320 0 do viewheight screenheightarray i cells + ! -1 negonearray i cells + ! loop
  viewheight 0 ?do
    i viewheight 2/ - 16 lshift FRACUNIT 2/ + abs32 { dy }
    viewwidth detailshift lshift 2/ FRACUNIT * dy fixdiv yslope i cells + !
  loop
  viewwidth 0 ?do
    xtoviewangle i @c >fine fcos abs32 FRACUNIT swap fixdiv distscale i cells + !
  loop
  16 0 do
    15 i - 2* 32 * 16 / { startmap }
    48 0 do
      startmap i 320 * viewwidth detailshift lshift / 2/ - 0 max 31 min
      256 * colormaps @ + scalelight j 48 * i + cells + !
    loop
  loop ;
: R_InitLightTables
  16 0 do
    15 i - 2* 32 * 16 / { startmap }
    128 0 do
      160 16 lshift i 1+ 20 lshift fixdiv 12 sar
      startmap swap 2/ - 0 max 31 min
      256 * colormaps @ + zlight j 128 * i + cells + !
    loop
  loop ;
: R_PointToAngle ( x y -- a ) viewx viewy 2swap R_PointToAngle2 ;
: R_PointToDist ( x y -- d )
  viewy - w32 abs32 swap viewx - w32 abs32 ( dy dx )
  2dup > if swap then ( small big )
  dup 0= if 2drop 0 exit then
  tuck fixdiv 5 sar tantoangle@ ANG90 + u32 >fine fsin fixdiv ;

\ ---------- planes ----------
128 constant MAXVISPLANES
5 cells 322 cells 2* + constant VP-SIZE
create visplanes MAXVISPLANES 1+ VP-SIZE * allot
visplanes MAXVISPLANES 1+ VP-SIZE * erase
0 value lastvisplane
: vp.height ; : vp.picnum cell+ ; : vp.light 2 cells + ; : vp.minx 3 cells + ; : vp.maxx 4 cells + ;
: vp.top ( x vp -- addr ) swap 6 + cells + ;
: vp.bottom ( x vp -- addr ) swap 6 + 322 + cells + ;
: vp-cleartop ( vp -- ) 5 cells + 322 0 do $ff over ! cell+ loop drop ;
create floorclip 320 cells allot
create ceilingclip 320 cells allot
20480 constant MAXOPENINGS
create openings MAXOPENINGS 8 * cells allot
0 value lastopening
create cachedheight 200 cells allot  cachedheight 200 cells erase
create cacheddistance 200 cells allot cacheddistance 200 cells erase
create cachedxstep 200 cells allot cachedxstep 200 cells erase
create cachedystep 200 cells allot cachedystep 200 cells erase
create spanstart 200 cells allot
0 value basexscale 0 value baseyscale 0 value planeheight 0 value planezlight
0 value floorplane 0 value ceilingplane

: R_ClearPlanes
  viewwidth 0 ?do viewheight floorclip i cells + ! -1 ceilingclip i cells + ! loop
  visplanes to lastvisplane openings to lastopening
  cachedheight 200 cells erase
  viewangle ANG90 - u32 >fine { a }
  a fcos centerxfrac fixdiv to basexscale
  a fsin centerxfrac fixdiv negate w32 to baseyscale ;
: new-visplane ( -- vp )
  lastvisplane visplanes - VP-SIZE / MAXVISPLANES >= if s" R_FindPlane: no more visplanes" fatal then
  lastvisplane dup VP-SIZE + to lastvisplane ;
: R_FindPlane { height pic light -- vp }
  pic skyflatnum @ = if 0 to height 0 to light then
  lastvisplane visplanes ?do
    i vp.height @ height = i vp.picnum @ pic = and i vp.light @ light = and if i unloop exit then
  VP-SIZE +loop
  new-visplane { vp }
  height vp vp.height ! pic vp vp.picnum ! light vp vp.light !
  320 vp vp.minx ! -1 vp vp.maxx ! vp vp-cleartop vp ;
: plane-copy { pl start stop -- vp }
  new-visplane { vp }
  pl vp.height @ vp vp.height ! pl vp.picnum @ vp vp.picnum ! pl vp.light @ vp vp.light !
  start vp vp.minx ! stop vp vp.maxx ! vp vp-cleartop vp ;
: R_CheckPlane { pl start stop -- vp }
  0 0 0 0 { intrl unionl intrh unionh }
  start pl vp.minx @ < if pl vp.minx @ to intrl start to unionl else pl vp.minx @ to unionl start to intrl then
  stop pl vp.maxx @ > if pl vp.maxx @ to intrh stop to unionh else pl vp.maxx @ to unionh stop to intrh then
  intrl begin dup intrh <= while dup pl vp.top @ $ff <> if drop pl start stop plane-copy exit then 1+ repeat drop
  unionl pl vp.minx ! unionh pl vp.maxx ! pl ;
