\ finale.fs - text screens, end pictures, cast call, title loop (chapters 10.6, 10.7, 01 section 10)
0 value finalestage 0 value finalecount 0 value ftext 0 value ftextlen 0 value fflat 0 value fflatlen
0 value laststage
: ftx ( flat-a u text-id-a u -- ) $$ to ftextlen to ftext to fflatlen to fflat ;
: (F_StartFinale)
  ga_nothing to gameaction GS_FINALE to gamestate false to viewactive false to automapactive
  gamemode commercial = if gamemap case
      6 of s" SLIME16" s" C1TEXT" ftx endof 11 of s" RROCK14" s" C2TEXT" ftx endof
      20 of s" RROCK07" s" C3TEXT" ftx endof 30 of s" RROCK17" s" C4TEXT" ftx endof
      15 of s" RROCK13" s" C5TEXT" ftx endof 31 of s" RROCK19" s" C6TEXT" ftx endof endcase
  else gameepisode case
      1 of s" FLOOR4_8" s" E1TEXT" ftx endof 2 of s" SFLR6_1" s" E2TEXT" ftx endof
      3 of s" MFLR8_4" s" E3TEXT" ftx endof 4 of s" MFLR8_3" s" E4TEXT" ftx endof endcase then
  0 to finalestage 0 to finalecount ;
' (F_StartFinale) is F_StartFinale
\ ---- cast call ----
17 2* cell-array casttab
: cast! { type a u n -- } type casttab n 2* th ! a u >heap drop casttab n 2* 1+ th ! ;
MT_POSSESSED s" CC_ZOMBIE" 0 cast! MT_SHOTGUY s" CC_SHOTGUN" 1 cast! MT_CHAINGUY s" CC_HEAVY" 2 cast!
MT_TROOP s" CC_IMP" 3 cast! MT_SERGEANT s" CC_DEMON" 4 cast! MT_SKULL s" CC_LOST" 5 cast! MT_HEAD s" CC_CACO" 6 cast!
MT_KNIGHT s" CC_HELL" 7 cast! MT_BRUISER s" CC_BARON" 8 cast! MT_BABY s" CC_ARACH" 9 cast! MT_PAIN s" CC_PAIN" 10 cast!
MT_UNDEAD s" CC_REVEN" 11 cast! MT_FATSO s" CC_MANCU" 12 cast! MT_VILE s" CC_ARCH" 13 cast! MT_SPIDER s" CC_SPIDER" 14 cast!
MT_CYBORG s" CC_CYBER" 15 cast! MT_PLAYER s" CC_HERO" 16 cast!
0 value castnum 0 value caststate 0 value casttics 0 value castdeath 0 value castframes 0 value castonmelee 0 value castattacking
: castinfo ( -- mi ) casttab castnum 2* th @ info> ;
: seest ( -- st ) castinfo mi.seestate @ state> ;
: F_StartCast
  -1 to wipegamestate 0 to castnum seest to caststate caststate st.tics @ to casttics false to castdeath
  2 to finalestage 0 to castframes 0 to castonmelee false to castattacking ;
: cast-sfx ( stateidx -- sfx ) case
    S_PLAY_ATK1 of sfx_dshtgn endof S_POSS_ATK2 of sfx_pistol endof S_SPOS_ATK2 of sfx_shotgn endof
    S_VILE_ATK2 of sfx_vilatk endof S_SKEL_FIST2 of sfx_skeswg endof S_SKEL_FIST4 of sfx_skepch endof
    S_SKEL_MISS2 of sfx_skeatk endof S_FATT_ATK8 of sfx_firsht endof S_FATT_ATK5 of sfx_firsht endof S_FATT_ATK2 of sfx_firsht endof
    S_CPOS_ATK2 of sfx_shotgn endof S_CPOS_ATK3 of sfx_shotgn endof S_CPOS_ATK4 of sfx_shotgn endof
    S_TROO_ATK3 of sfx_claw endof S_SARG_ATK2 of sfx_sgtatk endof S_BOSS_ATK2 of sfx_firsht endof S_BOS2_ATK2 of sfx_firsht endof
    S_HEAD_ATK2 of sfx_firsht endof S_SKULL_ATK2 of sfx_sklatk endof S_SPID_ATK2 of sfx_shotgn endof S_SPID_ATK3 of sfx_shotgn endof
    S_BSPI_ATK2 of sfx_plasma endof S_CYBER_ATK2 of sfx_rlaunc endof S_CYBER_ATK4 of sfx_rlaunc endof S_CYBER_ATK6 of sfx_rlaunc endof
    S_PAIN_ATK3 of sfx_sklatk endof 0 swap endcase ;
: stop-attack false to castattacking 0 to castframes seest to caststate ;
: cast-attackstate ( -- ) castonmelee if castinfo mi.meleestate @ else castinfo mi.missilestate @ then state> to caststate ;
: F_CastTicker
  -1 +to casttics casttics 0> if exit then
  caststate st.idx @ S_PLAY_ATK1 = { hero }
  caststate st.tics @ -1 = caststate st.next @ 0= or if
    castnum 1+ 17 mod to castnum false to castdeath
    castinfo mi.seesound @ ?dup if wi-sfx then
    seest to caststate 0 to castframes
  else hero if stop-attack else
    caststate st.next @ dup state> to caststate 1 +to castframes cast-sfx ?dup if wi-sfx then then then
  hero 0= if
    castframes 12 = if
      true to castattacking cast-attackstate castonmelee 1 xor to castonmelee
      caststate st.idx @ 0= if cast-attackstate then then
    castattacking if castframes 24 = caststate seest = or if stop-attack then then then
  caststate st.tics @ dup -1 = if drop 15 then to casttics ;
: cast-key \ any key kills the actor
  castdeath 0= if true to castdeath castinfo mi.deathstate @ state> to caststate caststate st.tics @ to casttics
    0 to castframes false to castattacking castinfo mi.deathsound @ ?dup if wi-sfx then then ;
: (F_Ticker)
  gamemode commercial = finalecount 50 > and if
    false 4 0 do i player> pl.buttons @ or loop if
      gamemap 30 = if F_StartCast else ga_worlddone to gameaction then then then
  1 +to finalecount
  finalestage 2 = if F_CastTicker exit then
  gamemode commercial = if exit then
  finalestage 0= finalecount ftextlen 3 * 250 + > and if 0 to finalecount 1 to finalestage -1 to wipegamestate then ;
' (F_Ticker) is F_Ticker
: tile-flat ( a u -- ) CacheName drop { fl } 200 0 do 5 0 do fl j 63 and 64 * + 0 screen j 320 * + i 64 * + 64 move loop loop ;
: textWrite
  fflat fflatlen tile-flat
  10 10 finalecount 10 - 3 / 0 max ftextlen min { cx cy n }
  n 0 ?do ftext i + c@ { c }
    c 10 = if 10 to cx cy 11 + to cy else c glyph ?dup if { p }
      cx p pt.width + 320 > if leave then cx cy 0 p DrawPatch cx p pt.width + to cx else cx 4 + to cx then then loop ;
: fullpic ( a u -- ) patch-named >r 0 0 0 r> DrawPatch ;
: bunny
  s" PFUB2" patch-named s" PFUB1" patch-named { p1 p2 }
  320 finalecount 230 - 2 c/ - 0 max 320 min { sc }
  320 0 do i sc + 320 < if p1 i sc + else p2 i sc + 320 - then pt.col 0 screen i + draw-post loop
  finalecount 1130 < if exit then
  finalecount 1180 < if 108 68 0 s" END0" patch-named DrawPatch 0 to laststage exit then
  finalecount 1180 - 5 / 6 min { st }
  st laststage > if sfx_pistol wi-sfx st to laststage then
  s" END" l$ st l+n 108 68 0 lpatch DrawPatch ;
: castDrawer
  s" BOSSBACK" fullpic
  casttab castnum 2* 1+ th @ dup begin dup c@ while 1+ repeat over - $$ { a u }
  0 u 0 ?do a i + c@ glyph ?dup if pt.width else 4 then + loop 160 swap 2/ - { x } a u x 180 drawTextLine drop
  caststate st.sprite @ caststate st.frame @ sprite-frame { sf }
  160 170 0 sf sf.lump @ sprite-patch sf sf.flip @ if DrawPatchFlipped else DrawPatch then ;
: (F_Drawer) finalestage case
    0 of textWrite endof 2 of castDrawer endof
    1 of gameepisode case 1 of gamemode retail = if s" CREDIT" else s" HELP2" then fullpic endof
        2 of s" VICTORY2" fullpic endof 3 of bunny endof 4 of s" ENDPIC" fullpic endof endcase endof endcase ;
' (F_Drawer) is F_Drawer

\ ---- title loop ----
0 value pagetic 0 value pagename 0 value pagenamelen 0 value advancedemo -1 value demosequence
: page ( tics a u -- ) to pagenamelen to pagename to pagetic GS_DEMOSCREEN to gamestate ;
:noname true to advancedemo ; is D_AdvanceDemo
:noname -1 +to pagetic pagetic 0< if D_AdvanceDemo then ; is D_PageTicker
:noname pagename if pagename pagenamelen fullpic then ; is D_PageDrawer
: D_DoAdvanceDemo
  PST_LIVE consoleplr pl.playerstate ! false to advancedemo false to usergame false to paused ga_nothing to gameaction
  demosequence 1+ gameversion exe_ultimate = gameversion exe_final = or if 7 else 6 then mod to demosequence
  demosequence case
    0 of gamemode commercial = if 385 else 170 then s" TITLEPIC" page endof
    1 of s" DEMO1" G_DeferedPlayDemo endof
    2 of 200 s" CREDIT" page endof
    3 of s" DEMO2" G_DeferedPlayDemo endof
    4 of gamemode commercial = if 385 s" TITLEPIC" else 200 gameversion exe_ultimate >= if s" CREDIT" else s" HELP2" then then page endof
    5 of s" DEMO3" G_DeferedPlayDemo endof
    6 of s" DEMO4" G_DeferedPlayDemo endof endcase ;
: D_StartTitle ga_nothing to gameaction -1 to demosequence D_AdvanceDemo ;
