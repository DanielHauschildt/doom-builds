\ ppspr.fs - player weapons (chapter 07)
6 FRACUNIT * constant LOWERSPEED  128 FRACUNIT * constant WEAPONBOTTOM  32 FRACUNIT * constant WEAPONTOP
0 constant ps_weapon 1 constant ps_flash
defer NoiseAlert ( target emitter -- )
: psprite ( pl n -- psp ) psp-size * swap pl.psprites + ;
: SetPsprite { pl pos stnum -- }
  pl pos psprite { psp }
  begin
    stnum 0= if 0 psp psp.state ! exit then
    stnum state> { st }
    st psp psp.state ! st st.tics @ psp psp.tics !
    st st.misc1 @ ?dup if 16 lshift psp psp.sx ! st st.misc2 @ 16 lshift psp psp.sy ! then
    st st.action @ ?dup if pl psp rot execute psp psp.state @ 0= if exit then then
    psp psp.state @ st.next @ to stnum
    psp psp.tics @
  until ;
: MovePsprites { pl -- }
  2 0 do pl i psprite { psp }
    psp psp.state @ if psp psp.tics @ -1 <> if
      psp psp.tics 1-! psp psp.tics @ 0= if pl i psp psp.state @ st.next @ SetPsprite then then then loop
  pl 0 psprite psp.sx @ pl 1 psprite psp.sx ! pl 0 psprite psp.sy @ pl 1 psprite psp.sy ! ;
: rwinfo ( pl -- wi ) pl.readyweapon @ weapon> ;
: BringUpWeapon { pl -- }
  pl pl.pendingweapon @ wp_nochange = if pl pl.readyweapon @ pl pl.pendingweapon ! then
  pl pl.pendingweapon @ wp_chainsaw = if pl pl.mo @ sfx_sawup S_StartMo then
  pl pl.pendingweapon @ weapon> wi.up @ { ns }
  wp_nochange pl pl.pendingweapon !
  WEAPONBOTTOM pl ps_weapon psprite psp.sy !
  pl ps_weapon ns SetPsprite ;
: SetupPsprites { pl -- }
  0 pl 0 psprite psp.state ! 0 pl 1 psprite psp.state !
  pl pl.readyweapon @ pl pl.pendingweapon ! pl BringUpWeapon ;
' SetupPsprites is BringUpPsprites
: lower-weapon ( pl -- ) dup ps_weapon rot rwinfo wi.down @ SetPsprite ;
' lower-weapon is DropWeapon
: CheckAmmo { pl -- f }
  pl pl.readyweapon @ { rw } rw weapon> wi.ammo @ { am }
  rw wp_bfg = if 40 else rw wp_supershotgun = if 2 else 1 then then { count }
  am am_noammo = if true exit then
  pl pl.ammo am th @ count >= if true exit then
  pl pl.weaponowned { own } pl pl.ammo { a }
  own wp_plasma th @ 0<> a am_cell th @ 0> and gamemode shareware <> and if wp_plasma else
  own wp_supershotgun th @ 0<> a am_shell th @ 2 > and gamemode commercial = and if wp_supershotgun else
  own wp_chaingun th @ 0<> a am_clip th @ 0> and if wp_chaingun else
  own wp_shotgun th @ 0<> a am_shell th @ 0> and if wp_shotgun else
  a am_clip th @ 0> if wp_pistol else
  own wp_chainsaw th @ if wp_chainsaw else
  own wp_missile th @ 0<> a am_misl th @ 0> and if wp_missile else
  own wp_bfg th @ 0<> a am_cell th @ 40 > and gamemode shareware <> and if wp_bfg else
  wp_fist then then then then then then then then
  pl pl.pendingweapon !
  pl lower-weapon false ;
: FireWeapon { pl -- }
  pl CheckAmmo 0= if exit then
  pl pl.mo @ S_PLAY_ATK1 setstate
  pl ps_weapon pl rwinfo wi.atk @ SetPsprite
  pl pl.mo @ dup NoiseAlert ;
: A_WeaponReady { pl psp -- }
  pl pl.mo @ { mo }
  mo mo.state @ dup S_PLAY_ATK1 state> = swap S_PLAY_ATK2 state> = or if mo S_PLAY setstate then
  pl pl.readyweapon @ wp_chainsaw = psp psp.state @ S_SAW state> = and if mo sfx_sawidl S_StartMo then
  pl pl.pendingweapon @ wp_nochange <> pl pl.health @ 0= or if pl lower-weapon exit then
  pl pl.buttons @ BT_ATTACK and if
    pl pl.attackdown @ 0= pl pl.readyweapon @ dup wp_missile <> swap wp_bfg <> and or if
      1 pl pl.attackdown ! pl FireWeapon exit then
  else 0 pl pl.attackdown ! then
  128 leveltime *w 8191 and { a }
  pl pl.bob @ finecosine a th @ fmul FRACUNIT +w psp psp.sx !
  pl pl.bob @ finesine a 4095 and th @ fmul WEAPONTOP +w psp psp.sy ! ;
: A_ReFire { pl psp -- }
  pl pl.buttons @ BT_ATTACK and 0<> pl pl.pendingweapon @ wp_nochange = and pl pl.health @ 0<> and if
    pl pl.refire 1+! pl FireWeapon
  else 0 pl pl.refire ! pl CheckAmmo drop then ;
: A_CheckReload ( pl psp -- ) drop CheckAmmo drop ;
: A_Lower { pl psp -- }
  LOWERSPEED psp psp.sy +w!
  psp psp.sy @ WEAPONBOTTOM < if exit then
  pl pl.playerstate @ PST_DEAD = if WEAPONBOTTOM psp psp.sy ! exit then
  pl pl.health @ 0= if pl ps_weapon S_NULL SetPsprite exit then
  pl pl.pendingweapon @ pl pl.readyweapon ! pl BringUpWeapon ;
: A_Raise { pl psp -- }
  LOWERSPEED negate psp psp.sy +w!
  psp psp.sy @ WEAPONTOP > if exit then
  WEAPONTOP psp psp.sy !
  pl ps_weapon pl rwinfo wi.ready @ SetPsprite ;
: A_GunFlash { pl psp -- }
  pl pl.mo @ S_PLAY_ATK2 setstate pl ps_flash pl rwinfo wi.flash @ SetPsprite ;
: A_Light0 ( pl psp -- ) drop 0 swap pl.extralight ! ;
: A_Light1 ( pl psp -- ) drop 1 swap pl.extralight ! ;
: A_Light2 ( pl psp -- ) drop 2 swap pl.extralight ! ;
: melee-turn ( mo -- angle ) >r r@ mo.x @ r> mo.y @ linetarget mo.x @ linetarget mo.y @ PointToAngle2 ;
: A_Punch { pl psp -- }
  pl pl.mo @ { mo }
  P_Random 10 mod 1+ 2* { damage }
  pl pl.powers pw_strength th @ if damage 10 * to damage then
  mo mo.angle @ P_SubRandom 18 lshift +a { angle }
  mo angle MELEERANGE mo angle MELEERANGE AimLineAttack damage LineAttack
  linetarget if mo sfx_punch S_StartMo mo melee-turn mo mo.angle ! then ;
: A_Saw { pl psp -- }
  pl pl.mo @ { mo }
  P_Random 10 mod 1+ 2* { damage }
  mo mo.angle @ P_SubRandom 18 lshift +a { angle }
  mo angle MELEERANGE 1+ mo angle MELEERANGE 1+ AimLineAttack damage LineAttack
  linetarget 0= if mo sfx_sawful S_StartMo exit then
  mo sfx_sawhit S_StartMo
  mo melee-turn to angle
  angle mo mo.angle @ -a { d }
  d ANG180 > if
    d $FCCCCCCD < if angle $030C30C3 +a else mo mo.angle @ $03333333 -a then
  else
    d $03333333 > if angle $030C30C3 -a else mo mo.angle @ $03333333 +a then
  then mo mo.angle !
  MF_JUSTATTACKED mo mo.flags on! ;
: use-ammo { pl n -- } n negate pl pl.ammo pl rwinfo wi.ammo @ th +! ;
: A_FireMissile ( pl psp -- ) drop dup 1 use-ammo pl.mo @ MT_ROCKET SpawnPlayerMissile ;
: A_FireBFG ( pl psp -- ) drop dup 40 use-ammo pl.mo @ MT_BFG SpawnPlayerMissile ;
: A_FirePlasma { pl psp -- }
  pl 1 use-ammo
  pl ps_flash pl rwinfo wi.flash @ P_Random 1 and + SetPsprite
  pl pl.mo @ MT_PLASMA SpawnPlayerMissile ;
: BulletSlope { mo -- }
  mo mo.angle @ { an }
  mo an AIMRANGE AimLineAttack bslope !
  linetarget 0= if
    an 1 26 lshift +a to an mo an AIMRANGE AimLineAttack bslope !
    linetarget 0= if an 2 26 lshift -a to an mo an AIMRANGE AimLineAttack bslope ! then then ;
: GunShot { mo accurate -- }
  P_Random 3 mod 1+ 5 * { damage }
  mo mo.angle @ accurate 0= if P_SubRandom 18 lshift +a then { angle }
  mo angle MISSILERANGE bslope @ damage LineAttack ;
: gun-start { pl n sfx flash -- } \ common start of the hitscan weapons
  pl pl.mo @ sfx S_StartMo  pl pl.mo @ S_PLAY_ATK2 setstate
  pl n use-ammo
  pl ps_flash pl rwinfo wi.flash @ flash + SetPsprite
  pl pl.mo @ BulletSlope ;
: A_FirePistol { pl psp -- } pl 1 sfx_pistol 0 gun-start pl pl.mo @ pl pl.refire @ 0= GunShot ;
: A_FireShotgun { pl psp -- } pl 1 sfx_shotgn 0 gun-start 7 0 do pl pl.mo @ false GunShot loop ;
: A_FireShotgun2 { pl psp -- }
  pl 2 sfx_dshtgn 0 gun-start pl pl.mo @ { mo }
  20 0 do
    P_Random 3 mod 1+ 5 * { damage }
    mo mo.angle @ P_SubRandom 19 lshift +a { angle }
    mo angle MISSILERANGE bslope @ P_SubRandom 5 lshift +w damage LineAttack loop ;
: A_FireCGun { pl psp -- }
  pl pl.ammo pl rwinfo wi.ammo @ th @ 0= if pl pl.mo @ sfx_pistol S_StartMo exit then
  pl 1 sfx_pistol psp psp.state @ st.idx @ S_CHAIN1 - gun-start
  pl pl.mo @ pl pl.refire @ 0= GunShot ;
: A_BFGsound ( pl psp -- ) drop pl.mo @ sfx_bfg S_StartMo ;
: A_BFGSpray { mo -- }
  40 0 do
    mo mo.target @ mo mo.angle @ $20000000 -a $01999999 i * +a AIMRANGE AimLineAttack drop
    linetarget if linetarget { lt }
      lt mo.x @ lt mo.y @ lt mo.z @ lt mo.height @ 2 sra +w MT_EXTRABFG SpawnMobj drop
      0 15 0 do P_Random 7 and 1+ + loop { damage }
      lt mo mo.target @ dup damage DamageMobj then loop ;
: A_OpenShotgun2 ( pl psp -- ) drop pl.mo @ sfx_dbopn S_StartMo ;
: A_LoadShotgun2 ( pl psp -- ) drop pl.mo @ sfx_dbload S_StartMo ;
: A_CloseShotgun2 { pl psp -- } pl pl.mo @ sfx_dbcls S_StartMo pl psp A_ReFire ;
