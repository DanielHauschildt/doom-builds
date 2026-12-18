; ===========================================================================
; m_menu3.asm - menu item routines (spec 10 §4.3, §4.4)
; ===========================================================================

section .text

%macro SOUND 1
    ccall S_StartSound, 0, %1
%endmacro

%macro PLRMSG 1             ; local player's message = %1
    mov eax, [consoleplayer]
    imul eax, eax, player_t_size
    mov dword [players + eax + player_t.message], %1
%endmacro

; ---- main menu
FUNC M_NewGame
    cmp dword [netgame], 0
    je .ok
    cmp dword [demoplayback], 0
    jne .ok
    ccall M_StartMessage, txt_NOTE_NEW_GAME_IN_NETWORK_GAME, 0, 0
    ret
.ok:
    mov eax, mm_EpiDef
    cmp dword [gamemode], commercial
    jne .s
    mov eax, mm_NewDef
.s: ccall M_SetupNextMenu, eax
    ret

FUNC M_Options
    ccall M_SetupNextMenu, mm_OptionsDef
    ret

FUNC M_ReadThis
    ccall M_SetupNextMenu, mm_ReadDef1
    ret

FUNC M_ReadThis2
    ccall M_SetupNextMenu, mm_ReadDef2
    ret

FUNC M_FinishReadThis
    ccall M_SetupNextMenu, mm_MainDef
    ret

; ---- episode / skill
FUNC M_Episode
    mov eax, [esp+4]
    cmp dword [gamemode], shareware
    jne .reg
    test eax, eax
    jz .reg
    ccall M_StartMessage, txt_NOTE_SHAREWARE, 0, 0
    ccall M_SetupNextMenu, mm_ReadDef1
    ret
.reg:
    cmp dword [gamemode], registered
    jne .ok
    cmp eax, 2
    jle .ok
    xor eax, eax
.ok:
    mov [mm_epi], eax
    ccall M_SetupNextMenu, mm_NewDef
    ret

FUNC M_VerifyNightmare
    cmp dword [esp+4], 'y'
    jne .d
    mov eax, [mm_epi]
    inc eax
    ccall G_DeferedInitNew, sk_nightmare, eax, 1
    call M_ClearMenus
.d: ret

FUNC M_ChooseSkill
    mov eax, [esp+4]
    cmp eax, sk_nightmare
    jne .go
    ccall M_StartMessage, txt_ASK_NIGHTMARE, M_VerifyNightmare, 1
    ret
.go:
    mov edx, [mm_epi]
    inc edx
    ccall G_DeferedInitNew, eax, edx, 1
    call M_ClearMenus
    ret

; ---- options
FUNC M_EndGameResponse
    cmp dword [esp+4], 'y'
    jne .d
    mov eax, [currentMenu]
    mov edx, [itemOn]
    mov [eax+menu_t.lastOn], edx
    call M_ClearMenus
    call D_StartTitle
.d: ret

FUNC M_EndGame
    cmp dword [usergame], 0
    jne .u
    SOUND sfx_oof
    ret
.u: cmp dword [netgame], 0
    je .q
    ccall M_StartMessage, txt_NOTE_END_NETWORK_GAME, 0, 0
    ret
.q: ccall M_StartMessage, txt_ASK_END_GAME, M_EndGameResponse, 1
    ret

FUNC M_ChangeMessages
    xor dword [showMessages], 1
    jz .off
    PLRMSG txt_MESSAGES_ON
    jmp .d
.off:
    PLRMSG txt_MESSAGES_OFF
.d: mov dword [message_dontfuckwithme], 1
    ret

FUNC M_ChangeDetail
    xor dword [detailLevel], 1
    ccall R_SetViewSize, dword [screenblocks], dword [detailLevel]
    cmp dword [detailLevel], 0
    jne .lo
    PLRMSG txt_HIGH_DETAIL
    ret
.lo:
    PLRMSG txt_LOW_DETAIL
    ret

FUNC M_SizeDisplay
    mov eax, [esp+4]
    test eax, eax
    jnz .up
    cmp dword [screenSize], 0
    jle .set
    dec dword [screenblocks]
    dec dword [screenSize]
    jmp .set
.up:
    cmp eax, 1
    jne .set
    cmp dword [screenSize], 8
    jge .set
    inc dword [screenblocks]
    inc dword [screenSize]
.set:
    ccall R_SetViewSize, dword [screenblocks], dword [detailLevel]
    ret

FUNC M_ChangeSensitivity
    mov eax, [esp+4]
    test eax, eax
    jnz .up
    cmp dword [mouseSensitivity], 0
    je .d
    dec dword [mouseSensitivity]
    ret
.up:
    cmp eax, 1
    jne .d
    cmp dword [mouseSensitivity], 9
    jge .d
    inc dword [mouseSensitivity]
.d: ret

FUNC M_Sound
    ccall M_SetupNextMenu, mm_SoundDef
    ret

FUNC M_SfxVol
    mov eax, [esp+4]
    test eax, eax
    jnz .up
    cmp dword [snd_SfxVolume], 0
    je .set
    dec dword [snd_SfxVolume]
    jmp .set
.up:
    cmp eax, 1
    jne .set
    cmp dword [snd_SfxVolume], 15
    jge .set
    inc dword [snd_SfxVolume]
.set:
    mov eax, [snd_SfxVolume]
    shl eax, 3
    ccall S_SetSfxVolume, eax
    ret

FUNC M_MusicVol
    mov eax, [esp+4]
    test eax, eax
    jnz .up
    cmp dword [snd_MusicVolume], 0
    je .set
    dec dword [snd_MusicVolume]
    jmp .set
.up:
    cmp eax, 1
    jne .set
    cmp dword [snd_MusicVolume], 15
    jge .set
    inc dword [snd_MusicVolume]
.set:
    mov eax, [snd_MusicVolume]
    shl eax, 3
    ccall S_SetMusicVolume, eax
    ret

; ---- load / save (10 §4.3, 12 §4)
; M_ReadSaveStrings() - descriptions of the 6 slots
FUNC M_ReadSaveStrings
    push ebx
    push esi
    xor ebx, ebx
.l: imul esi, ebx, SAVESTRINGSIZE
    add esi, savegamestrings
    ccall G_ReadSaveDescription, ebx, esi
    mov ecx, ebx
    shl ecx, 4
    test eax, eax
    jnz .have
    mov dword [mm_LoadMenu + ecx + menuitem_t.status], 0
    ccall strcpy, esi, mm_s_empty
    jmp .n
.have:
    mov dword [mm_LoadMenu + ecx + menuitem_t.status], 1
.n: inc ebx
    cmp ebx, 6
    jb .l
    pop esi
    pop ebx
    ret

FUNC M_LoadGame
    cmp dword [netgame], 0
    je .ok
    ccall M_StartMessage, txt_NOTE_LOAD_IN_NETWORK_GAME, 0, 0
    ret
.ok:
    ccall M_SetupNextMenu, mm_LoadDef
    call M_ReadSaveStrings
    ret

FUNC M_LoadSelect
    ccall G_LoadGame, dword [esp+4]
    call M_ClearMenus
    ret

FUNC M_SaveGame
    cmp dword [usergame], 0
    jne .u
    ccall M_StartMessage, txt_NOTE_SAVE_WITHOUT_GAME, 0, 0
    ret
.u: cmp dword [gamestate], GS_LEVEL
    jne .d
    ccall M_SetupNextMenu, mm_SaveDef
    call M_ReadSaveStrings
.d: ret

; M_DoSave(slot)
FUNC M_DoSave
    mov eax, [esp+4]
    imul edx, eax, SAVESTRINGSIZE
    add edx, savegamestrings
    ccall G_SaveGame, eax, edx
    call M_ClearMenus
    cmp dword [quickSaveSlot], -2
    jne .d
    mov eax, [esp+4]
    mov [quickSaveSlot], eax
.d: ret

; M_SaveSelect(slot) - start typing the description
FUNC M_SaveSelect
    push esi
    mov eax, [esp+8]
    mov dword [saveStringEnter], 1
    mov [mm_saveSlot], eax
    imul esi, eax, SAVESTRINGSIZE
    add esi, savegamestrings
    ccall strcpy, mm_saveOldString, esi
    ccall strcmp, esi, mm_s_empty
    test eax, eax
    jnz .k
    mov byte [esi], 0
.k: ccall strlen, esi
    mov [mm_saveCharIndex], eax
    pop esi
    ret

; ---- quick save / load (10 §4.4)
FUNC M_QuickSaveResponse
    cmp dword [esp+4], 'y'
    jne .d
    ccall M_DoSave, dword [quickSaveSlot]
    SOUND sfx_swtchx
.d: ret

FUNC M_QuickSave
    cmp dword [usergame], 0
    jne .u
    SOUND sfx_oof
    ret
.u: cmp dword [gamestate], GS_LEVEL
    jne .d
    cmp dword [quickSaveSlot], 0
    jge .ask
    call M_StartControlPanel
    call M_ReadSaveStrings
    ccall M_SetupNextMenu, mm_SaveDef
    mov dword [quickSaveSlot], -2
    ret
.ask:
    imul eax, [quickSaveSlot], SAVESTRINGSIZE
    add eax, savegamestrings
    ccall M_Sprintf, mm_tempstring, txt_ASK_QUICKSAVE, eax
    ccall M_StartMessage, mm_tempstring, M_QuickSaveResponse, 1
.d: ret

FUNC M_QuickLoadResponse
    cmp dword [esp+4], 'y'
    jne .d
    ccall M_LoadSelect, dword [quickSaveSlot]
    SOUND sfx_swtchx
.d: ret

FUNC M_QuickLoad
    cmp dword [netgame], 0
    je .n
    ccall M_StartMessage, txt_NOTE_QUICKLOAD_IN_NETWORK_GAME, 0, 0
    ret
.n: cmp dword [quickSaveSlot], 0
    jge .ask
    ccall M_StartMessage, txt_NOTE_NO_QUICKSAVE_SLOT, 0, 0
    ret
.ask:
    imul eax, [quickSaveSlot], SAVESTRINGSIZE
    add eax, savegamestrings
    ccall M_Sprintf, mm_tempstring, txt_ASK_QUICKLOAD, eax
    ccall M_StartMessage, mm_tempstring, M_QuickLoadResponse, 1
    ret

; ---- quit (10 §4.3)
FUNC M_QuitResponse
    cmp dword [esp+4], 'y'
    jne .d
    cmp dword [netgame], 0
    jne .q
    mov eax, [gametic]
    shr eax, 2
    and eax, 7
    mov edx, [mm_quitsnd1 + eax*4]
    cmp dword [gamemode], commercial
    jne .s
    mov edx, [mm_quitsnd2 + eax*4]
.s: SOUND edx
    ccall I_WaitVBL, 105
.q: call I_Quit
.d: ret

FUNC M_QuitDOOM
    mov eax, [gametic]
    and eax, 7
    mov edx, [mm_quit1 + eax*4]
    cmp dword [gamemode], commercial
    jne .s
    mov edx, [mm_quit2 + eax*4]
.s: ccall M_Sprintf, mm_tempstring, mm_s_quitfmt, edx, txt_QUIT_ENDING
    ccall M_StartMessage, mm_tempstring, M_QuitResponse, 1
    ret

%include "ui/m_menu4.asm"

section .text
