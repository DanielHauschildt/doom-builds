; ===========================================================================
; m_menu2.asm - menu drawing, init, ticker, text (spec 10 §4.1, §4.5, §4.6)
; ===========================================================================

section .text

; mm_patch(name) -> patch pointer (fatal if missing)
%macro DRAWNAMED 3          ; x, y, name
    ccall W_CacheLumpName, %3, PU_CACHE
    ccall V_DrawPatchDirect, %1, %2, 0, eax
%endmacro

; M_StringWidth(str) - 10 §0.3
FUNC M_StringWidth
    push esi
    mov esi, [esp+8]
    xor ecx, ecx
.l: movzx eax, byte [esi]
    test eax, eax
    jz .d
    inc esi
    push ecx
    push eax
    call toupper
    add esp, 4
    pop ecx
    sub eax, '!'
    jb .sp
    cmp eax, 63
    jae .sp
    mov eax, [hu_font + eax*4]
    movzx eax, word [eax+patch_t.width]
    add ecx, eax
    jmp .l
.sp:
    add ecx, 4
    jmp .l
.d: mov eax, ecx
    pop esi
    ret

; M_StringHeight(str) - font height per line
FUNC M_StringHeight
    mov edx, [esp+4]
    mov eax, [hu_font]
    movzx ecx, word [eax+patch_t.height]
    mov eax, ecx
.l: cmp byte [edx], 0
    je .d
    cmp byte [edx], 10
    jne .n
    add eax, ecx
.n: inc edx
    jmp .l
.d: ret

; M_WriteText(x, y, str) - 10 §4.1 menu text
FUNC M_WriteText
    PROLOGUE
    mov esi, [ebp+16]
    mov ebx, [ebp+8]                    ; cx
    mov edi, [ebp+12]                   ; cy
.l: movzx eax, byte [esi]
    test eax, eax
    jz .d
    inc esi
    cmp eax, 10
    jne .nc
    mov ebx, [ebp+8]
    add edi, 12
    jmp .l
.nc:
    push eax
    call toupper
    add esp, 4
    sub eax, '!'
    jb .sp
    cmp eax, 63
    jae .sp
    mov eax, [hu_font + eax*4]
    movzx edx, word [eax+patch_t.width]
    add edx, ebx
    cmp edx, SCREENWIDTH
    jg .d
    push edx
    ccall V_DrawPatchDirect, ebx, edi, 0, eax
    pop ebx
    jmp .l
.sp:
    add ebx, 4
    jmp .l
.d: EPILOGUE

; M_DrawThermo(x, y, width, dot) - slider (10 §4.1)
FUNC M_DrawThermo
    PROLOGUE
    mov ebx, [ebp+8]
    DRAWNAMED ebx, dword [ebp+12], mm_s_therml
    add ebx, 8
    mov esi, [ebp+16]
.l: test esi, esi
    jz .e
    DRAWNAMED ebx, dword [ebp+12], mm_s_thermm
    add ebx, 8
    dec esi
    jmp .l
.e: DRAWNAMED ebx, dword [ebp+12], mm_s_thermr
    mov ebx, [ebp+20]
    shl ebx, 3
    add ebx, [ebp+8]
    add ebx, 8
    DRAWNAMED ebx, dword [ebp+12], mm_s_thermo
    EPILOGUE

; M_DrawSaveLoadBorder(x, y)
FUNC M_DrawSaveLoadBorder
    PROLOGUE
    mov ebx, [ebp+8]
    mov edi, [ebp+12]
    add edi, 7
    sub ebx, 8
    DRAWNAMED ebx, edi, mm_s_lsleft
    add ebx, 8
    mov esi, 24
.l: DRAWNAMED ebx, edi, mm_s_lscntr
    add ebx, 8
    dec esi
    jnz .l
    DRAWNAMED ebx, edi, mm_s_lsrght
    EPILOGUE

; ---- menu draw routines
FUNC M_DrawMainMenu
    DRAWNAMED 94, 2, mm_s_doom
    ret

FUNC M_DrawEpisode
    DRAWNAMED 54, 38, mm_s_episod
    ret

FUNC M_DrawNewGame
    DRAWNAMED 96, 14, mm_s_newg
    DRAWNAMED 54, 38, mm_s_skill
    ret

FUNC M_DrawOptions
    DRAWNAMED 108, 15, mm_s_optttl
    mov eax, [detailLevel]
    and eax, 1
    DRAWNAMED 60+175, 37+LINEHEIGHT*2, dword [mm_detailNames + eax*4]
    mov eax, [showMessages]
    and eax, 1
    DRAWNAMED 60+120, 37+LINEHEIGHT*1, dword [mm_msgNames + eax*4]
    ccall M_DrawThermo, 60, 37+LINEHEIGHT*6, 10, dword [mouseSensitivity]
    ccall M_DrawThermo, 60, 37+LINEHEIGHT*4, 9, dword [screenSize]
    ret

FUNC M_DrawSound
    DRAWNAMED 60, 38, mm_s_svol
    ccall M_DrawThermo, 80, 64+LINEHEIGHT*1, 16, dword [snd_SfxVolume]
    ccall M_DrawThermo, 80, 64+LINEHEIGHT*3, 16, dword [snd_MusicVolume]
    ret

; mm_drawslots - the 6 slot frames and descriptions
mm_drawslots:
    push ebx
    xor ebx, ebx
.l: mov eax, ebx
    shl eax, 4
    add eax, 54
    push eax
    ccall M_DrawSaveLoadBorder, 80, eax
    pop eax
    imul edx, ebx, SAVESTRINGSIZE
    add edx, savegamestrings
    ccall M_WriteText, 80, eax, edx
    inc ebx
    cmp ebx, 6
    jb .l
    pop ebx
    ret

FUNC M_DrawLoad
    DRAWNAMED 72, 28, mm_s_loadg
    call mm_drawslots
    ret

FUNC M_DrawSave
    DRAWNAMED 72, 28, mm_s_saveg
    call mm_drawslots
    cmp dword [saveStringEnter], 0
    je .d
    mov eax, [mm_saveSlot]
    imul eax, eax, SAVESTRINGSIZE
    add eax, savegamestrings
    ccall M_StringWidth, eax
    add eax, 80
    mov edx, [mm_saveSlot]
    shl edx, 4
    add edx, 54
    ccall M_WriteText, eax, edx, mm_s_under
.d: ret

; help pages (10 §4.6)
FUNC M_DrawReadThis1
    mov dword [inhelpscreens], 1
    mov eax, mm_s_help2
    cmp dword [gamemode], commercial
    jne .d
    mov eax, mm_s_help
.d: DRAWNAMED 0, 0, eax
    ret

FUNC M_DrawReadThis2
    mov dword [inhelpscreens], 1
    mov eax, mm_s_help1
    cmp dword [gamemode], commercial
    jne .d
    mov eax, mm_s_help
.d: DRAWNAMED 0, 0, eax
    ret

; M_Drawer() - note/question or the current menu (10 §4.1, §4.5)
FUNC M_Drawer
    PROLOGUE 4
    mov dword [inhelpscreens], 0
    cmp dword [messageToPrint], 0
    je .menu
    mov esi, [messageString]
    ccall M_StringHeight, esi
    shr eax, 1
    mov edi, 100
    sub edi, eax                        ; y
.line:
    cmp byte [esi], 0
    je .done
    ; copy one line into mm_linebuf
    xor ecx, ecx
.cp: mov al, [esi]
    test al, al
    jz .eol
    inc esi
    cmp al, 10
    je .eol
    cmp ecx, 160
    jae .cp
    mov [mm_linebuf + ecx], al
    inc ecx
    jmp .cp
.eol:
    mov byte [mm_linebuf + ecx], 0
    ccall M_StringWidth, mm_linebuf
    shr eax, 1
    mov ebx, 160
    sub ebx, eax
    ccall M_WriteText, ebx, edi, mm_linebuf
    mov eax, [hu_font]
    movzx eax, word [eax+patch_t.height]
    add edi, eax
    jmp .line
.menu:
    cmp dword [menuactive], 0
    je .done
    mov esi, [currentMenu]
    mov eax, [esi+menu_t.draw]
    test eax, eax
    jz .items
    call eax
.items:
    mov ebx, [esi+menu_t.y]
    mov edi, [esi+menu_t.items]
    mov ecx, [esi+menu_t.numitems]
    mov [ebp-4], ecx
.it:
    cmp dword [ebp-4], 0
    je .skull
    mov eax, [edi+menuitem_t.name]
    test eax, eax
    jz .nx
    ccall W_CheckNumForName, eax        ; a missing graphic is left out
    cmp eax, -1
    je .nx
    ccall W_CacheLumpNum, eax, PU_CACHE
    ccall V_DrawPatchDirect, dword [esi+menu_t.x], ebx, 0, eax
.nx:
    add ebx, LINEHEIGHT
    add edi, menuitem_t_size
    dec dword [ebp-4]
    jmp .it
.skull:
    mov edi, [itemOn]
    shl edi, 4
    add edi, [esi+menu_t.y]
    sub edi, 5
    mov ebx, [esi+menu_t.x]
    add ebx, SKULLXOFF
    mov ecx, [mm_whichSkull]
    DRAWNAMED ebx, edi, dword [mm_skullName + ecx*4]
.done:
    EPILOGUE

; M_Ticker() - skull animation (10 §4.1)
FUNC M_Ticker
    dec dword [mm_skullAnimCounter]
    jg .d
    xor dword [mm_whichSkull], 1
    mov dword [mm_skullAnimCounter], 8
.d: ret

FUNC M_ClearMenus
    mov dword [menuactive], 0
    ret

; M_SetupNextMenu(menu_t*)
FUNC M_SetupNextMenu
    mov eax, [esp+4]
    mov [currentMenu], eax
    mov eax, [eax+menu_t.lastOn]
    mov [itemOn], eax
    ret

; M_StartControlPanel() - open the main menu with its stored item
FUNC M_StartControlPanel
    cmp dword [menuactive], 0
    jne .d
    mov dword [menuactive], 1
    ccall M_SetupNextMenu, mm_MainDef
.d: ret

; M_StartMessage(string, routine, input)
FUNC M_StartMessage
    mov eax, [menuactive]
    mov [mm_messageLastMenuActive], eax
    mov dword [messageToPrint], 1
    mov eax, [esp+4]
    mov [messageString], eax
    mov eax, [esp+8]
    mov [mm_messageRoutine], eax
    mov eax, [esp+12]
    mov [mm_messageNeedsInput], eax
    mov dword [menuactive], 1
    ret

; M_Init() - version dependent menus (10 §4.1, §4.6, 16 §16.6)
FUNC M_Init
    mov dword [currentMenu], mm_MainDef
    mov dword [menuactive], 0
    mov dword [itemOn], 0
    mov dword [mm_whichSkull], 0
    mov dword [mm_skullAnimCounter], 10
    mov eax, [screenblocks]
    sub eax, 3
    mov [screenSize], eax
    mov dword [messageToPrint], 0
    mov dword [messageString], 0
    mov dword [mm_messageLastMenuActive], 0
    mov dword [quickSaveSlot], -1
    ; episodes: 4 from Ultimate Doom on, else 3
    mov dword [mm_EpiDef+menu_t.numitems], 3
    cmp dword [gameversion], exe_ultimate
    jl .noult
    mov dword [mm_EpiDef+menu_t.numitems], 4
    ; help: open the last page directly, no way back
    mov dword [mm_MainRead+menuitem_t.routine], M_ReadThis2
    mov dword [mm_ReadDef2+menu_t.prev], 0
.noult:
    cmp dword [gamemode], commercial
    jne .d
    ; Doom II: no "read this", main menu 8 lower, skill after main menu
    mov eax, [mm_MainQuit+0]
    mov [mm_MainRead+0], eax
    mov eax, [mm_MainQuit+4]
    mov [mm_MainRead+4], eax
    mov eax, [mm_MainQuit+8]
    mov [mm_MainRead+8], eax
    mov eax, [mm_MainQuit+12]
    mov [mm_MainRead+12], eax
    mov dword [mm_MainDef+menu_t.numitems], 5
    mov dword [mm_MainDef+menu_t.y], 72
    mov dword [mm_NewDef+menu_t.prev], mm_MainDef
    mov dword [mm_ReadDef1+menu_t.x], 330
    mov dword [mm_ReadDef1+menu_t.y], 165
    mov dword [mm_ReadMenu1+menuitem_t.routine], M_FinishReadThis
.d: ret

section .text
