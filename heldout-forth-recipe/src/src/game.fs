\ game.fs -- level setup, tic flow, rebirth, exits, demos, title loop

\ hooks filled in by the UI / sound modules
defer S_Start  ' noop is S_Start
defer ST_Ticker ' noop is ST_Ticker
defer AM_Ticker ' noop is AM_Ticker
defer HU_Ticker ' noop is HU_Ticker
defer WI_Start ' noop is WI_Start
defer WI_Ticker ' noop is WI_Ticker
defer F_StartFinale ' noop is F_StartFinale
defer F_Ticker ' noop is F_Ticker
defer S_ChangeMusic ( mus loop -- ) ' 2drop is S_ChangeMusic
defer S_PauseSound ' noop is S_PauseSound
defer S_ResumeSound ' noop is S_ResumeSound
defer M_Ticker ' noop is M_Ticker
defer I_Quit ' noop is I_Quit       \ front end shutdown
' noop is ST_Start ' noop is HU_Start ' noop is AM_Stop
' drop is S_StopSound ' 2drop is S_StartSound

0 constant ga_nothing 1 constant ga_loadlevel 2 constant ga_newgame 3 constant ga_loadgame
4 constant ga_savegame 5 constant ga_playdemo 6 constant ga_completed 7 constant ga_victory
8 constant ga_worlddone 9 constant ga_screenshot
variable gameaction
0 constant GS_LEVEL 1 constant GS_INTERMISSION 2 constant GS_FINALE 3 constant GS_DEMOSCREEN
variable gamestate GS_DEMOSCREEN gamestate !
variable wipegamestate GS_DEMOSCREEN wipegamestate !
variable advancedemo variable demosequence -1 demosequence !
variable pagetic 2variable pagename
variable netdemo
variable starttime
variable precache
variable d_skill variable d_episode variable d_map

\ ---------- intermission info ----------
variable wm.next variable wm.last variable wm.epsd variable wm.didsecret variable wm.partime variable wm.pnum
create wm.plyr 4 6 * cells allot  \ in kills items secret time frags(sum, unused)
: wm.p ( n -- addr ) 6 * cells wm.plyr + ;
variable sky-texture

\ ---------- time ----------
: I_GetTime ( -- tics ) utime d>s 35 * 1000000 / ;

\ ---------- player rebirth ----------
100 value deh-initial-health
50 value deh-initial-bullets
create maxammo-tab 200 , 50 , 300 , 50 ,
: (G_PlayerReborn) ( n -- )
  player# { p }
  p p.frags 4 cells pad swap move
  p p.killcount @ p p.itemcount @ p p.secretcount @ p p.num @ { k it s num }
  p PLAYER-SIZE erase
  pad p p.frags 4 cells move
  k p p.killcount ! it p p.itemcount ! s p p.secretcount ! num p p.num !
  true p p.usedown ! true p p.attackdown !
  PST_LIVE p p.playerstate ! deh-initial-health p p.health !
  wp_pistol p p.readyweapon ! wp_pistol p p.pendingweapon !
  true wp_fist p p.weapon ! true wp_pistol p p.weapon !
  deh-initial-bullets am_clip p p.ammo# !
  4 0 do maxammo-tab i cells + @ i p p.maxammo# ! loop ;
' (G_PlayerReborn) is G_PlayerReborn

\ body queue
32 constant BODYQUESIZE
create bodyque BODYQUESIZE cells allot
variable bodyqueslot
create pstart-seen 4 cells allot
: init-pstarts 4 0 do i 1+ i pstart# 3 cells + ! loop pstart-seen 4 cells erase ;
init-pstarts

create fogshift
  1310700 , 500 , 926460 , 927160 , -500 , 1310700 , -927160 , 926460 ,
  500 , 876761216 , 1311720 , -1309700 , 500 , 500 , 927160 , 1311720 ,

: G_CheckSpot ( playernum mthing -- f )
  { pn mthing }
  mthing @ 16 lshift w32 mthing cell+ @ 16 lshift w32 { x y }
  pn player# p.mo @ 0= if
    pn 0 ?do i ingame? if
        i player# p.mo @ ?dup if dup m.x @ x = swap m.y @ y = and if false unloop exit then then
      then loop
    true exit then
  pn player# p.mo @ x y P_CheckPosition 0= if false exit then
  bodyqueslot @ BODYQUESIZE >= if bodyque bodyqueslot @ BODYQUESIZE mod cells + @ P_RemoveMobj then
  pn player# p.mo @ bodyque bodyqueslot @ BODYQUESIZE mod cells + ! bodyqueslot 1+!
  x y R_PointInSubsector ss.sector @ sec.floorheight @ { fz }
  mthing 2 cells + @ 45 / 7 and 2* cells fogshift + { sh }
  x sh @ + w32 y sh cell+ @ + w32 fz MT:teleport-fog P_SpawnMobj
  consoleplayer @ player# p.viewz @ 1 <> if sfx_telept S_StartSound else drop then
  true ;

variable in-setup
: G_DeathMatchSpawnPlayer ( pn -- )
  { pn }
  deathmatch_p @ { sel }
  sel 4 < if s" Only " sel n>str s+ s"  deathmatch spots, 4 required" s+ fatal then
  20 0 do
    P_Random sel mod { i }
    deathmatchstarts i 5 * cells + { ms }
    pn ms G_CheckSpot if pn 1+ ms 3 cells + ! ms P_SpawnPlayer unloop exit then
  loop
  pn cells pstart-seen + @ 0= if
    in-setup @ if s" G_DeathMatchSpawnPlayer: no player start" fatal then exit then
  pn pstart# P_SpawnPlayer ;

: G_DoReborn ( pn -- )
  { pn }
  netgame @ 0= if ga_loadlevel gameaction ! exit then
  pn player# p.mo @ ?dup if 0 swap m.player ! then
  deathmatch @ if pn G_DeathMatchSpawnPlayer exit then
  pn pn pstart# G_CheckSpot if pn pstart# P_SpawnPlayer exit then
  4 0 do
    pn i pstart# G_CheckSpot if
      pn 1+ i pstart# 3 cells + ! i pstart# P_SpawnPlayer i 1+ i pstart# 3 cells + !
      unloop exit then
  loop
  pn pstart# P_SpawnPlayer ;

\ ---------- level setup ----------
: P_LoadThings
  1 maplump+ 10 / 0 ?do
    dup i 10 * + { a }
    a sw@ a 2 + sw@ a 4 + sw@ a 6 + sw@ a 8 + sw@ { x y an ty op }
    here x , y , an , ty , op , { mt }    \ permanent copy (spawnpoints keep it)
    ty 1 >= ty 4 <= and if true ty 1- cells pstart-seen + ! then
    mt P_SpawnMapThing
  loop drop ;

create mapname 8 allot variable mapname-len
: map-lumpname ( -- a u )
  commercial? if s" MAP" mapname place gamemap @ 10 < if s" 0" mapname +place then
    gamemap @ n>str mapname +place
  else s" E" mapname place gameepisode @ n>str mapname +place s" M" mapname +place gamemap @ n>str mapname +place then
  mapname count ;

create turbomarks 4 cells allot

: P_SetupLevel
  0 totalkills ! 0 totalitems ! 0 totalsecret ! 0 wminfo-maxfrags ! 180 wm.partime !
  4 0 do 0 i player# p.killcount ! 0 i player# p.secretcount ! 0 i player# p.itemcount ! loop
  1 consoleplayer @ player# p.viewz !
  S_Start
  P_InitThinkers
  map-lumpname W_GetNumForName maplump !
  0 leveltime !
  P_LoadBlockMap P_LoadVertexes P_LoadSectors P_LoadSideDefs P_LoadLineDefs
  P_LoadSubsectors P_LoadNodes P_LoadSegs P_GroupLines P_LoadReject
  0 bodyqueslot ! 0 deathmatch_p !
  true in-setup !
  P_LoadThings
  deathmatch @ if 4 0 do i ingame? if 0 i player# p.mo ! i G_DeathMatchSpawnPlayer then loop then
  false in-setup !
  0 iquehead ! 0 iquetail !
  P_SpawnSpecials ;

: G_DoLoadLevel
  wipegamestate @ GS_LEVEL = if -1 wipegamestate ! then
  GS_LEVEL gamestate !
  4 0 do i ingame? if i player# p.playerstate @ PST_DEAD = if PST_REBORN i player# p.playerstate ! then then
    i player# p.frags 4 cells erase loop
  turbomarks 4 cells erase
  P_SetupLevel
  consoleplayer @ displayplayer !
  I_GetTime starttime !
  ga_nothing gameaction !
  false paused ! ;

\ fast monsters
variable prevskill
: G_InitNew ( skill episode map -- )
  { skill episode map }
  paused @ if false paused ! S_ResumeSound then
  skill 4 > if 4 to skill then
  gameversion @ exe_ultimate >= if episode 0= if 4 to episode then
  else episode 1 < if 1 to episode then episode 3 > if 3 to episode then then
  gamemode @ shareware = episode 1 > and if 1 to episode then
  map 1 < if 1 to map then
  commercial? 0= map 9 > and if 9 to map then
  M_ClearRandom
  skill 4 = respawnparm @ or respawnmonsters !
  fastparm @ skill 4 = gameskill @ 4 <> and or if
    S:demon-pain-2 1+ S:demon-chase-1 do i st-tics dup @ 2/ swap ! loop
    20 units MT:baron-shot mi mi.speed ! 20 units MT:cacodemon-shot mi mi.speed ! 20 units MT:imp-shot mi mi.speed !
  else skill 4 <> gameskill @ 4 = and if
    S:demon-pain-2 1+ S:demon-chase-1 do i st-tics dup @ 2* swap ! loop
    15 units MT:baron-shot mi mi.speed ! 10 units MT:cacodemon-shot mi mi.speed ! 10 units MT:imp-shot mi mi.speed !
  then then
  4 0 do PST_REBORN i player# p.playerstate ! loop
  true usergame ! false paused ! false demoplayback ! false automapactive ! true viewactive !
  episode gameepisode ! map gamemap ! skill gameskill !
  commercial? if map 12 < if s" SKY1" else map 21 < if s" SKY2" else s" SKY3" then then
  else episode case 1 of s" SKY1" endof 2 of s" SKY2" endof 3 of s" SKY3" endof 4 of s" SKY4" endof s" SKY1" rot endcase then
  R_TextureNumForName sky-texture !
  G_DoLoadLevel ;

: G_DeferedInitNew ( skill episode map -- ) d_map ! d_episode ! d_skill ! ga_newgame gameaction ! ;
: G_DoNewGame
  false demoplayback ! false netdemo ! false netgame ! 0 deathmatch !
  false 1 cells playeringame + ! false 2 cells playeringame + ! false 3 cells playeringame + !
  false respawnparm ! false fastparm ! false nomonsters ! 0 consoleplayer !
  d_skill @ d_episode @ d_map @ G_InitNew ga_nothing gameaction ! ;

\ ---------- exits ----------
: (G_ExitLevel) false secretexit ! ga_completed gameaction ! ;
' (G_ExitLevel) is G_ExitLevel
: (G_SecretExitLevel)
  commercial? s" MAP31" W_CheckNumForName 0< and if false else true then secretexit !
  ga_completed gameaction ! ;
' (G_SecretExitLevel) is G_SecretExitLevel

create pars
  0 , 0 , 0 , 0 , 0 , 0 , 0 , 0 , 0 , 0 ,
  0 , 30 , 75 , 120 , 90 , 165 , 180 , 180 , 30 , 165 ,
  0 , 90 , 90 , 90 , 120 , 90 , 360 , 240 , 30 , 170 ,
  0 , 90 , 45 , 90 , 150 , 90 , 90 , 165 , 30 , 135 ,
create cpars
  30 , 90 , 120 , 120 , 90 , 150 , 120 , 120 , 270 , 90 ,
  210 , 150 , 150 , 150 , 210 , 150 , 420 , 150 , 210 , 150 ,
  240 , 150 , 180 , 150 , 150 , 300 , 330 , 420 , 300 , 180 ,
  120 , 30 , -168538955 ,

: G_PlayerFinishLevel ( n -- )
  player# { p }
  p p.powers 6 cells erase p p.cards 6 cells erase
  p p.mo @ ?dup if MF:shadowed mflag- then
  0 p p.extralight ! 0 p p.fixedcolormap ! 0 p p.damagecount ! 0 p p.bonuscount ! ;

: G_DoCompleted
  ga_nothing gameaction !
  4 0 do i ingame? if i G_PlayerFinishLevel then loop
  automapactive @ if AM_Stop then
  commercial? 0= if
    gamemap @ 8 = if ga_victory gameaction ! exit then
    gamemap @ 9 = if 4 0 do true i player# p.didsecret ! loop then
  then
  consoleplayer @ player# p.didsecret @ wm.didsecret !
  gameepisode @ 1- wm.epsd ! gamemap @ 1- wm.last !
  commercial? if
    secretexit @ if gamemap @ case 15 of 30 wm.next ! endof 31 of 31 wm.next ! endof endcase
    else gamemap @ case 31 of 15 wm.next ! endof 32 of 15 wm.next ! endof gamemap @ wm.next ! endcase then
  else
    secretexit @ if 8 wm.next !
    else gamemap @ 9 = if
        gameepisode @ case 1 of 3 wm.next ! endof 2 of 5 wm.next ! endof 3 of 6 wm.next ! endof 4 of 2 wm.next ! endof endcase
      else gamemap @ wm.next ! then
    then
  then
  0 wminfo-maxfrags !
  commercial? if
    gamemap @ 1- dup 33 < if cells cpars + @ dup -168538955 <> if 35 * then else drop 0 then
  else
    gameepisode @ 4 = if gamemap @ 33 < if gamemap @ cells cpars + @ 35 * else 0 then
    else gameepisode @ 1 4 within gamemap @ 0 10 within and if gameepisode @ 10 * gamemap @ + cells pars + @ 35 * else 0 then then
  then wm.partime !
  consoleplayer @ wm.pnum !
  4 0 do
    i player# { p } i wm.p { w }
    i ingame? w ! p p.killcount @ w cell+ ! p p.itemcount @ w 2 cells + ! p p.secretcount @ w 3 cells + !
    leveltime @ w 4 cells + !
    0 4 0 do i p p.frag @ + loop w 5 cells + !
  loop
  GS_INTERMISSION gamestate ! false viewactive ! false automapactive !
  WI_Start ;

: G_WorldDone
  ga_worlddone gameaction !
  secretexit @ if true consoleplayer @ player# p.didsecret ! then
  commercial? if
    gamemap @ case
      15 of secretexit @ if F_StartFinale then endof
      31 of secretexit @ if F_StartFinale then endof
      dup 6 = over 11 = or over 20 = or over 30 = or ?of F_StartFinale endof
    endcase
  then ;

: G_DoWorldDone
  GS_LEVEL gamestate ! wm.next @ 1+ gamemap ! G_DoLoadLevel ga_nothing gameaction ! true viewactive ! ;

\ ---------- demos ----------
variable demobuffer variable demo_p variable demoend
2variable defdemoname
create demoname-buf 256 allot
variable demo-file-buf variable demo-file-size
defer D_AdvanceDemo
variable gametic-start

defer hash-report ' noop is hash-report

: G_DeferedPlayDemo ( a u -- ) defdemoname 2! ga_playdemo gameaction ! ;

: G_CheckDemoStatus ( -- )
  timingdemo @ if
    I_GetTime starttime @ - { realtics }
    hash-report
    s" timed " etype gametic @ n>str etype s"  gametics in " etype realtics n>str etype s"  realtics" etype ecr
    I_Quit 0 (bye) then
  demoplayback @ if
    singledemo @ if hash-report I_Quit 0 (bye) then
    false demoplayback ! false netdemo ! false netgame ! 0 deathmatch !
    false 1 cells playeringame + ! false 2 cells playeringame + ! false 3 cells playeringame + !
    false respawnparm ! false fastparm ! false nomonsters ! 0 consoleplayer !
    D_AdvanceDemo then ;

: G_ReadDemoTiccmd ( p -- )
  { p }
  demo_p @ demoend @ >= if G_CheckDemoStatus exit then
  demo_p @ c@ $80 = if G_CheckDemoStatus exit then
  demo_p @ { d }
  d c@ w8 p p.forwardmove ! d 1+ c@ w8 p p.sidemove ! d 2 + c@ 8 lshift w16 p p.angleturn ! d 3 + c@ p p.buttons !
  d 4 + demo_p ! ;

: G_DoPlayDemo
  ga_nothing gameaction !
  defdemoname 2@ W_CacheLumpName dup demobuffer ! demo_p !
  defdemoname 2@ W_GetNumForName lump-size demobuffer @ + demoend !
  demo_p @ c@ 109 <> if
    s" Demo is from a different game version! (read " demo_p @ c@ n>str s+ s" , expected 109)" s+ fatal then
  demo_p @ 1+ { d }
  d c@ d 1+ c@ d 2 + c@ { skill episode map }
  d 3 + c@ deathmatch ! d 4 + c@ 0<> respawnparm ! d 5 + c@ 0<> fastparm ! d 6 + c@ 0<> nomonsters !
  d 7 + c@ consoleplayer !
  4 0 do d 8 + i + c@ 0<> i cells playeringame + ! loop
  d 12 + demo_p !
  1 ingame? if true netgame ! true netdemo ! then
  solonet @ if true netgame ! true netdemo ! then
  false precache ! skill episode map G_InitNew true precache !
  false usergame ! true demoplayback ! ;

\ recording
variable demorecord-buf variable demorecord-p variable demorecord-end 2variable demorecord-name
variable maxdemo 131072 maxdemo !
variable turn-rest
defer I_KeyHeld? ( c -- f )
: (key-held-none) ( c -- f ) drop false ;
' (key-held-none) is I_KeyHeld?
: G_WriteDemoFile
  demorecord-p @ demorecord-buf @ - { n }
  $80 demorecord-p @ c! n 1+ to n
  demorecord-buf @ n demorecord-name 2@ spit
  false demorecording ! ;
: G_StopRecording ( -- )
  G_WriteDemoFile
  s" Demo " etype demorecord-name 2@ etype s"  recorded" etype ecr I_Quit 0 (bye) ;
: G_BeginRecording
  demorecord-buf @ demorecord-p !
  demorecord-p @ { d }
  109 d c! gameskill @ d 1+ c! gameepisode @ d 2 + c! gamemap @ d 3 + c! deathmatch @ d 4 + c!
  respawnparm @ 0<> 1 and d 5 + c! fastparm @ 0<> 1 and d 6 + c! nomonsters @ 0<> 1 and d 7 + c!
  consoleplayer @ d 8 + c! 4 0 do i ingame? 1 and d 9 + i + c! loop
  d 13 + demorecord-p ! ;
: G_WriteDemoTiccmd ( p -- )
  { p }
  [char] q I_KeyHeld? if G_StopRecording then
  demorecord-p @ demorecord-end @ 16 - > if G_StopRecording then
  p p.forwardmove @ -128 = if G_StopRecording then
  demorecord-p @ { d }
  p p.forwardmove @ d c! p p.sidemove @ d 1+ c! p p.angleturn @ 8 rshift d 2 + c! p p.buttons @ d 3 + c!
  d 4 + demorecord-p ! ;
: G_RecordDemo ( a u -- )
  s" .lmp" s+ demorecord-name 2!
  maxdemo @ allocate throw dup demorecord-buf ! maxdemo @ + demorecord-end !
  true demorecording ! ;
\ turn rounding when recording (applied when the local command is made)
: round-turn ( turn -- turn' )
  turn-rest @ + w16 { t }
  t 128 + -256 and w16 { r }
  t r - turn-rest ! r ;

\ ---------- title loop ----------
: (D_AdvanceDemo) true advancedemo ! ;
' (D_AdvanceDemo) is D_AdvanceDemo
: D_DoAdvanceDemo
  PST_LIVE consoleplayer @ player# p.playerstate !
  false advancedemo ! false usergame ! false paused ! ga_nothing gameaction !
  demosequence @ 1+ gameversion @ exe_ultimate >= if 7 else 6 then mod demosequence !
  demosequence @ case
    0 of commercial? if 385 else 170 then pagetic ! GS_DEMOSCREEN gamestate ! s" TITLEPIC" pagename 2!
         commercial? if mus_dm2ttl else mus_intro then 0 S_ChangeMusic endof
    1 of s" DEMO1" G_DeferedPlayDemo endof
    2 of 200 pagetic ! GS_DEMOSCREEN gamestate ! s" CREDIT" pagename 2! endof
    3 of s" DEMO2" G_DeferedPlayDemo endof
    4 of GS_DEMOSCREEN gamestate !
         commercial? if 385 pagetic ! s" TITLEPIC" pagename 2! mus_dm2ttl 0 S_ChangeMusic
         else 200 pagetic ! gameversion @ exe_ultimate >= if s" CREDIT" else s" HELP2" then pagename 2! then endof
    5 of s" DEMO3" G_DeferedPlayDemo endof
    6 of s" DEMO4" G_DeferedPlayDemo endof
  endcase ;
: D_PageTicker pagetic 1-! pagetic @ 0< if D_AdvanceDemo then ;
: D_StartTitle ga_nothing gameaction ! -1 demosequence ! D_AdvanceDemo ;

\ ---------- tics ----------
: P_RunThinkers
  thinkercap th.next @
  begin dup thinkercap <> while
    dup th.func @ case
      TH-REMOVED of dup th.next @ over th.prev @ th.next ! dup th.prev @ over th.next @ th.prev ! endof
      0 of endof
      depth >r over swap dup >r execute r> depth r> <> if
        cr ." thinker stack effect bad: " >name .name .s cr abort then drop 0
    endcase
    th.next @
  repeat drop ;

: P_Ticker
  paused @ if exit then
  netgame @ 0= menuactive @ and demoplayback @ 0= and consoleplayer @ player# p.viewz @ 1 <> and if exit then
  4 0 do i ingame? if i player# P_PlayerThink then loop
  P_RunThinkers
  P_UpdateSpecials
  P_RespawnSpecials
  leveltime 1+! ;

\ local command (built by the front end); 4 cells: forward side turn buttons
create localcmd 4 cells allot
create turbomsg 64 allot variable turbomsg-len
: player-color ( n -- a u ) case 0 of s" Green" endof 1 of s" Indigo" endof 2 of s" Brown" endof s" Red" rot endcase ;
: turbo-check ( p i -- )
  { p i }
  p p.forwardmove @ 50 > if true i cells turbomarks + ! then
  gametic @ 31 and 0= gametic @ 5 rshift 3 and i = and i cells turbomarks + @ and if
    i player-color turbomsg place s" :  is turbo!" turbomsg +place
    turbomsg count consoleplayer @ player# tuck p.messagelen ! p.message !
    false i cells turbomarks + ! then ;

defer G_DoSaveGame ' noop is G_DoSaveGame
defer G_DoLoadGame ' noop is G_DoLoadGame
defer G_DoScreenShot ' noop is G_DoScreenShot
variable savegameslot

: G_Ticker
  4 0 do i ingame? if i player# p.playerstate @ PST_REBORN = if i G_DoReborn then then loop
  begin gameaction @ ga_nothing <> while
    gameaction @ case
      ga_loadlevel of G_DoLoadLevel endof
      ga_newgame of G_DoNewGame endof
      ga_loadgame of G_DoLoadGame endof
      ga_savegame of G_DoSaveGame endof
      ga_playdemo of G_DoPlayDemo endof
      ga_completed of G_DoCompleted endof
      ga_victory of F_StartFinale ga_nothing gameaction ! endof
      ga_worlddone of G_DoWorldDone endof
      ga_screenshot of G_DoScreenShot ga_nothing gameaction ! endof
    endcase
  repeat
  4 0 do i ingame? if
      i player# { p }
      i consoleplayer @ = if
        localcmd @ p p.forwardmove ! localcmd cell+ @ p p.sidemove !
        localcmd 2 cells + @ demorecording @ if round-turn then p p.angleturn ! localcmd 3 cells + @ p p.buttons ! then
      demoplayback @ if p G_ReadDemoTiccmd then
      demorecording @ if p G_WriteDemoTiccmd then
      i ingame? if p i turbo-check then
    then loop
  4 0 do i ingame? if i player# p.buttons @ { b }
      b BT_SPECIAL and if
        b BT_SPECIALMASK and case
          BTS_PAUSE of paused @ 0= paused ! paused @ if S_PauseSound else S_ResumeSound then endof
          BTS_SAVEGAME of b BTS_SAVEMASK and BTS_SAVESHIFT rshift savegameslot ! ga_savegame gameaction ! endof
        endcase then
    then loop
  gamestate @ case
    GS_LEVEL of P_Ticker ST_Ticker AM_Ticker HU_Ticker endof
    GS_INTERMISSION of WI_Ticker endof
    GS_FINALE of F_Ticker endof
    GS_DEMOSCREEN of D_PageTicker endof
  endcase ;

defer tic-hook ' noop is tic-hook
: run-tic ( -- )
  advancedemo @ if D_DoAdvanceDemo then
  M_Ticker G_Ticker gametic 1+! tic-hook ;

: init-player-nums 4 0 do i i player# p.num ! loop ; init-player-nums
