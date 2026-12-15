\ rdata.fs - textures, flats, sprite lumps (chapter 03 section 5)
0 value numtextures
0 fld tx.name fld tx.width fld tx.height fld tx.npatch fld tx.patches fld tx.mask
  fld tx.collump fld tx.colofs fld tx.composite fld tx.compsize fld tx.ok constant tx-size
0 fld tp.x fld tp.y fld tp.lump constant tp-size
0 value textures  0 value texturetranslation
: tex> ( i -- tx ) tx-size * textures + ;
: textureheight ( i -- fixed ) tex> tx.height @ 16 lshift ;
0 value pnames 0 value patchlookup
: load-tex { mt tx -- } \ mt = maptexture_t
  mt tx tx.name 8 move
  mt 12 + sw@ tx tx.width !  mt 14 + sw@ tx tx.height !
  mt 20 + sw@ { n } n tx tx.npatch !
  n tp-size * xalloc { p } p tx tx.patches !
  n 0 ?do mt 22 + i 10 * + { mp } p i tp-size * + { q }
    mp sw@ q tp.x ! mp 2 + sw@ q tp.y !  patchlookup mp 4 + sw@ th @ q tp.lump !
    q tp.lump @ -1 = if s" R_InitTextures: Missing patch in texture" fatal then loop
  1 begin dup 2* tx tx.width @ <= while 2* repeat 1- tx tx.mask ! ;
: load-texlump ( lump len first -- count ) { base len first }
  base sl@ { n }
  n 0 ?do base i 1+ 4 * + sl@ dup len > if s" R_InitTextures: bad texture directory" fatal then
    base + first i + tex> load-tex loop n ;
: InitTextures
  s" PNAMES" CacheName drop to pnames
  pnames sl@ { np } np cells xalloc to patchlookup
  np 0 ?do pnames 4 + i 8 * + dup name8len CheckNumForName patchlookup i th ! loop
  s" TEXTURE1" CacheName { t1 l1 } s" TEXTURE2" CheckNumForName { t2 }
  t1 sl@ t2 0>= if t2 lumpdata sl@ + then to numtextures
  numtextures tx-size * xalloc to textures
  t1 l1 0 load-texlump
  t2 0>= if t2 lumpdata t2 lumplen rot load-texlump then drop
  numtextures 1+ cells xalloc to texturetranslation
  numtextures 0 do i texturetranslation i th ! loop ;
create tnamebuf 8 allot
: CheckTextureNumForName ( a u -- n ) \ forward scan, first match wins
  over c@ [char] - = if 2drop 0 exit then
  tnamebuf s>name8 tnamebuf name8up
  numtextures 0 do
    i tex> tx.name @ keybuf ! keybuf 8 bounds do i c@ 0= if i keybuf 8 + over - erase leave then loop
    keybuf name8up keybuf @ tnamebuf @ = if i unloop exit then loop -1 ;
: TextureNumForName ( a u -- n )
  2dup CheckTextureNumForName dup -1 = if drop ." R_TextureNumForName: not found: " type cr 1 (bye) then nip nip ;

0 value firstflat 0 value numflats 0 value flattranslation
: InitFlats
  s" F_START" GetNumForName 1+ to firstflat
  s" F_END" GetNumForName firstflat - to numflats
  numflats 1+ cells xalloc to flattranslation
  numflats 0 do i flattranslation i th ! loop ;
: FlatNumForName ( a u -- n ) GetNumForName firstflat - ;

0 value firstspritelump 0 value numspritelumps
: InitSpriteLumps
  s" S_START" GetNumForName 1+ to firstspritelump
  s" S_END" GetNumForName firstspritelump - to numspritelumps ;
\ spriteframe: rotate, lump[8], flip[8]
0 fld sf.rotate 8 flds sf.lump 8 flds sf.flip constant sf-size
0 value spritedefs  \ per sprite: numframes, frames
create sprtemp sf-size 29 * allot  0 value maxframe
: InstallSpriteLump { lump frame rot flipped -- }
  frame 29 u>= rot 8 u> or if s" R_InstallSpriteLump: Bad frame characters in lump" fatal then
  frame maxframe max to maxframe
  frame sf-size * sprtemp + { f }
  rot 0= if
    f sf.rotate @ 0= if s" R_InitSprites: multiple rot=0 lumps" fatal then
    f sf.rotate @ 1 = if s" R_InitSprites: rotations and a rot=0 lump" fatal then
    0 f sf.rotate ! 8 0 do lump f sf.lump i th ! flipped f sf.flip i th ! loop exit then
  f sf.rotate @ 0= if s" R_InitSprites: rotations and a rot=0 lump" fatal then
  1 f sf.rotate !
  f sf.lump rot 1- th @ -1 <> if s" R_InitSprites: two lumps mapped to it" fatal then
  lump f sf.lump rot 1- th ! flipped f sf.flip rot 1- th ! ;
: InitSprites
  NUMSPRITES 2* cells xalloc to spritedefs
  NUMSPRITES 0 do
    sprtemp sf-size 29 * -1 fill -1 to maxframe
    i sprname ul@ { key }
    numspritelumps 0 do
      i firstspritelump + lump> lu.name { nm }
      nm ul@ key = if
        i nm 4 + c@ 65 - nm 5 + c@ 48 - 0 InstallSpriteLump
        nm 6 + c@ if i nm 6 + c@ 65 - nm 7 + c@ 48 - 1 InstallSpriteLump then
      then loop
    maxframe 0>= if
      maxframe 1+ 0 do i sf-size * sprtemp + { f }
        f sf.rotate @ -1 = if s" R_InitSprites: No patches found for frame" fatal then
        f sf.rotate @ 1 = if 8 0 do f sf.lump i th @ -1 = if s" R_InitSprites: missing rotations" fatal then loop then
      loop
      maxframe 1+ sf-size * dup xalloc { n p } sprtemp p n move
      maxframe 1+ spritedefs i 2* th !  p spritedefs i 2* 1+ th !
    then
  loop ;
