; ===========================================================================
; r_plane.asm - floors, ceilings and sky (spec 09 §6, §15)
; ===========================================================================
section .text

FUNC R_InitPlanes
    ret

; R_ClearPlanes - at the start of each picture
FUNC R_ClearPlanes
    push ebx
    xor ecx, ecx
    mov ax, [viewheight]
.l:
    cmp ecx, [viewwidth]
    jge .d
    mov [floorclip+ecx*2], ax
    mov word [ceilingclip+ecx*2], -1
    inc ecx
    jmp .l
.d:
    mov dword [lastvisplane], visplanes
    mov dword [lastopening], openings
    xor eax, eax
    mov ecx, SCREENHEIGHT
.c:
    mov [cachedheight+ecx*4-4], eax
    dec ecx
    jnz .c
    mov ebx, [viewangle]
    sub ebx, ANG90
    shr ebx, ANGLETOFINESHIFT
    ccall FixedDiv, dword [finesine+8192+ebx*4], dword [centerxfrac]
    mov [basexscale], eax
    ccall FixedDiv, dword [finesine+ebx*4], dword [centerxfrac]
    neg eax
    mov [baseyscale], eax
    pop ebx
    ret

; R_FindPlane(height, picnum, lightlevel) - 09 §6.1
FUNC R_FindPlane
    push ebx
    push esi
    push edi
    mov eax, [esp+16]               ; height
    mov ebx, [esp+20]               ; picnum
    mov ecx, [esp+24]               ; light
    cmp ebx, [skyflatnum]
    jne .ns
    xor eax, eax
    xor ecx, ecx
.ns:
    mov esi, visplanes
.l:
    cmp esi, [lastvisplane]
    jae .new
    cmp eax, [esi+visplane_t.height]
    jne .nx
    cmp ebx, [esi+visplane_t.picnum]
    jne .nx
    cmp ecx, [esi+visplane_t.lightlevel]
    je .found
.nx:
    add esi, visplane_t_size
    jmp .l
.new:
    cmp esi, visplanes + MAXVISPLANES*visplane_t_size
    jb .ok
    ccall I_Error, rp_e_noplanes
.ok:
    add dword [lastvisplane], visplane_t_size
    mov [esi+visplane_t.height], eax
    mov [esi+visplane_t.picnum], ebx
    mov [esi+visplane_t.lightlevel], ecx
    mov dword [esi+visplane_t.minx], SCREENWIDTH
    mov dword [esi+visplane_t.maxx], -1
    lea edi, [esi+visplane_t.top]
    mov eax, 0xffffffff
    mov ecx, SCREENWIDTH/4
    rep stosd
.found:
    mov eax, esi
    pop edi
    pop esi
    pop ebx
    ret

; R_CheckPlane(pl, start, stop) - 09 §6.1 new surface if rows already used
FUNC R_CheckPlane
    push ebx
    push esi
    push edi
    mov esi, [esp+16]               ; pl
    mov eax, [esp+20]               ; start
    mov edx, [esp+24]               ; stop
    mov ecx, [esi+visplane_t.minx]
    cmp eax, ecx
    jge .a
    mov ebx, ecx                    ; intrl
    mov ecx, eax                    ; unionl
    jmp .b
.a:
    mov ebx, eax                    ; intrl = start, unionl = minx
.b:
    mov edi, [esi+visplane_t.maxx]
    cmp edx, edi
    jle .c
    xchg edx, edi                   ; intrh = maxx, unionh = stop
.c:                                 ; else intrh = stop (edx), unionh = maxx (edi)
.l:
    cmp ebx, edx
    jg .free
    cmp byte [esi+visplane_t.top+ebx], 0xff
    jne .used
    inc ebx
    jmp .l
.free:
    mov [esi+visplane_t.minx], ecx
    mov [esi+visplane_t.maxx], edi
    mov eax, esi
    jmp .ret
.used:
    mov edi, [lastvisplane]
    cmp edi, visplanes + MAXVISPLANES*visplane_t_size
    jb .ok
    ccall I_Error, rp_e_noplanes
.ok:
    mov eax, [esi+visplane_t.height]
    mov [edi+visplane_t.height], eax
    mov eax, [esi+visplane_t.picnum]
    mov [edi+visplane_t.picnum], eax
    mov eax, [esi+visplane_t.lightlevel]
    mov [edi+visplane_t.lightlevel], eax
    add dword [lastvisplane], visplane_t_size
    mov eax, [esp+20]
    mov [edi+visplane_t.minx], eax
    mov eax, [esp+24]
    mov [edi+visplane_t.maxx], eax
    mov esi, edi
    lea edi, [esi+visplane_t.top]
    mov eax, 0xffffffff
    mov ecx, SCREENWIDTH/4
    rep stosd
    mov eax, esi
.ret:
    pop edi
    pop esi
    pop ebx
    ret

; R_MapPlane(y, x1, x2) - one run of a surface (09 §6.2)
FUNC R_MapPlane
    push ebx
    push esi
    push edi
    mov ebx, [esp+16]               ; y
    mov eax, [planeheight]
    cmp eax, [cachedheight+ebx*4]
    je .cached
    mov [cachedheight+ebx*4], eax
    imul dword [yslope+ebx*4]
    shrd eax, edx, 16
    mov [cacheddistance+ebx*4], eax
    mov esi, eax
    imul dword [basexscale]
    shrd eax, edx, 16
    mov [cachedxstep+ebx*4], eax
    mov [ds_xstep], eax
    mov eax, esi
    imul dword [baseyscale]
    shrd eax, edx, 16
    mov [cachedystep+ebx*4], eax
    mov [ds_ystep], eax
    jmp .c
.cached:
    mov esi, [cacheddistance+ebx*4]
    mov eax, [cachedxstep+ebx*4]
    mov [ds_xstep], eax
    mov eax, [cachedystep+ebx*4]
    mov [ds_ystep], eax
.c:
    mov edi, [esp+20]               ; x1
    mov [ds_x1], edi
    mov eax, esi
    imul dword [distscale+edi*4]
    shrd eax, edx, 16
    mov ecx, eax                    ; length
    mov edi, [xtoviewangle+edi*4]
    add edi, [viewangle]
    shr edi, ANGLETOFINESHIFT
    mov eax, [finesine+8192+edi*4]
    imul ecx
    shrd eax, edx, 16
    add eax, [viewx]
    mov [ds_xfrac], eax
    mov eax, [finesine+edi*4]
    imul ecx
    shrd eax, edx, 16
    mov edx, [viewy]
    neg edx
    sub edx, eax
    mov [ds_yfrac], edx
    mov eax, [fixedcolormap]
    test eax, eax
    jnz .cm
    mov eax, esi
    shr eax, LIGHTZSHIFT
    cmp eax, MAXLIGHTZ-1
    jbe .z
    mov eax, MAXLIGHTZ-1
.z:
    mov edx, [planezlight]
    mov eax, [edx+eax*4]
.cm:
    mov [ds_colormap], eax
    mov [ds_y], ebx
    mov eax, [esp+24]
    mov [ds_x2], eax
    call [spanfunc]
    pop edi
    pop esi
    pop ebx
    ret

; R_DrawPlanes - all surfaces in order of creation (09 §6, §15)
FUNC R_DrawPlanes
    PROLOGUE 16
    mov eax, [ds_p]
    sub eax, drawsegs
    cmp eax, MAXDRAWSEGS*drawseg_t_size
    jle .r1
    xor edx, edx
    mov ecx, drawseg_t_size
    div ecx
    ccall I_Error, rp_e_ds, eax
.r1:
    mov eax, [lastvisplane]
    sub eax, visplanes
    cmp eax, MAXVISPLANES*visplane_t_size
    jle .r2
    xor edx, edx
    mov ecx, visplane_t_size
    div ecx
    ccall I_Error, rp_e_vp, eax
.r2:
    mov eax, [lastopening]
    sub eax, openings
    sar eax, 1
    cmp eax, MAXOPENINGS
    jle .r3
    ccall I_Error, rp_e_op, eax
.r3:
    mov esi, visplanes
.pl:
    cmp esi, [lastvisplane]
    jae .done
    mov eax, [esi+visplane_t.minx]
    cmp eax, [esi+visplane_t.maxx]
    jg .next
    mov eax, [esi+visplane_t.picnum]
    cmp eax, [skyflatnum]
    jne .flat
    ; ---- sky (09 §6.3)
    mov eax, [pspriteiscale]
    mov ecx, [detailshift]
    sar eax, cl
    mov [dc_iscale], eax
    mov eax, [colormaps]
    mov [dc_colormap], eax
    mov eax, [skytexturemid]
    mov [dc_texturemid], eax
    mov ebx, [esi+visplane_t.minx]
.sx:
    cmp ebx, [esi+visplane_t.maxx]
    jg .next
    movzx eax, byte [esi+visplane_t.top+ebx]
    movzx edx, byte [esi+visplane_t.bottom+ebx]
    cmp eax, edx
    jg .snx
    mov [dc_yl], eax
    mov [dc_yh], edx
    mov eax, [xtoviewangle+ebx*4]
    add eax, [viewangle]
    shr eax, ANGLETOSKYSHIFT
    mov [dc_x], ebx
    ccall R_GetColumn, dword [skytexture], eax
    mov [dc_source], eax
    call [colfunc]
.snx:
    inc ebx
    jmp .sx
.flat:
    mov edx, [flattranslation]
    mov eax, [edx+eax*4]
    add eax, [firstflat]
    ccall W_CacheLumpNum, eax, PU_STATIC
    mov [ds_source], eax
    mov eax, [esi+visplane_t.height]
    sub eax, [viewz]
    cdq
    xor eax, edx
    sub eax, edx
    mov [planeheight], eax
    mov eax, [esi+visplane_t.lightlevel]
    sar eax, LIGHTSEGSHIFT
    add eax, [extralight]
    jns .lz1
    xor eax, eax
.lz1:
    cmp eax, LIGHTLEVELS-1
    jle .lz2
    mov eax, LIGHTLEVELS-1
.lz2:
    imul eax, MAXLIGHTZ*4
    add eax, zlight
    mov [planezlight], eax
    mov eax, [esi+visplane_t.maxx]
    mov byte [esi+visplane_t.top+eax+1], 0xff
    inc eax
    mov [ebp-8], eax                ; stop
    mov eax, [esi+visplane_t.minx]
    mov byte [esi+visplane_t.top+eax-1], 0xff
    mov [ebp-4], eax                ; x
.mx:
    mov eax, [ebp-4]
    cmp eax, [ebp-8]
    jg .next
    ; R_MakeSpans(x, t1, b1, t2, b2)
    movzx ebx, byte [esi+visplane_t.top+eax-1]      ; t1
    movzx edi, byte [esi+visplane_t.bottom+eax-1]   ; b1
    movzx ecx, byte [esi+visplane_t.top+eax]        ; t2
    mov [ebp-12], ecx
    movzx ecx, byte [esi+visplane_t.bottom+eax]     ; b2
    mov [ebp-16], ecx
    dec eax                                         ; x-1
.w1:
    cmp ebx, [ebp-12]
    jge .w2
    cmp ebx, edi
    jg .w2
    ccall R_MapPlane, ebx, dword [rp_spanstart+ebx*4], eax
    mov eax, [ebp-4]
    dec eax
    inc ebx
    jmp .w1
.w2:
    cmp edi, [ebp-16]
    jle .w3
    cmp edi, ebx
    jl .w3
    ccall R_MapPlane, edi, dword [rp_spanstart+edi*4], eax
    mov eax, [ebp-4]
    dec eax
    dec edi
    jmp .w2
.w3:
    inc eax                                         ; x
    mov ecx, [ebp-12]                               ; t2
.w3l:
    cmp ecx, ebx
    jge .w4
    cmp ecx, [ebp-16]
    jg .w4
    mov [rp_spanstart+ecx*4], eax
    inc ecx
    jmp .w3l
.w4:
    mov edx, [ebp-16]                               ; b2
.w4l:
    cmp edx, edi
    jle .w5
    cmp edx, ecx
    jl .w5
    mov [rp_spanstart+edx*4], eax
    dec edx
    jmp .w4l
.w5:
    inc dword [ebp-4]
    jmp .mx
.next:
    add esi, visplane_t_size
    jmp .pl
.done:
    EPILOGUE

section .data
rp_e_noplanes: db "R_FindPlane: no more visplanes", 0
rp_e_ds:       db "R_DrawPlanes: drawsegs overflow (%i)", 0
rp_e_vp:       db "R_DrawPlanes: visplane overflow (%i)", 0
rp_e_op:       db "R_DrawPlanes: opening overflow (%i)", 0

section .bss
alignb 4
GLOBAL_DATA floorplane
    resd 1
GLOBAL_DATA ceilingplane
    resd 1
GLOBAL_DATA lastvisplane
    resd 1
GLOBAL_DATA lastopening
    resd 1
GLOBAL_DATA planeheight
    resd 1
GLOBAL_DATA planezlight
    resd 1
GLOBAL_DATA basexscale
    resd 1
GLOBAL_DATA baseyscale
    resd 1
GLOBAL_DATA floorclip
    resw SCREENWIDTH
GLOBAL_DATA ceilingclip
    resw SCREENWIDTH
GLOBAL_DATA cachedheight
    resd SCREENHEIGHT
GLOBAL_DATA cacheddistance
    resd SCREENHEIGHT
GLOBAL_DATA cachedxstep
    resd SCREENHEIGHT
GLOBAL_DATA cachedystep
    resd SCREENHEIGHT
rp_spanstart: resd 256
; one spare visplane so that writing the 129th header can't overrun
GLOBAL_DATA visplanes
    resb (MAXVISPLANES+1)*visplane_t_size
; openings: room for every possible stretch so the overflow check of
; R_DrawPlanes (09 §15) runs before anything is overwritten
GLOBAL_DATA openings
    resw MAXDRAWSEGS*SCREENWIDTH*3
section .text
