\ puser.fs - player movement and thinking (chapter 04)
defer PlayerInSpecialSector ( pl -- )
defer G_PlayerReborn ( i -- )
defer ST_HU_Start  ' noop is ST_HU_Start
0 value onground
$038E38E3 constant ANG5
: Thrust { pl angle move -- }
  pl pl.mo @ { mo }
  move angle finecos fmul mo mo.momx +w! move angle finesin fmul mo mo.momy +w! ;
: MovePlayer { pl -- }
  pl pl.mo @ { mo }
  pl pl.angleturn @ 16 lshift mo mo.angle @ +a mo mo.angle !
  mo mo.z @ mo mo.floorz @ <= to onground
  pl pl.forwardmove @ if onground if pl mo mo.angle @ pl pl.forwardmove @ 2048 * Thrust then then
  pl pl.sidemove @ if onground if pl mo mo.angle @ ANG90 -a pl pl.sidemove @ 2048 * Thrust then then
  pl pl.forwardmove @ pl pl.sidemove @ or mo mo.state @ S_PLAY state> = and if mo S_PLAY_RUN1 setstate then ;
: CalcHeight { pl -- }
  pl pl.mo @ { mo }
  mo mo.momx @ dup fmul mo mo.momy @ dup fmul +w 2 sra $100000 min pl pl.bob !
  pl pl.cheats @ CF_NOMOMENTUM and onground 0= or if
    mo mo.z @ pl pl.viewheight @ +w pl pl.viewz ! exit then
  pl pl.bob @ 2 c/ finesine 409 leveltime *w 8191 and th @ fmul { bob }
  pl pl.playerstate @ PST_LIVE = if
    pl pl.viewheight { vh } pl pl.deltaviewheight { dvh }
    dvh @ vh +w!
    vh @ EYEHEIGHT > if EYEHEIGHT vh ! 0 dvh ! then
    vh @ EYEHEIGHT 2/ < if EYEHEIGHT 2/ vh ! dvh @ 0<= if 1 dvh ! then then
    dvh @ if FRACUNIT 4 / dvh +w! dvh @ 0= if 1 dvh ! then then then
  mo mo.z @ pl pl.viewheight @ +w bob +w mo mo.ceilingz @ 4 FRACUNIT * -w min pl pl.viewz ! ;
: dec-damage ( pl -- ) pl.damagecount dup @ if 1-! else drop then ;
: DeathThink { pl -- }
  pl MovePsprites
  pl pl.mo @ { mo } pl pl.viewheight { vh }
  vh @ 6 FRACUNIT * > if FRACUNIT negate vh +w! then
  vh @ 6 FRACUNIT * < if 6 FRACUNIT * vh ! then
  0 pl pl.deltaviewheight !
  mo mo.z @ mo mo.floorz @ <= to onground
  pl CalcHeight
  pl pl.attacker @ { at }
  at 0<> at mo <> and if
    mo mo.x @ mo mo.y @ at mo.x @ at mo.y @ PointToAngle2 { angle }
    angle mo mo.angle @ -a { delta }
    delta ANG5 < delta ANG5 negate u32 > or if angle mo mo.angle ! pl dec-damage
    else mo mo.angle @ delta ANG180 < if ANG5 +a else ANG5 -a then mo mo.angle ! then
  else pl dec-damage then
  pl pl.buttons @ BT_USE and if PST_REBORN pl pl.playerstate ! then ;
: blinkmap ( tics -- f ) dup 128 > swap 8 and 0<> or ;
: PlayerThink { pl -- }
  pl pl.mo @ { mo } pl pl.powers { pw }
  MF_NOCLIP mo mo.flags pl pl.cheats @ CF_NOCLIP and if on! else off! then
  mo mo.flags @ MF_JUSTATTACKED and if
    0 pl pl.angleturn ! 100 pl pl.forwardmove ! 0 pl pl.sidemove ! MF_JUSTATTACKED mo mo.flags off! then
  pl pl.playerstate @ PST_DEAD = if pl DeathThink exit then
  mo mo.reactiontime @ if mo mo.reactiontime 1-! else pl MovePlayer then
  pl CalcHeight
  mo mo.subsector @ ss.sector @ sec.special @ if pl PlayerInSpecialSector then
  pl pl.buttons @ BT_SPECIAL and if 0 pl pl.buttons ! then
  pl pl.buttons @ BT_CHANGE and if
    pl pl.buttons @ BT_WEAPONMASK and 3 rshift { nw } pl pl.weaponowned { own } pl pl.readyweapon @ { rw }
    nw wp_fist = own wp_chainsaw th @ 0<> and rw wp_chainsaw = pw pw_strength th @ 0<> and 0= and if wp_chainsaw to nw then
    gamemode commercial = nw wp_shotgun = and own wp_supershotgun th @ 0<> and rw wp_supershotgun <> and if
      wp_supershotgun to nw then
    own nw th @ 0<> nw rw <> and if
      nw wp_plasma <> nw wp_bfg <> and gamemode shareware <> or if nw pl pl.pendingweapon ! then then then
  pl pl.buttons @ BT_USE and if
    pl pl.usedown @ 0= if pl UseLines 1 pl pl.usedown ! then
  else 0 pl pl.usedown ! then
  pl MovePsprites
  pl pl.mo @ to mo
  pw pw_strength th @ if pw pw_strength th 1+! then
  pw pw_invulnerability th @ if pw pw_invulnerability th 1-! then
  pw pw_invisibility th @ if pw pw_invisibility th 1-!
    pw pw_invisibility th @ 0= if MF_SHADOW mo mo.flags off! then then
  pw pw_infrared th @ if pw pw_infrared th 1-! then
  pw pw_ironfeet th @ if pw pw_ironfeet th 1-! then
  pl dec-damage
  pl pl.bonuscount @ if pl pl.bonuscount 1-! then
  pw pw_invulnerability th @ ?dup if blinkmap if 32 else 0 then
  else pw pw_infrared th @ ?dup if blinkmap if 1 else 0 then else 0 then then pl pl.fixedcolormap ! ;

: (SpawnPlayer) { mt -- }
  mt mt.type @ 1- { pn }
  pn in-game? 0= if exit then
  pn player> { p }
  p pl.playerstate @ PST_REBORN = if pn G_PlayerReborn then
  mt mt>xy ONFLOORZ MT_PLAYER SpawnMobj { mo }
  pn if pn 26 lshift mo mo.flags on! then
  mt mt.angle @ mtangle mo mo.angle !
  p mo mo.player ! p pl.health @ mo mo.health !
  mo p pl.mo ! PST_LIVE p pl.playerstate !
  0 p pl.refire ! 0 p pl.message ! 0 p pl.damagecount ! 0 p pl.bonuscount ! 0 p pl.extralight ! 0 p pl.fixedcolormap !
  EYEHEIGHT p pl.viewheight !
  p BringUpPsprites
  deathmatch if 6 0 do 1 p pl.cards i th ! loop then
  pn consoleplayer = if ST_HU_Start then ;
' (SpawnPlayer) is SpawnPlayer
