; stubs needed by module specials (skipped once the owner defines the symbol)
; play
STUB P_ChangeSector
STUB P_TeleportMove
STUB P_SpawnMobj
STUB P_AddThinker
STUB P_RemoveThinker
STUB P_MobjThinker
STUBBSS sectors, 4
STUBBSS numsectors, 4
STUBBSS lines, 4
STUBBSS numlines, 4
STUBBSS sides, 4
STUBBSS leveltime, 4
STUBBSS thinkercap, thinker_t_size
; combat
STUB P_DamageMobj
; game
STUB S_StartSound
STUB G_ExitLevel
STUB G_SecretExitLevel
STUBBSS deathmatch, 4
STUBBSS gamemode, 4
STUBBSS totalsecret, 4
; render
STUB R_TextureNumForName
STUB R_FlatNumForName
STUB R_CheckTextureNumForName
STUBBSS texturetranslation, 4
STUBBSS flattranslation, 4
STUBBSS textureheight, 4
