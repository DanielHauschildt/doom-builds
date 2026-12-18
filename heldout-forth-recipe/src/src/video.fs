\ video.fs -- flat pictures, palette, screen output (spec 09 §1, §14)

variable usegamma 0 usegamma !
variable curpalette 0 curpalette !
screen value vbuf
: V_DrawPatch { x y patch -- }
  y patch 6 + pw@ - to y  x patch 4 + pw@ - to x
  patch pw@ { w } patch 2 + pw@ { h }
  x 0< x w + 320 > or y 0< or y h + 200 > or if s" Bad V_DrawPatch" fatal then
  w 0 ?do
    patch 8 + i 4 * + sl@ patch + { col }
    begin col c@ $ff <> while
      vbuf y col c@ + 320 * + x + i + { dest }
      col 1+ c@ 0 ?do col 3 + i + c@ dest c! dest 320 + to dest loop
      col dup 1+ c@ + 4 + to col
    repeat
  loop ;
: V_DrawPatchFlipped { x y patch -- }
  y patch 6 + pw@ - to y  x patch 4 + pw@ - to x
  patch pw@ { w } patch 2 + pw@ { h }
  x 0< x w + 320 > or y 0< or y h + 200 > or if s" Bad V_DrawPatchFlipped" fatal then
  w 0 ?do
    patch 8 + w 1- i - 4 * + sl@ patch + { col }
    begin col c@ $ff <> while
      vbuf y col c@ + 320 * + x + i + { dest }
      col 1+ c@ 0 ?do col 3 + i + c@ dest c! dest 320 + to dest loop
      col dup 1+ c@ + 4 + to col
    repeat
  loop ;
: patch-named ( a u -- patch ) W_GetNumForName patch@ ;
: V_DrawPatchName ( x y a u -- ) patch-named V_DrawPatch ;
: V_DrawRawScreen ( lumpaddr -- ) screen 64000 move ;

\ ---------- RGB conversion ----------
create rgbscreen 64000 3 * allot
: palette-addr ( -- a ) s" PLAYPAL" W_CacheLumpName curpalette @ 768 * + ;
: gamma ( c -- c' ) cells usegamma @ 256 * cells + gammatab + @ $FC and ;
create rgbpal 768 allot
: build-rgbpal palette-addr 768 0 do dup i + c@ gamma rgbpal i + c! loop drop ;
: screen>rgb
  build-rgbpal
  64000 0 do screen i + c@ 3 * rgbpal + rgbscreen i 3 * + 3 move loop ;
create ppmhdr 32 allot
: write-ppm ( a u -- )
  screen>rgb
  w/o bin create-file throw >r
  s\" P6\n320 200\n255\n" r@ write-file throw
  rgbscreen 64000 3 * r@ write-file throw
  r> close-file throw ;
