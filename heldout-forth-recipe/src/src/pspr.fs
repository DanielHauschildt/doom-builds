\ pspr.fs -- weapon pictures and player attacks

32 units constant WEAPONTOP
128 units constant WEAPONBOTTOM
6 units constant LOWERSPEED
6 units constant RAISESPEED
40 constant BFGCELLS
: psp.state ; : psp.tics cell+ ; : psp.sx 2 cells + ; : psp.sy 3 cells + ;

: (P_SetPsprite) ( player position stnum -- )
  { player position stnum }
  position player p.psp { psp }
  begin
    stnum 0= if 0 psp psp.state ! exit then
    stnum psp psp.state !
    stnum st-tics @ psp psp.tics !
    stnum st-misc1 @ if stnum st-misc1 @ 16 lshift w32 psp psp.sx ! stnum st-misc2 @ 16 lshift w32 psp psp.sy ! then
    stnum st-action @ ?dup if action-xt ?dup if player psp rot execute psp psp.state @ 0= if exit then then then
    psp psp.state @ st-next @ to stnum
    psp psp.tics @
  until ;
' (P_SetPsprite) is P_SetPsprite

: P_BringUpWeapon ( player -- )
  { player }
  player p.pendingweapon @ wp_nochange = if player p.readyweapon @ player p.pendingweapon ! then
  player p.pendingweapon @ wp_chainsaw = if player p.mo @ sfx_sawup S_StartSound then
  player p.pendingweapon @ wi wi.upstate @ { newstate }
  wp_nochange player p.pendingweapon !
  WEAPONBOTTOM ps_weapon player p.psp psp.sy !
  player ps_weapon newstate P_SetPsprite ;

: P_CheckAmmo ( player -- f )
  { player }
  player p.readyweapon @ wi wi.ammo @ { ammo }
  player p.readyweapon @ dup wp_bfg = if drop BFGCELLS else wp_supershotgun = if 2 else 1 then then { count }
  ammo am_noammo = if true exit then
  ammo player p.ammo# @ count >= if true exit then
  wp_plasma player p.weapon @ am_cell player p.ammo# @ 0<> and gamemode @ shareware <> and if wp_plasma else
  wp_supershotgun player p.weapon @ am_shell player p.ammo# @ 2 > and commercial? and if wp_supershotgun else
  wp_chaingun player p.weapon @ am_clip player p.ammo# @ 0<> and if wp_chaingun else
  wp_shotgun player p.weapon @ am_shell player p.ammo# @ 0<> and if wp_shotgun else
  am_clip player p.ammo# @ if wp_pistol else
  wp_chainsaw player p.weapon @ if wp_chainsaw else
  wp_missile player p.weapon @ am_misl player p.ammo# @ 0<> and if wp_missile else
  wp_bfg player p.weapon @ am_cell player p.ammo# @ 40 > and gamemode @ shareware <> and if wp_bfg else
  wp_fist then then then then then then then then player p.pendingweapon !
  player ps_weapon player p.readyweapon @ wi wi.downstate @ P_SetPsprite
  false ;

: P_FireWeapon ( player -- )
  { player }
  player P_CheckAmmo 0= if exit then
  player p.mo @ S:player-attack-1 P_SetMobjState drop
  player ps_weapon player p.readyweapon @ wi wi.atkstate @ P_SetPsprite
  player p.mo @ player p.mo @ P_NoiseAlert ;

: A_WeaponReady ( player psp -- )
  { player psp }
  player p.mo @ m.state @ dup S:player-attack-1 = swap S:player-attack-2 = or if player p.mo @ S:player P_SetMobjState drop then
  player p.readyweapon @ wp_chainsaw = psp psp.state @ S:chainsaw-ready = and if player p.mo @ sfx_sawidl S_StartSound then
  player p.pendingweapon @ wp_nochange <> player p.health @ 0= or if
    player ps_weapon player p.readyweapon @ wi wi.downstate @ P_SetPsprite exit then
  player p.buttons @ BT_ATTACK and if
    player p.attackdown @ 0= player p.readyweapon @ dup wp_missile <> swap wp_bfg <> and or if
      true player p.attackdown ! player P_FireWeapon exit then
  else false player p.attackdown ! then
  128 leveltime @ * FINEMASK and { angle }
  FRACUNIT player p.bob @ angle fcos fixmul + w32 psp psp.sx !
  angle FINEANGLES 2/ 1- and to angle
  WEAPONTOP player p.bob @ angle fsin fixmul + w32 psp psp.sy ! ;

: A_ReFire ( player psp -- )
  drop { player }
  player p.buttons @ BT_ATTACK and player p.pendingweapon @ wp_nochange = and player p.health @ 0<> and if
    player p.refire 1+! player P_FireWeapon
  else 0 player p.refire ! player P_CheckAmmo drop then ;
: A_CheckReload ( player psp -- ) drop P_CheckAmmo drop ;
: A_Lower ( player psp -- )
  { player psp }
  psp psp.sy @ LOWERSPEED + w32 psp psp.sy !
  psp psp.sy @ WEAPONBOTTOM < if exit then
  player p.playerstate @ PST_DEAD = if WEAPONBOTTOM psp psp.sy ! exit then
  player p.health @ 0= if player ps_weapon 0 P_SetPsprite exit then
  player p.pendingweapon @ player p.readyweapon !
  player P_BringUpWeapon ;
: A_Raise ( player psp -- )
  { player psp }
  psp psp.sy @ RAISESPEED - w32 psp psp.sy !
  psp psp.sy @ WEAPONTOP > if exit then
  WEAPONTOP psp psp.sy !
  player ps_weapon player p.readyweapon @ wi wi.readystate @ P_SetPsprite ;
: A_GunFlash ( player psp -- )
  drop dup p.mo @ S:player-attack-2 P_SetMobjState drop
  dup ps_flash rot p.readyweapon @ wi wi.flashstate @ P_SetPsprite ;

: A_Punch ( player psp -- )
  drop { player }
  P_Random 10 mod 1+ 2* { damage }
  pw_strength player p.power @ if damage 10 * to damage then
  player p.mo @ { mo }
  mo m.angle @ P_SubRandom 18 lshift + u32 { angle }
  mo angle MELEERANGE P_AimLineAttack { slope }
  mo angle MELEERANGE slope damage P_LineAttack
  linetarget @ if
    mo sfx_punch S_StartSound
    mo m.x @ mo m.y @ linetarget @ m.x @ linetarget @ m.y @ R_PointToAngle2 mo m.angle !
  then ;
: A_Saw ( player psp -- )
  drop { player }
  P_Random 10 mod 1+ 2* { damage }
  player p.mo @ { mo }
  mo m.angle @ P_SubRandom 18 lshift + u32 { angle }
  mo angle MELEERANGE 1+ P_AimLineAttack { slope }
  mo angle MELEERANGE 1+ slope damage P_LineAttack
  linetarget @ 0= if mo sfx_sawful S_StartSound exit then
  mo sfx_sawhit S_StartSound
  mo m.x @ mo m.y @ linetarget @ m.x @ linetarget @ m.y @ R_PointToAngle2 to angle
  angle mo m.angle @ a- ANG180 > if
    angle mo m.angle @ a- $FCCCCCCD < if angle $30C30C3 a+ mo m.angle !
    else mo m.angle @ $3333333 a- mo m.angle ! then
  else
    angle mo m.angle @ a- $3333333 > if angle $30C30C3 a- mo m.angle !
    else mo m.angle @ $3333333 a+ mo m.angle ! then
  then
  mo MF:just-attacked mflag+ ;

: use-ammo ( player n -- ) swap dup p.readyweapon @ wi wi.ammo @ swap p.ammo# dup @ rot - swap ! ;
: A_FireMissile ( player psp -- ) drop dup 1 use-ammo p.mo @ MT:rocket P_SpawnPlayerMissile ;
: A_FireBFG ( player psp -- ) drop dup BFGCELLS use-ammo p.mo @ MT:bfg-shot P_SpawnPlayerMissile ;
: A_FirePlasma ( player psp -- )
  drop dup 1 use-ammo
  dup ps_flash 2 pick p.readyweapon @ wi wi.flashstate @ P_Random 1 and + P_SetPsprite
  p.mo @ MT:plasma-shot P_SpawnPlayerMissile ;

: P_BulletSlope ( mo -- )
  { mo }
  mo m.angle @ { an }
  mo an 1024 units P_AimLineAttack bulletslope !
  linetarget @ 0= if
    an $4000000 a+ to an mo an 1024 units P_AimLineAttack bulletslope !
    linetarget @ 0= if an $8000000 a- to an mo an 1024 units P_AimLineAttack bulletslope ! then
  then ;
: P_GunShot ( mo accurate -- )
  { mo accurate }
  P_Random 3 mod 1+ 5 * { damage }
  mo m.angle @ { angle }
  accurate 0= if angle P_SubRandom 18 lshift + u32 to angle then
  mo angle MISSILERANGE bulletslope @ damage P_LineAttack ;
: gun-start ( player sound n -- )
  { player snd n }
  player p.mo @ snd S_StartSound
  player p.mo @ S:player-attack-2 P_SetMobjState drop
  player n use-ammo
  player ps_flash player p.readyweapon @ wi wi.flashstate @ P_SetPsprite
  player p.mo @ P_BulletSlope ;
: A_FirePistol ( player psp -- )
  drop dup sfx_pistol 1 gun-start dup p.mo @ swap p.refire @ 0= P_GunShot ;
: A_FireShotgun ( player psp -- )
  drop dup sfx_shotgn 1 gun-start 7 0 do dup p.mo @ false P_GunShot loop drop ;
: A_FireShotgun2 ( player psp -- )
  drop { player }
  player sfx_dshtgn 2 gun-start
  20 0 do
    P_Random 3 mod 1+ 5 * { damage }
    player p.mo @ m.angle @ P_SubRandom 19 lshift + u32 { angle }
    player p.mo @ angle MISSILERANGE bulletslope @ P_SubRandom 5 lshift + w32 damage P_LineAttack
  loop ;
: A_FireCGun ( player psp -- )
  { player psp }
  player p.mo @ sfx_pistol S_StartSound
  player p.readyweapon @ wi wi.ammo @ player p.ammo# @ 0= if exit then
  player p.mo @ S:player-attack-2 P_SetMobjState drop
  player 1 use-ammo
  player ps_flash player p.readyweapon @ wi wi.flashstate @ psp psp.state @ S:chaingun-fire-1 - + P_SetPsprite
  player p.mo @ P_BulletSlope
  player p.mo @ player p.refire @ 0= P_GunShot ;
: A_Light0 ( player psp -- ) drop 0 swap p.extralight ! ;
: A_Light1 ( player psp -- ) drop 1 swap p.extralight ! ;
: A_Light2 ( player psp -- ) drop 2 swap p.extralight ! ;
: A_BFGSpray ( mo -- )
  { mo }
  40 0 do
    mo m.angle @ ANG90 2/ a- $1999999 i * a+ { an }
    mo m.target @ an 1024 units P_AimLineAttack drop
    linetarget @ if
      linetarget @ { lt }
      lt m.x @ lt m.y @ lt m.z @ lt m.height @ 2 sar + w32 MT:bfg-hit P_SpawnMobj drop
      0 15 0 do P_Random 7 and 1+ + loop { damage }
      lt mo m.target @ mo m.target @ damage P_DamageMobj
    then
  loop ;
: A_BFGsound ( player psp -- ) drop p.mo @ sfx_bfg S_StartSound ;
: A_OpenShotgun2 ( player psp -- ) drop p.mo @ sfx_dbopn S_StartSound ;
: A_LoadShotgun2 ( player psp -- ) drop p.mo @ sfx_dbload S_StartSound ;
: A_CloseShotgun2 ( player psp -- ) over p.mo @ sfx_dbcls S_StartSound A_ReFire ;

: (P_SetupPsprites) ( player -- )
  { player }
  0 ps_weapon player p.psp ! 0 ps_flash player p.psp !
  player p.readyweapon @ player p.pendingweapon !
  player P_BringUpWeapon ;
' (P_SetupPsprites) is P_SetupPsprites

: P_MovePsprites ( player -- )
  { player }
  2 0 do
    i player p.psp { psp }
    psp psp.state @ if
      psp psp.tics @ -1 <> if
        psp psp.tics @ 1- psp psp.tics !
        psp psp.tics @ 0= if player i psp psp.state @ st-next @ P_SetPsprite then
      then
    then
  loop
  ps_weapon player p.psp psp.sx @ ps_flash player p.psp psp.sx !
  ps_weapon player p.psp psp.sy @ ps_flash player p.psp psp.sy ! ;
