; stubs needed by module ui (skipped once the owner defines the symbol)
; render
STUB R_SetViewSize
STUBBSS viewwidth, 4
STUBBSS viewwindowx, 4
STUBBSS viewwindowy, 4
STUBBSS viewheight, 4
%ifndef HAVE_R_VideoErase
; R_VideoErase(ofs, count): copy count bytes of screens[1] to screens[0] at ofs
R_VideoErase:
    push esi
    push edi
    mov esi, [screens+4]
    mov edi, [screens]
    mov eax, [esp+12]
    add esi, eax
    add edi, eax
    mov ecx, [esp+16]
    rep movsb
    pop edi
    pop esi
    ret
%xdefine HAVE_R_VideoErase 1
%endif
; status
STUBBSS automapactive, 4
; game
STUB G_ScreenShot
STUB G_DeferedInitNew
STUB G_LoadGame
STUB G_SaveGame
STUB G_ReadSaveDescription
STUB D_StartTitle
STUB S_StartSound
STUB S_ChangeMusic
STUB S_StartMusic
STUB S_SetSfxVolume
STUB S_SetMusicVolume
STUBBSS snd_SfxVolume, 4
STUBBSS snd_MusicVolume, 4
STUBBSS gamemap, 4
STUBBSS gameepisode, 4
STUBBSS gamemode, 4
STUBBSS gameversion, 4
STUBBSS consoleplayer, 4
STUBBSS players, MAXPLAYERS*player_t_size
STUBBSS playeringame, MAXPLAYERS*4
STUBBSS netgame, 4
STUBBSS demoplayback, 4
STUBBSS usergame, 4
STUBBSS gamestate, 4
STUBBSS gameaction, 4
STUBBSS gametic, 4
STUBBSS devparm, 4
STUBBSS wipegamestate, 4
STUBBSS viewactive, 4
