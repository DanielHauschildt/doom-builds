; ===========================================================================
; lib.asm - small C-library style helpers, fixed-point math, random numbers,
;           angle from point to point, approximate distance.
; ===========================================================================
section .text
bits 32

; memset(dest, byte, count)
FUNC memset
    push edi
    mov edi, [esp+8]
    mov eax, [esp+12]
    mov ecx, [esp+16]
    rep stosb
    mov eax, [esp+8]
    pop edi
    ret

; memcpy(dest, src, count)
FUNC memcpy
    push esi
    push edi
    mov edi, [esp+12]
    mov esi, [esp+16]
    mov ecx, [esp+20]
    mov edx, ecx
    shr ecx, 2
    rep movsd
    mov ecx, edx
    and ecx, 3
    rep movsb
    mov eax, [esp+12]
    pop edi
    pop esi
    ret

; memmove(dest, src, count)
FUNC memmove
    push esi
    push edi
    mov edi, [esp+12]
    mov esi, [esp+16]
    mov ecx, [esp+20]
    cmp edi, esi
    jbe .fwd
    lea esi, [esi+ecx-1]
    lea edi, [edi+ecx-1]
    std
    rep movsb
    cld
    jmp .d
.fwd:
    rep movsb
.d: mov eax, [esp+12]
    pop edi
    pop esi
    ret

; strlen(s)
FUNC strlen
    mov edx, [esp+4]
    xor eax, eax
.l: cmp byte [edx+eax], 0
    je .d
    inc eax
    jmp .l
.d: ret

; strcpy(dest, src)
FUNC strcpy
    mov edx, [esp+4]
    mov ecx, [esp+8]
.l: mov al, [ecx]
    mov [edx], al
    inc ecx
    inc edx
    test al, al
    jnz .l
    mov eax, [esp+4]
    ret

; strncpy(dest, src, n) - pads with zeros like C
FUNC strncpy
    push edi
    mov edi, [esp+8]
    mov edx, [esp+12]
    mov ecx, [esp+16]
.l: test ecx, ecx
    jz .d
    mov al, [edx]
    mov [edi], al
    inc edi
    dec ecx
    test al, al
    jz .pad
    inc edx
    jmp .l
.pad:
    xor al, al
    rep stosb
.d: mov eax, [esp+8]
    pop edi
    ret

; strcat(dest, src)
FUNC strcat
    push dword [esp+4]
    call strlen
    add esp, 4
    add eax, [esp+4]
    push dword [esp+8]
    push eax
    call strcpy
    add esp, 8
    mov eax, [esp+4]
    ret

; toupper(c)
FUNC toupper
    mov eax, [esp+4]
    cmp eax, 'a'
    jb .d
    cmp eax, 'z'
    ja .d
    sub eax, 32
.d: ret

; tolower(c)
FUNC tolower
    mov eax, [esp+4]
    cmp eax, 'A'
    jb .d
    cmp eax, 'Z'
    ja .d
    add eax, 32
.d: ret

; strcmp(a, b)
FUNC strcmp
    push esi
    push edi
    mov esi, [esp+12]
    mov edi, [esp+16]
.l: movzx eax, byte [esi]
    movzx ecx, byte [edi]
    sub eax, ecx
    jnz .d
    test ecx, ecx
    jz .d
    inc esi
    inc edi
    jmp .l
.d: pop edi
    pop esi
    ret

; strncasecmp(a, b, n) - 0 if equal ignoring case within n chars
FUNC strncasecmp
    push esi
    push edi
    push ebx
    mov esi, [esp+16]
    mov edi, [esp+20]
    mov ebx, [esp+24]
.l: xor eax, eax
    test ebx, ebx
    jz .d
    movzx eax, byte [esi]
    movzx ecx, byte [edi]
    cmp al, 'a'
    jb .1
    cmp al, 'z'
    ja .1
    sub al, 32
.1: cmp cl, 'a'
    jb .2
    cmp cl, 'z'
    ja .2
    sub cl, 32
.2: sub eax, ecx
    jnz .d
    test ecx, ecx
    jz .d
    inc esi
    inc edi
    dec ebx
    jmp .l
.d: pop ebx
    pop edi
    pop esi
    ret

; strcasecmp(a, b)
FUNC strcasecmp
    push dword 0x7fffffff
    push dword [esp+12]
    push dword [esp+12]
    call strncasecmp
    add esp, 12
    ret

; atoi(s) - optional sign and decimal digits
FUNC atoi
    mov edx, [esp+4]
    xor eax, eax
    xor ecx, ecx
.ws: cmp byte [edx], ' '
    jne .s
    inc edx
    jmp .ws
.s: cmp byte [edx], '-'
    jne .p
    mov ecx, 1
    inc edx
    jmp .l2
.p: cmp byte [edx], '+'
    jne .l2
    inc edx
.l2:
    push ecx
    movzx ecx, byte [edx]
    sub ecx, '0'
    cmp ecx, 9
    ja .e
    imul eax, 10
    add eax, ecx
    inc edx
    pop ecx
    jmp .l2
.e: pop ecx
    test ecx, ecx
    jz .r
    neg eax
.r: ret

; M_Sprintf(buf, fmt, ...) / M_VSprintf(buf, fmt, argptr)
; Formats: %s %d %i %u %x %X %c %%, with optional '-', '0' and width.
FUNC M_Sprintf
    lea eax, [esp+12]
    push eax
    push dword [esp+12]
    push dword [esp+12]
    call M_VSprintf
    add esp, 12
    ret

FUNC M_VSprintf
    PROLOGUE 48
    ; [ebp-4] flags zero, [ebp-8] width, [ebp-12] left, [ebp-48..-16] digits
    mov edi, [ebp+8]
    mov esi, [ebp+12]
    mov ebx, [ebp+16]
.next:
    lodsb
    test al, al
    jz .end
    cmp al, '%'
    je .fmt
    stosb
    jmp .next
.fmt:
    mov dword [ebp-4], 0
    mov dword [ebp-8], 0
    mov dword [ebp-12], 0
.flags:
    lodsb
    cmp al, '-'
    jne .f0
    mov dword [ebp-12], 1
    jmp .flags
.f0:
    cmp al, '0'
    jne .w
    mov dword [ebp-4], 1
    jmp .flags
.w: cmp al, '0'
    jb .conv
    cmp al, '9'
    ja .conv
    movzx eax, al
    sub eax, '0'
    mov ecx, [ebp-8]
    imul ecx, 10
    add ecx, eax
    mov [ebp-8], ecx
    lodsb
    jmp .w
.conv:
    cmp al, 'l'
    jne .c1
    lodsb
.c1:
    cmp al, '%'
    jne .c2
    stosb
    jmp .next
.c2:
    cmp al, 'c'
    jne .c3
    mov eax, [ebx]
    add ebx, 4
    stosb
    jmp .next
.c3:
    cmp al, 's'
    jne .c4
    mov edx, [ebx]
    add ebx, 4
    test edx, edx
    jnz .sl
    mov edx, str_null
.sl:
    ; width padding (right align unless '-')
    push edx
    push edx
    call strlen
    add esp, 4
    pop edx
    mov ecx, [ebp-8]
    sub ecx, eax
    cmp dword [ebp-12], 0
    jne .scopy
    test ecx, ecx
    jle .scopy
    mov al, ' '
    rep stosb
    xor ecx, ecx
.scopy:
    mov al, [edx]
    test al, al
    jz .spad
    stosb
    inc edx
    jmp .scopy
.spad:
    test ecx, ecx
    jle .next
    mov al, ' '
    rep stosb
    jmp .next
.c4:
    ; numbers
    mov edx, [ebx]
    add ebx, 4
    xor ecx, ecx                ; sign flag
    push esi
    lea esi, [ebp-16]           ; digits written backwards
    cmp al, 'x'
    je .hex
    cmp al, 'X'
    je .hexu
    cmp al, 'u'
    je .dec
    test edx, edx
    jns .dec
    neg edx
    mov ecx, 1
.dec:
    mov eax, edx
.dl: xor edx, edx
    push ecx
    mov ecx, 10
    div ecx
    pop ecx
    add dl, '0'
    dec esi
    mov [esi], dl
    test eax, eax
    jnz .dl
    jmp .emit
.hexu:
    mov eax, edx
.hul: mov edx, eax
    and edx, 15
    mov dl, [hexdigits_u + edx]
    dec esi
    mov [esi], dl
    shr eax, 4
    jnz .hul
    jmp .emit
.hex:
    mov eax, edx
.hl: mov edx, eax
    and edx, 15
    mov dl, [hexdigits + edx]
    dec esi
    mov [esi], dl
    shr eax, 4
    jnz .hl
.emit:
    ; length = (ebp-16) - esi, plus sign
    lea edx, [ebp-16]
    sub edx, esi
    add edx, ecx
    mov eax, [ebp-8]
    sub eax, edx                ; padding
    cmp dword [ebp-12], 0
    jne .nosp
    cmp dword [ebp-4], 0
    jne .zp
    ; space pad then sign
.sp: test eax, eax
    jle .nosp
    mov byte [edi], ' '
    inc edi
    dec eax
    jmp .sp
.zp: test ecx, ecx
    jz .zp2
    mov byte [edi], '-'
    inc edi
    xor ecx, ecx
.zp2:
    test eax, eax
    jle .nosp
    mov byte [edi], '0'
    inc edi
    dec eax
    jmp .zp2
.nosp:
    test ecx, ecx
    jz .dg
    mov byte [edi], '-'
    inc edi
.dg: lea edx, [ebp-16]
.dgl:
    cmp esi, edx
    jae .dge
    mov cl, [esi]
    mov [edi], cl
    inc edi
    inc esi
    jmp .dgl
.dge:
    ; left-justified padding
    cmp dword [ebp-12], 0
    je .nn
.lp: test eax, eax
    jle .nn
    mov byte [edi], ' '
    inc edi
    dec eax
    jmp .lp
.nn: pop esi
    jmp .next
.end:
    mov byte [edi], 0
    mov eax, edi
    sub eax, [ebp+8]
    EPILOGUE

; ---------------------------------------------------------------- fixed point
; FixedMul(a, b) = (a*b) >> 16, rounded down
FUNC FixedMul
    mov eax, [esp+4]
    imul dword [esp+8]
    shrd eax, edx, 16
    ret

; FixedDiv(a, b) - chapter 02 §3
FUNC FixedDiv
    push ebx
    push esi
    mov eax, [esp+12]           ; a
    mov ecx, [esp+16]           ; b
    ; abs(a) >> 14 (arithmetic) >= abs(b) (signed compare)
    mov edx, eax
    test edx, edx
    jns .a1
    neg edx
.a1: sar edx, 14
    mov ebx, ecx
    test ebx, ebx
    jns .b1
    neg ebx
.b1: cmp edx, ebx
    jl .ok
    xor eax, ecx
    mov eax, 0x7fffffff
    jns .r
    mov eax, 0x80000000
    jmp .r
.ok:
    ; exact a*65536/b truncated toward zero, low 32 bits
    test ecx, ecx
    jnz .nz
    push msg_fixeddiv0
    call I_Error
.nz:
    mov esi, eax
    xor esi, ecx                ; sign of result in esi
    test eax, eax
    jns .p1
    neg eax                     ; MININT stays 0x80000000 = 2^31 unsigned: fine
.p1: test ecx, ecx
    jns .p2
    neg ecx
.p2: ; n = eax << 16 (48 bit): hi = eax >> 16, lo = eax << 16
    mov ebx, eax
    shl ebx, 16                 ; lo
    shr eax, 16                 ; hi
    xor edx, edx
    div ecx                     ; hi / d, remainder edx
    mov eax, ebx
    div ecx                     ; (r:lo) / d -> low 32 bits of quotient
    test esi, esi
    jns .r
    neg eax
.r: pop esi
    pop ebx
    ret

; FixedDiv2 alias (some code calls it directly)
FUNC FixedDiv2
    jmp FixedDiv

; ---------------------------------------------------------------- random
; P_Random() - game sequence
FUNC P_Random
    mov eax, [prndindex]
    inc eax
    and eax, 255
    mov [prndindex], eax
    movzx eax, byte [rndtable + eax]
    ret

; M_Random() - display sequence
FUNC M_Random
    mov eax, [rndindex]
    inc eax
    and eax, 255
    mov [rndindex], eax
    movzx eax, byte [rndtable + eax]
    ret

FUNC M_ClearRandom
    mov dword [prndindex], 0
    mov dword [rndindex], 0
    ret

; ---------------------------------------------------------------- angles
; SlopeDiv(num, den) unsigned
FUNC SlopeDiv
    mov ecx, [esp+8]
    cmp ecx, 512
    jb .big
    shr ecx, 8
    mov eax, [esp+4]
    shl eax, 3
    xor edx, edx
    div ecx
    cmp eax, SLOPERANGE
    jbe .r
.big:
    mov eax, SLOPERANGE
.r: ret

; R_PointToAngle2(x1, y1, x2, y2) - chapter 02 §5
FUNC R_PointToAngle2
    mov eax, [esp+12]
    sub eax, [esp+4]            ; dx
    mov edx, [esp+16]
    sub edx, [esp+8]            ; dy
; entry with eax = x, edx = y (relative)
PointToAngle_xy:
    push ebx
    push esi
    mov ecx, eax
    or ecx, edx
    jnz .nz
    xor eax, eax
    jmp .ret
.nz:
    test eax, eax
    js .xneg
    ; x >= 0
    test edx, edx
    js .q4
    ; x>=0,y>=0
    cmp eax, edx
    jle .o1b
    ; octant 0: x larger: tantoangle[SlopeDiv(y,x)]
    push eax
    push edx
    call SlopeDiv
    add esp, 8
    mov eax, [tantoangle + eax*4]
    jmp .ret
.o1b:
    push edx
    push eax
    call SlopeDiv
    add esp, 8
    mov ecx, ANG90-1
    sub ecx, [tantoangle + eax*4]
    mov eax, ecx
    jmp .ret
.q4: ; x>=0, y<0
    neg edx
    cmp eax, edx
    jle .o7b
    push eax
    push edx
    call SlopeDiv
    add esp, 8
    mov eax, [tantoangle + eax*4]
    neg eax
    jmp .ret
.o7b:
    push edx
    push eax
    call SlopeDiv
    add esp, 8
    mov ecx, ANG270
    add ecx, [tantoangle + eax*4]
    mov eax, ecx
    jmp .ret
.xneg:
    neg eax
    test edx, edx
    js .q3
    ; x<0, y>=0
    cmp eax, edx
    jle .o2b
    push eax
    push edx
    call SlopeDiv
    add esp, 8
    mov ecx, ANG180-1
    sub ecx, [tantoangle + eax*4]
    mov eax, ecx
    jmp .ret
.o2b:
    push edx
    push eax
    call SlopeDiv
    add esp, 8
    mov ecx, ANG90
    add ecx, [tantoangle + eax*4]
    mov eax, ecx
    jmp .ret
.q3: ; x<0, y<0
    neg edx
    cmp eax, edx
    jle .o5b
    push eax
    push edx
    call SlopeDiv
    add esp, 8
    mov ecx, ANG180
    add ecx, [tantoangle + eax*4]
    mov eax, ecx
    jmp .ret
.o5b:
    push edx
    push eax
    call SlopeDiv
    add esp, 8
    mov ecx, ANG270-1
    sub ecx, [tantoangle + eax*4]
    mov eax, ecx
.ret:
    pop esi
    pop ebx
    ret

; P_AproxDistance(dx, dy) - chapter 02 §6
FUNC P_AproxDistance
    mov eax, [esp+4]
    mov ecx, eax
    sar ecx, 31
    xor eax, ecx
    sub eax, ecx
    mov edx, [esp+8]
    mov ecx, edx
    sar ecx, 31
    xor edx, ecx
    sub edx, ecx
    cmp eax, edx
    jge .ok
    xchg eax, edx
.ok: ; eax larger, edx smaller
    add eax, edx
    sar edx, 1
    sub eax, edx
    ret

section .data
str_null:     db "(null)", 0
hexdigits:    db "0123456789abcdef"
hexdigits_u:  db "0123456789ABCDEF"
msg_fixeddiv0: db "FixedDiv: divide by zero", 0
align 4
GLOBAL_DATA prndindex
    dd 0
GLOBAL_DATA rndindex
    dd 0
