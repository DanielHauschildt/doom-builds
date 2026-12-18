; =====================================================================
; ui_menu.asm -- menus (linuxdoom m_menu.c), module u1_
; Spec: chapter 10 §4, chapter 01 §8.2 (defaults).
; =====================================================================

%define u1_LINEHEIGHT    16
%define u1_SKULLXOFF     (-32)
%define u1_SAVESTRINGSIZE 24

%define u1_sfx_pistol 1
%define u1_sfx_pstop  19
%define u1_sfx_stnmov 22
%define u1_sfx_swtchn 23
%define u1_sfx_swtchx 24
%define u1_sfx_oof    34

; joystick buttons for the menu (vanilla defaults joyb_fire 0, joyb_use 3)
%define u1_JOYB_FIRE_MASK 1
%define u1_JOYB_USE_MASK  8

struc u1_menu
  .numitems: resd 1
  .prev:     resd 1
  .items:    resd 1
  .draw:     resd 1
  .x:        resd 1
  .y:        resd 1
  .lastOn:   resd 1
endstruc

struc u1_item
  .status:  resd 1     ; -1 empty, 0 can't be chosen, 1 ok, 2 slider
  .name:    resd 1     ; lump name or 0
  .routine: resd 1     ; routine(edi = choice)
  .key:     resd 1
endstruc

%macro u1_SND 1
        xor     edi, edi
        mov     esi, %1
        call    S_StartSound
%endmacro

section .data
alignb 4
; ---- settings (vanilla defaults) ----
showMessages:       dd 1
detailLevel:        dd 0
screenblocks:       dd 9
screenSize:         dd 6
mouseSensitivity:   dd 5
quickSaveSlot:      dd -1
menuactive:         dd 0
inhelpscreens:      dd 0
messageToPrint:     dd 0
u1_skullAnimCounter: dd 10
u1_whichSkull:      dd 0
u1_currentMenu:     dd u1_MainDef
u1_itemOn:          dd 0

; ---- menus ----
u1_MainMenu:
        dd 1, u1_s_ngame,  u1_M_NewGame,  'n'
        dd 1, u1_s_option, u1_M_Options,  'o'
        dd 1, u1_s_loadg,  u1_M_LoadGame, 'l'
        dd 1, u1_s_saveg,  u1_M_SaveGame, 's'
        dd 1, u1_s_rdthis, u1_M_ReadThis, 'r'
        dd 1, u1_s_quitg,  u1_M_QuitDOOM, 'q'
u1_MainDef:     dd 6, 0, u1_MainMenu, u1_M_DrawMainMenu, 97, 64, 0

u1_EpisodeMenu:
        dd 1, u1_s_epi1, u1_M_Episode, 'k'
        dd 1, u1_s_epi2, u1_M_Episode, 't'
        dd 1, u1_s_epi3, u1_M_Episode, 'i'
        dd 1, u1_s_epi4, u1_M_Episode, 't'
u1_EpiDef:      dd 4, u1_MainDef, u1_EpisodeMenu, u1_M_DrawEpisode, 48, 63, 0

u1_NewGameMenu:
        dd 1, u1_s_jkill, u1_M_ChooseSkill, 'i'
        dd 1, u1_s_rough, u1_M_ChooseSkill, 'h'
        dd 1, u1_s_hurt,  u1_M_ChooseSkill, 'h'
        dd 1, u1_s_ultra, u1_M_ChooseSkill, 'u'
        dd 1, u1_s_nmare, u1_M_ChooseSkill, 'n'
u1_NewDef:      dd 5, u1_EpiDef, u1_NewGameMenu, u1_M_DrawNewGame, 48, 63, 2

u1_OptionsMenu:
        dd 1,  u1_s_endgam, u1_M_EndGame, 'e'
        dd 1,  u1_s_messg,  u1_M_ChangeMessages, 'm'
        dd 1,  u1_s_detail, u1_M_ChangeDetail, 'g'
        dd 2,  u1_s_scrnsz, u1_M_SizeDisplay, 's'
        dd -1, 0, 0, 0
        dd 2,  u1_s_msens,  u1_M_ChangeSensitivity, 'm'
        dd -1, 0, 0, 0
        dd 1,  u1_s_svol,   u1_M_Sound, 's'
u1_OptionsDef:  dd 8, u1_MainDef, u1_OptionsMenu, u1_M_DrawOptions, 60, 37, 0

u1_ReadMenu1:   dd 1, 0, u1_M_ReadThis2, 0
u1_ReadDef1:    dd 1, u1_MainDef, u1_ReadMenu1, u1_M_DrawReadThis1, 280, 185, 0
u1_ReadMenu2:   dd 1, 0, u1_M_FinishReadThis, 0
u1_ReadDef2:    dd 1, u1_ReadDef1, u1_ReadMenu2, u1_M_DrawReadThis2, 330, 175, 0

u1_SoundMenu:
        dd 2,  u1_s_sfxvol, u1_M_SfxVol, 's'
        dd -1, 0, 0, 0
        dd 2,  u1_s_musvol, u1_M_MusicVol, 'm'
        dd -1, 0, 0, 0
u1_SoundDef:    dd 4, u1_OptionsDef, u1_SoundMenu, u1_M_DrawSound, 80, 64, 0

u1_LoadMenu:
        dd 1, 0, u1_M_LoadSelect, '1'
        dd 1, 0, u1_M_LoadSelect, '2'
        dd 1, 0, u1_M_LoadSelect, '3'
        dd 1, 0, u1_M_LoadSelect, '4'
        dd 1, 0, u1_M_LoadSelect, '5'
        dd 1, 0, u1_M_LoadSelect, '6'
u1_LoadDef:     dd 6, u1_MainDef, u1_LoadMenu, u1_M_DrawLoad, 80, 54, 0

u1_SaveMenu:
        dd 1, 0, u1_M_SaveSelect, '1'
        dd 1, 0, u1_M_SaveSelect, '2'
        dd 1, 0, u1_M_SaveSelect, '3'
        dd 1, 0, u1_M_SaveSelect, '4'
        dd 1, 0, u1_M_SaveSelect, '5'
        dd 1, 0, u1_M_SaveSelect, '6'
u1_SaveDef:     dd 6, u1_MainDef, u1_SaveMenu, u1_M_DrawSave, 80, 54, 0

u1_quitsounds:  dd 57, 26, 27, 31, 35, 36, 38, 52
u1_quitsounds2: dd 80, 93, 95, 31, 56, 72, 78, 52

; ---- names ----
u1_s_ngame:     db 'M_NGAME',0
u1_s_option:    db 'M_OPTION',0
u1_s_loadg:     db 'M_LOADG',0
u1_s_saveg:     db 'M_SAVEG',0
u1_s_rdthis:    db 'M_RDTHIS',0
u1_s_quitg:     db 'M_QUITG',0
u1_s_epi1:      db 'M_EPI1',0
u1_s_epi2:      db 'M_EPI2',0
u1_s_epi3:      db 'M_EPI3',0
u1_s_epi4:      db 'M_EPI4',0
u1_s_jkill:     db 'M_JKILL',0
u1_s_rough:     db 'M_ROUGH',0
u1_s_hurt:      db 'M_HURT',0
u1_s_ultra:     db 'M_ULTRA',0
u1_s_nmare:     db 'M_NMARE',0
u1_s_endgam:    db 'M_ENDGAM',0
u1_s_messg:     db 'M_MESSG',0
u1_s_detail:    db 'M_DETAIL',0
u1_s_scrnsz:    db 'M_SCRNSZ',0
u1_s_msens:     db 'M_MSENS',0
u1_s_svol:      db 'M_SVOL',0
u1_s_sfxvol:    db 'M_SFXVOL',0
u1_s_musvol:    db 'M_MUSVOL',0
u1_s_doom:      db 'M_DOOM',0
u1_s_newg:      db 'M_NEWG',0
u1_s_skill:     db 'M_SKILL',0
u1_s_episod:    db 'M_EPISOD',0
u1_s_optttl:    db 'M_OPTTTL',0
u1_s_gdhigh:    db 'M_GDHIGH',0
u1_s_gdlow:     db 'M_GDLOW',0
u1_s_msgoff:    db 'M_MSGOFF',0
u1_s_msgon:     db 'M_MSGON',0
u1_s_therml:    db 'M_THERML',0
u1_s_thermm:    db 'M_THERMM',0
u1_s_thermr:    db 'M_THERMR',0
u1_s_thermo:    db 'M_THERMO',0
u1_s_lsleft:    db 'M_LSLEFT',0
u1_s_lscntr:    db 'M_LSCNTR',0
u1_s_lsrght:    db 'M_LSRGHT',0
u1_s_skull1:    db 'M_SKULL1',0
u1_s_skull2:    db 'M_SKULL2',0
u1_s_help:      db 'HELP',0
u1_s_help1:     db 'HELP1',0
u1_s_help2:     db 'HELP2',0
u1_s_playpal2:  db 'PLAYPAL',0
u1_s_emptyslot: db 'empty slot',0        ; not patchable (§4.3)
u1_s_underscore: db '_',0
u1_s_nlnl:      db 10,10,0

section .bss
alignb 4
u1_messageString:       resd 1
u1_messageRoutine:      resd 1
u1_messageNeedsInput:   resd 1
u1_messageLastMenuActive: resd 1
u1_saveStringEnter:     resd 1
u1_saveSlot:            resd 1
u1_saveCharIndex:       resd 1
u1_epi:                 resd 1
u1_joywait:             resd 1
u1_mousewait:           resd 1
u1_mousex:              resd 1
u1_mousey:              resd 1
u1_lastx:               resd 1
u1_lasty:               resd 1
u1_saveOldString:       resb 32
savegamestrings:        resb 10*u1_SAVESTRINGSIZE
                        resb 4             ; terminator guard
u1_tempstring:          resb 260
u1_linebuf:             resb 260

section .text

; ---------------------------------------------------------------------
; small helpers
; ---------------------------------------------------------------------
; u1_drawName(edi = x, esi = y, rdx = lump name)
u1_drawName:
        push    rbx
        push    r12
        sub     rsp, 8
        mov     ebx, edi
        mov     r12d, esi
        mov     rdi, rdx
        call    W_CacheLumpName
        mov     edi, ebx
        mov     esi, r12d
        xor     edx, edx
        mov     rcx, rax
        call    V_DrawPatchDirect
        add     rsp, 8
        pop     r12
        pop     rbx
        ret

; u1_strcpy(rdi = dest, rsi = src, edx = max bytes incl. terminator)
u1_strcpy:
        dec     edx
.l:     test    edx, edx
        jz      .e
        mov     al, [rsi]
        test    al, al
        jz      .e
        mov     [rdi], al
        inc     rsi
        inc     rdi
        dec     edx
        jmp     .l
.e:     mov     byte [rdi], 0
        mov     rax, rdi            ; end of string
        ret

; u1_sgs(edi = slot) -> rax = savegamestrings[slot]
u1_sgs:
        imul    eax, edi, u1_SAVESTRINGSIZE
        add     eax, savegamestrings
        ret

; u1_toupper(eax) -> eax
u1_toupper:
        cmp     eax, 'a'
        jb      .r
        cmp     eax, 'z'
        ja      .r
        sub     eax, 32
.r:     ret

; ---------------------------------------------------------------------
; M_StringWidth(rdi = string) -> eax
; ---------------------------------------------------------------------
M_StringWidth:
        xor     edx, edx
.l:     movzx   eax, byte [rdi]
        test    eax, eax
        jz      .e
        inc     rdi
        call    u1_toupper
        sub     eax, '!'
        jb      .sp
        cmp     eax, 63
        jae     .sp
        mov     eax, [hu_font+rax*4]
        movzx   eax, word [rax+patch_t.width]
        add     edx, eax
        jmp     .l
.sp:    add     edx, 4
        jmp     .l
.e:     mov     eax, edx
        ret

; ---------------------------------------------------------------------
; M_StringHeight(rdi = string) -> eax
; ---------------------------------------------------------------------
M_StringHeight:
        mov     ecx, [u1_fonth]
        mov     eax, ecx
.l:     mov     dl, [rdi]
        test    dl, dl
        jz      .e
        inc     rdi
        cmp     dl, 10
        jne     .l
        add     eax, ecx
        jmp     .l
.e:     ret

; ---------------------------------------------------------------------
; M_WriteText(edi = x, esi = y, rdx = string)
; ---------------------------------------------------------------------
M_WriteText:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        mov     r12d, edi           ; x start
        mov     r13d, edi           ; cx
        mov     r14d, esi           ; cy
        mov     rbx, rdx
.l:     movzx   eax, byte [rbx]
        test    eax, eax
        jz      .e
        inc     rbx
        cmp     eax, 10
        jne     .c
        mov     r13d, r12d
        add     r14d, 12
        jmp     .l
.c:     call    u1_toupper
        sub     eax, '!'
        jb      .sp
        cmp     eax, 63
        jae     .sp
        mov     ecx, [hu_font+rax*4]
        movzx   ebp, word [rcx+patch_t.width]
        lea     eax, [r13+rbp]
        cmp     eax, SCREENWIDTH
        jg      .e
        mov     edi, r13d
        mov     esi, r14d
        xor     edx, edx
        call    V_DrawPatchDirect
        add     r13d, ebp
        jmp     .l
.sp:    add     r13d, 4
        jmp     .l
.e:     pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; M_StartMessage(rdi = string, rsi = routine or 0, edx = needs input)
; ---------------------------------------------------------------------
M_StartMessage:
        mov     eax, [menuactive]
        mov     [u1_messageLastMenuActive], eax
        mov     dword [messageToPrint], 1
        mov     [u1_messageString], edi
        mov     [u1_messageRoutine], esi
        mov     [u1_messageNeedsInput], edx
        mov     dword [menuactive], 1
        ret

; u1_note(rdi = text slot address): note without input
u1_note:
        mov     edi, [rdi]
        xor     esi, esi
        xor     edx, edx
        jmp     M_StartMessage

; u1_fmt(rsi = format text, rdx = argument): u1_tempstring = format with the
; first %s replaced by the argument -> rax = u1_tempstring
u1_fmt:
        lea     rdi, [u1_tempstring]
        lea     rcx, [u1_tempstring+255]
        xor     r8d, r8d                ; %s used
.l:     cmp     rdi, rcx
        jae     .e
        mov     al, [rsi]
        test    al, al
        jz      .e
        test    r8d, r8d
        jnz     .ch
        cmp     al, '%'
        jne     .ch
        cmp     byte [rsi+1], 's'
        jne     .ch
        add     rsi, 2
        mov     r8d, 1
.a:     cmp     rdi, rcx
        jae     .e
        mov     al, [rdx]
        test    al, al
        jz      .l
        mov     [rdi], al
        inc     rdi
        inc     rdx
        jmp     .a
.ch:    mov     [rdi], al
        inc     rdi
        inc     rsi
        jmp     .l
.e:     mov     byte [rdi], 0
        lea     rax, [u1_tempstring]
        ret

; ---------------------------------------------------------------------
; menu control
; ---------------------------------------------------------------------
M_ClearMenus:
        mov     dword [menuactive], 0
        ret

; u1_SetupNextMenu(rdi = menu)
u1_SetupNextMenu:
        mov     [u1_currentMenu], edi
        mov     eax, [rdi+u1_menu.lastOn]
        mov     [u1_itemOn], eax
        ret

M_StartControlPanel:
        cmp     dword [menuactive], 0
        jne     .r
        mov     dword [menuactive], 1
        lea     rdi, [u1_MainDef]
        call    u1_SetupNextMenu
.r:     ret

; ---------------------------------------------------------------------
; M_Init
; ---------------------------------------------------------------------
M_Init:
        mov     dword [u1_currentMenu], u1_MainDef
        mov     dword [menuactive], 0
        mov     eax, [u1_MainDef+u1_menu.lastOn]
        mov     [u1_itemOn], eax
        mov     dword [u1_whichSkull], 0
        mov     dword [u1_skullAnimCounter], 10
        mov     eax, [screenblocks]
        sub     eax, 3
        mov     [screenSize], eax
        mov     dword [messageToPrint], 0
        mov     dword [u1_messageString], 0
        mov     dword [u1_messageLastMenuActive], 0
        mov     dword [quickSaveSlot], -1
        ; version hacks (as the original executables)
        mov     eax, [gameversion]
        cmp     eax, exe_ultimate
        jl      .nu
        mov     dword [u1_MainMenu+4*u1_item_size+u1_item.routine], u1_M_ReadThis2
        mov     dword [u1_ReadDef2+u1_menu.prev], 0
.nu:    cmp     eax, exe_final
        jl      .nf
        cmp     eax, exe_final2
        jg      .nf
        mov     dword [u1_ReadDef2+u1_menu.draw], u1_M_DrawReadThisCommercial
.nf:    cmp     dword [gamemode], commercial
        jne     .nc
        ; quit takes the place of "read this"
        mov     ecx, [u1_MainMenu+5*u1_item_size]
        mov     [u1_MainMenu+4*u1_item_size], ecx
        mov     ecx, [u1_MainMenu+5*u1_item_size+4]
        mov     [u1_MainMenu+4*u1_item_size+4], ecx
        mov     ecx, [u1_MainMenu+5*u1_item_size+8]
        mov     [u1_MainMenu+4*u1_item_size+8], ecx
        mov     ecx, [u1_MainMenu+5*u1_item_size+12]
        mov     [u1_MainMenu+4*u1_item_size+12], ecx
        dec     dword [u1_MainDef+u1_menu.numitems]
        add     dword [u1_MainDef+u1_menu.y], 8
        mov     dword [u1_NewDef+u1_menu.prev], u1_MainDef
        mov     dword [u1_ReadDef1+u1_menu.draw], u1_M_DrawReadThisCommercial
        mov     dword [u1_ReadDef1+u1_menu.x], 330
        mov     dword [u1_ReadDef1+u1_menu.y], 165
        mov     dword [u1_ReadMenu1+u1_item.routine], u1_M_FinishReadThis
.nc:    cmp     eax, exe_ultimate
        jge     .u4
        dec     dword [u1_EpiDef+u1_menu.numitems]
        ret
.u4:    cmp     eax, exe_chex
        jne     .r
        mov     dword [u1_EpiDef+u1_menu.numitems], 1
.r:     ret

; ---------------------------------------------------------------------
; M_Ticker
; ---------------------------------------------------------------------
M_Ticker:
        dec     dword [u1_skullAnimCounter]
        jg      .r
        xor     dword [u1_whichSkull], 1
        mov     dword [u1_skullAnimCounter], 8
.r:     ret

; ---------------------------------------------------------------------
; draw routines
; ---------------------------------------------------------------------
u1_M_DrawMainMenu:
        mov     edi, 94
        mov     esi, 2
        lea     rdx, [u1_s_doom]
        jmp     u1_drawName

u1_M_DrawNewGame:
        mov     edi, 96
        mov     esi, 14
        lea     rdx, [u1_s_newg]
        call    u1_drawName
        mov     edi, 54
        mov     esi, 38
        lea     rdx, [u1_s_skill]
        jmp     u1_drawName

u1_M_DrawEpisode:
        mov     edi, 54
        mov     esi, 38
        lea     rdx, [u1_s_episod]
        jmp     u1_drawName

; u1_M_DrawThermo(edi = x, esi = y, edx = steps, ecx = value)
u1_M_DrawThermo:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        mov     ebx, edi
        mov     r12d, esi
        mov     r13d, edx
        mov     r14d, ecx
        lea     rdx, [u1_s_therml]
        call    u1_drawName
        lea     ebp, [rbx+8]
.l:     test    r13d, r13d
        jz      .e
        mov     edi, ebp
        mov     esi, r12d
        lea     rdx, [u1_s_thermm]
        call    u1_drawName
        add     ebp, 8
        dec     r13d
        jmp     .l
.e:     mov     edi, ebp
        mov     esi, r12d
        lea     rdx, [u1_s_thermr]
        call    u1_drawName
        lea     edi, [rbx+8+r14*8]
        mov     esi, r12d
        lea     rdx, [u1_s_thermo]
        call    u1_drawName
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

u1_M_DrawOptions:
        mov     edi, 108
        mov     esi, 15
        lea     rdx, [u1_s_optttl]
        call    u1_drawName
        mov     edi, 60+175
        mov     esi, 37+u1_LINEHEIGHT*2
        lea     rdx, [u1_s_gdhigh]
        cmp     dword [detailLevel], 0
        je      .d
        lea     rdx, [u1_s_gdlow]
.d:     call    u1_drawName
        mov     edi, 60+120
        mov     esi, 37+u1_LINEHEIGHT*1
        lea     rdx, [u1_s_msgoff]
        cmp     dword [showMessages], 0
        je      .m
        lea     rdx, [u1_s_msgon]
.m:     call    u1_drawName
        mov     edi, 60
        mov     esi, 37+u1_LINEHEIGHT*6
        mov     edx, 10
        mov     ecx, [mouseSensitivity]
        call    u1_M_DrawThermo
        mov     edi, 60
        mov     esi, 37+u1_LINEHEIGHT*4
        mov     edx, 9
        mov     ecx, [screenSize]
        jmp     u1_M_DrawThermo

u1_M_DrawSound:
        mov     edi, 60
        mov     esi, 38
        lea     rdx, [u1_s_svol]
        call    u1_drawName
        mov     edi, 80
        mov     esi, 64+u1_LINEHEIGHT*1
        mov     edx, 16
        mov     ecx, [snd_SfxVolume]
        call    u1_M_DrawThermo
        mov     edi, 80
        mov     esi, 64+u1_LINEHEIGHT*3
        mov     edx, 16
        mov     ecx, [snd_MusicVolume]
        jmp     u1_M_DrawThermo

; u1_drawSlots: the six frames and descriptions
u1_drawSlots:
        push    rbx
        push    r12
        push    r13
        xor     ebx, ebx
.l:     imul    r12d, ebx, u1_LINEHEIGHT
        add     r12d, 54+7
        mov     edi, 72
        mov     esi, r12d
        lea     rdx, [u1_s_lsleft]
        call    u1_drawName
        mov     r13d, 80
.c:     mov     edi, r13d
        mov     esi, r12d
        lea     rdx, [u1_s_lscntr]
        call    u1_drawName
        add     r13d, 8
        cmp     r13d, 80+24*8
        jb      .c
        mov     edi, r13d
        mov     esi, r12d
        lea     rdx, [u1_s_lsrght]
        call    u1_drawName
        mov     edi, ebx
        call    u1_sgs
        mov     rdx, rax
        mov     edi, 80
        lea     esi, [r12-7]
        call    M_WriteText
        inc     ebx
        cmp     ebx, 6
        jb      .l
        pop     r13
        pop     r12
        pop     rbx
        ret

u1_M_DrawLoad:
        mov     edi, 72
        mov     esi, 28
        lea     rdx, [u1_s_loadg]
        call    u1_drawName
        jmp     u1_drawSlots

u1_M_DrawSave:
        push    rbx
        mov     edi, 72
        mov     esi, 28
        lea     rdx, [u1_s_saveg]
        call    u1_drawName
        call    u1_drawSlots
        cmp     dword [u1_saveStringEnter], 0
        je      .r
        mov     edi, [u1_saveSlot]
        call    u1_sgs
        mov     rdi, rax
        call    M_StringWidth
        lea     ebx, [rax+80]
        imul    esi, [u1_saveSlot], u1_LINEHEIGHT
        add     esi, 54
        mov     edi, ebx
        lea     rdx, [u1_s_underscore]
        call    M_WriteText
.r:     pop     rbx
        ret

u1_M_DrawReadThis1:
        mov     dword [inhelpscreens], 1
        lea     rdx, [u1_s_help2]
        mov     edi, 280
        mov     esi, 185
        mov     eax, [gameversion]
        cmp     eax, exe_ultimate
        jl      .d19
        lea     rdx, [u1_s_help1]
        mov     edi, 330
        mov     esi, 175
        cmp     eax, exe_final
        je      .fin
        cmp     eax, exe_final2
        jne     .set
.fin:   lea     rdx, [u1_s_help]
        jmp     .set
.d19:   cmp     dword [gamemode], commercial
        jne     .set
        lea     rdx, [u1_s_help]
        mov     edi, 330
        mov     esi, 165
.set:   mov     [u1_ReadDef1+u1_menu.x], edi
        mov     [u1_ReadDef1+u1_menu.y], esi
        xor     edi, edi
        xor     esi, esi
        jmp     u1_drawName

u1_M_DrawReadThis2:
        mov     dword [inhelpscreens], 1
        xor     edi, edi
        xor     esi, esi
        lea     rdx, [u1_s_help1]
        jmp     u1_drawName

u1_M_DrawReadThisCommercial:
        mov     dword [inhelpscreens], 1
        xor     edi, edi
        xor     esi, esi
        lea     rdx, [u1_s_help]
        jmp     u1_drawName

; ---------------------------------------------------------------------
; M_Drawer
; ---------------------------------------------------------------------
M_Drawer:
        push    rbx
        push    rbp
        push    r12
        push    r13
        mov     dword [inhelpscreens], 0
        cmp     dword [messageToPrint], 0
        je      .menu
        ; note or question: centered lines
        mov     ebx, [u1_messageString]
        test    ebx, ebx
        jz      .out
        mov     rdi, rbx
        call    M_StringHeight
        shr     eax, 1
        mov     r12d, 100
        sub     r12d, eax
.line:  cmp     byte [rbx], 0
        je      .out
        lea     rdi, [u1_linebuf]
        lea     rcx, [u1_linebuf+255]
.cp:    mov     al, [rbx]
        test    al, al
        jz      .eol
        inc     rbx
        cmp     al, 10
        je      .eol
        cmp     rdi, rcx
        jae     .cp
        mov     [rdi], al
        inc     rdi
        jmp     .cp
.eol:   mov     byte [rdi], 0
        lea     rdi, [u1_linebuf]
        call    M_StringWidth
        shr     eax, 1
        mov     edi, 160
        sub     edi, eax
        mov     esi, r12d
        lea     rdx, [u1_linebuf]
        call    M_WriteText
        add     r12d, [u1_fonth]
        jmp     .line
.menu:  cmp     dword [menuactive], 0
        je      .out
        mov     ebx, [u1_currentMenu]
        mov     eax, [rbx+u1_menu.draw]
        test    eax, eax
        jz      .items
        call    rax
.items: mov     ebx, [u1_currentMenu]
        mov     r12d, [rbx+u1_menu.y]
        xor     r13d, r13d
.il:    cmp     r13d, [rbx+u1_menu.numitems]
        jge     .skull
        mov     ebp, [rbx+u1_menu.items]
        mov     eax, r13d
        shl     eax, 4
        mov     edi, [rbp+rax+u1_item.name]
        test    edi, edi
        jz      .in
        call    W_CheckNumForName
        test    eax, eax
        js      .in
        mov     edi, eax
        call    W_CacheLumpNum
        mov     rcx, rax
        mov     edi, [rbx+u1_menu.x]
        mov     esi, r12d
        xor     edx, edx
        call    V_DrawPatchDirect
.in:    add     r12d, u1_LINEHEIGHT
        inc     r13d
        jmp     .il
.skull: mov     edi, [rbx+u1_menu.x]
        add     edi, u1_SKULLXOFF
        imul    esi, [u1_itemOn], u1_LINEHEIGHT
        add     esi, [rbx+u1_menu.y]
        sub     esi, 5
        lea     rdx, [u1_s_skull1]
        cmp     dword [u1_whichSkull], 0
        je      .sk
        lea     rdx, [u1_s_skull2]
.sk:    call    u1_drawName
.out:   pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; item routines (edi = choice)
; ---------------------------------------------------------------------
u1_M_NewGame:
        cmp     dword [netgame], 0
        je      .ok
        cmp     dword [demoplayback], 0
        jne     .ok
        lea     rdi, [txt_note_new_game_in_network_game]
        jmp     u1_note
.ok:    lea     rdi, [u1_EpiDef]
        cmp     dword [gamemode], commercial
        jne     .s
        lea     rdi, [u1_NewDef]
.s:     jmp     u1_SetupNextMenu

u1_M_Episode:
        cmp     dword [gamemode], shareware
        jne     .ok
        test    edi, edi
        jz      .ok
        lea     rdi, [txt_note_shareware]
        call    u1_note
        lea     rdi, [u1_ReadDef1]
        jmp     u1_SetupNextMenu
.ok:    mov     [u1_epi], edi
        lea     rdi, [u1_NewDef]
        jmp     u1_SetupNextMenu

u1_M_VerifyNightmare:
        cmp     edi, 'y'
        jne     .r
        mov     edi, sk_nightmare
        mov     esi, [u1_epi]
        inc     esi
        mov     edx, 1
        call    G_DeferedInitNew
        call    M_ClearMenus
.r:     ret

u1_M_ChooseSkill:
        cmp     edi, sk_nightmare
        jne     .go
        mov     edi, [txt_ask_nightmare]
        lea     rsi, [u1_M_VerifyNightmare]
        mov     edx, 1
        jmp     M_StartMessage
.go:    mov     esi, [u1_epi]
        inc     esi
        mov     edx, 1
        call    G_DeferedInitNew
        jmp     M_ClearMenus

u1_M_Options:
        lea     rdi, [u1_OptionsDef]
        jmp     u1_SetupNextMenu

u1_M_Sound:
        lea     rdi, [u1_SoundDef]
        jmp     u1_SetupNextMenu

u1_M_ReadThis:
        lea     rdi, [u1_ReadDef1]
        jmp     u1_SetupNextMenu

u1_M_ReadThis2:
        lea     rdi, [u1_ReadDef2]
        jmp     u1_SetupNextMenu

u1_M_FinishReadThis:
        lea     rdi, [u1_MainDef]
        jmp     u1_SetupNextMenu

u1_M_ChangeMessages:
        mov     eax, 1
        sub     eax, [showMessages]
        mov     [showMessages], eax
        mov     edx, [txt_messages_off]
        test    eax, eax
        jz      .m
        mov     edx, [txt_messages_on]
.m:     imul    eax, [consoleplayer], player_size
        mov     [players+rax+player.message], edx
        mov     dword [message_dontfuckwithme], 1
        ret

u1_M_ChangeDetail:
        mov     eax, 1
        sub     eax, [detailLevel]
        mov     [detailLevel], eax
        mov     edi, [screenblocks]
        mov     esi, eax
        call    R_SetViewSize
        mov     edx, [txt_high_detail]
        cmp     dword [detailLevel], 0
        je      .m
        mov     edx, [txt_low_detail]
.m:     imul    eax, [consoleplayer], player_size
        mov     [players+rax+player.message], edx
        ret

u1_M_SizeDisplay:
        mov     eax, [screenSize]
        test    edi, edi
        jnz     .up
        test    eax, eax
        jle     .set
        dec     dword [screenblocks]
        dec     dword [screenSize]
        jmp     .set
.up:    cmp     eax, 8
        jge     .set
        inc     dword [screenblocks]
        inc     dword [screenSize]
.set:   mov     edi, [screenblocks]
        mov     esi, [detailLevel]
        jmp     R_SetViewSize

u1_M_ChangeSensitivity:
        mov     eax, [mouseSensitivity]
        test    edi, edi
        jnz     .up
        test    eax, eax
        jz      .r
        dec     eax
        jmp     .s
.up:    cmp     eax, 9
        jge     .r
        inc     eax
.s:     mov     [mouseSensitivity], eax
.r:     ret

u1_M_SfxVol:
        mov     eax, [snd_SfxVolume]
        test    edi, edi
        jnz     .up
        test    eax, eax
        jz      .s
        dec     eax
        jmp     .s
.up:    cmp     eax, 15
        jge     .s
        inc     eax
.s:     mov     [snd_SfxVolume], eax
        mov     edi, eax
        jmp     S_SetSfxVolume

u1_M_MusicVol:
        mov     eax, [snd_MusicVolume]
        test    edi, edi
        jnz     .up
        test    eax, eax
        jz      .s
        dec     eax
        jmp     .s
.up:    cmp     eax, 15
        jge     .s
        inc     eax
.s:     mov     [snd_MusicVolume], eax
        mov     edi, eax
        jmp     S_SetMusicVolume

u1_M_EndGameResponse:
        cmp     edi, 'y'
        jne     .r
        mov     eax, [u1_currentMenu]
        mov     ecx, [u1_itemOn]
        mov     [rax+u1_menu.lastOn], ecx
        call    M_ClearMenus
        call    D_StartTitle
.r:     ret

u1_M_EndGame:
        cmp     dword [usergame], 0
        jne     .g
        u1_SND  u1_sfx_oof
        ret
.g:     cmp     dword [netgame], 0
        je      .ask
        lea     rdi, [txt_note_end_network_game]
        jmp     u1_note
.ask:   mov     edi, [txt_ask_end_game]
        lea     rsi, [u1_M_EndGameResponse]
        mov     edx, 1
        jmp     M_StartMessage

u1_M_QuitResponse:
        cmp     edi, 'y'
        jne     .r
        cmp     dword [netgame], 0
        jne     .q
        mov     eax, [gametic]
        shr     eax, 2
        and     eax, 7
        mov     esi, [u1_quitsounds+rax*4]
        cmp     dword [gamemode], commercial
        jne     .s
        mov     esi, [u1_quitsounds2+rax*4]
.s:     xor     edi, edi
        call    S_StartSound
        mov     edi, 105
        call    I_WaitVBL
.q:     jmp     I_Quit
.r:     ret

u1_M_QuitDOOM:
        mov     eax, [gametic]
        and     eax, 7
        mov     esi, [txt_quit_doom_i_0+rax*4]
        cmp     dword [gamemode], commercial
        jne     .t
        mov     esi, [txt_quit_doom_ii_0+rax*4]
.t:     lea     rdi, [u1_tempstring]
        mov     edx, 200
        call    u1_strcpy
        mov     rdi, rax
        lea     rsi, [u1_s_nlnl]
        mov     edx, 3
        call    u1_strcpy
        mov     rdi, rax
        mov     esi, [txt_quit_ending]
        lea     rdx, [u1_tempstring+256]
        sub     rdx, rax
        call    u1_strcpy
        lea     rdi, [u1_tempstring]
        lea     rsi, [u1_M_QuitResponse]
        mov     edx, 1
        jmp     M_StartMessage

; ---- load / save ----
u1_M_ReadSaveStrings:
        push    rbx
        push    r12
        xor     ebx, ebx
.l:     mov     edi, ebx
        call    u1_sgs
        mov     r12, rax
        mov     edi, ebx
        mov     rsi, r12
        mov     edx, u1_SAVESTRINGSIZE
        call    I_ReadSave
        imul    ecx, ebx, u1_item_size
        test    eax, eax
        jns     .f
        mov     dword [u1_LoadMenu+rcx+u1_item.status], 0
        mov     rdi, r12
        lea     rsi, [u1_s_emptyslot]
        mov     edx, u1_SAVESTRINGSIZE
        call    u1_strcpy
        jmp     .n
.f:     xor     edx, edx
        cmp     eax, u1_SAVESTRINGSIZE
        setge   dl
        mov     [u1_LoadMenu+rcx+u1_item.status], edx
.n:     inc     ebx
        cmp     ebx, 6
        jb      .l
        pop     r12
        pop     rbx
        ret

u1_M_LoadGame:
        cmp     dword [netgame], 0
        je      .ok
        lea     rdi, [txt_note_load_in_network_game]
        jmp     u1_note
.ok:    lea     rdi, [u1_LoadDef]
        call    u1_SetupNextMenu
        jmp     u1_M_ReadSaveStrings

u1_M_LoadSelect:
        call    G_LoadGame
        jmp     M_ClearMenus

u1_M_SaveGame:
        cmp     dword [usergame], 0
        jne     .g
        lea     rdi, [txt_note_save_without_game]
        jmp     u1_note
.g:     cmp     dword [gamestate], GS_LEVEL
        jne     .r
        lea     rdi, [u1_SaveDef]
        call    u1_SetupNextMenu
        jmp     u1_M_ReadSaveStrings
.r:     ret

; u1_M_DoSave(edi = slot)
u1_M_DoSave:
        push    rbx
        mov     ebx, edi
        call    u1_sgs
        mov     edi, ebx
        mov     rsi, rax
        call    G_SaveGame
        call    M_ClearMenus
        cmp     dword [quickSaveSlot], -2
        jne     .r
        mov     [quickSaveSlot], ebx
.r:     pop     rbx
        ret

u1_M_SaveSelect:
        push    rbx
        mov     dword [u1_saveStringEnter], 1
        mov     [u1_saveSlot], edi
        call    u1_sgs
        mov     rbx, rax
        lea     rdi, [u1_saveOldString]
        mov     rsi, rbx
        mov     edx, 32
        call    u1_strcpy
        ; description "empty slot" -> empty
        mov     rdi, rbx
        lea     rsi, [u1_s_emptyslot]
.c:     mov     al, [rdi]
        cmp     al, [rsi]
        jne     .ne
        test    al, al
        jz      .eq
        inc     rdi
        inc     rsi
        jmp     .c
.eq:    mov     byte [rbx], 0
.ne:    xor     ecx, ecx
.len:   cmp     byte [rbx+rcx], 0
        je      .d
        inc     ecx
        jmp     .len
.d:     mov     [u1_saveCharIndex], ecx
        pop     rbx
        ret

u1_M_QuickSaveResponse:
        cmp     edi, 'y'
        jne     .r
        mov     edi, [quickSaveSlot]
        call    u1_M_DoSave
        u1_SND  u1_sfx_swtchx
.r:     ret

u1_M_QuickSave:
        cmp     dword [usergame], 0
        jne     .g
        u1_SND  u1_sfx_oof
        ret
.g:     cmp     dword [gamestate], GS_LEVEL
        jne     .r
        cmp     dword [quickSaveSlot], 0
        jge     .ask
        call    M_StartControlPanel
        call    u1_M_ReadSaveStrings
        lea     rdi, [u1_SaveDef]
        call    u1_SetupNextMenu
        mov     dword [quickSaveSlot], -2
        ret
.ask:   mov     edi, [quickSaveSlot]
        call    u1_sgs
        mov     rdx, rax
        mov     esi, [txt_ask_quicksave]
        call    u1_fmt
        mov     rdi, rax
        lea     rsi, [u1_M_QuickSaveResponse]
        mov     edx, 1
        jmp     M_StartMessage
.r:     ret

u1_M_QuickLoadResponse:
        cmp     edi, 'y'
        jne     .r
        mov     edi, [quickSaveSlot]
        call    u1_M_LoadSelect
        u1_SND  u1_sfx_swtchx
.r:     ret

u1_M_QuickLoad:
        cmp     dword [netgame], 0
        je      .n
        lea     rdi, [txt_note_quickload_in_network_game]
        jmp     u1_note
.n:     cmp     dword [quickSaveSlot], 0
        jge     .ask
        lea     rdi, [txt_note_no_quicksave_slot]
        jmp     u1_note
.ask:   mov     edi, [quickSaveSlot]
        call    u1_sgs
        mov     rdx, rax
        mov     esi, [txt_ask_quickload]
        call    u1_fmt
        mov     rdi, rax
        lea     rsi, [u1_M_QuickLoadResponse]
        mov     edx, 1
        jmp     M_StartMessage

; ---------------------------------------------------------------------
; M_Responder(rdi = event) -> eax eaten
; ---------------------------------------------------------------------
M_Responder:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        mov     r12d, -1                        ; ch
        mov     eax, [rbx+event.type]
        cmp     eax, ev_joystick
        jne     .notjoy
        ; ---- joystick: only with the menu open, no wait ----
        cmp     dword [menuactive], 0
        je      .chk
        mov     eax, [rbx+event.data3]
        test    eax, eax
        jz      .j2
        mov     r12d, KEY_UPARROW
        js      .j2
        mov     r12d, KEY_DOWNARROW
.j2:    mov     eax, [rbx+event.data2]
        test    eax, eax
        jz      .j4
        mov     r12d, KEY_LEFTARROW
        js      .j4
        mov     r12d, KEY_RIGHTARROW
.j4:    test    dword [rbx+event.data1], u1_JOYB_FIRE_MASK
        jz      .j6
        mov     r12d, KEY_ENTER
        cmp     dword [messageToPrint], 0
        je      .j6
        cmp     dword [u1_messageNeedsInput], 0
        je      .j6
        mov     r12d, 'y'
.j6:    test    dword [rbx+event.data1], u1_JOYB_USE_MASK
        jz      .chk
        cmp     dword [messageToPrint], 0
        je      .j7
        cmp     dword [u1_messageNeedsInput], 0
        je      .j7
        mov     r12d, 'n'
        jmp     .chk
.j7:    mov     r12d, KEY_BACKSPACE
        cmp     dword [u1_saveStringEnter], 0
        je      .chk
        mov     r12d, KEY_ESCAPE
        jmp     .chk
.notjoy:
        cmp     eax, ev_mouse
        jne     .notmouse
        cmp     dword [menuactive], 0
        je      .chk
        call    I_GetTime
        mov     r13d, eax
        cmp     [u1_mousewait], eax
        jge     .chk
        mov     eax, [u1_mousey]
        add     eax, [rbx+event.data3]
        mov     [u1_mousey], eax
        mov     ecx, [u1_lasty]
        lea     edx, [rcx-30]
        cmp     eax, edx
        jge     .my2
        mov     r12d, KEY_DOWNARROW
        lea     eax, [r13+5]
        mov     [u1_mousewait], eax
        mov     [u1_lasty], edx
        mov     [u1_mousey], edx
        jmp     .mx
.my2:   lea     edx, [rcx+30]
        cmp     eax, edx
        jle     .mx
        mov     r12d, KEY_UPARROW
        lea     eax, [r13+5]
        mov     [u1_mousewait], eax
        mov     [u1_lasty], edx
        mov     [u1_mousey], edx
.mx:    mov     eax, [u1_mousex]
        add     eax, [rbx+event.data2]
        mov     [u1_mousex], eax
        mov     ecx, [u1_lastx]
        lea     edx, [rcx-30]
        cmp     eax, edx
        jge     .mx2
        mov     r12d, KEY_LEFTARROW
        lea     eax, [r13+5]
        mov     [u1_mousewait], eax
        mov     [u1_lastx], edx
        mov     [u1_mousex], edx
        jmp     .mb
.mx2:   lea     edx, [rcx+30]
        cmp     eax, edx
        jle     .mb
        mov     r12d, KEY_RIGHTARROW
        lea     eax, [r13+5]
        mov     [u1_mousewait], eax
        mov     [u1_lastx], edx
        mov     [u1_mousex], edx
.mb:    test    dword [rbx+event.data1], 1
        jz      .mb2
        mov     r12d, KEY_ENTER
        lea     eax, [r13+15]
        mov     [u1_mousewait], eax
.mb2:   test    dword [rbx+event.data1], 2
        jz      .chk
        mov     r12d, KEY_BACKSPACE
        lea     eax, [r13+15]
        mov     [u1_mousewait], eax
        jmp     .chk
.notmouse:
        cmp     eax, ev_keydown
        jne     .chk
        mov     r12d, [rbx+event.data1]
.chk:   cmp     r12d, -1
        je      .ret0

        ; ---- typing a save description ----
        cmp     dword [u1_saveStringEnter], 0
        je      .nosave
        mov     edi, [u1_saveSlot]
        call    u1_sgs
        mov     rbx, rax                        ; description
        cmp     r12d, KEY_BACKSPACE
        jne     .se1
        mov     eax, [u1_saveCharIndex]
        test    eax, eax
        jle     .ret1
        dec     eax
        mov     [u1_saveCharIndex], eax
        mov     byte [rbx+rax], 0
        jmp     .ret1
.se1:   cmp     r12d, KEY_ESCAPE
        jne     .se2
        mov     dword [u1_saveStringEnter], 0
        mov     rdi, rbx
        lea     rsi, [u1_saveOldString]
        mov     edx, u1_SAVESTRINGSIZE
        call    u1_strcpy
        jmp     .ret1
.se2:   cmp     r12d, KEY_ENTER
        jne     .se3
        mov     dword [u1_saveStringEnter], 0
        cmp     byte [rbx], 0
        je      .ret1
        mov     edi, [u1_saveSlot]
        call    u1_M_DoSave
        jmp     .ret1
.se3:   mov     eax, r12d
        call    u1_toupper
        mov     r12d, eax
        cmp     eax, ' '
        je      .se4
        cmp     eax, '!'
        jl      .ret1
        cmp     eax, '_'
        jg      .ret1
.se4:   cmp     dword [u1_saveCharIndex], u1_SAVESTRINGSIZE-1
        jge     .ret1
        mov     rdi, rbx
        call    M_StringWidth
        cmp     eax, (u1_SAVESTRINGSIZE-2)*8
        jge     .ret1
        mov     eax, [u1_saveCharIndex]
        mov     [rbx+rax], r12b
        inc     eax
        mov     [u1_saveCharIndex], eax
        mov     byte [rbx+rax], 0
        jmp     .ret1

        ; ---- note or question ----
.nosave:
        cmp     dword [messageToPrint], 0
        je      .nomsg
        cmp     dword [u1_messageNeedsInput], 0
        je      .mclose
        cmp     r12d, ' '
        je      .mclose
        cmp     r12d, 'n'
        je      .mclose
        cmp     r12d, 'y'
        je      .mclose
        cmp     r12d, KEY_ESCAPE
        jne     .ret0
.mclose:
        mov     eax, [u1_messageLastMenuActive]
        mov     [menuactive], eax
        mov     dword [messageToPrint], 0
        mov     eax, [u1_messageRoutine]
        test    eax, eax
        jz      .mc2
        mov     edi, r12d
        call    rax
.mc2:   mov     dword [menuactive], 0
        u1_SND  u1_sfx_swtchx
        jmp     .ret1

.nomsg: cmp     dword [devparm], 0
        je      .nodev
        cmp     r12d, KEY_F1
        jne     .nodev
        call    G_ScreenShot
        jmp     .ret1
.nodev: cmp     dword [menuactive], 0
        jne     .inmenu
        ; ---- function keys ----
        cmp     r12d, KEY_MINUS
        je      .kminus
        cmp     r12d, KEY_EQUALS
        je      .kminus
        cmp     r12d, KEY_F1
        je      .kf1
        cmp     r12d, KEY_F2
        je      .kf2
        cmp     r12d, KEY_F3
        je      .kf3
        cmp     r12d, KEY_F4
        je      .kf4
        cmp     r12d, KEY_F5
        je      .kf5
        cmp     r12d, KEY_F6
        je      .kf6
        cmp     r12d, KEY_F7
        je      .kf7
        cmp     r12d, KEY_F8
        je      .kf8
        cmp     r12d, KEY_F9
        je      .kf9
        cmp     r12d, KEY_F10
        je      .kf10
        cmp     r12d, KEY_F11
        je      .kf11
        cmp     r12d, KEY_ESCAPE
        jne     .ret0
        call    M_StartControlPanel
        u1_SND  u1_sfx_swtchn
        jmp     .ret1
.kminus:
        cmp     dword [automapactive], 0
        jne     .ret0
        cmp     dword [chat_on], 0
        jne     .ret0
        xor     edi, edi
        cmp     r12d, KEY_EQUALS
        sete    dil
        call    u1_M_SizeDisplay
        u1_SND  u1_sfx_stnmov
        jmp     .ret1
.kf1:   call    M_StartControlPanel
        mov     dword [u1_currentMenu], u1_ReadDef1
        cmp     dword [gameversion], exe_ultimate
        jl      .kf1b
        mov     dword [u1_currentMenu], u1_ReadDef2
.kf1b:  mov     dword [u1_itemOn], 0
        u1_SND  u1_sfx_swtchn
        jmp     .ret1
.kf2:   call    M_StartControlPanel
        u1_SND  u1_sfx_swtchn
        xor     edi, edi
        call    u1_M_SaveGame
        jmp     .ret1
.kf3:   call    M_StartControlPanel
        u1_SND  u1_sfx_swtchn
        xor     edi, edi
        call    u1_M_LoadGame
        jmp     .ret1
.kf4:   call    M_StartControlPanel
        mov     dword [u1_currentMenu], u1_SoundDef
        mov     dword [u1_itemOn], 0
        u1_SND  u1_sfx_swtchn
        jmp     .ret1
.kf5:   xor     edi, edi
        call    u1_M_ChangeDetail
        u1_SND  u1_sfx_swtchn
        jmp     .ret1
.kf6:   u1_SND  u1_sfx_swtchn
        call    u1_M_QuickSave
        jmp     .ret1
.kf7:   u1_SND  u1_sfx_swtchn
        xor     edi, edi
        call    u1_M_EndGame
        jmp     .ret1
.kf8:   xor     edi, edi
        call    u1_M_ChangeMessages
        u1_SND  u1_sfx_swtchn
        jmp     .ret1
.kf9:   u1_SND  u1_sfx_swtchn
        call    u1_M_QuickLoad
        jmp     .ret1
.kf10:  u1_SND  u1_sfx_swtchn
        xor     edi, edi
        call    u1_M_QuitDOOM
        jmp     .ret1
.kf11:  mov     eax, [usegamma]
        inc     eax
        cmp     eax, 4
        jle     .g1
        xor     eax, eax
.g1:    mov     [usegamma], eax
        mov     edx, [txt_gamma_0+rax*4]
        imul    eax, [consoleplayer], player_size
        mov     [players+rax+player.message], edx
        lea     rdi, [u1_s_playpal2]
        call    W_CacheLumpName
        mov     rdi, rax
        call    I_SetPalette
        jmp     .ret1

        ; ---- keys inside a menu ----
.inmenu:
        mov     ebx, [u1_currentMenu]
        mov     r13d, [rbx+u1_menu.items]       ; item array
        cmp     r12d, KEY_DOWNARROW
        jne     .k1
.dn:    mov     eax, [u1_itemOn]
        inc     eax
        cmp     eax, [rbx+u1_menu.numitems]
        jl      .dn1
        xor     eax, eax
.dn1:   mov     [u1_itemOn], eax
        u1_SND  u1_sfx_pstop
        mov     eax, [u1_itemOn]
        shl     eax, 4
        cmp     dword [r13+rax+u1_item.status], -1
        je      .dn
        jmp     .ret1
.k1:    cmp     r12d, KEY_UPARROW
        jne     .k2
.up:    mov     eax, [u1_itemOn]
        test    eax, eax
        jnz     .up1
        mov     eax, [rbx+u1_menu.numitems]
.up1:   dec     eax
        mov     [u1_itemOn], eax
        u1_SND  u1_sfx_pstop
        mov     eax, [u1_itemOn]
        shl     eax, 4
        cmp     dword [r13+rax+u1_item.status], -1
        je      .up
        jmp     .ret1
.k2:    cmp     r12d, KEY_LEFTARROW
        je      .lr
        cmp     r12d, KEY_RIGHTARROW
        jne     .k3
.lr:    mov     eax, [u1_itemOn]
        shl     eax, 4
        add     r13, rax
        cmp     dword [r13+u1_item.routine], 0
        je      .ret1
        cmp     dword [r13+u1_item.status], 2
        jne     .ret1
        u1_SND  u1_sfx_stnmov
        xor     edi, edi
        cmp     r12d, KEY_RIGHTARROW
        sete    dil
        mov     eax, [r13+u1_item.routine]
        call    rax
        jmp     .ret1
.k3:    cmp     r12d, KEY_ENTER
        jne     .k4
        mov     eax, [u1_itemOn]
        shl     eax, 4
        add     r13, rax
        cmp     dword [r13+u1_item.routine], 0
        je      .ret1
        cmp     dword [r13+u1_item.status], 0
        je      .ret1
        mov     eax, [u1_itemOn]
        mov     [rbx+u1_menu.lastOn], eax
        cmp     dword [r13+u1_item.status], 2
        jne     .en1
        mov     edi, 1
        mov     eax, [r13+u1_item.routine]
        call    rax
        u1_SND  u1_sfx_stnmov
        jmp     .ret1
.en1:   mov     edi, [u1_itemOn]
        mov     eax, [r13+u1_item.routine]
        call    rax
        u1_SND  u1_sfx_pistol
        jmp     .ret1
.k4:    cmp     r12d, KEY_ESCAPE
        jne     .k5
        mov     eax, [u1_itemOn]
        mov     [rbx+u1_menu.lastOn], eax
        call    M_ClearMenus
        u1_SND  u1_sfx_swtchx
        jmp     .ret1
.k5:    cmp     r12d, KEY_BACKSPACE
        jne     .k6
        mov     eax, [u1_itemOn]
        mov     [rbx+u1_menu.lastOn], eax
        mov     eax, [rbx+u1_menu.prev]
        test    eax, eax
        jz      .ret1
        mov     rdi, rax
        call    u1_SetupNextMenu
        u1_SND  u1_sfx_swtchn
        jmp     .ret1
.k6:    ; letter: after the current item, then from the first to it
        mov     ecx, [u1_itemOn]
        inc     ecx
.a1:    cmp     ecx, [rbx+u1_menu.numitems]
        jge     .a2s
        mov     eax, ecx
        shl     eax, 4
        cmp     [r13+rax+u1_item.key], r12d
        je      .af
        inc     ecx
        jmp     .a1
.a2s:   xor     ecx, ecx
.a2:    cmp     ecx, [u1_itemOn]
        jg      .ret0
        mov     eax, ecx
        shl     eax, 4
        cmp     [r13+rax+u1_item.key], r12d
        je      .af
        inc     ecx
        jmp     .a2
.af:    mov     [u1_itemOn], ecx
        u1_SND  u1_sfx_pstop
.ret1:  mov     eax, 1
        jmp     .out
.ret0:  xor     eax, eax
.out:   pop     r13
        pop     r12
        pop     rbx
        ret
