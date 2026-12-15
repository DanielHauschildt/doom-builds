\ entry.fs - start-up
: create-out ( opt -- fid|0 ) 2@ dup if w/o bin create-file throw else 2drop 0 then ;
: usage
  ." usage: doom-forth -iwad <file> [options]" cr
  ."   -playdemo <lump|file>  -nodraw  -maxtics <n>  -statehash <file>  -statedump <tic>" cr
  ."   -framedump <tic> <file>  -videoout <file>  -audioout <file.wav>  -screenblocks <3..11>  -detail <0|1>" cr
  ."   -gameversion <v>  -nodeh  -warp <map | episode map>  -skill <1..5>  -fast  -respawn  -nomonsters" cr
  ." without -playdemo the game starts in the terminal (24-bit colour needed)" cr 1 (bye) ;
: main
  parse-args load-tables
  opt-iwad 2@ dup 0= if 2drop usage then
  2dup AddFile identify-iwad init-version
  opt-nodeh 0= if LoadDehacked then
  InitTextures InitFlats InitSpriteLumps InitSprites InitSwitchList InitPicAnims
  opt-hash 2@ dup to hashnamelen hashname swap move
  opt-hash create-out to hashfile opt-video create-out to videofile
  opt-demo @ 0= opt-nodraw 0= and opt-maxtics 0= and { interactive }
  opt-nodraw 0= if
    interactive videofile or opt-frametic 0>= or opt-audio @ or if true to soundon init-display init-menus interactive 0= to drawing then
    opt-audio 2@ dup if open-wav else 2drop then then
  true playeringame !
  GS_DEMOSCREEN to gamestate
  opt-demo 2@ dup if true to singledemo G_DeferedPlayDemo else 2drop
    opt-warped if opt-skill opt-episode opt-map G_InitNew else D_StartTitle then then
  interactive if run-interactive then
  begin advancedemo if D_DoAdvanceDemo then tic again ;
