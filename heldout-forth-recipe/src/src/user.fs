\ user.fs -- the player's tic (spec 04 §9)

41 units constant VIEWHEIGHT
16 units constant MAXBOB
$038E38E3 constant ANG5
variable onground

: P_Thrust ( player angle move -- )
  { p an move } an >fine to an
  p p.mo @ { mo }
  mo m.momx @ move an fcos fixmul + w32 mo m.momx !
  mo m.momy @ move an fsin fixmul + w32 mo m.momy ! ;

: P_CalcHeight ( player -- )
  { p } p p.mo @ { mo }
  mo m.momx @ dup fixmul mo m.momy @ dup fixmul + w32 2 sar MAXBOB min p p.bob !
  p p.cheats @ CF_NOMOMENTUM and onground @ 0= or if
    mo m.z @ p p.viewheight @ + w32 p p.viewz ! exit then
  8192 20 / leveltime @ * w32 FINEMASK and { an }
  p p.bob @ 2/ an fsin fixmul { bob }
  p p.playerstate @ PST_LIVE = if
    p p.viewheight @ p p.deltaviewheight @ + w32 p p.viewheight !
    p p.viewheight @ VIEWHEIGHT > if VIEWHEIGHT p p.viewheight ! 0 p p.deltaviewheight ! then
    p p.viewheight @ VIEWHEIGHT 2/ < if VIEWHEIGHT 2/ p p.viewheight !
      p p.deltaviewheight @ 0<= if 1 p p.deltaviewheight ! then then
    p p.deltaviewheight @ if
      p p.deltaviewheight @ FRACUNIT 4 / + w32 dup 0= if drop 1 then p p.deltaviewheight ! then
  then
  mo m.z @ p p.viewheight @ + bob + w32
  mo m.ceilingz @ 4 units - w32 min p p.viewz ! ;

: P_MovePlayer ( player -- )
  { p } p p.mo @ { mo }
  mo m.angle @ p p.angleturn @ 16 lshift + u32 mo m.angle !
  mo m.z @ mo m.floorz @ <= onground !
  p p.forwardmove @ onground @ and if p mo m.angle @ p p.forwardmove @ 2048 * P_Thrust then
  p p.sidemove @ onground @ and if p mo m.angle @ ANG90 a- p p.sidemove @ 2048 * P_Thrust then
  p p.forwardmove @ p p.sidemove @ or mo m.state @ S:player = and if mo S:player-chase-1 P_SetMobjState drop then ;

: P_DeathThink ( player -- )
  { p } p p.mo @ { mo }
  p P_MovePsprites
  p p.viewheight @ 6 units > if p p.viewheight @ FRACUNIT - p p.viewheight ! then
  p p.viewheight @ 6 units < if 6 units p p.viewheight ! then
  0 p p.deltaviewheight !
  mo m.z @ mo m.floorz @ <= onground !
  p P_CalcHeight
  p p.attacker @ dup 0<> swap mo <> and if
    p p.attacker @ { att }
    mo m.x @ mo m.y @ att m.x @ att m.y @ R_PointToAngle2 { an }
    an mo m.angle @ a- { delta }
    delta ANG5 u< delta ANG5 negate u32 u> or if
      an mo m.angle ! p p.damagecount @ if p p.damagecount 1-! then
    else delta ANG180 u< if mo m.angle @ ANG5 a+ else mo m.angle @ ANG5 a- then mo m.angle ! then
  else p p.damagecount @ if p p.damagecount 1-! then then
  p p.buttons @ BT_USE and if PST_REBORN p p.playerstate ! then ;

: P_PlayerThink ( player -- )
  { p } p p.mo @ { mo }
  p p.cheats @ CF_NOCLIP and if mo MF:no-clipping mflag+ else mo MF:no-clipping mflag- then
  mo MF:just-attacked mflag? if
    0 p p.angleturn ! 100 p p.forwardmove ! 0 p p.sidemove ! mo MF:just-attacked mflag- then
  p p.playerstate @ PST_DEAD = if p P_DeathThink exit then
  mo m.reactiontime @ if mo m.reactiontime 1-! else p P_MovePlayer then
  p P_CalcHeight
  mo m.subsector @ ss.sector @ sec.special @ if p P_PlayerInSpecialSector then
  p p.buttons @ BT_SPECIAL and if 0 p p.buttons ! then
  p p.buttons @ BT_CHANGE and if
    p p.buttons @ BT_WEAPONMASK and BT_WEAPONSHIFT rshift { nw }
    nw wp_fist = wp_chainsaw p p.weapon @ and
    p p.readyweapon @ wp_chainsaw = pw_strength p p.power @ 0<> and 0= and if wp_chainsaw to nw then
    gamemode @ commercial = nw wp_shotgun = and wp_supershotgun p p.weapon @ and
    p p.readyweapon @ wp_supershotgun <> and if wp_supershotgun to nw then
    nw p p.weapon @ nw p p.readyweapon @ <> and if
      nw wp_plasma <> nw wp_bfg <> and gamemode @ shareware <> or if nw p p.pendingweapon ! then then
  then
  p p.buttons @ BT_USE and if p p.usedown @ 0= if p P_UseLines true p p.usedown ! then
  else false p p.usedown ! then
  p P_MovePsprites
  pw_strength p p.power @ if pw_strength p p.power 1+! then
  pw_invulnerability p p.power @ if pw_invulnerability p p.power 1-! then
  pw_invisibility p p.power @ if pw_invisibility p p.power 1-!
    pw_invisibility p p.power @ 0= if mo MF:shadowed mflag- then then
  pw_infrared p p.power @ if pw_infrared p p.power 1-! then
  pw_ironfeet p p.power @ if pw_ironfeet p p.power 1-! then
  p p.damagecount @ if p p.damagecount 1-! then
  p p.bonuscount @ if p p.bonuscount 1-! then
  pw_invulnerability p p.power @ ?dup if
    dup 128 > swap 8 and or if 32 else 0 then
  else pw_infrared p p.power @ ?dup if dup 128 > swap 8 and or if 1 else 0 then else 0 then then
  p p.fixedcolormap ! ;
