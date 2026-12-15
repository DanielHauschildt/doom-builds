\ cmdline.fs - command line and main loop
: opt$ ( "name" -- ) create 0 , 0 , ;
opt$ opt-iwad opt$ opt-demo opt$ opt-hash opt$ opt-framefile opt$ opt-video opt$ opt-audio
0 value opt-nodraw -1 value opt-dumptic 0 value opt-maxtics 0 value opt-nodeh 0 value opt-warped 2 value opt-skill 1 value opt-episode 1 value opt-map -1 value opt-frametic
: need-arg ( -- a u ) next-arg dup 0= if ." missing option argument" cr 1 (bye) then ;
: opt? ( a u a2 u2 -- a u f ) 2over istr= ;
: num-arg need-arg a>n ;
: digit-arg? ( -- f ) 1 arg if c@ 48 - 10 u< else drop false then ;
: warp-args ( n -- ) \ "-warp <map>" or "-warp <episode> <map>"
  digit-arg? if to opt-episode num-arg to opt-map else to opt-map then ;
: parse-args
  begin next-arg dup while
    s" -iwad" opt? if 2drop need-arg opt-iwad 2! else
    s" -playdemo" opt? if 2drop need-arg opt-demo 2! else
    s" -statehash" opt? if 2drop need-arg opt-hash 2! else
    s" -statedump" opt? if 2drop num-arg to opt-dumptic else
    s" -maxtics" opt? if 2drop num-arg to opt-maxtics else
    s" -nodraw" opt? if 2drop true to opt-nodraw else
    s" -nodeh" opt? if 2drop true to opt-nodeh else
    s" -framedump" opt? if 2drop num-arg to opt-frametic need-arg opt-framefile 2! else
    s" -videoout" opt? if 2drop need-arg opt-video 2! else
    s" -audioout" opt? if 2drop need-arg opt-audio 2! else
    s" -screenblocks" opt? if 2drop num-arg 3 max 11 min to screenblocks else
    s" -detail" opt? if 2drop num-arg 1 and to detaillevel else
    s" -gameversion" opt? if 2drop need-arg 15 min dup to gvarglen gvarg swap move else
    s" -skill" opt? if 2drop num-arg 1- 0 max 4 min to opt-skill true to opt-warped else
    s" -warp" opt? if 2drop true to opt-warped num-arg warp-args else
    s" -fast" opt? if 2drop true to fastparm else
    s" -respawn" opt? if 2drop true to respawnparm else
    s" -nomonsters" opt? if 2drop true to nomonsters else
    ." unknown option: " type cr
    then then then then then then then then then then then then then then then then then then
  repeat 2drop ;
: close-outputs
  hashfile if hashfile close-file drop 0 to hashfile then
  videofile if videofile close-file drop 0 to videofile then close-wav ;
: (quit-game) close-outputs 0 (bye) ;
' (quit-game) is quit-game
false value drawing
: draw-tic \ the first tic of a level is never displayed (chapter 14)
  S_UpdateSounds
  gamestate GS_LEVEL = leveltime 1 = and if exit then
  D_Display
  gamestate GS_LEVEL = if
    videofile if frame>rgb rgbframe SCREENSIZE 3 * videofile write-file throw then
    wav-tic
    gametic opt-frametic = if opt-framefile 2@ write-frame then then ;
: tic
  G_Ticker
  gamestate GS_LEVEL = if
    hashfile if write-hash then
    gametic opt-dumptic = if write-dump then then
  drawing if draw-tic then
  1 +to gametic
  opt-maxtics if gametic opt-maxtics >= if quit-game then then ;
