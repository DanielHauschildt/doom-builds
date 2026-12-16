\ game.fs - game flow (chapters 01, 12, 16)
defer ST_Ticker ' noop is ST_Ticker   defer HU_Ticker ' noop is HU_Ticker   defer AM_Ticker ' noop is AM_Ticker
defer WI_Start ' noop is WI_Start     defer WI_Ticker ' noop is WI_Ticker
defer F_StartFinale ' noop is F_StartFinale  defer F_Ticker ' noop is F_Ticker
defer D_PageTicker ' noop is D_PageTicker    defer D_AdvanceDemo ' noop is D_AdvanceDemo
: G_DoLoadGame ga_nothing to gameaction ;       \ savegames are not supported
: G_DoSaveGame ga_nothing to gameaction s" GGSAVED" consoleplr setmsg ;  \ a demo can contain a save request
defer get-netcmd ( pl -- ) ' drop is get-netcmd  \ live input for the console player
defer quit-game  ' bye is quit-game
defer level-start-view ' noop is level-start-view

: (G_PlayerReborn) { pn -- }
  pn player> { p }
  p pl.frags 4 0 do dup i th @ swap loop drop p pl.killcount @ p pl.itemcount @ p pl.secretcount @ { f0 f1 f2 f3 k it s }
  p pl-size erase
  pn p pl.idx !
  f0 p pl.frags ! f1 p pl.frags 1 th ! f2 p pl.frags 2 th ! f3 p pl.frags 3 th !
  k p pl.killcount ! it p pl.itemcount ! s p pl.secretcount !
  1 p pl.usedown ! 1 p pl.attackdown ! PST_LIVE p pl.playerstate ! 100 p pl.health !
  wp_pistol p pl.readyweapon ! wp_pistol p pl.pendingweapon !
  1 p pl.weaponowned wp_fist th ! 1 p pl.weaponowned wp_pistol th ! 50 p pl.ammo am_clip th !
  4 0 do maxammo-init i th @ p pl.maxammo i th ! loop ;
' (G_PlayerReborn) is G_PlayerReborn

: G_CheckSpot { pn mt -- f }
  pn player> pl.mo @ { body } mt mt>xy { x y }
  body 0= if
    pn 0 ?do i player> pl.mo @ ?dup if dup mo.x @ x = swap mo.y @ y = and if false unloop exit then then loop true exit then
  body x y CheckPosition 0= if false exit then
  bodyqueslot 32 >= if bodyque bodyqueslot 31 and th @ RemoveMobj then
  body bodyque bodyqueslot 31 and th ! 1 +to bodyqueslot
  mt mt.angle @ mtangle { an }
  x 20 an finecos * +w y 20 an finesin * +w x y floor-at MT_TFOG SpawnMobj { mo }
  consoleplr pl.viewz @ 1 <> if mo sfx_telept S_StartMo then true ;
: pstart ( i -- mt ) mt-size * playerstarts + ;
: (DeathMatchSpawnPlayer) { pn -- }
  numdmstarts 4 < if s" Not enough deathmatch spots, 4 required" fatal then
  20 0 do P_Random numdmstarts mod mt-size * deathmatchstarts + { mt }
    pn mt G_CheckSpot if pn 1+ mt mt.type ! mt SpawnPlayer unloop exit then loop
  pn pstart SpawnPlayer ;
' (DeathMatchSpawnPlayer) is G_DeathMatchSpawnPlayer
: G_DoReborn { pn -- }
  netgame 0= if ga_loadlevel to gameaction exit then
  0 pn player> pl.mo @ mo.player !
  deathmatch if pn G_DeathMatchSpawnPlayer exit then
  pn pn pstart G_CheckSpot if pn pstart SpawnPlayer exit then
  4 0 do pn i pstart G_CheckSpot if
    pn 1+ i pstart mt.type ! i pstart SpawnPlayer i 1+ i pstart mt.type ! unloop exit then loop
  pn pstart SpawnPlayer ;

create skyname 8 allot
: set-sky
  gamemode commercial = if gamemap 12 < if 1 else gamemap 21 < if 2 else 3 then then else gameepisode then
  s" SKY" skyname swap move 48 + skyname 3 + c! skyname 4 CheckTextureNumForName 0 max to skytexture ;
: G_DoLoadLevel
  s" F_SKY1" FlatNumForName to skyflatnum
  gamemode commercial = gameversion exe_final2 >= and if set-sky then
  gametic to levelstarttic
  GS_LEVEL to gamestate
  4 0 do i player> { p }
    i in-game? p pl.playerstate @ PST_DEAD = and if PST_REBORN p pl.playerstate ! then
    p pl.frags 4 cells erase loop
  SetupLevel
  consoleplayer to displayplayer
  ga_nothing to gameaction
  false to paused ;
: ftics { from xt -- } S_SARG_PAIN2 1+ S_SARG_RUN1 do i state> st.tics dup @ xt execute swap ! loop ;
: fireball-speeds ( bruiser head troop -- )
  FRACUNIT * MT_TROOPSHOT info> mi.speed ! FRACUNIT * MT_HEADSHOT info> mi.speed ! FRACUNIT * MT_BRUISERSHOT info> mi.speed ! ;
: (half) 2/ ; : (dbl) 2* ;
: G_InitNew { skill ep map -- }
  false to paused
  skill sk_nightmare min to skill
  gameversion exe_ultimate >= if ep 0= if 4 to ep then else ep 1 max 3 min to ep then
  ep 1 > gamemode shareware = and if 1 to ep then
  map 1 max to map
  map 9 > gamemode commercial <> and if 9 to map then
  M_ClearRandom
  skill sk_nightmare = respawnparm or to respawnmonsters
  fastparm skill sk_nightmare = gameskill sk_nightmare <> and or if
    0 ['] (half) ftics 20 20 20 fireball-speeds
  else skill sk_nightmare <> gameskill sk_nightmare = and if
    0 ['] (dbl) ftics 15 10 10 fireball-speeds then then
  4 0 do PST_REBORN i player> pl.playerstate ! loop
  true to usergame false to demoplayback false to automapactive true to viewactive
  ep to gameepisode map to gamemap skill to gameskill
  set-sky
  G_DoLoadLevel ;
0 value d_skill 0 value d_episode 0 value d_map
: G_DeferedInitNew ( skill ep map -- ) to d_map to d_episode to d_skill ga_newgame to gameaction ;
: G_DoNewGame
  false to demoplayback false to netdemo false to netgame 0 to deathmatch
  0 playeringame 1 th ! 0 playeringame 2 th ! 0 playeringame 3 th !
  false to respawnparm false to fastparm false to nomonsters 0 to consoleplayer
  d_skill d_episode d_map G_InitNew ga_nothing to gameaction ;

\ ---- demos ----
create demoname 64 allot 0 value demonamelen
0 value demo_p 0 value demoend
: db@ ( -- b ) demo_p demoend >= if $80 else demo_p c@ then 1 +to demo_p ;
: G_DeferedPlayDemo ( a u -- ) 63 min dup to demonamelen demoname swap move ga_playdemo to gameaction ;
: basename ( a u -- a' u' ) \ strip directory and extension
  begin 2dup s" /" search while 1 /string 2nip repeat 2drop
  2dup s" ." search if nip - else 2drop then ;
: VanillaVersionCode gameversion case exe_doom_1_666 of 106 endof exe_doom_1_7 of 107 endof exe_doom_1_8 of 108 endof 109 swap endcase ;
: G_DoPlayDemo
  ga_nothing to gameaction
  demoname demonamelen CheckNumForName dup 0>= if dup lumpdata swap lumplen
  else drop demoname demonamelen r/o open-file if drop ." demo not found: " demoname demonamelen type cr 1 (bye) then
    close-file drop demoname demonamelen slurp then
  over + to demoend to demo_p
  db@ { v }
  v VanillaVersionCode <> if
    ." Demo is from a different game version! (read " v . ." )" cr 1 (bye) then
  db@ db@ db@ { sk ep mp }
  db@ to deathmatch db@ 0<> to respawnparm db@ 0<> to fastparm db@ 0<> to nomonsters db@ to consoleplayer
  4 0 do db@ 0<> playeringame i th ! loop
  1 in-game? if true to netgame true to netdemo then
  sk ep mp G_InitNew
  false to usergame true to demoplayback ;
: G_CheckDemoStatus
  demoplayback if
    singledemo if quit-game then
    false to demoplayback false to netdemo false to netgame 0 to deathmatch
    0 playeringame 1 th ! 0 playeringame 2 th ! 0 playeringame 3 th !
    false to respawnparm false to fastparm false to nomonsters 0 to consoleplayer
    D_AdvanceDemo then ;
: s8 ( b -- n ) dup 127 > if 256 - then ;
: s16 ( w -- n ) $ffff and dup 32767 > if 65536 - then ;
: G_ReadDemoTiccmd { p -- }
  demo_p demoend >= if true else demo_p c@ $80 = then if G_CheckDemoStatus exit then
  db@ s8 p pl.forwardmove ! db@ s8 p pl.sidemove ! db@ 8 lshift s16 p pl.angleturn ! db@ p pl.buttons ! ;

\ ---- level completion ----
:noname false to secretexit ga_completed to gameaction ; is G_ExitLevel
:noname gamemode commercial = s" MAP31" CheckNumForName 0< and 0= to secretexit ga_completed to gameaction ; is G_SecretExitLevel
0 value wm.didsecret 0 value wm.epsd 0 value wm.last 0 value wm.next 0 value wm.partime 0 value wm.stime
: G_PlayerFinishLevel { p -- }
  p pl.powers 6 cells erase p pl.cards 6 cells erase MF_SHADOW p pl.mo @ mo.flags off!
  0 p pl.extralight ! 0 p pl.fixedcolormap ! 0 p pl.damagecount ! 0 p pl.bonuscount ! ;
: G_DoCompleted
  ga_nothing to gameaction
  4 0 do i in-game? if i player> G_PlayerFinishLevel then loop
  automapactive if AM_Stop then
  gamemode commercial <> if
    gamemap 8 = if ga_victory to gameaction exit then
    gamemap 9 = if 4 0 do 1 i player> pl.didsecret ! loop then then
  consoleplr pl.didsecret @ to wm.didsecret
  gameepisode 1- to wm.epsd gamemap 1- to wm.last
  gamemode commercial = if
    secretexit if gamemap 15 = if 30 to wm.next then gamemap 31 = if 31 to wm.next then
    else gamemap 31 = gamemap 32 = or if 15 else gamemap then to wm.next then
    cpars gamemap 1- 31 min th @
  else
    secretexit if 8 else gamemap 9 = if
      gameepisode case 1 of 3 endof 2 of 5 endof 3 of 6 endof 4 of 2 endof 0 swap endcase
    else gamemap then then to wm.next
    pars gameepisode 4 min 10 * gamemap + th @
  then 35 * to wm.partime
  leveltime to wm.stime
  GS_INTERMISSION to gamestate false to viewactive false to automapactive
  WI_Start ;
: G_WorldDone
  ga_worlddone to gameaction
  secretexit if 1 consoleplr pl.didsecret ! then
  gamemode commercial = if
    gamemap 15 = gamemap 31 = or secretexit and
    gamemap 6 = or gamemap 11 = or gamemap 20 = or gamemap 30 = or if F_StartFinale then then ;
: G_DoWorldDone
  GS_LEVEL to gamestate wm.next 1+ to gamemap G_DoLoadLevel ga_nothing to gameaction true to viewactive ;

: P_Ticker
  paused if exit then
  netgame 0= menuactive and demoplayback 0= and consoleplr pl.viewz @ 1 <> and if exit then
  4 0 do i in-game? if i player> PlayerThink then loop
  RunThinkers UpdateSpecials RespawnSpecials
  1 +to leveltime ;

create turbomsg 64 allot
defer S_PauseSound ' noop is S_PauseSound
0 value savegameslot
: do-gameactions
  begin gameaction while
    gameaction case
      ga_loadlevel of G_DoLoadLevel endof
      ga_newgame of G_DoNewGame endof
      ga_loadgame of G_DoLoadGame endof
      ga_savegame of G_DoSaveGame endof
      ga_playdemo of G_DoPlayDemo endof
      ga_completed of G_DoCompleted endof
      ga_victory of F_StartFinale endof
      ga_worlddone of G_DoWorldDone endof
      ga_screenshot of ga_nothing to gameaction endof
    endcase repeat ;
: player-color ( i -- a u ) case 0 of s" HUSTR_PLRGREEN" endof 1 of s" HUSTR_PLRINDIGO" endof 2 of s" HUSTR_PLRBROWN" endof s" HUSTR_PLRRED" rot endcase ;
: turbo-message { i -- }
  i player-color $$ { a u } a turbomsg u move s" is turbo!" turbomsg u + swap move turbomsg u 9 + consoleplr setmsg ;
: G_Ticker
  4 0 do i in-game? if i player> pl.playerstate @ PST_REBORN = if i G_DoReborn then then loop
  do-gameactions
  4 0 do i in-game? if i player> { p }
    p get-netcmd
    demoplayback if p G_ReadDemoTiccmd then
    p pl.forwardmove @ $32 > gametic 31 and 0= and gametic 5 rshift 3 and i = and if i turbo-message then
  then loop
  4 0 do i in-game? if i player> pl.buttons @ { b } b BT_SPECIAL and if
    b 3 and 1 = if paused 0= to paused S_PauseSound then
    b 3 and 2 = if b 2 rshift 7 and to savegameslot ga_savegame to gameaction then then then loop
  gamestate case
    GS_LEVEL of P_Ticker ST_Ticker AM_Ticker HU_Ticker endof
    GS_INTERMISSION of WI_Ticker endof
    GS_FINALE of F_Ticker endof
    GS_DEMOSCREEN of D_PageTicker endof
  endcase ;
