# combat module notes (p_enemy, p_pspr, p_inter)

Files: `p_enemy.asm` (spec 06), `p_pspr.asm` (spec 07 §1-§3), `p_inter.asm` (spec 07 §4-§7).

## Implemented
- Every action routine named in `tools/mkdata.py` ACTIONS (monster and weapon), plus
  P_NoiseAlert, P_RecursiveSound, P_CheckMeleeRange, P_CheckMissileRange, P_Move, P_TryWalk,
  P_NewChaseDir, P_LookForPlayers, PIT_VileCheck, A_PainShootSkull, braintargets/numbraintargets/braintargeton.
- P_SetPsprite, P_SetupPsprites, P_MovePsprites, P_BringUpWeapon, P_CheckAmmo, P_FireWeapon,
  P_DropWeapon, P_BulletSlope, P_GunShot, global bulletslope.
- P_GiveAmmo, P_GiveWeapon, P_GiveBody, P_GiveArmor, P_GiveCard, P_GivePower, P_TouchSpecialThing,
  P_KillMobj, P_DamageMobj, globals maxammo, clipammo.
- Version rules: 16.5.2 (last boss before Ultimate: `gameversion < exe_ultimate`), 16.5.3/4/5/6 (1.2 melee
  reach, loyalty, demon bite, self revenge), 16.5.7 (Chex: no drops), 16.6 getpow->itemup in 1.2.
- Unit-tested in a private test main (build-combat/ctest.asm): weapon raise (16 steps), pistol fire/refire
  timing, out-of-ammo weapon switch and lowering, ammo pickup weapon switch, armor absorption, medikit pickup.
  Monster AI not run-tested yet (needs P_SetupLevel).

## Decisions / spec ambiguities
- Pain sound: `mobjinfo_t` (gen/info.inc) has no painsound field. A_Pain uses a private table
  `cb_painsound` indexed by mobj type, generated from things.json "pain sound" (DEHACKED thing blocks are not
  applied by mkdata, so this is exact). If the coordinator adds a field, A_Pain can switch to it.
- Noise (06 §1): opening computed locally, the global "last opening" (openrange etc.) is NOT written (05 §0.2).
- Mancubus volleys without target (06 §6.5) and cube arrival without target (06 §8), BFG rays without shooter
  (07 §3.7): use a zeroed dummy mobj `cb_nullmobj` (x,y,z 0, height 0, no flags).
- A_BrainSpit with no targets does nothing (13.2 #24); cube momy 0 / state tics 0 -> reactiontime 0 (undefined).
- braintargets has room for 1024 (original 32; overflow is not emulated).
- P_Move with numspechit < 0 on entry (13.2 #27 corner case): loop stops at once instead of reading spechit[-2..].
- EV_DoDoor / EV_DoFloor kinds passed as the C enum values: door open=3, blazeOpen=6; floor
  lowerFloorToLowest=1, raiseToTexture=5. A_KeenDie/A_BossDeath pass a private fake line with only `tag` set.

## Relies on (other modules)
- play: P_SpawnMobj, P_RemoveMobj, P_SetMobjState, P_TryMove, P_CheckPosition, P_CheckSight, P_AimLineAttack,
  P_LineAttack, P_RadiusAttack, P_SpawnMissile (returns the missile even if it exploded), P_SpawnPlayerMissile,
  P_SpawnPuff, P_TeleportMove, P_UnsetThingPosition, P_SetThingPosition, P_BlockThingsIterator,
  P_MobjThinker (address compared to find mobjs), linetarget, numspechit, spechit (array of line_t*),
  floatok, tmfloorz, validcount, bmaporgx/y, thinkercap, leveltime.
- specials: P_UseSpecialLine(thing, line, side), EV_DoDoor(line, kind), EV_DoFloor(line, kind).
- game: S_StartSound(origin or 0, sfx), G_ExitLevel, gameskill, gamemap, gameepisode, gamemode, gameversion
  (exe_* from game/module.inc), netgame, deathmatch, players, playeringame (dword array), consoleplayer,
  fastparm, gametic.
- status: AM_Stop, automapactive.
