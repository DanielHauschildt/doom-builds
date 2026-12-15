\ flow.fs - drives level exits, intermission, finale, automap and menus, and dumps screens:
\   gforth tests/flow.fs <iwad> <episode> <map> <outdir>
s" ../src/load.fs" required
: snapname ( n -- a u ) s" snap" l$ dup 10 / l+n 10 mod l+n lname lnamelen ;
create snapdir 256 allot 0 value snapdirlen 0 value snapn
create snapbuf 300 allot
: snap ( -- ) D_Display snapdir snapbuf snapdirlen move snapn snapname >r snapbuf snapdirlen + r@ move snapbuf snapdirlen r> + write-frame
  ." snap " snapn . ." gamestate " gamestate . ." map " gamemap . ." leveltime " leveltime . cr 1 +to snapn ;
0 value btn
: testcmd { p -- } 0 p pl.forwardmove ! 0 p pl.sidemove ! 0 p pl.angleturn ! btn p pl.buttons ! ;
: step advancedemo if D_DoAdvanceDemo then M_Ticker G_Ticker S_UpdateSounds 1 +to gametic ;
: steps 0 ?do step loop ;
: main-test
  load-tables next-arg 2dup AddFile identify-iwad init-version LoadDehacked
  InitTextures InitFlats InitSpriteLumps InitSprites InitSwitchList InitPicAnims
  true to soundon init-display init-menus true playeringame ! GS_DEMOSCREEN to gamestate
  next-arg a>n next-arg a>n 2 -rot G_InitNew
  next-arg dup to snapdirlen snapdir swap move [char] / snapdir snapdirlen + c! 1 +to snapdirlen
  ['] testcmd is get-netcmd
  20 steps snap
  KEY_TAB am-key drop 5 steps snap                              \ automap
  [char] 0 am-key drop [char] g am-key drop [char] m am-key drop 2 steps snap
  s" iddtiddt" bounds do i c@ am-key drop loop 2 steps snap  KEY_TAB am-key drop 3 steps
  s" idkfa" bounds do i c@ cheats loop 3 steps snap
  KEY_ESC menu-key drop snap [char] o menu-key drop KEY_ENTER menu-key drop snap  \ menus
  KEY_ESC menu-key drop KEY_ESC menu-key drop KEY_ENTER menu-key drop snap KEY_ENTER menu-key drop snap
  KEY_ESC menu-key drop 10 fkey menu-key drop snap [char] n menu-key drop 3 steps
  G_ExitLevel 120 steps snap 300 steps snap
  BT_USE to btn 2 steps 0 to btn 2 steps BT_USE to btn 2 steps 0 to btn 3 steps snap
  200 steps snap 400 steps snap BT_ATTACK to btn 3 steps 0 to btn 10 steps snap 700 steps snap 1200 steps snap ;
main-test bye
