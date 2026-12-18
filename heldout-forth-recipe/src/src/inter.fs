\ inter.fs -- items, damage, death

: txt ( idx -- a u ) 4 * cells texts-tab + 2@str ;
: set-message ( p idx -- ) txt rot dup >r p.messagelen ! r> p.message ! ;
defer AM_Stop
create clipammo 10 , 4 , 20 , 1 ,
6 constant BONUSADD
100 constant BASETHRESHOLD

: P_GiveAmmo ( player ammo num -- f )
  { player ammo num }
  ammo am_noammo = if false exit then
  ammo player p.ammo# @ ammo player p.maxammo# @ = if false exit then
  num if num ammo clipammo cell@ * else ammo clipammo cell@ 2/ then to num
  gameskill @ 0= gameskill @ 4 = or if num 2* to num then
  ammo player p.ammo# @ { oldammo }
  oldammo num + ammo player p.maxammo# @ min ammo player p.ammo# !
  oldammo if true exit then
  player p.readyweapon @ { rw }
  ammo case
    am_clip of rw wp_fist = if wp_chaingun player p.weapon @ if wp_chaingun else wp_pistol then player p.pendingweapon ! then endof
    am_shell of rw wp_fist = rw wp_pistol = or if wp_shotgun player p.weapon @ if wp_shotgun player p.pendingweapon ! then then endof
    am_cell of rw wp_fist = rw wp_pistol = or if wp_plasma player p.weapon @ if wp_plasma player p.pendingweapon ! then then endof
    am_misl of rw wp_fist = if wp_missile player p.weapon @ if wp_missile player p.pendingweapon ! then then endof
  endcase true ;

: P_GiveWeapon ( player weapon dropped -- f )
  { player weapon dropped }
  netgame @ deathmatch @ 2 <> and dropped 0= and if
    weapon player p.weapon @ if false exit then
    player p.bonuscount @ BONUSADD + player p.bonuscount !
    true weapon player p.weapon !
    player weapon wi wi.ammo @ deathmatch @ if 5 else 2 then P_GiveAmmo drop
    weapon player p.pendingweapon !
    player consoleplayer @ player# = if 0 sfx_wpnup S_StartSound then
    false exit then
  weapon wi wi.ammo @ am_noammo <> if player weapon wi wi.ammo @ dropped if 1 else 2 then P_GiveAmmo
  else false then { gaveammo }
  weapon player p.weapon @ if false else true weapon player p.weapon ! weapon player p.pendingweapon ! true then
  gaveammo or ;

: P_GiveBody ( player num -- f )
  { player num }
  player p.health @ 100 >= if false exit then
  player p.health @ num + 100 min player p.health !
  player p.health @ player p.mo @ m.health ! true ;
: P_GiveArmor ( player type -- f )
  { player type }
  type 100 * player p.armorpoints @ <= if false exit then
  type player p.armortype ! type 100 * player p.armorpoints ! true ;
: P_GiveCard ( player card -- )
  { player card }
  card player p.card @ if exit then
  BONUSADD player p.bonuscount ! 1 card player p.card ! ;
: P_GivePower ( player power -- f )
  { player power }
  power case
    pw_invulnerability of INVULNTICS power player p.power ! true exit endof
    pw_invisibility of INVISTICS power player p.power ! player p.mo @ MF:shadowed mflag+ true exit endof
    pw_infrared of INFRATICS power player p.power ! true exit endof
    pw_ironfeet of IRONTICS power player p.power ! true exit endof
    pw_strength of player 100 P_GiveBody drop 1 power player p.power ! true exit endof
  endcase
  power player p.power @ if false exit then
  1 power player p.power ! true ;

: (P_TouchSpecialThing) ( special toucher -- )
  { special toucher }
  special m.z @ toucher m.z @ - w32 { delta }
  delta toucher m.height @ > delta -8 units < or if exit then
  sfx_itemup { sound }
  toucher m.player @ { player }
  toucher m.health @ 0<= if exit then
  special m.sprite @ { spr }
  spr case
    SPR_ARM1 of player 1 P_GiveArmor 0= if exit then player T:pickup-green-armor set-message endof
    SPR_ARM2 of player 2 P_GiveArmor 0= if exit then player T:pickup-blue-armor set-message endof
    SPR_BON1 of player p.health @ 1+ 200 min player p.health ! player p.health @ player p.mo @ m.health !
      player T:pickup-health-bonus set-message endof
    SPR_BON2 of player p.armorpoints @ 1+ 200 min player p.armorpoints !
      player p.armortype @ 0= if 1 player p.armortype ! then player T:pickup-armor-bonus set-message endof
    SPR_SOUL of player p.health @ 100 + 200 min player p.health ! player p.health @ player p.mo @ m.health !
      player T:pickup-soulsphere set-message sfx_getpow to sound endof
    SPR_MEGA of commercial? 0= if exit then 200 player p.health ! 200 player p.mo @ m.health !
      player 2 P_GiveArmor drop player T:pickup-megasphere set-message sfx_getpow to sound endof
    SPR_BKEY of 0 player p.card @ 0= if player T:pickup-blue-keycard set-message then player 0 P_GiveCard netgame @ if exit then endof
    SPR_YKEY of 1 player p.card @ 0= if player T:pickup-yellow-keycard set-message then player 1 P_GiveCard netgame @ if exit then endof
    SPR_RKEY of 2 player p.card @ 0= if player T:pickup-red-keycard set-message then player 2 P_GiveCard netgame @ if exit then endof
    SPR_BSKU of 3 player p.card @ 0= if player T:pickup-blue-skull-key set-message then player 3 P_GiveCard netgame @ if exit then endof
    SPR_YSKU of 4 player p.card @ 0= if player T:pickup-yellow-skull-key set-message then player 4 P_GiveCard netgame @ if exit then endof
    SPR_RSKU of 5 player p.card @ 0= if player T:pickup-red-skull-key set-message then player 5 P_GiveCard netgame @ if exit then endof
    SPR_STIM of player 10 P_GiveBody 0= if exit then player T:pickup-stimpack set-message endof
    SPR_MEDI of player 25 P_GiveBody 0= if exit then
      player p.health @ 25 < if T:pickup-medikit-when-badly-hurt else T:pickup-medikit then player swap set-message endof
    SPR_PINV of player pw_invulnerability P_GivePower 0= if exit then player T:pickup-invulnerability set-message sfx_getpow to sound endof
    SPR_PSTR of player pw_strength P_GivePower 0= if exit then player T:pickup-berserk-pack set-message
      player p.readyweapon @ wp_fist <> if wp_fist player p.pendingweapon ! then sfx_getpow to sound endof
    SPR_PINS of player pw_invisibility P_GivePower 0= if exit then player T:pickup-partial-invisibility set-message sfx_getpow to sound endof
    SPR_SUIT of player pw_ironfeet P_GivePower 0= if exit then player T:pickup-radiation-suit set-message sfx_getpow to sound endof
    SPR_PMAP of player pw_allmap P_GivePower 0= if exit then player T:pickup-computer-map set-message sfx_getpow to sound endof
    SPR_PVIS of player pw_infrared P_GivePower 0= if exit then player T:pickup-light-visor set-message sfx_getpow to sound endof
    SPR_CLIP of player am_clip special MF:dropped mflag? if 0 else 1 then P_GiveAmmo 0= if exit then player T:pickup-clip set-message endof
    SPR_AMMO of player am_clip 5 P_GiveAmmo 0= if exit then player T:pickup-box-of-bullets set-message endof
    SPR_ROCK of player am_misl 1 P_GiveAmmo 0= if exit then player T:pickup-rocket set-message endof
    SPR_BROK of player am_misl 5 P_GiveAmmo 0= if exit then player T:pickup-box-of-rockets set-message endof
    SPR_CELL of player am_cell 1 P_GiveAmmo 0= if exit then player T:pickup-energy-cell set-message endof
    SPR_CELP of player am_cell 5 P_GiveAmmo 0= if exit then player T:pickup-cell-pack set-message endof
    SPR_SHEL of player am_shell 1 P_GiveAmmo 0= if exit then player T:pickup-shells set-message endof
    SPR_SBOX of player am_shell 5 P_GiveAmmo 0= if exit then player T:pickup-box-of-shells set-message endof
    SPR_BPAK of player p.backpack @ 0= if 4 0 do i player p.maxammo# dup @ 2* swap ! loop true player p.backpack ! then
      4 0 do player i 1 P_GiveAmmo drop loop player T:pickup-backpack set-message endof
    SPR_BFUG of player wp_bfg false P_GiveWeapon 0= if exit then player T:pickup-BFG set-message sfx_wpnup to sound endof
    SPR_MGUN of player wp_chaingun special MF:dropped mflag? P_GiveWeapon 0= if exit then player T:pickup-chaingun set-message sfx_wpnup to sound endof
    SPR_CSAW of player wp_chainsaw false P_GiveWeapon 0= if exit then player T:pickup-chainsaw set-message sfx_wpnup to sound endof
    SPR_LAUN of player wp_missile false P_GiveWeapon 0= if exit then player T:pickup-rocket-launcher set-message sfx_wpnup to sound endof
    SPR_PLAS of player wp_plasma false P_GiveWeapon 0= if exit then player T:pickup-plasma-rifle set-message sfx_wpnup to sound endof
    SPR_SHOT of player wp_shotgun special MF:dropped mflag? P_GiveWeapon 0= if exit then player T:pickup-shotgun set-message sfx_wpnup to sound endof
    SPR_SGN2 of player wp_supershotgun special MF:dropped mflag? P_GiveWeapon 0= if exit then player T:pickup-super-shotgun set-message sfx_wpnup to sound endof
    s" P_SpecialThing: Unknown gettable thing" fatal
  endcase
  special MF:counts-as-item mflag? if player p.itemcount 1+! then
  special P_RemoveMobj
  player p.bonuscount @ BONUSADD + player p.bonuscount !
  player consoleplayer @ player# = if 0 sound S_StartSound then ;
' (P_TouchSpecialThing) is P_TouchSpecialThing

: P_DropWeapon ( player -- ) { p } p ps_weapon p p.readyweapon @ wi wi.downstate @ P_SetPsprite ;

: (P_KillMobj) ( source target -- )
  { source target }
  target m.flags @ MF:shootable MF:floats or MF:charging or invert and target m.flags !
  target m.type @ MT:lost-soul <> if target MF:no-gravity mflag- then
  target m.flags @ MF:corpse or MF:crosses-ledges or target m.flags !
  target m.height @ 2 sar target m.height !
  source if source m.player @ else 0 then ?dup if { sp }
    target MF:counts-as-kill mflag? if sp p.killcount 1+! then
    target m.player @ ?dup if p.num @ sp p.frag 1 swap +! then
  else
    netgame @ 0= target MF:counts-as-kill mflag? and if 0 player# p.killcount 1+! then
  then
  target m.player @ ?dup if { tp }
    source 0= if tp p.num @ tp p.frag 1 swap +! then
    target MF:solid mflag-
    PST_DEAD tp p.playerstate !
    tp P_DropWeapon
    tp consoleplayer @ player# = automapactive @ and if AM_Stop then
  then
  target m.health @ target m.info mi.spawnhealth @ negate < target m.info mi.xdeathstate @ 0<> and if
    target target m.info mi.xdeathstate @ else target target m.info mi.deathstate @ then P_SetMobjState drop
  target m.tics @ P_Random 3 and - dup 1 < if drop 1 then target m.tics !
  target m.type @ case
    MT:ss-soldier of MT:clip endof
    MT:zombieman of MT:clip endof
    MT:shotgun-guy of MT:shotgun-pickup endof
    MT:chaingunner of MT:chaingun-pickup endof
    drop exit
  endcase { item }
  target m.x @ target m.y @ ONFLOORZ item P_SpawnMobj MF:dropped mflag+ ;
' (P_KillMobj) is P_KillMobj

: (P_DamageMobj) ( target inflictor source damage -- )
  { target inflictor source damage }
  target MF:shootable mflag? 0= if exit then
  target m.health @ 0<= if exit then
  target MF:charging mflag? if 0 target m.momx ! 0 target m.momy ! 0 target m.momz ! then
  target m.player @ { player }
  player gameskill @ 0= and if damage 2/ to damage then
  inflictor target MF:no-clipping mflag? 0= and
  source if source m.player @ dup if p.readyweapon @ wp_chainsaw <> else drop true then else true then and if
    inflictor m.x @ inflictor m.y @ target m.x @ target m.y @ R_PointToAngle2 { ang }
    damage 8192 * 100 * w32 target m.info mi.mass @ s/ { thrust }
    damage 40 < damage target m.health @ > and target m.z @ inflictor m.z @ - w32 64 units > and if
      P_Random 1 and if ang ANG180 a+ to ang thrust 4 * w32 to thrust then then
    ang >fine { an }
    target m.momx @ thrust an fcos fixmul + w32 target m.momx !
    target m.momy @ thrust an fsin fixmul + w32 target m.momy !
  then
  player if
    target m.subsector @ ss.sector @ sec.special @ 11 = damage target m.health @ >= and if target m.health @ 1- to damage then
    damage 1000 < player p.cheats @ CF_GODMODE and pw_invulnerability player p.power @ or 0<> and if exit then
    player p.armortype @ if
      player p.armortype @ 1 = if damage 3 s/ else damage 2 s/ then { saved }
      player p.armorpoints @ saved <= if player p.armorpoints @ to saved 0 player p.armortype ! then
      player p.armorpoints @ saved - player p.armorpoints !
      damage saved - to damage
    then
    player p.health @ damage - 0 max player p.health !
    source player p.attacker !
    player p.damagecount @ damage + 100 min player p.damagecount !
  then
  target m.health @ damage - w32 target m.health !
  target m.health @ 0<= if source target P_KillMobj exit then
  P_Random target m.info mi.painchance @ < target MF:charging mflag? 0= and if
    target MF:just-hurt mflag+ target target m.info mi.painstate @ P_SetMobjState drop then
  0 target m.reactiontime !
  target m.threshold @ 0= target m.type @ MT:arch-vile = or source 0<> and if
    source target <> source m.type @ MT:arch-vile <> and if
      source target m.target ! BASETHRESHOLD target m.threshold !
      target m.state @ target m.info mi.spawnstate @ = target m.info mi.seestate @ 0<> and if
        target target m.info mi.seestate @ P_SetMobjState drop then
    then
  then ;
' (P_DamageMobj) is P_DamageMobj
