\ display.fs - composing a frame (D_Display), frame and video output (chapters 09, 10, 14)
defer AM_Drawer ' noop is AM_Drawer   defer WI_Drawer ' noop is WI_Drawer
defer F_Drawer ' noop is F_Drawer     defer D_PageDrawer ' noop is D_PageDrawer
defer M_Drawer ' noop is M_Drawer
0 value inhelpscreens
GS_DEMOSCREEN value wipegamestate  -1 value oldgamestate
0 value borderdrawcount 0 value menuactivestate 0 value viewactivestate 0 value inhelpstate 0 value wasfullscreen
0 value wiping
defer do-wipe ( -- ) \ interactive front ends animate the melt; screens 2 and 0 hold start and end
' noop is do-wipe
160 2* cell-array wipey
: wipe-init \ the 320 M_Random calls are part of the visible behaviour
  M_Random 16 mod negate wipey !
  320 1 do M_Random 3 mod 1- wipey i 1- th @ + dup 0> if drop 0 else dup -16 = if drop -15 then then wipey i th ! loop ;
: D_Display
  false { redrawsbar }
  setsizeneeded if ExecuteSetViewSize -1 to oldgamestate 3 to borderdrawcount then
  gamestate wipegamestate <> dup to wiping if 0 screen 2 screen SCREENSIZE move then
  gamestate GS_LEVEL = { level }
  level if HU_Erase then
  gamestate case
    GS_LEVEL of
      automapactive if AM_Drawer then
      wiping viewheight 200 <> wasfullscreen and or inhelpstate inhelpscreens 0= and or to redrawsbar
      viewheight 200 = redrawsbar ST_Drawer viewheight 200 = to wasfullscreen endof
    GS_INTERMISSION of WI_Drawer endof
    GS_FINALE of F_Drawer endof
    GS_DEMOSCREEN of D_PageDrawer endof
  endcase
  level automapactive 0= and if displayplayer player> RenderPlayerView then
  level if HU_Drawer then
  gamestate oldgamestate <> level 0= and if 0 SetPalette then
  level oldgamestate GS_LEVEL <> and if false to viewactivestate FillBackScreen then
  level automapactive 0= and scaledviewwidth 320 <> and if
    menuactive menuactivestate or viewactivestate 0= or if 3 to borderdrawcount then
    borderdrawcount if DrawViewBorder -1 +to borderdrawcount then then
  menuactive to menuactivestate viewactive to viewactivestate inhelpscreens to inhelpstate
  gamestate to oldgamestate gamestate to wipegamestate
  paused if viewwindowx scaledviewwidth 68 - 2/ + automapactive if 4 else viewwindowy 4 + then 0 s" M_PAUSE" patch-named DrawPatch then
  M_Drawer
  wiping if wipe-init do-wipe then ;
: init-display init-video init-render st-load hu-load ;

0 value videofile
create rgbframe SCREENSIZE 3 * allot
: frame>rgb
  0 screen rgbframe SCREENSIZE 0 do ( src dst )
    over i + c@ 3 * palrgb + over 2dup over c@ over c! swap 1+ c@ swap 1+ c! swap 2 + c@ swap 2 + c!
    3 + loop 2drop ;
: write-frame ( a u -- ) w/o bin create-file throw { fd }
  0 screen SCREENSIZE fd write-file throw palrgb 768 fd write-file throw fd close-file throw ;
