\ version.fs - game mode / mission / version detection (chapter 16)
0 constant ms-doom 1 constant ms-doom2 2 constant ms-tnt 3 constant ms-plut 4 constant ms-chex 5 constant ms-hacx
create gvarg 16 allot 0 value gvarglen
: lower ( c -- c' ) dup [char] A >= over [char] Z <= and if 32 + then ;
: istr= { a u b v -- f } u v <> if false exit then u 0 ?do a i + c@ lower b i + c@ lower <> if false unloop exit then loop true ;
: filename ( a u -- a' u' ) begin 2dup s" /" search while 1 /string 2nip repeat 2drop ;
: has-lump ( a u -- f ) CheckNumForName 0> ;
: identify-iwad { a u -- }
  a u filename { b v } -1 to gamemission
  b v s" doom2.wad" istr= b v s" doom2f.wad" istr= or b v s" freedoom2.wad" istr= or b v s" freedm.wad" istr= or if ms-doom2 to gamemission then
  b v s" plutonia.wad" istr= if ms-plut to gamemission then
  b v s" tnt.wad" istr= if ms-tnt to gamemission then
  b v s" doom.wad" istr= b v s" doom1.wad" istr= or b v s" freedoom1.wad" istr= or if ms-doom to gamemission then
  b v s" chex.wad" istr= if ms-chex to gamemission then
  b v s" hacx.wad" istr= if ms-hacx to gamemission then
  gamemission -1 = if
    numlumps 0 do i lump> lu.name @ { k } keybuf 8 erase s" MAP01" keybuf swap move k keybuf @ = if ms-doom2 to gamemission leave then
      keybuf 8 erase s" E1M1" keybuf swap move k keybuf @ = if ms-doom to gamemission leave then loop then
  gamemission -1 = if s" Unknown or invalid IWAD file." fatal then
  gamemission ms-doom = gamemission ms-chex = or if
    s" E4M1" has-lump if retail else s" E3M1" has-lump if registered else shareware then then
  else commercial then to gamemode ;
: demo-version ( -- v )
  s" DEMO1" s" DEMO2" s" DEMO3" 3 0 do { a u } a u has-lump if a u CacheName drop c@ { v }
    v 4 <= if exe_doom_1_2 else v case 106 of exe_doom_1_666 endof 107 of exe_doom_1_7 endof 108 of exe_doom_1_8 endof
      109 of exe_doom_1_9 endof -1 swap endcase then
    dup -1 <> if 2 i - 0 ?do >r 2drop r> loop unloop exit then drop then loop exe_doom_1_9 ;
: init-version
  gvarglen if
    gvarg gvarglen { a u }
    a u s" 1.2" compare 0= if exe_doom_1_2 else a u s" 1.5" compare 0= if exe_doom_1_5 else
    a u s" 1.666" compare 0= if exe_doom_1_666 else a u s" 1.7" compare 0= if exe_doom_1_7 else
    a u s" 1.8" compare 0= if exe_doom_1_8 else a u s" 1.9" compare 0= if exe_doom_1_9 else
    a u s" hacx" compare 0= if exe_hacx else a u s" ultimate" compare 0= if exe_ultimate else
    a u s" final" compare 0= if exe_final else a u s" final2" compare 0= if exe_final2 else
    a u s" chex" compare 0= if exe_chex else ." Unknown game version '" a u type ." '" cr 1 (bye)
    then then then then then then then then then then then
  else
    gamemission ms-chex = if exe_chex else gamemission ms-hacx = if exe_hacx else
    gamemode shareware = gamemode registered = or gamemission ms-doom2 = or if demo-version else
    gamemode retail = if exe_ultimate else exe_final then then then then then to gameversion
  V12? deathmatch 2 = and if 1 to deathmatch then
  gameversion exe_ultimate < gamemode retail = and if registered to gamemode then
  gameversion exe_final < gamemission ms-tnt = gamemission ms-plut = or and if ms-doom2 to gamemission then ;
