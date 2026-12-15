\ rdraw.fs - texture columns, view size, column and span drawers (chapter 09 sections 3, 5, 12, 13)
\ ---- texture columns ----
: build-composite { tx -- }
  tx tx.width @ tx tx.height @ { w h }
  w cells xalloc w cells xalloc { cnt ptr } ptr tx tx.colofs !
  0 { csize }
  tx tx.npatch @ 0 ?do tx tx.patches @ i tp-size * + { q }
    q tp.lump @ patch { p } q tp.x @ { x1 }
    x1 p pt.width + w min  x1 0 max  +do
      cnt i th 1+!  p i x1 - pt.col 3 + ptr i th ! loop loop
  w 0 ?do cnt i th @ 0= if ." R_GenerateLookup: column without a patch" cr leave then
    cnt i th @ 1 > if csize ptr i th ! csize h + to csize then loop
  \ bytes after the block model the next zone header (chapter 09 section 3.1)
  csize 7 + -8 and { al }
  al 512 + xalloc 8 + { block }  255 block 3 - c!
  al 40 + block al + l!  1 block al + 16 + l!  $1D4A11 block al + 20 + l!
  block tx tx.composite !  block csize + tx tx.compsize !
  w 0 ?do cnt i th @ 1 > if block ptr i th +! then loop
  tx tx.npatch @ 0 ?do tx tx.patches @ i tp-size * + { q }
    q tp.lump @ patch { p } q tp.x @ { x1 }
    x1 p pt.width + w min  x1 0 max  +do cnt i th @ 1 > if
      p i x1 - pt.col { post }
      begin post c@ 255 <> while
        post c@ q tp.y @ + post 1+ c@ { pos len } len { n }
        pos 0< if n pos + to n 0 to pos then
        pos n + h > if h pos - to n then
        n 0> if post 3 + ptr i th @ pos + n move then
        post len + 4 + to post repeat then loop loop
  cnt free drop  1 tx tx.ok ! ;
: tex-ready ( tex -- tx ) tex> dup tx.ok @ 0= if dup build-composite then ;
: GetColumn ( tex col -- addr ) swap tex-ready { tx } tx tx.mask @ and cells tx tx.colofs @ + @ ;

\ ---- view geometry ----
9 value screenblocks 0 value detaillevel
0 value setblocks 0 value setdetail true value setsizeneeded
0 value scaledviewwidth 0 value viewwidth 0 value viewheight 0 value detailshift
0 value centerx 0 value centery 0 value centerxfrac 0 value centeryfrac 0 value projection
0 value viewwindowx 0 value viewwindowy 0 value viewbase
0 value pspritescale 0 value pspriteiscale 0 value clipangle
4096 cell-array viewangletox  322 cell-array xtoviewangle
200 cell-array yslope 320 cell-array distscale
320 cell-array screenheightarray 320 cell-array negonearray
16 48 * cell-array scalelight 16 128 * cell-array zlight 48 cell-array scalelightfixed
0 value colormaps
create translationtables 768 allot
: clampi ( n lo hi -- n ) rot min max ;

: InitTextureMapping
  centerxfrac finetangent 3072 th @ fdiv { focal }
  4096 0 do finetangent i th @ { ft }
    ft 2 FRACUNIT * > if -1 else ft -2 FRACUNIT * < if viewwidth 1+ else
      centerxfrac ft focal fmul -w $ffff +w 16 sra -1 max viewwidth 1+ min then then
    viewangletox i th ! loop
  viewwidth 1+ 0 do 0 begin dup cells viewangletox + @ i > while 1+ repeat
    19 lshift ANG90 -a xtoviewangle i th ! loop
  4096 0 do viewangletox i th { p } p @ -1 = if 0 p ! else p @ viewwidth 1+ = if viewwidth p ! then then loop
  xtoviewangle @ to clipangle ;
: InitLightTables
  16 0 do 15 i - 4 * { startmap } 128 0 do
    160 FRACUNIT * i 1+ 20 lshift fdiv 12 sra 2/ startmap swap - 0 max 31 min 8 lshift colormaps +
    zlight j 128 * i + th ! loop loop ;
: InitTranslationTables
  256 0 do i i $70 >= i $7f <= and if 15 and then { v }
    i $70 >= i $7f <= and 0<> { g }
    v g if $60 + then translationtables i + c!
    v g if $40 + then translationtables 256 + i + c!
    v g if $20 + then translationtables 512 + i + c! loop ;
: SetViewSize ( blocks detail -- ) to setdetail to setblocks true to setsizeneeded ;
: ExecuteSetViewSize
  false to setsizeneeded
  setblocks 11 = if 320 to scaledviewwidth 200 to viewheight
  else setblocks 32 * to scaledviewwidth setblocks 168 * 10 / -8 and to viewheight then
  setdetail to detailshift
  scaledviewwidth detailshift rshift to viewwidth
  viewheight 2/ to centery viewwidth 2/ to centerx
  centerx 16 lshift to centerxfrac centery 16 lshift to centeryfrac centerxfrac to projection
  320 scaledviewwidth - 2/ to viewwindowx
  scaledviewwidth 320 = if 0 else 168 viewheight - 2/ then to viewwindowy
  0 screen viewwindowy 320 * + viewwindowx + to viewbase
  InitTextureMapping
  FRACUNIT viewwidth * 320 / to pspritescale FRACUNIT 320 * viewwidth / to pspriteiscale
  viewwidth 0 do viewheight screenheightarray i th ! loop
  320 0 do -1 negonearray i th ! loop
  viewheight 0 do
    viewwidth detailshift lshift 2/ FRACUNIT *  i viewheight 2/ - 16 lshift $8000 + abs fdiv yslope i th ! loop
  viewwidth 0 do FRACUNIT xtoviewangle i th @ finecos abs fdiv distscale i th ! loop
  16 0 do 15 i - 4 * { startmap } 48 0 do
    startmap i 320 * viewwidth detailshift lshift / 2/ - 0 max 31 min 8 lshift colormaps +
    scalelight j 48 * i + th ! loop loop ;

\ ---- column drawers ----
0 value dc_colormap 0 value dc_x 0 value dc_yl 0 value dc_yh 0 value dc_iscale 0 value dc_texturemid
0 value dc_source 0 value dc_translation
: colsetup ( -- dest count frac ) \ shared start of the drawers
  dc_yl 320 * viewbase + dc_x detailshift lshift +
  dc_yh dc_yl - 1+
  dc_yl centery - dc_iscale * dc_texturemid + ;
: DrawColumn
  dc_yh dc_yl < if exit then
  dc_source dc_colormap dc_iscale { src cmap step }
  colsetup -rot 320 * over + swap do
    dup 16 rshift 127 and src + c@ cmap + c@ i c!  step +
  320 +loop drop ;
: DrawColumnLow
  dc_yh dc_yl < if exit then
  dc_source dc_colormap dc_iscale { src cmap step }
  colsetup -rot 320 * over + swap do
    dup 16 rshift 127 and src + c@ cmap + c@ dup i c! i 1+ c!  step +
  320 +loop drop ;
: transpix ( frac -- pix ) s32 16 rshift s32 dup 0< if drop 0 else dc_source + c@ then
  dc_translation + c@ dc_colormap + c@ ;
: DrawTranslatedColumn
  dc_yh dc_yl < if exit then
  colsetup -rot 320 * over + swap do dup transpix i c! dc_iscale + 320 +loop drop ;
: DrawTranslatedColumnLow
  dc_yh dc_yl < if exit then
  colsetup -rot 320 * over + swap do dup transpix dup i c! i 1+ c! dc_iscale + 320 +loop drop ;
0 value fuzzpos
: F+ 320 , ; : F- -320 , ;
create fuzzoffset F+ F- F+ F- F+ F+ F-  F+ F+ F- F+ F+ F+ F-  F+ F+ F+ F- F- F- F-
  F+ F- F- F+ F+ F+ F+ F-  F+ F- F+ F+ F- F- F+  F+ F- F- F- F- F+ F+  F+ F+ F- F+ F+ F- F+
: fuzzclamp dc_yl 0= if 1 to dc_yl then dc_yh viewheight 1- = if viewheight 2 - to dc_yh then ;
: fuzzpix { dest map -- } dest fuzzoffset fuzzpos th @ + c@ map + c@ dest c! ;
: DrawFuzzColumn
  fuzzclamp dc_yh dc_yl < if exit then
  colormaps 6 256 * + { map }
  colsetup drop 320 * over + swap do i map fuzzpix
    fuzzpos 1+ dup 50 = if drop 0 then to fuzzpos 320 +loop ;
: DrawFuzzColumnLow
  fuzzclamp dc_yh dc_yl < if exit then
  colormaps 6 256 * + { map }
  colsetup drop 320 * over + swap do i map fuzzpix i 1+ map fuzzpix
    fuzzpos 1+ dup 50 = if drop 0 then to fuzzpos 320 +loop ;

0 value ds_y 0 value ds_x1 0 value ds_x2 0 value ds_colormap 0 value ds_source
0 value ds_xfrac 0 value ds_yfrac 0 value ds_xstep 0 value ds_ystep
: pack ( x y -- p ) u32 6 rshift $ffff and swap 10 lshift $ffff0000 and or ;
: DrawSpan
  ds_source ds_colormap ds_xstep ds_ystep pack { src cmap step }
  ds_xfrac ds_yfrac pack
  ds_y 320 * viewbase + dup ds_x2 + 1+ swap ds_x1 + do
    dup 4 rshift $fc0 and over 26 rshift or src + c@ cmap + c@ i c!  step + u32 loop drop ;
: DrawSpanLow
  ds_source ds_colormap ds_xstep ds_ystep pack { src cmap step }
  ds_xfrac ds_yfrac pack
  ds_y 320 * viewbase + dup ds_x2 1+ 2* + swap ds_x1 2* + do
    dup 4 rshift $fc0 and over 26 rshift or src + c@ cmap + c@ dup i c! i 1+ c!  step + u32 2 +loop drop ;
: basecol detailshift if DrawColumnLow else DrawColumn then ;
0 value colmode \ 0 normal, 1 fuzz, 2 translated
: colfunc colmode case
    0 of basecol endof
    1 of detailshift if DrawFuzzColumnLow else DrawFuzzColumn then endof
    2 of detailshift if DrawTranslatedColumnLow else DrawTranslatedColumn then endof endcase ;

\ ---- view border ----
: FillBackScreen
  scaledviewwidth 320 = if exit then
  gamemode commercial = if s" GRNROCK" else s" FLOOR7_2" then CacheName drop { flat }
  168 0 do 320 0 do flat j 63 and 64 * + i 63 and + c@ 1 screen j 320 * + i + c! loop loop
  viewwindowx viewwindowy { vx vy }
  scaledviewwidth 0 do
    vx i + vy 8 - 1 s" BRDR_T" patch-named DrawPatch
    vx i + vy viewheight + 1 s" BRDR_B" patch-named DrawPatch 8 +loop
  viewheight 0 do
    vx 8 - vy i + 1 s" BRDR_L" patch-named DrawPatch
    vx scaledviewwidth + vy i + 1 s" BRDR_R" patch-named DrawPatch 8 +loop
  vx 8 - vy 8 - 1 s" BRDR_TL" patch-named DrawPatch
  vx scaledviewwidth + vy 8 - 1 s" BRDR_TR" patch-named DrawPatch
  vx 8 - vy viewheight + 1 s" BRDR_BL" patch-named DrawPatch
  vx scaledviewwidth + vy viewheight + 1 s" BRDR_BR" patch-named DrawPatch ;
: VideoErase { ofs n -- } 1 screen ofs + 0 screen ofs + n move ;
: DrawViewBorder
  scaledviewwidth 320 = if exit then
  168 viewheight - 2/ 320 scaledviewwidth - 2/ { top side }
  0 top 320 * side + VideoErase
  viewheight top + 320 * side - top 320 * side + VideoErase
  viewheight 1 +do top i + 320 * side - side 2* VideoErase loop ;
