\ video.fs - screens, patches, palette (chapter 09 section 2)
320 constant SCREENWIDTH 200 constant SCREENHEIGHT 64000 constant SCREENSIZE
create screenptr 5 cells allot
: init-screens 5 0 do SCREENSIZE xalloc screenptr i th ! loop ;
: screen ( n -- addr ) screenptr swap th @ ;
\ Patches are read with indices that can run up to 127 bytes past a post, so each one
\ is kept in a private buffer followed by zeros.
0 value patchcache
: patch ( lump -- addr )
  patchcache 0= if numlumps 1+ cells xalloc to patchcache then
  dup cells patchcache + { slot } slot @ ?dup if nip exit then
  dup lumplen over lumpdata { len src } drop
  len 8 + 512 + xalloc { buf } src buf len move buf slot ! buf ;
: patch-named ( addr u -- patch ) GetNumForName patch ;
: pt.width ( p -- n ) sw@ ;   : pt.height ( p -- n ) 2 + sw@ ;
: pt.left ( p -- n ) 4 + sw@ ; : pt.top ( p -- n ) 6 + sw@ ;
: pt.col ( p x -- post ) 4 * over + 8 + sl@ + ;
: draw-post { post dst -- } \ copy all posts of a patch column, dst = screen address of row 0
  begin post c@ dup 255 <> while { td }
    post 1+ c@ { len }
    post 3 + dst td 320 * + len 0 ?do over i + c@ over c! 320 + loop 2drop
    post len + 4 + to post repeat drop ;
: DrawPatch { x y scrn p -- }
  y p pt.top - to y  x p pt.left - to x  p pt.width { w }
  x 0< x w + 320 > or y 0< or y p pt.height + 200 > or if exit then
  scrn screen y 320 * + x + { dst }
  w 0 ?do p i pt.col dst i + draw-post loop ;
: DrawPatchFlipped { x y scrn p -- }
  y p pt.top - to y  x p pt.left - to x  p pt.width { w }
  x 0< x w + 320 > or y 0< or y p pt.height + 200 > or if s" Bad V_DrawPatch in V_DrawPatchFlipped" fatal then
  scrn screen y 320 * + x + { dst }
  w 0 ?do p w 1- i - pt.col dst i + draw-post loop ;
: CopyRect { sx sy ss w h dx dy ds -- }
  ss screen sy 320 * + sx + ds screen dy 320 * + dx + { src dst }
  h 0 ?do src i 320 * + dst i 320 * + w move loop ;

0 value playpal 0 value usegamma 0 value curpal
create palrgb 768 allot   \ the 768 displayed RGB bytes
: SetPalette ( n -- ) to curpal  playpal 0= if exit then   \ no palette when running headless
  768 0 do playpal curpal 768 * + i + c@ usegamma 256 * + gammatable swap th @ $FC and palrgb i + c! loop ;
: init-video init-screens s" PLAYPAL" CacheName drop to playpal 0 SetPalette ;
