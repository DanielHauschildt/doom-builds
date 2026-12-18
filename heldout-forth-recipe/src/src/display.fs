\ display.fs -- D_Display: what is drawn each picture (spec 09 §13, §14; spec 10 §0.4)

defer AM_Drawer ' noop is AM_Drawer
defer WI_Drawer ' noop is WI_Drawer
defer F_Drawer ' noop is F_Drawer
defer M_Drawer ' noop is M_Drawer
defer frontend-present ' noop is frontend-present
defer extra-init ' noop is extra-init
variable inhelpscreens variable inhelpscreensstate
: (D_PageDrawer) pagename 2@ dup if 0 0 2swap V_DrawPatchName else 2drop then ;

variable shot-tic -1 shot-tic !
2variable shot-name
variable oldgamestate -1 oldgamestate !
variable fullscreen variable menuactivestate variable viewactivestate
variable borderdrawcount
variable wipe
create wipe-y 320 cells allot
create wipe-old 64000 allot
defer do-melt ( -- ) ' noop is do-melt     \ the front end shows the melt in real time
: wipe-init
  M_Random 16 mod negate wipe-y !
  320 1 do
    wipe-y i 1- cells + @ M_Random 3 mod + 1- dup 0> if drop 0 else dup -16 = if drop -15 then then
    wipe-y i cells + !
  loop ;
: D_Display
  false { redrawsbar }
  setsizeneeded if setblocks setdetail R_ExecuteSetViewSize false to setsizeneeded
    -1 oldgamestate ! 3 borderdrawcount ! then
  gamestate @ wipegamestate @ <> dup wipe ! if screen wipe-old 64000 move then
  gamestate @ GS_LEVEL = gametic @ 0<> and if HU_Erase then
  gamestate @ case
    GS_LEVEL of gametic @ if
        automapactive @ if AM_Drawer then
        wipe @ viewheight 200 <> fullscreen @ and or if true to redrawsbar then
        inhelpscreensstate @ inhelpscreens @ 0= and if true to redrawsbar then
        viewheight 200 = redrawsbar ST_Drawer
        viewheight 200 = fullscreen !
      then endof
    GS_INTERMISSION of WI_Drawer endof
    GS_FINALE of F_Drawer endof
    GS_DEMOSCREEN of (D_PageDrawer) endof
  endcase
  gamestate @ GS_LEVEL = automapactive @ 0= and gametic @ 0<> and if
    sky-texture @ to skytexture 100 FRACUNIT * to skytexturemid
    displayplayer @ player# R_RenderPlayerView then
  gamestate @ GS_LEVEL = gametic @ 0<> and if HU_Drawer then
  gamestate @ oldgamestate @ <> gamestate @ GS_LEVEL <> and if 0 curpalette ! then
  gamestate @ GS_LEVEL = oldgamestate @ GS_LEVEL <> and if false viewactivestate ! R_FillBackScreen then
  gamestate @ GS_LEVEL = automapactive @ 0= and scaledviewwidth 320 <> and if
    menuactive @ menuactivestate @ or viewactivestate @ 0= or if 3 borderdrawcount ! then
    borderdrawcount @ if R_DrawViewBorder borderdrawcount 1-! then
  then
  menuactive @ menuactivestate ! viewactive @ viewactivestate ! inhelpscreens @ inhelpscreensstate !
  gamestate @ dup oldgamestate ! wipegamestate !
  paused @ if
    viewwindowx scaledviewwidth 68 - 2/ + automapactive @ if 4 else viewwindowy 4 + then
    s" M_PAUSE" V_DrawPatchName then
  M_Drawer
  wipe @ if wipe-init do-melt then
  S_UpdateSounds
  gametic @ shot-tic @ = if shot-name 2@str write-ppm then
  frontend-present ;
: display-init
  nodrawers @ 0= if R_Init ST_Init HU_Init then
  s" -wavout" parm-value if wav-open then
  extra-init
  s" -nosound" M_CheckParm if false soundon ! then
  s" -shot" M_CheckParm ?dup if dup 1+ argc @ < if
      dup arg str>num shot-tic ! dup 1+ arg shot-name 2!str then drop then ;
' display-init is frontend-init
' D_Display is frontend-frame
