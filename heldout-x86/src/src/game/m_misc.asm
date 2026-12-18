; ===========================================================================
; m_misc.asm - settings (spec 01 §8). Kept as free text "name value" lines
; in the 64 KB settings block after the 6 save slots on the disk.
; ===========================================================================
section .text

%define CFG_SECTORS 128
%define T_INT 0
%define T_KEY 1
%define T_STR 2

; mm_key2scan(eax = doom key) -> eax = scan code (0 = none)
mm_key2scan:
    cmp eax, KEY_PAUSE
    jne .a
    mov eax, 69
    ret
.a: cmp eax, KEY_RSHIFT
    jne .b
    mov eax, 54
    ret
.b: mov ecx, 1
.l: cmp [scan_xlat + ecx], al
    je .f
    inc ecx
    cmp ecx, 128
    jb .l
    xor eax, eax
    ret
.f: mov eax, ecx
    ret

; mm_parsenum(esi = text) -> eax  (decimal, 0x hex, leading 0 octal, '-')
mm_parsenum:
    push ebx
    xor eax, eax
    xor ebx, ebx                    ; sign
    cmp byte [esi], '-'
    jne .ns
    inc ebx
    inc esi
.ns:
    mov ecx, 10
    cmp byte [esi], '0'
    jne .dig
    mov ecx, 8
    inc esi
    mov dl, [esi]
    or dl, 0x20
    cmp dl, 'x'
    jne .dig
    mov ecx, 16
    inc esi
.dig:
    movzx edx, byte [esi]
    cmp dl, '0'
    jb .end
    cmp dl, '9'
    ja .hex
    sub edx, '0'
    jmp .add
.hex:
    or dl, 0x20
    cmp dl, 'a'
    jb .end
    cmp dl, 'f'
    ja .end
    sub edx, 'a'-10
.add:
    cmp edx, ecx
    jae .end
    imul eax, ecx
    add eax, edx
    inc esi
    jmp .dig
.end:
    test ebx, ebx
    jz .r
    neg eax
.r: pop ebx
    ret

; M_LoadDefaults() - defaults, then the settings block
FUNC M_LoadDefaults
    PROLOGUE 8
    mov esi, mm_defaults
.def:
    mov eax, [esi]
    test eax, eax
    jz .read
    cmp dword [esi+12], T_STR
    je .dn
    mov eax, [esi+4]
    mov ecx, [esi+8]
    mov [eax], ecx
.dn: add esi, 16
    jmp .def
.read:
    call I_SaveAreaLBA
    add eax, 6*0x2C000/512
    ccall I_DiskIO, 0, eax, CFG_SECTORS, mm_buf
    test eax, eax
    jnz .done
    mov byte [mm_buf + CFG_SECTORS*512 - 1], 0
    mov esi, mm_buf
.line:
    ; skip white space
    movzx eax, byte [esi]
    test eax, eax
    jz .done
    cmp eax, ' '
    ja .name
    inc esi
    jmp .line
.name:
    mov edi, mm_name
    xor ecx, ecx
.nl: movzx eax, byte [esi]
    cmp eax, ' '
    jbe .ne
    cmp ecx, 31
    jae .ns
    mov [edi+ecx], al
    inc ecx
.ns: inc esi
    jmp .nl
.ne: mov byte [edi+ecx], 0
    ; skip blanks (not end of line)
.sb: mov al, [esi]
    cmp al, ' '
    je .sb1
    cmp al, 9
    jne .val
.sb1: inc esi
    jmp .sb
.val:
    mov [ebp-4], esi                ; value start
.vl: mov al, [esi]
    test al, al
    jz .ve
    cmp al, 10
    je .ve
    cmp al, 13
    je .ve
    inc esi
    jmp .vl
.ve:
    ; strip unprintable characters at the end
    mov edi, esi
.st: cmp edi, [ebp-4]
    je .stend
    mov al, [edi-1]
    cmp al, 32
    jb .stdel
    cmp al, 126
    jbe .stend
.stdel: dec edi
    jmp .st
.stend:
    cmp edi, [ebp-4]
    je .line                        ; no value
    mov [ebp-8], esi                ; continue point
    mov al, [edi]
    mov byte [edi], 0
    mov [mm_saved], al
    mov [mm_savedp], edi
    ; find the setting
    mov ebx, mm_defaults
.find:
    cmp dword [ebx], 0
    je .restore
    ccall strcmp, dword [ebx], mm_name
    test eax, eax
    jz .found
    add ebx, 16
    jmp .find
.found:
    mov esi, [ebp-4]
    cmp dword [ebx+12], T_STR
    jne .num
    cmp byte [esi], '"'
    jne .restore
    inc esi
    mov edi, [mm_savedp]
    cmp byte [edi-1], '"'
    jne .sq
    mov byte [edi-1], 0
.sq:
    mov eax, [ebx+8]                ; macro index
    imul edi, eax, 80
    add edi, mm_macros
    ccall strncpy, edi, esi, 79
    mov eax, [ebx+8]
    mov [chat_macros + eax*4], edi
    jmp .restore
.num:
    call mm_parsenum
    cmp dword [ebx+12], T_KEY
    jne .store
    cmp eax, 127
    ja .nokey
    cmp eax, 69
    jne .xl
    mov eax, KEY_PAUSE
    jmp .store
.xl: movzx eax, byte [scan_xlat + eax]
    jmp .store
.nokey: xor eax, eax
.store:
    mov ecx, [ebx+4]
    mov [ecx], eax
.restore:
    mov edi, [mm_savedp]
    mov al, [mm_saved]
    mov [edi], al
    mov esi, [ebp-8]
    jmp .line
.done:
    EPILOGUE

; M_SaveDefaults() - writes the settings block (01 §8.1)
FUNC M_SaveDefaults
    PROLOGUE
    mov edi, mm_buf
    xor eax, eax
    mov ecx, CFG_SECTORS*512/4
    rep stosd
    mov edi, mm_buf
    mov ebx, mm_defaults
.l: cmp dword [ebx], 0
    je .w
    cmp dword [ebx+12], T_STR
    jne .n
    mov eax, [ebx+8]
    mov eax, [chat_macros + eax*4]
    test eax, eax
    jz .next
    ccall M_Sprintf, edi, mm_fmt_s, dword [ebx], eax
    jmp .adv
.n: mov ecx, [ebx+4]
    mov eax, [ecx]
    cmp dword [ebx+12], T_KEY
    jne .i
    call mm_key2scan
.i: ccall M_Sprintf, edi, mm_fmt_d, dword [ebx], eax
.adv:
    ccall strlen, edi
    add edi, eax
.next:
    add ebx, 16
    jmp .l
.w:
    call I_SaveAreaLBA
    add eax, 6*0x2C000/512
    ccall I_DiskIO, 1, eax, CFG_SECTORS, mm_buf
    EPILOGUE

section .data
align 4
GLOBAL_DATA snd_SfxVolume
    dd 8
GLOBAL_DATA snd_MusicVolume
    dd 8
GLOBAL_DATA numChannels
    dd 8
%macro DEFV 4
    dd %%n, %2, %3, %4
[section .data]
%%n: db %1, 0
__SECT__
%endmacro
; entries: name, variable, default, type
mm_defaults:
    DEFV "mouse_sensitivity", mouseSensitivity, 5, T_INT
    DEFV "sfx_volume", snd_SfxVolume, 8, T_INT
    DEFV "music_volume", snd_MusicVolume, 8, T_INT
    DEFV "show_messages", showMessages, 1, T_INT
    DEFV "key_right", key_right, KEY_RIGHTARROW, T_KEY
    DEFV "key_left", key_left, KEY_LEFTARROW, T_KEY
    DEFV "key_up", key_up, KEY_UPARROW, T_KEY
    DEFV "key_down", key_down, KEY_DOWNARROW, T_KEY
    DEFV "key_strafeleft", key_strafeleft, ',', T_KEY
    DEFV "key_straferight", key_straferight, '.', T_KEY
    DEFV "key_fire", key_fire, KEY_RCTRL, T_KEY
    DEFV "key_use", key_use, ' ', T_KEY
    DEFV "key_strafe", key_strafe, KEY_RALT, T_KEY
    DEFV "key_speed", key_speed, KEY_RSHIFT, T_KEY
    DEFV "use_mouse", usemouse, 1, T_INT
    DEFV "mouseb_fire", mousebfire, 0, T_INT
    DEFV "mouseb_strafe", mousebstrafe, 1, T_INT
    DEFV "mouseb_forward", mousebforward, 2, T_INT
    DEFV "use_joystick", usejoystick, 0, T_INT
    DEFV "joyb_fire", joybfire, 0, T_INT
    DEFV "joyb_strafe", joybstrafe, 1, T_INT
    DEFV "joyb_use", joybuse, 3, T_INT
    DEFV "joyb_speed", joybspeed, 2, T_INT
    DEFV "screenblocks", screenblocks, 9, T_INT
    DEFV "detaillevel", detailLevel, 0, T_INT
    DEFV "snd_channels", numChannels, 8, T_INT
    DEFV "usegamma", usegamma, 0, T_INT
    DEFV "dclick_use", dclick_use, 1, T_INT
    DEFV "key_pause", key_pause, KEY_PAUSE, T_KEY
    DEFV "key_spy", key_spy, KEY_F12, T_KEY
    DEFV "key_weapon1", key_weapon+0, '1', T_KEY
    DEFV "key_weapon2", key_weapon+4, '2', T_KEY
    DEFV "key_weapon3", key_weapon+8, '3', T_KEY
    DEFV "key_weapon4", key_weapon+12, '4', T_KEY
    DEFV "key_weapon5", key_weapon+16, '5', T_KEY
    DEFV "key_weapon6", key_weapon+20, '6', T_KEY
    DEFV "key_weapon7", key_weapon+24, '7', T_KEY
    DEFV "key_weapon8", key_weapon+28, '8', T_KEY
%assign i 0
%rep 10
    DEFV {"chatmacro", '0'+i}, 0, i, T_STR
%assign i i+1
%endrep
    dd 0
mm_fmt_d: db "%-29s %d", 10, 0
mm_fmt_s: db "%-29s ", 34, "%s", 34, 10, 0

section .bss
alignb 4
mm_saved:  resd 1
mm_savedp: resd 1
mm_name:   resb 32
mm_macros: resb 10*80
mm_buf:    resb CFG_SECTORS*512
section .text
