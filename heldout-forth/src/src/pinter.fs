\ pinter.fs - items, damage, death (chapter 07); messages
: player-msg ( addr u pl -- ) setmsg ;
create maxammo-init 200 , 50 , 300 , 50 ,
create clipammo 10 , 4 , 20 , 1 ,
6 constant BONUSADD
defer DropWeapon ( pl -- )
: GiveAmmo { pl am num -- f }
  am am_noammo = if false exit then
  pl pl.ammo am th { a } pl pl.maxammo am th @ { mx }
  a @ mx = if false exit then
  clipammo am th @ num if num * else 2/ then
  gameskill sk_baby = gameskill sk_nightmare = or if 2* then
  a @ { old } old + mx min a !
  old if true exit then
  pl pl.readyweapon @ { rw } pl pl.weaponowned { own } pl pl.pendingweapon { pend }
  am case
    am_clip of rw wp_fist = if own wp_chaingun th @ if wp_chaingun else wp_pistol then pend ! then endof
    am_shell of rw wp_fist = rw wp_pistol = or own wp_shotgun th @ and if wp_shotgun pend ! then endof
    am_cell of rw wp_fist = rw wp_pistol = or own wp_plasma th @ and if wp_plasma pend ! then endof
    am_misl of rw wp_fist = own wp_missile th @ and if wp_missile pend ! then endof
  endcase true ;
: GiveWeapon { pl w dropped -- f }
  pl pl.weaponowned w th { own } w weapon> wi.ammo @ { am }
  netgame deathmatch 2 <> and dropped 0= and if
    own @ if false exit then
    BONUSADD pl pl.bonuscount +! 1 own !
    pl am deathmatch if 5 else 2 then GiveAmmo drop
    w pl pl.pendingweapon !
    pl consoleplr = if 0 sfx_wpnup S_StartSound then false exit then
  am am_noammo <> if pl am dropped if 1 else 2 then GiveAmmo else false then
  own @ 0= if 1 own ! w pl pl.pendingweapon ! drop true then ;
: GiveBody { pl num -- f }
  pl pl.health @ 100 >= if false exit then
  pl pl.health @ num + 100 min dup pl pl.health ! pl pl.mo @ mo.health ! true ;
: GiveArmor { pl ty -- f }
  pl pl.armorpoints @ ty 100 * >= if false exit then
  ty pl pl.armortype ! ty 100 * pl pl.armorpoints ! true ;
: GiveCard { pl c -- }
  pl pl.cards c th @ if exit then BONUSADD pl pl.bonuscount ! 1 pl pl.cards c th ! ;
: GivePower { pl p -- f }
  pl pl.powers p th { a }
  p case
    pw_invulnerability of 30 35 * a ! true endof
    pw_invisibility of 60 35 * a ! MF_SHADOW pl pl.mo @ mo.flags on! true endof
    pw_infrared of 120 35 * a ! true endof
    pw_ironfeet of 60 35 * a ! true endof
    pw_strength of pl 100 GiveBody drop 1 a ! true endof
    drop a @ if false else 1 a ! true then 0
  endcase ;

0 value tsnd
: cardpick { pl c addr u -- keep? } \ true when the key must stay (netgame)
  pl pl.cards c th @ 0= if addr u pl player-msg then pl c GiveCard netgame ;
: (TouchSpecialThing) { sp toucher -- }
  sp mo.z @ toucher mo.z @ -w { delta }
  delta toucher mo.height @ > delta -8 FRACUNIT * < or if exit then
  sfx_itemup to tsnd
  toucher mo.player @ { pl }
  toucher mo.health @ 0<= if exit then
  sp mo.flags @ MF_DROPPED and 0<> { dr }
  sp mo.sprite @ case
    SPR_ARM1 of pl 1 GiveArmor 0= if exit then s" GOTARMOR" endof
    SPR_ARM2 of pl 2 GiveArmor 0= if exit then s" GOTMEGA" endof
    SPR_BON1 of pl pl.health @ 1+ 200 min dup pl pl.health ! pl pl.mo @ mo.health ! s" GOTHTHBONUS" endof
    SPR_BON2 of pl pl.armorpoints @ 1+ 200 min pl pl.armorpoints !
      pl pl.armortype @ 0= if 1 pl pl.armortype ! then s" GOTARMBONUS" endof
    SPR_SOUL of pl pl.health @ 100 + 200 min dup pl pl.health ! pl pl.mo @ mo.health !
      sfx_getpow to tsnd s" GOTSUPER" endof
    SPR_MEGA of gamemode commercial <> if exit then 200 pl pl.health ! 200 pl pl.mo @ mo.health !
      pl 2 GiveArmor drop sfx_getpow to tsnd s" GOTMSPHERE" endof
    SPR_BKEY of pl it_bluecard s" GOTBLUECARD" cardpick if exit then 0 0 endof
    SPR_YKEY of pl it_yellowcard s" GOTYELWCARD" cardpick if exit then 0 0 endof
    SPR_RKEY of pl it_redcard s" GOTREDCARD" cardpick if exit then 0 0 endof
    SPR_BSKU of pl it_blueskull s" GOTBLUESKUL" cardpick if exit then 0 0 endof
    SPR_YSKU of pl it_yellowskull s" GOTYELWSKUL" cardpick if exit then 0 0 endof
    SPR_RSKU of pl it_redskull s" GOTREDSKULL" cardpick if exit then 0 0 endof
    SPR_STIM of pl 10 GiveBody 0= if exit then s" GOTSTIM" endof
    SPR_MEDI of pl 25 GiveBody 0= if exit then
      pl pl.health @ 25 < if s" GOTMEDINEED" else s" GOTMEDIKIT" then endof
    SPR_PINV of pl pw_invulnerability GivePower 0= if exit then sfx_getpow to tsnd s" GOTINVUL" endof
    SPR_PSTR of pl pw_strength GivePower 0= if exit then
      pl pl.readyweapon @ wp_fist <> if wp_fist pl pl.pendingweapon ! then sfx_getpow to tsnd s" GOTBERSERK" endof
    SPR_PINS of pl pw_invisibility GivePower 0= if exit then sfx_getpow to tsnd s" GOTINVIS" endof
    SPR_SUIT of pl pw_ironfeet GivePower 0= if exit then sfx_getpow to tsnd s" GOTSUIT" endof
    SPR_PMAP of pl pw_allmap GivePower 0= if exit then sfx_getpow to tsnd s" GOTMAP" endof
    SPR_PVIS of pl pw_infrared GivePower 0= if exit then sfx_getpow to tsnd s" GOTVISOR" endof
    SPR_CLIP of pl am_clip dr if 0 else 1 then GiveAmmo 0= if exit then s" GOTCLIP" endof
    SPR_AMMO of pl am_clip 5 GiveAmmo 0= if exit then s" GOTCLIPBOX" endof
    SPR_ROCK of pl am_misl 1 GiveAmmo 0= if exit then s" GOTROCKET" endof
    SPR_BROK of pl am_misl 5 GiveAmmo 0= if exit then s" GOTROCKBOX" endof
    SPR_CELL of pl am_cell 1 GiveAmmo 0= if exit then s" GOTCELL" endof
    SPR_CELP of pl am_cell 5 GiveAmmo 0= if exit then s" GOTCELLBOX" endof
    SPR_SHEL of pl am_shell 1 GiveAmmo 0= if exit then s" GOTSHELLS" endof
    SPR_SBOX of pl am_shell 5 GiveAmmo 0= if exit then s" GOTSHELLBOX" endof
    SPR_BPAK of
      pl pl.backpack @ 0= if 4 0 do pl pl.maxammo i th dup @ 2* swap ! loop 1 pl pl.backpack ! then
      4 0 do pl i 1 GiveAmmo drop loop s" GOTBACKPACK" endof
    SPR_BFUG of pl wp_bfg false GiveWeapon 0= if exit then sfx_wpnup to tsnd s" GOTBFG9000" endof
    SPR_MGUN of pl wp_chaingun dr GiveWeapon 0= if exit then sfx_wpnup to tsnd s" GOTCHAINGUN" endof
    SPR_CSAW of pl wp_chainsaw false GiveWeapon 0= if exit then sfx_wpnup to tsnd s" GOTCHAINSAW" endof
    SPR_LAUN of pl wp_missile false GiveWeapon 0= if exit then sfx_wpnup to tsnd s" GOTLAUNCHER" endof
    SPR_PLAS of pl wp_plasma false GiveWeapon 0= if exit then sfx_wpnup to tsnd s" GOTPLASMA" endof
    SPR_SHOT of pl wp_shotgun dr GiveWeapon 0= if exit then sfx_wpnup to tsnd s" GOTSHOTGUN" endof
    SPR_SGN2 of pl wp_supershotgun dr GiveWeapon 0= if exit then sfx_wpnup to tsnd s" GOTSHOTGUN2" endof
    s" P_SpecialThing: Unknown gettable thing" fatal
  endcase
  dup if pl player-msg else 2drop then
  sp mo.flags @ MF_COUNTITEM and if pl pl.itemcount 1+! then
  sp RemoveMobj
  BONUSADD pl pl.bonuscount +!
  pl consoleplr = if 0 tsnd S_StartSound then ;
' (TouchSpecialThing) is TouchSpecialThing

: KillMobj { source target -- }
  [ MF_SHOOTABLE MF_FLOAT or MF_SKULLFLY or ] literal target mo.flags off!
  target mo.type @ MT_SKULL <> if MF_NOGRAVITY target mo.flags off! then
  [ MF_CORPSE MF_DROPOFF or ] literal target mo.flags on!
  target mo.height @ 2 sra target mo.height !
  target mo.player @ { tpl }
  source if source mo.player @ else 0 then { spl }
  spl if
    target mo.flags @ MF_COUNTKILL and if spl pl.killcount 1+! then
    tpl if spl pl.frags tpl pl.idx @ th 1+! then
  else netgame 0= target mo.flags @ MF_COUNTKILL and 0<> and if 0 player> pl.killcount 1+! then then
  tpl if
    source 0= if tpl pl.frags tpl pl.idx @ th 1+! then
    MF_SOLID target mo.flags off!
    PST_DEAD tpl pl.playerstate !
    tpl DropWeapon
    tpl consoleplr = automapactive and if AM_Stop then then
  target mo.info @ { mi }
  target mo.health @ mi mi.spawnhealth @ negate < mi mi.xdeathstate @ 0<> and
  if mi mi.xdeathstate @ else mi mi.deathstate @ then target swap setstate
  P_Random 3 and negate target mo.tics +! target clamp-tics
  gameversion exe_chex = if exit then
  target mo.type @ case
    MT_WOLFSS of MT_CLIP endof
    MT_POSSESSED of MT_CLIP endof
    MT_SHOTGUY of MT_SHOTGUN endof
    MT_CHAINGUY of MT_CHAINGUN endof
    drop exit
  endcase { item }
  target mo.x @ target mo.y @ ONFLOORZ item SpawnMobj MF_DROPPED swap mo.flags on! ;

: (DamageMobj) { target inflictor source damage -- }
  target mo.flags @ MF_SHOOTABLE and 0= if exit then
  target mo.health @ 0<= if exit then
  target mo.flags @ MF_SKULLFLY and if 0 target mo.momx ! 0 target mo.momy ! 0 target mo.momz ! then
  target mo.player @ { pl }
  pl 0<> gameskill sk_baby = and if damage 1 sra to damage then
  inflictor if
    target mo.flags @ MF_NOCLIP and 0=
    source if source mo.player @ ?dup if pl.readyweapon @ wp_chainsaw <> and then then if
      inflictor mo.x @ inflictor mo.y @ target mo.x @ target mo.y @ PointToAngle2 { ang }
      damage 8192 *w 100 *w target mo.info @ mi.mass @ c/ { thrust }
      damage 40 < if damage target mo.health @ > if
        target mo.z @ inflictor mo.z @ -w 64 FRACUNIT * > if
          P_Random 1 and if ang ANG180 +a to ang thrust 4 *w to thrust then then then then
      thrust ang finecos fmul target mo.momx +w!
      thrust ang finesin fmul target mo.momy +w! then then
  pl if
    target mo.subsector @ ss.sector @ sec.special @ 11 = damage target mo.health @ >= and if
      target mo.health @ 1- to damage then
    damage 1000 < pl pl.cheats @ CF_GODMODE and pl pl.powers pw_invulnerability th @ or 0<> and if exit then
    pl pl.armortype @ if
      pl pl.armortype @ 1 = if damage 3 c/ else damage 2 c/ then { saved }
      pl pl.armorpoints @ saved <= if pl pl.armorpoints @ to saved 0 pl pl.armortype ! then
      saved negate pl pl.armorpoints +! damage saved - to damage then
    pl pl.health @ damage - 0 max pl pl.health !
    source pl pl.attacker !
    pl pl.damagecount @ damage + 100 min pl pl.damagecount ! then
  damage negate target mo.health +w!
  target mo.health @ 0<= if source target KillMobj exit then
  target mo.info @ { mi }
  P_Random mi mi.painchance @ < target mo.flags @ MF_SKULLFLY and 0= and if
    MF_JUSTHIT target mo.flags on! target mi mi.painstate @ setstate then
  0 target mo.reactiontime !
  target mo.threshold @ 0= target mo.type @ MT_VILE = or source 0<> and if
    source target <> gameversion exe_doom_1_5 < or source mo.type @ MT_VILE <> and if
      source target mo.target ! 100 target mo.threshold !
      target mo.state @ mi mi.spawnstate @ state> = mi mi.seestate @ 0<> and if
        target mi mi.seestate @ setstate then then then ;
' (DamageMobj) is DamageMobj
