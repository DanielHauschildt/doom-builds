; stubs needed by module combat
; play
STUB P_SpawnMobj
STUB P_RemoveMobj
STUB P_SetMobjState
STUB P_TryMove
STUB P_CheckPosition
STUB P_CheckSight
STUB P_AimLineAttack
STUB P_LineAttack
STUB P_RadiusAttack
STUB P_SpawnMissile
STUB P_SpawnPlayerMissile
STUB P_SpawnPuff
STUB P_TeleportMove
STUB P_UnsetThingPosition
STUB P_SetThingPosition
STUB P_BlockThingsIterator
STUB P_MobjThinker
STUBBSS linetarget, 4
STUBBSS numspechit, 4
STUBBSS spechit, 4*64
STUBBSS floatok, 4
STUBBSS tmfloorz, 4
STUBBSS validcount, 4
STUBBSS bmaporgx, 4
STUBBSS bmaporgy, 4
STUBBSS thinkercap, thinker_t_size
STUBBSS leveltime, 4
; specials
STUB P_UseSpecialLine
STUB EV_DoDoor
STUB EV_DoFloor
; game
STUB S_StartSound
STUB G_ExitLevel
STUBBSS gameskill, 4
STUBBSS gamemap, 4
STUBBSS gameepisode, 4
STUBBSS gamemode, 4
STUBBSS gameversion, 4
STUBBSS netgame, 4
STUBBSS deathmatch, 4
STUBBSS players, MAXPLAYERS*player_t_size
STUBBSS playeringame, 4*MAXPLAYERS
STUBBSS consoleplayer, 4
STUBBSS fastparm, 4
STUBBSS gametic, 4
; status
STUB AM_Stop
STUBBSS automapactive, 4
