; stubs needed by module game (skipped once the owner defines the symbol)
; ui
STUB M_Responder
STUB M_Ticker
STUB M_Drawer
STUB M_Init
STUB M_StartControlPanel
STUB V_Init
STUB V_DrawPatch
STUB V_DrawPatchDirect
STUB HU_Init
STUB HU_Responder
STUB HU_Ticker
STUB HU_Drawer
STUB HU_Erase
STUB HU_dequeueChatChar
STUB F_Responder
STUB F_Ticker
STUB F_Drawer
STUB F_StartFinale
STUBBSS menuactive, 4
STUBBSS inhelpscreens, 4
STUBBSS screenblocks, 4
STUBBSS detailLevel, 4
STUBBSS showMessages, 4
STUBBSS mouseSensitivity, 4
STUBBSS chat_macros, 40
; status
STUB ST_Init
STUB ST_Responder
STUB ST_Ticker
STUB ST_Drawer
STUB AM_Responder
STUB AM_Ticker
STUB AM_Drawer
STUB AM_Stop
STUB AM_CycleCheat
STUB WI_Start
STUB WI_Ticker
STUB WI_Drawer
STUBBSS automapactive, 4
; render
STUB R_Init
STUB R_ExecuteSetViewSize
STUB R_RenderPlayerView
STUB R_FillBackScreen
STUB R_DrawViewBorder
STUB R_TextureNumForName
STUB R_FlatNumForName
STUB wipe_StartScreen
STUB wipe_EndScreen
%ifndef HAVE_wipe_ScreenWipe
wipe_ScreenWipe:                ; placeholder: the melt is done at once
    mov eax, 1
    ret
%xdefine HAVE_wipe_ScreenWipe 1
%endif
STUBBSS setsizeneeded, 4
STUBBSS viewheight, 4
STUBBSS viewwindowx, 4
STUBBSS viewwindowy, 4
STUBBSS scaledviewwidth, 4
STUBBSS skytexture, 4
STUBBSS skyflatnum, 4
; play
STUB P_Init
STUB P_Ticker
STUB P_SetupLevel
STUB P_SpawnPlayer
STUB P_CheckPosition
STUB P_SpawnMobj
STUB P_RemoveMobj
STUB R_PointInSubsector
STUB P_MobjThinker
STUB P_SetThingPosition
STUB P_InitThinkers
STUB P_AddThinker
STUBBSS leveltime, 4
STUBBSS thinkercap, thinker_t_size
STUBBSS sectors, 4
STUBBSS numsectors, 4
STUBBSS lines, 4
STUBBSS numlines, 4
STUBBSS sides, 4
STUBBSS deathmatchstarts, 10*mapthing_t_size
STUBBSS deathmatch_p, 4
STUBBSS playerstarts, MAXPLAYERS*mapthing_t_size
; combat
STUB P_GivePower
; specials
STUB T_MoveCeiling
STUB T_VerticalDoor
STUB T_MoveFloor
STUB T_PlatRaise
STUB T_LightFlash
STUB T_StrobeFlash
STUB T_Glow
STUB P_AddActiveCeiling
STUB P_AddActivePlat
STUBBSS activeceilings, 30*4
