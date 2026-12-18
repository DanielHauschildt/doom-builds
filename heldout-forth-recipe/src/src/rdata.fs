\ rdata.fs -- screen, colormaps, texture columns, sprite frames (spec 03, 09 §7)

create screen 320 200 * allot  screen 320 200 * erase
variable colormaps

\ ---------- padded lump copies: bytes after the end of a lump read as 0 ----------
variable pcache
: R_InitPatchCache numlumps @ cells alloc0 pcache ! ;
: patch@ { lump -- addr }
  lump cells pcache @ + { slot }
  slot @ ?dup if exit then
  lump lump-size 1024 + alloc0 { buf }
  lump lump-data buf lump lump-size move
  buf slot ! buf ;
: pw@ ( addr -- n ) sw@ ;
: put32 ( n addr -- ) 2dup c! over 8 rshift over 1+ c! over 16 rshift over 2 + c! swap 24 rshift swap 3 + c! ;

\ ---------- textures ----------
variable patchlookup     \ pnames index -> lump
variable tx-collump variable tx-colofs variable tx-compsize variable tx-composite
variable tx-widthmask variable tx-height
: tx@ ( tex var -- addr ) @ swap cells + ;
: texdef ( tex -- addr ) texture# tx.def @ ;
: R_InitPatchLookup
  pnames-lump @ sl@ dup cells alloc0 patchlookup !
  0 ?do pnames-lump @ 4 + i 8 * + 8 W_CheckNumForName i cells patchlookup @ + ! loop ;
: tex-patch ( tex k -- addr ) 10 * 22 + swap texdef + ;
: patch-lump ( pp -- lump ) 4 + pw@ cells patchlookup @ + @ ;
: R_GenerateLookup { tex -- }
  tex texture# tx.width @ { w }
  w cells alloc0 { pc }
  w cells alloc0 { cl } w cells alloc0 { co }
  cl tex tx-collump tx@ ! co tex tx-colofs tx@ !
  tex texture# tx.patchcount @ 0 ?do
    tex i tex-patch { pp }
    pp pw@ { x1 }
    pp patch-lump { lump }
    lump 0< if s" R_GenerateLookup: missing patch" fatal then
    lump lump-data { rp }
    x1 rp pw@ + w min { x2 }
    x2 x1 0 max ?do
      1 pc i cells + +!
      lump cl i cells + !
      rp 8 + i x1 - 4 * + sl@ 3 + co i cells + !
    loop
  loop
  0 { size }
  w 0 ?do
    pc i cells + @ 0= if -1 cl i cells + ! 0 co i cells + ! then
    pc i cells + @ 1 > if -1 cl i cells + ! size co i cells + ! size tex texture# tx.height @ + to size then
  loop
  size tex tx-compsize tx@ !
  pc free throw ;
: R_DrawColumnInCache { patch cache originy cacheheight -- }
  begin patch c@ $ff <> while
    patch 3 + { source } patch 1+ c@ { count } originy patch c@ + { position }
    position 0< if count position + to count 0 to position then
    position count + cacheheight > if cacheheight position - to count then
    count 0> if source cache position + count move then
    patch dup 1+ c@ + 4 + to patch
  repeat ;
: R_GenerateComposite { tex -- buf }
  tex tx-compsize tx@ @ 7 + -8 and { n }
  n 24 + 1024 + alloc0 { buf }
  n 40 + buf n + put32  1 buf n + 16 + put32  $1D4A11 buf n + 20 + put32
  tex texture# tx.width @ { w }
  tex tx-collump tx@ @ { cl } tex tx-colofs tx@ @ { co }
  tex texture# tx.patchcount @ 0 ?do
    tex i tex-patch { pp }
    pp pw@ { x1 } pp 2 + pw@ { oy }
    pp patch-lump patch@ { rp }
    x1 rp pw@ + w min { x2 }
    x2 x1 0 max ?do
      cl i cells + @ 0< if
        rp rp 8 + i x1 - 4 * + sl@ + buf co i cells + @ + oy tex texture# tx.height @ R_DrawColumnInCache
      then
    loop
  loop buf dup tex tx-composite tx@ ! ;
: composite@ ( tex -- buf ) dup tx-composite tx@ @ ?dup if nip else R_GenerateComposite then ;
: R_GetColumn ( tex col -- addr )
  over tx-widthmask tx@ @ and { tex col }
  col cells tex tx-collump tx@ @ + @ { lump }
  col cells tex tx-colofs tx@ @ + @ { ofs }
  lump 0> if lump patch@ ofs + else tex composite@ ofs + then ;
: R_InitTextures
  R_InitPatchLookup
  numtextures @ 1+ cells
  dup alloc0 tx-collump ! dup alloc0 tx-colofs ! dup alloc0 tx-compsize ! dup alloc0 tx-composite !
  dup alloc0 tx-widthmask ! alloc0 tx-height !
  numtextures @ 0 ?do
    i R_GenerateLookup
    1 begin dup 2* i texture# tx.width @ <= while 2* repeat 1- i tx-widthmask tx@ !
    i texture# tx.height @ 16 lshift i tx-height tx@ !
  loop ;
: textureheight ( tex -- fixed ) tx-height tx@ @ ;

\ ---------- sprites ----------
variable firstspritelump variable lastspritelump variable numspritelumps
variable spritewidth variable spriteoffset variable spritetopoffset
: spr@ ( lump var -- addr ) @ swap cells + ;
17 cells constant SPRFRAME-SIZE        \ rotate lump[8] flip[8]
create sprite-defs NUMSPRITES 2 * cells allot   \ numframes frames
create sprtemp 29 SPRFRAME-SIZE * allot
variable maxframe
: R_InstallSpriteLump { lump frame rr flip -- }
  frame 29 >= rr 8 > or if s" R_InstallSpriteLump: bad frame characters" fatal then
  frame maxframe @ max maxframe !
  frame SPRFRAME-SIZE * sprtemp + { f }
  lump firstspritelump @ - to lump
  rr 0= if 0 f ! 8 0 do lump f i 1+ cells + ! flip f i 9 + cells + ! loop exit then
  1 f ! rr 1- to rr
  lump f rr 1+ cells + ! flip f rr 9 + cells + ! ;
: sprname ( i -- a u ) 2 * cells sprnames-tab + 2@str ;
: R_InitSpriteDefs
  NUMSPRITES 0 do
    -1 maxframe ! sprtemp 29 SPRFRAME-SIZE * -1 fill
    lastspritelump @ 1+ firstspritelump @ ?do
      i lump-name drop 4 j sprname drop 4 compare 0= if
        i lump-name drop { nm }
        i nm 4 + c@ [char] A - nm 5 + c@ [char] 0 - 0 R_InstallSpriteLump
        i lump-name nip 6 > if nm 6 + c@ if
          i nm 6 + c@ [char] A - nm 7 + c@ [char] 0 - 1 R_InstallSpriteLump then then
      then
    loop
    maxframe @ 1+ { n }
    n i 2 * cells sprite-defs + !
    n SPRFRAME-SIZE * alloc0 dup i 2 * 1+ cells sprite-defs + !
    sprtemp swap n SPRFRAME-SIZE * move
  loop ;
: sprframe ( sprite frame -- addr )
  over 2 * cells sprite-defs + @ over <= if s" R_ProjectSprite: invalid sprite frame" fatal then
  SPRFRAME-SIZE * swap 2 * 1+ cells sprite-defs + @ + ;
: R_InitSprites
  s" S_START" W_GetNumForName 1+ firstspritelump !
  s" S_END" W_GetNumForName 1- lastspritelump !
  lastspritelump @ firstspritelump @ - 1+ numspritelumps !
  numspritelumps @ cells dup alloc0 spritewidth ! dup alloc0 spriteoffset ! alloc0 spritetopoffset !
  numspritelumps @ 0 ?do
    i firstspritelump @ + lump-data { p }
    p pw@ 16 lshift i spritewidth spr@ !
    p 4 + pw@ 16 lshift i spriteoffset spr@ !
    p 6 + pw@ 16 lshift i spritetopoffset spr@ !
  loop
  R_InitSpriteDefs ;

\ ---------- colormaps, translations ----------
create translationtables 3 256 * allot
: R_InitTranslationTables
  256 0 do
    i $70 >= i $7f <= and if
      $60 i 15 and + translationtables i + c!
      $40 i 15 and + translationtables 256 + i + c!
      $20 i 15 and + translationtables 512 + i + c!
    else
      i translationtables i + c! i translationtables 256 + i + c! i translationtables 512 + i + c!
    then
  loop ;
: R_InitColormaps s" COLORMAP" W_GetNumForName patch@ colormaps ! ;

: R_InitData
  R_InitPatchCache R_InitTextures R_InitSprites R_InitColormaps R_InitTranslationTables ;
