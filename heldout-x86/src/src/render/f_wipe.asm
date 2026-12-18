; ===========================================================================
; f_wipe.asm - screen melt (spec 09 §14.2, 10 §7)
; screens[2] = old picture, screens[3] = new picture
; ===========================================================================
section .text

; wipe_StartScreen(x, y, width, height) - keep the old picture
FUNC wipe_StartScreen
    ccall I_ReadScreen, dword [screens+8]
    xor eax, eax
    ret

; wipe_EndScreen(x, y, width, height) - keep the new one, show the old again
FUNC wipe_EndScreen
    push esi
    push edi
    ccall I_ReadScreen, dword [screens+12]
    mov esi, [screens+8]
    mov edi, [screens]
    mov ecx, SCREENWIDTH*SCREENHEIGHT/4
    rep movsd
    pop edi
    pop esi
    xor eax, eax
    ret

; wipe_ScreenWipe(wipeno, x, y, width, height, ticks) -> 1 when done
FUNC wipe_ScreenWipe
    PROLOGUE 8
    cmp dword [fw_go], 0
    jne .run
    mov dword [fw_go], 1
    ; 320 display draws (only the first 160 offsets are used)
    call M_Random
    and eax, 15
    neg eax
    mov [fw_y], eax
    mov ebx, 1
.init:
    call M_Random
    xor edx, edx
    mov ecx, 3
    div ecx
    dec edx
    add edx, [fw_y+ebx*4-4]
    jle .i1
    xor edx, edx
    jmp .i2
.i1:
    cmp edx, -16
    jne .i2
    mov edx, -15
.i2:
    mov [fw_y+ebx*4], edx
    inc ebx
    cmp ebx, SCREENWIDTH
    jl .init
.run:
    ; steps
    mov dword [ebp-4], 1            ; done
    mov edi, [ebp+28]               ; ticks
.tk:
    test edi, edi
    jle .tkd
    dec edi
    xor ebx, ebx
.band:
    mov eax, [fw_y+ebx*4]
    test eax, eax
    jns .b1
    inc eax
    mov [fw_y+ebx*4], eax
    mov dword [ebp-4], 0
    jmp .bn
.b1:
    cmp eax, SCREENHEIGHT
    jge .bn
    mov ecx, 8
    cmp eax, 16
    jge .b2
    lea ecx, [eax+1]
.b2:
    add eax, ecx
    cmp eax, SCREENHEIGHT
    jle .b3
    mov eax, SCREENHEIGHT
.b3:
    mov [fw_y+ebx*4], eax
    mov dword [ebp-4], 0
.bn:
    inc ebx
    cmp ebx, SCREENWIDTH/2
    jl .band
    jmp .tk
.tkd:
    ; compose screens[0]
    xor ebx, ebx
.cb:
    mov edx, [fw_y+ebx*4]
    test edx, edx
    jns .c1
    xor edx, edx
.c1:
    mov edi, [screens]
    lea edi, [edi+ebx*2]
    mov esi, [screens+12]
    lea esi, [esi+ebx*2]
    mov ecx, edx
.cn:
    test ecx, ecx
    jz .co
    mov ax, [esi]
    mov [edi], ax
    add esi, SCREENWIDTH
    add edi, SCREENWIDTH
    dec ecx
    jmp .cn
.co:
    mov esi, [screens+8]
    lea esi, [esi+ebx*2]
    mov ecx, SCREENHEIGHT
    sub ecx, edx
.cl:
    test ecx, ecx
    jz .cd
    mov ax, [esi]
    mov [edi], ax
    add esi, SCREENWIDTH
    add edi, SCREENWIDTH
    dec ecx
    jmp .cl
.cd:
    inc ebx
    cmp ebx, SCREENWIDTH/2
    jl .cb
    mov eax, [ebp-4]
    test eax, eax
    jz .ret
    mov dword [fw_go], 0
.ret:
    EPILOGUE

section .bss
alignb 4
fw_go: resd 1
fw_y:  resd SCREENWIDTH
section .text
