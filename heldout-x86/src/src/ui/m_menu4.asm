; ===========================================================================
; m_menu4.asm - M_Responder (spec 10 §4.2 - §4.5). Included by m_menu3.asm
; ===========================================================================

section .text

; M_Responder(event_t*) -> 1 if the event was used up
FUNC M_Responder
    PROLOGUE
    mov esi, [ebp+8]
    cmp dword [esi+event_t.type], ev_keydown
    jne .false                          ; no mouse/joystick devices here
    mov ebx, [esi+event_t.data1]        ; ch

    ; ---- typing a save description (10 §4.3)
    cmp dword [saveStringEnter], 0
    je .nosave
    mov edi, [mm_saveSlot]
    imul edi, edi, SAVESTRINGSIZE
    add edi, savegamestrings
    cmp ebx, KEY_BACKSPACE
    jne .s_nbs
    mov eax, [mm_saveCharIndex]
    test eax, eax
    jz .true
    dec eax
    mov [mm_saveCharIndex], eax
    mov byte [edi+eax], 0
    jmp .true
.s_nbs:
    cmp ebx, KEY_ESCAPE
    jne .s_nesc
    mov dword [saveStringEnter], 0
    ccall strcpy, edi, mm_saveOldString
    jmp .true
.s_nesc:
    cmp ebx, KEY_ENTER
    jne .s_nent
    mov dword [saveStringEnter], 0
    cmp byte [edi], 0
    je .true
    ccall M_DoSave, dword [mm_saveSlot]
    jmp .true
.s_nent:
    ccall toupper, ebx
    mov ebx, eax
    cmp ebx, ' '
    je .s_ok
    cmp ebx, '!'
    jl .true
    cmp ebx, '_'
    jg .true
.s_ok:
    cmp dword [mm_saveCharIndex], SAVESTRINGSIZE-1
    jge .true
    ccall M_StringWidth, edi
    cmp eax, (SAVESTRINGSIZE-2)*8
    jge .true
    mov eax, [mm_saveCharIndex]
    mov [edi+eax], bl
    inc eax
    mov [mm_saveCharIndex], eax
    mov byte [edi+eax], 0
    jmp .true

    ; ---- notes and questions (10 §4.5)
.nosave:
    cmp dword [messageToPrint], 0
    je .nomsg
    cmp dword [mm_messageNeedsInput], 0
    je .m_go
    cmp ebx, ' '
    je .m_go
    cmp ebx, 'n'
    je .m_go
    cmp ebx, 'y'
    je .m_go
    cmp ebx, KEY_ESCAPE
    jne .false
.m_go:
    mov eax, [mm_messageLastMenuActive]
    mov [menuactive], eax
    mov dword [messageToPrint], 0
    mov eax, [mm_messageRoutine]
    test eax, eax
    jz .m_nr
    push ebx
    call eax
    add esp, 4
.m_nr:
    mov dword [menuactive], 0
    SOUND sfx_swtchx
    jmp .true

.nomsg:
    cmp dword [devparm], 0
    je .nodev
    cmp ebx, KEY_F1
    jne .nodev
    call G_ScreenShot
    jmp .true
.nodev:
    cmp dword [menuactive], 0
    jne .inmenu

    ; ---- function keys (10 §4.4)
    cmp ebx, KEY_MINUS
    jne .f_neq
    xor eax, eax
    jmp .f_size
.f_neq:
    cmp ebx, KEY_EQUALS
    jne .f_1
    mov eax, 1
.f_size:
    cmp dword [automapactive], 0
    jne .false
    cmp dword [chat_on], 0
    jne .false
    ccall M_SizeDisplay, eax
    SOUND sfx_stnmov
    jmp .true
.f_1:
    cmp ebx, KEY_F1
    jne .f_2
    call M_StartControlPanel
    mov eax, mm_ReadDef1
    cmp dword [gameversion], exe_ultimate
    jl .f_1s
    mov eax, mm_ReadDef2
.f_1s:
    mov [currentMenu], eax
    mov dword [itemOn], 0
    SOUND sfx_swtchn
    jmp .true
.f_2:
    cmp ebx, KEY_F2
    jne .f_3
    call M_StartControlPanel
    SOUND sfx_swtchn
    ccall M_SaveGame, 0
    jmp .true
.f_3:
    cmp ebx, KEY_F3
    jne .f_4
    call M_StartControlPanel
    SOUND sfx_swtchn
    ccall M_LoadGame, 0
    jmp .true
.f_4:
    cmp ebx, KEY_F4
    jne .f_5
    call M_StartControlPanel
    mov dword [currentMenu], mm_SoundDef
    mov dword [itemOn], 0
    SOUND sfx_swtchn
    jmp .true
.f_5:
    cmp ebx, KEY_F5
    jne .f_6
    ccall M_ChangeDetail, 0
    SOUND sfx_swtchn
    jmp .true
.f_6:
    cmp ebx, KEY_F6
    jne .f_7
    SOUND sfx_swtchn
    call M_QuickSave
    jmp .true
.f_7:
    cmp ebx, KEY_F7
    jne .f_8
    SOUND sfx_swtchn
    ccall M_EndGame, 0
    jmp .true
.f_8:
    cmp ebx, KEY_F8
    jne .f_9
    ccall M_ChangeMessages, 0
    SOUND sfx_swtchn
    jmp .true
.f_9:
    cmp ebx, KEY_F9
    jne .f_10
    SOUND sfx_swtchn
    call M_QuickLoad
    jmp .true
.f_10:
    cmp ebx, KEY_F10
    jne .f_11
    SOUND sfx_swtchn
    ccall M_QuitDOOM, 0
    jmp .true
.f_11:
    cmp ebx, KEY_F11
    jne .f_esc
    mov eax, [usegamma]
    inc eax
    cmp eax, 4
    jle .g
    xor eax, eax
.g: mov [usegamma], eax
    mov eax, [mm_gammamsg + eax*4]
    PLRMSG eax
    ccall W_CacheLumpName, mm_s_playpal, PU_CACHE
    ccall I_SetPalette, eax
    jmp .true
.f_esc:
    cmp ebx, KEY_ESCAPE
    jne .false
    call M_StartControlPanel
    SOUND sfx_swtchn
    jmp .true

    ; ---- keys in a menu (10 §4.2)
.inmenu:
    mov esi, [currentMenu]
    mov edi, [itemOn]
    shl edi, 4
    add edi, [esi+menu_t.items]         ; current item
    cmp ebx, KEY_DOWNARROW
    jne .k_up
.down:
    mov eax, [itemOn]
    inc eax
    cmp eax, [esi+menu_t.numitems]
    jl .d1
    xor eax, eax
.d1: mov [itemOn], eax
    SOUND sfx_pstop
    mov eax, [itemOn]
    shl eax, 4
    add eax, [esi+menu_t.items]
    cmp dword [eax+menuitem_t.status], -1
    je .down
    jmp .true
.k_up:
    cmp ebx, KEY_UPARROW
    jne .k_left
.up:
    mov eax, [itemOn]
    test eax, eax
    jnz .u1
    mov eax, [esi+menu_t.numitems]
.u1: dec eax
    mov [itemOn], eax
    SOUND sfx_pstop
    mov eax, [itemOn]
    shl eax, 4
    add eax, [esi+menu_t.items]
    cmp dword [eax+menuitem_t.status], -1
    je .up
    jmp .true
.k_left:
    xor eax, eax
    cmp ebx, KEY_LEFTARROW
    je .lr
    inc eax
    cmp ebx, KEY_RIGHTARROW
    jne .k_enter
.lr:
    cmp dword [edi+menuitem_t.routine], 0
    je .true
    cmp dword [edi+menuitem_t.status], 2
    jne .true
    push eax
    SOUND sfx_stnmov
    call [edi+menuitem_t.routine]
    add esp, 4
    jmp .true
.k_enter:
    cmp ebx, KEY_ENTER
    jne .k_esc
    cmp dword [edi+menuitem_t.routine], 0
    je .true
    mov eax, [edi+menuitem_t.status]
    test eax, eax
    jz .true
    mov edx, [itemOn]
    mov [esi+menu_t.lastOn], edx
    cmp eax, 2
    jne .e_item
    ccall [edi+menuitem_t.routine], 1
    SOUND sfx_stnmov
    jmp .true
.e_item:
    ccall [edi+menuitem_t.routine], dword [itemOn]
    SOUND sfx_pistol
    jmp .true
.k_esc:
    cmp ebx, KEY_ESCAPE
    jne .k_bs
    mov eax, [itemOn]
    mov [esi+menu_t.lastOn], eax
    call M_ClearMenus
    SOUND sfx_swtchx
    jmp .true
.k_bs:
    cmp ebx, KEY_BACKSPACE
    jne .k_alpha
    mov eax, [itemOn]
    mov [esi+menu_t.lastOn], eax
    mov eax, [esi+menu_t.prev]
    test eax, eax
    jz .true
    mov [currentMenu], eax
    mov eax, [eax+menu_t.lastOn]
    mov [itemOn], eax
    SOUND sfx_swtchn
    jmp .true
.k_alpha:
    ; next item with this letter: after the current one, then from the start
    mov ecx, [itemOn]
    inc ecx
.a1: cmp ecx, [esi+menu_t.numitems]
    jge .a2s
    mov eax, ecx
    shl eax, 4
    add eax, [esi+menu_t.items]
    cmp [eax+menuitem_t.alphakey], ebx
    je .afound
    inc ecx
    jmp .a1
.a2s:
    xor ecx, ecx
.a2: cmp ecx, [itemOn]
    jg .false
    mov eax, ecx
    shl eax, 4
    add eax, [esi+menu_t.items]
    cmp [eax+menuitem_t.alphakey], ebx
    je .afound
    inc ecx
    jmp .a2
.afound:
    mov [itemOn], ecx
    SOUND sfx_pstop
    jmp .true

.false:
    xor eax, eax
    EPILOGUE
.true:
    mov eax, 1
    EPILOGUE
