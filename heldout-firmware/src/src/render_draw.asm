; =====================================================================
; render_draw.asm -- r_plane.c, r_draw.c, r_sky.c and the view border
; (chapter 09 §6, §7, §12, §14.1, 10 §0.5)
; =====================================================================
section .data
align 4
r_fuzzoffset:
        dd 320,-320,320,-320,320,320,-320,320,320,-320
        dd 320,320,320,-320,320,320,320,-320,-320,-320
        dd -320,320,-320,-320,320,320,320,320,-320,320
        dd -320,320,320,-320,-320,320,320,-320,-320,-320
        dd -320,320,320,320,320,-320,320,320,-320,320
r_str_drawcol:  db 'R_DrawColumn: column outside the screen',0
r_str_grnrock:  db 'GRNROCK',0
r_str_floor7:   db 'FLOOR7_2',0
r_str_brdr_t:   db 'BRDR_T',0,0
r_str_brdr_b:   db 'BRDR_B',0,0
r_str_brdr_l:   db 'BRDR_L',0,0
r_str_brdr_r:   db 'BRDR_R',0,0
r_str_brdr_tl:  db 'BRDR_TL',0
r_str_brdr_tr:  db 'BRDR_TR',0
r_str_brdr_bl:  db 'BRDR_BL',0
r_str_brdr_br:  db 'BRDR_BR',0

section .text

; ---------------------------------------------------------------------
; r_plane.c
; ---------------------------------------------------------------------
R_InitPlanes:
        ret

R_ClearPlanes:
        mov     ecx, [viewwidth]
        mov     eax, [viewheight]
        xor     edx, edx
.l:     cmp     edx, ecx
        jge     .d
        mov     [floorclip+rdx*2], ax
        mov     word [ceilingclip+rdx*2], -1
        inc     edx
        jmp     .l
.d:     mov     dword [lastvisplane], visplanes
        mov     dword [lastopening], openings
        push    rbx
        mov     ebx, [viewangle]
        sub     ebx, ANG90
        shr     ebx, ANGLETOFINESHIFT
        mov     edi, [finecosine+rbx*4]
        mov     esi, [centerxfrac]
        call    FixedDiv
        mov     [basexscale], eax
        mov     edi, [finesine+rbx*4]
        mov     esi, [centerxfrac]
        call    FixedDiv
        neg     eax
        mov     [baseyscale], eax
        pop     rbx
        ret

; r_NewPlane -> rax = lastvisplane (advanced), fatal on overflow
r_NewPlane:
        mov     eax, [lastvisplane]
        cmp     eax, visplanes+R_MAXVISPLANES*R_VP_SIZE
        jb      .ok
        mov     rdi, r_str_noplanes
        xor     esi, esi
        call    r_ErrorName
.ok:    lea     ecx, [rax+R_VP_SIZE]
        mov     [lastvisplane], ecx
        push    rdi
        push    rax
        lea     rdi, [rax+R_VP_TOP]
        mov     ecx, SCREENWIDTH
        mov     al, 0xff
        rep stosb
        pop     rax
        pop     rdi
        ret

; R_FindPlane(edi=height, esi=picnum, edx=lightlevel) -> rax
R_FindPlane:
        cmp     esi, [skyflatnum]
        jne     .ns
        xor     edi, edi
        xor     edx, edx
.ns:    mov     eax, visplanes
        mov     ecx, [lastvisplane]
.l:     cmp     eax, ecx
        jae     .new
        cmp     [rax+R_VP_HEIGHT], edi
        jne     .n
        cmp     [rax+R_VP_PICNUM], esi
        jne     .n
        cmp     [rax+R_VP_LIGHT], edx
        je      .r
.n:     add     eax, R_VP_SIZE
        jmp     .l
.new:   push    rdi
        push    rsi
        push    rdx
        call    r_NewPlane
        pop     rdx
        pop     rsi
        pop     rdi
        mov     [rax+R_VP_HEIGHT], edi
        mov     [rax+R_VP_PICNUM], esi
        mov     [rax+R_VP_LIGHT], edx
        mov     dword [rax+R_VP_MINX], SCREENWIDTH
        mov     dword [rax+R_VP_MAXX], -1
.r:     ret

; R_CheckPlane(rdi=pl, esi=start, edx=stop) -> rax
R_CheckPlane:
        mov     r8d, [rdi+R_VP_MINX]
        mov     r9d, [rdi+R_VP_MAXX]
        ; intrl/unionl
        mov     r10d, esi                    ; intrl
        mov     ecx, r8d                     ; unionl
        cmp     esi, r8d
        jge     .a
        mov     r10d, r8d
        mov     ecx, esi
.a:     mov     r11d, edx                    ; intrh
        mov     eax, r9d                     ; unionh
        cmp     edx, r9d
        jle     .b
        mov     r11d, r9d
        mov     eax, edx
.b:     ; for x = intrl .. intrh: if top[x] != 0xff break
.l:     cmp     r10d, r11d
        jg      .free
        movsxd  r10, r10d
        cmp     byte [rdi+R_VP_TOP+r10], 0xff
        jne     .used
        inc     r10d
        jmp     .l
.free:  mov     [rdi+R_VP_MINX], ecx
        mov     [rdi+R_VP_MAXX], eax
        mov     rax, rdi
        ret
.used:  push    rdi
        push    rsi
        push    rdx
        call    r_NewPlane
        pop     rdx
        pop     rsi
        pop     rdi
        mov     ecx, [rdi+R_VP_HEIGHT]
        mov     [rax+R_VP_HEIGHT], ecx
        mov     ecx, [rdi+R_VP_PICNUM]
        mov     [rax+R_VP_PICNUM], ecx
        mov     ecx, [rdi+R_VP_LIGHT]
        mov     [rax+R_VP_LIGHT], ecx
        mov     [rax+R_VP_MINX], esi
        mov     [rax+R_VP_MAXX], edx
        ret

; R_MapPlane(edi=y, esi=x1, edx=x2)
R_MapPlane:
        push    rbx
        mov     [ds_y], edi
        mov     [ds_x1], esi
        mov     [ds_x2], edx
        mov     eax, [planeheight]
        imul    dword [yslope+rdi*4]
        shrd    eax, edx, 16
        mov     ebx, eax                     ; distance
        imul    dword [basexscale]
        shrd    eax, edx, 16
        mov     [ds_xstep], eax
        mov     eax, ebx
        imul    dword [baseyscale]
        shrd    eax, edx, 16
        mov     [ds_ystep], eax
        mov     eax, ebx
        imul    dword [distscale+rsi*4]
        shrd    eax, edx, 16
        mov     r8d, eax                     ; length
        mov     ecx, [xtoviewangle+rsi*4]
        add     ecx, [viewangle]
        shr     ecx, ANGLETOFINESHIFT
        mov     eax, [finecosine+rcx*4]
        imul    r8d
        shrd    eax, edx, 16
        add     eax, [viewx]
        mov     [ds_xfrac], eax
        mov     eax, [finesine+rcx*4]
        imul    r8d
        shrd    eax, edx, 16
        mov     edx, [viewy]
        neg     edx
        sub     edx, eax
        mov     [ds_yfrac], edx
        mov     eax, [fixedcolormap]
        test    eax, eax
        jnz     .cm
        mov     eax, ebx
        shr     eax, 20
        cmp     eax, R_MAXLIGHTZ
        jb      .z
        mov     eax, R_MAXLIGHTZ-1
.z:     mov     ecx, [planezlight]
        mov     eax, [rcx+rax*4]
.cm:    mov     [ds_colormap], eax
        mov     eax, [spanfunc]
        call    rax
        pop     rbx
        ret

; R_DrawPlanes
R_DrawPlanes:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     eax, [lastopening]
        sub     eax, openings
        cmp     eax, R_MAXOPENINGS*2
        jbe     .okop
        mov     rdi, r_str_opover
        xor     esi, esi
        call    r_ErrorName
.okop:  mov     ebx, visplanes
.pl:    cmp     ebx, [lastvisplane]
        jae     .done
        mov     r12d, [rbx+R_VP_MINX]
        mov     r13d, [rbx+R_VP_MAXX]
        cmp     r12d, r13d
        jg      .next
        mov     eax, [rbx+R_VP_PICNUM]
        cmp     eax, [skyflatnum]
        jne     .flat
        ; ---- sky
        mov     eax, [pspriteiscale]
        mov     ecx, [detailshift]
        sar     eax, cl
        mov     [dc_iscale], eax
        mov     eax, [colormaps]
        mov     [dc_colormap], eax
        mov     eax, [skytexturemid]
        mov     [dc_texturemid], eax
.sx:    cmp     r12d, r13d
        jg      .next
        movzx   eax, byte [rbx+R_VP_TOP+r12]
        movzx   ecx, byte [rbx+R_VP_BOTTOM+r12]
        cmp     eax, ecx
        jg      .sxn
        mov     [dc_yl], eax
        mov     [dc_yh], ecx
        mov     [dc_x], r12d
        mov     esi, [xtoviewangle+r12*4]
        add     esi, [viewangle]
        shr     esi, 22
        mov     edi, [skytexture]
        call    R_GetColumn
        mov     [dc_source], eax
        mov     eax, [colfunc]
        call    rax
.sxn:   inc     r12d
        jmp     .sx
.flat:  movsxd  rax, eax
        mov     ecx, [flattranslation]
        mov     edi, [rcx+rax*4]
        add     edi, [firstflat]
        call    W_CacheLumpNum
        mov     [ds_source], eax
        mov     eax, [rbx+R_VP_HEIGHT]
        sub     eax, [viewz]
        mov     ecx, eax
        neg     ecx
        cmovs   ecx, eax
        mov     [planeheight], ecx
        mov     eax, [rbx+R_VP_LIGHT]
        sar     eax, 4
        add     eax, [extralight]
        test    eax, eax
        jns     .l1
        xor     eax, eax
.l1:    cmp     eax, R_LIGHTLEVELS-1
        jle     .l2
        mov     eax, R_LIGHTLEVELS-1
.l2:    shl     eax, 9                       ; *128*4
        add     eax, zlight
        mov     [planezlight], eax
        mov     byte [rbx+R_VP_TOP+r13+1], 0xff
        mov     byte [rbx+R_VP_TOP+r12-1], 0xff
        lea     r14d, [r13+1]                ; stop
        ; x = minx .. stop: MakeSpans(x, top[x-1], bottom[x-1], top[x], bottom[x])
.mx:    cmp     r12d, r14d
        jg      .next
        movzx   r8d, byte [rbx+R_VP_TOP+r12-1]      ; t1
        movzx   r9d, byte [rbx+R_VP_BOTTOM+r12-1]   ; b1
        movzx   r10d, byte [rbx+R_VP_TOP+r12]       ; t2
        movzx   r11d, byte [rbx+R_VP_BOTTOM+r12]    ; b2
        mov     ebp, r8d
        mov     r15d, r9d
        ; keep t2/b2 on the stack
        push    r11
        push    r10
.m1:    cmp     ebp, [rsp]                   ; t1 < t2 && t1 <= b1
        jge     .m2
        cmp     ebp, r15d
        jg      .m2
        mov     edi, ebp
        mov     esi, [spanstart+rbp*4]
        lea     edx, [r12-1]
        call    R_MapPlane
        inc     ebp
        jmp     .m1
.m2:    cmp     r15d, [rsp+8]                ; b1 > b2 && b1 >= t1
        jle     .m3
        cmp     r15d, ebp
        jl      .m3
        mov     edi, r15d
        mov     esi, [spanstart+r15*4]
        lea     edx, [r12-1]
        call    R_MapPlane
        dec     r15d
        jmp     .m2
.m3:    pop     r10                          ; t2
        pop     r11                          ; b2
.m4:    cmp     r10d, ebp                    ; t2 < t1 && t2 <= b2
        jge     .m5
        cmp     r10d, r11d
        jg      .m5
        mov     [spanstart+r10*4], r12d
        inc     r10d
        jmp     .m4
.m5:    cmp     r11d, r15d                   ; b2 > b1 && b2 >= t2
        jle     .m6
        cmp     r11d, r10d
        jl      .m6
        mov     [spanstart+r11*4], r12d
        dec     r11d
        jmp     .m5
.m6:    inc     r12d
        jmp     .mx
.next:  add     ebx, R_VP_SIZE
        jmp     .pl
.done:  pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; r_draw.c -- column and span drawers
; ---------------------------------------------------------------------

; r_ColumnSetup: ecx = count (>=0 checked by caller), rdi = dest, edx = frac
; returns CF... (inline instead)
r_ColErr:
        mov     rdi, r_str_drawcol
        xor     esi, esi
        call    r_ErrorName

%macro R_COLCHECK 0
        mov     eax, [dc_yl]
        test    eax, eax
        js      r_ColErr
        cmp     dword [dc_yh], SCREENHEIGHT
        jge     r_ColErr
        cmp     dword [dc_x], SCREENWIDTH
        jae     r_ColErr
%endmacro

; rdi = dest of first pixel for view column x = dc_x * (1 << low)
%macro R_COLDEST 1        ; %1 = 0 high / 1 low
        mov     eax, [dc_yl]
        mov     edi, [ylookup+rax*4]
        mov     eax, [dc_x]
%if %1
        add     eax, eax
%endif
        add     edi, [columnofs+rax*4]
        add     edi, [screens]
%endmacro

; edx = frac = texturemid + (yl - centery) * iscale
%macro R_COLFRAC 0
        mov     eax, [dc_yl]
        sub     eax, [centery]
        imul    eax, [dc_iscale]
        add     eax, [dc_texturemid]
        mov     edx, eax
%endmacro

R_DrawColumn:
        mov     ecx, [dc_yh]
        sub     ecx, [dc_yl]
        js      .ret
        R_COLCHECK
        R_COLDEST 0
        R_COLFRAC
        mov     esi, [dc_source]
        mov     r8d, [dc_colormap]
        mov     r9d, [dc_iscale]
.l:     mov     eax, edx
        sar     eax, 16
        and     eax, 127
        movzx   eax, byte [rsi+rax]
        movzx   eax, byte [r8+rax]
        mov     [rdi], al
        add     rdi, SCREENWIDTH
        add     edx, r9d
        dec     ecx
        jns     .l
.ret:   ret

R_DrawColumnLow:
        mov     ecx, [dc_yh]
        sub     ecx, [dc_yl]
        js      .ret
        R_COLCHECK
        R_COLDEST 1
        R_COLFRAC
        mov     esi, [dc_source]
        mov     r8d, [dc_colormap]
        mov     r9d, [dc_iscale]
.l:     mov     eax, edx
        sar     eax, 16
        and     eax, 127
        movzx   eax, byte [rsi+rax]
        movzx   eax, byte [r8+rax]
        mov     ah, al
        mov     [rdi], ax
        add     rdi, SCREENWIDTH
        add     edx, r9d
        dec     ecx
        jns     .l
.ret:   ret

; shadow: rows 0 and viewheight-1 are never drawn
%macro R_FUZZLIMITS 0
        mov     eax, [dc_yl]
        test    eax, eax
        jnz     %%a
        mov     dword [dc_yl], 1
%%a:    mov     eax, [viewheight]
        dec     eax
        cmp     [dc_yh], eax
        jne     %%b
        dec     eax
        mov     [dc_yh], eax
%%b:
%endmacro

R_DrawFuzzColumn:
        R_FUZZLIMITS
        mov     ecx, [dc_yh]
        sub     ecx, [dc_yl]
        js      .ret
        R_COLCHECK
        R_COLDEST 0
        mov     r8d, [colormaps]
        add     r8d, 6*256
        mov     edx, [fuzzpos]
.l:     movsxd  rax, dword [r_fuzzoffset+rdx*4]
        movzx   eax, byte [rdi+rax]
        movzx   eax, byte [r8+rax]
        mov     [rdi], al
        inc     edx
        cmp     edx, 50
        jne     .n
        xor     edx, edx
.n:     add     rdi, SCREENWIDTH
        dec     ecx
        jns     .l
        mov     [fuzzpos], edx
.ret:   ret

R_DrawFuzzColumnLow:
        R_FUZZLIMITS
        mov     ecx, [dc_yh]
        sub     ecx, [dc_yl]
        js      .ret
        R_COLCHECK
        R_COLDEST 1
        mov     r8d, [colormaps]
        add     r8d, 6*256
        mov     edx, [fuzzpos]
.l:     movsxd  rax, dword [r_fuzzoffset+rdx*4]
        movzx   esi, byte [rdi+rax]
        movzx   esi, byte [r8+rsi]
        mov     [rdi], sil
        movzx   esi, byte [rdi+rax+1]
        movzx   esi, byte [r8+rsi]
        mov     [rdi+1], sil
        inc     edx
        cmp     edx, 50
        jne     .n
        xor     edx, edx
.n:     add     rdi, SCREENWIDTH
        dec     ecx
        jns     .l
        mov     [fuzzpos], edx
.ret:   ret

R_DrawTranslatedColumn:
        mov     ecx, [dc_yh]
        sub     ecx, [dc_yl]
        js      .ret
        R_COLCHECK
        R_COLDEST 0
        R_COLFRAC
        mov     esi, [dc_source]
        mov     r8d, [dc_colormap]
        mov     r9d, [dc_iscale]
        mov     r10d, [dc_translation]
.l:     mov     eax, edx
        sar     eax, 16
        movsxd  rax, eax
        movzx   eax, byte [rsi+rax]
        movzx   eax, byte [r10+rax]
        movzx   eax, byte [r8+rax]
        mov     [rdi], al
        add     rdi, SCREENWIDTH
        add     edx, r9d
        dec     ecx
        jns     .l
.ret:   ret

R_DrawTranslatedColumnLow:
        mov     ecx, [dc_yh]
        sub     ecx, [dc_yl]
        js      .ret
        R_COLCHECK
        R_COLDEST 1
        R_COLFRAC
        mov     esi, [dc_source]
        mov     r8d, [dc_colormap]
        mov     r9d, [dc_iscale]
        mov     r10d, [dc_translation]
.l:     mov     eax, edx
        sar     eax, 16
        movsxd  rax, eax
        movzx   eax, byte [rsi+rax]
        movzx   eax, byte [r10+rax]
        movzx   eax, byte [r8+rax]
        mov     ah, al
        mov     [rdi], ax
        add     rdi, SCREENWIDTH
        add     edx, r9d
        dec     ecx
        jns     .l
.ret:   ret

; packed position: x in the upper half, y in the lower half, 10 fraction bits each
%macro R_SPANSETUP 1
        mov     eax, [ds_xfrac]
        shl     eax, 10
        and     eax, 0xffff0000
        mov     edx, [ds_yfrac]
        sar     edx, 6
        and     edx, 0xffff
        or      edx, eax                     ; position
        mov     eax, [ds_xstep]
        shl     eax, 10
        and     eax, 0xffff0000
        mov     r9d, [ds_ystep]
        sar     r9d, 6
        and     r9d, 0xffff
        or      r9d, eax                     ; step
        mov     eax, [ds_y]
        mov     edi, [ylookup+rax*4]
        mov     eax, [ds_x1]
%if %1
        add     eax, eax
%endif
        add     edi, [columnofs+rax*4]
        add     edi, [screens]
        mov     ecx, [ds_x2]
        sub     ecx, [ds_x1]
        mov     esi, [ds_source]
        mov     r8d, [ds_colormap]
%endmacro

R_DrawSpan:
        R_SPANSETUP 0
        test    ecx, ecx
        js      .ret
.l:     mov     eax, edx
        shr     eax, 4
        and     eax, 0x0fc0
        mov     r10d, edx
        shr     r10d, 26
        or      eax, r10d
        movzx   eax, byte [rsi+rax]
        movzx   eax, byte [r8+rax]
        mov     [rdi], al
        inc     rdi
        add     edx, r9d
        dec     ecx
        jns     .l
.ret:   ret

R_DrawSpanLow:
        R_SPANSETUP 1
        test    ecx, ecx
        js      .ret
.l:     mov     eax, edx
        shr     eax, 4
        and     eax, 0x0fc0
        mov     r10d, edx
        shr     r10d, 26
        or      eax, r10d
        movzx   eax, byte [rsi+rax]
        movzx   eax, byte [r8+rax]
        mov     ah, al
        mov     [rdi], ax
        add     rdi, 2
        add     edx, r9d
        dec     ecx
        jns     .l
.ret:   ret

; R_InitTranslationTables
R_InitTranslationTables:
        mov     edi, 256*3+256
        call    Z_Malloc
        add     eax, 255
        and     eax, ~255
        mov     [translationtables], eax
        xor     ecx, ecx
.l:     mov     edx, ecx
        mov     r8d, ecx
        mov     r9d, ecx
        cmp     ecx, 0x70
        jb      .s
        cmp     ecx, 0x7f
        ja      .s
        mov     edx, ecx
        and     edx, 15
        lea     r8d, [rdx+0x40]
        lea     r9d, [rdx+0x20]
        add     edx, 0x60
.s:     mov     [rax+rcx], dl
        mov     [rax+rcx+256], r8b
        mov     [rax+rcx+512], r9b
        inc     ecx
        cmp     ecx, 256
        jb      .l
        ret

; R_InitSkyMap
R_InitSkyMap:
        mov     dword [skytexturemid], 100*FRACUNIT
        ret

; ---------------------------------------------------------------------
; View border (r_draw.c)
; ---------------------------------------------------------------------

; R_VideoErase(edi = ofs, esi = count): screens[1] -> screens[0]
R_VideoErase:
        mov     ecx, esi
        test    ecx, ecx
        jle     .r
        mov     eax, edi
        mov     esi, [screens+4]
        add     rsi, rax
        mov     edi, [screens]
        add     rdi, rax
        rep movsb
.r:     ret

; r_DrawBorderPatch(edi = x, esi = y, rdx = name)
r_BorderPatch:
        push    rdi
        push    rsi
        mov     rdi, rdx
        call    W_CacheLumpName
        pop     rsi
        pop     rdi
        mov     edx, 1
        mov     ecx, eax
        jmp     V_DrawPatch

; R_FillBackScreen
R_FillBackScreen:
        push    rbx
        push    r12
        push    r13
        cmp     dword [scaledviewwidth], SCREENWIDTH
        je      .ret
        mov     rdi, r_str_floor7
        cmp     dword [gamemode], commercial
        jne     .f
        mov     rdi, r_str_grnrock
.f:     call    W_CacheLumpName
        mov     esi, eax
        mov     edi, [screens+4]
        xor     edx, edx                     ; y
.y:     mov     eax, edx
        and     eax, 63
        shl     eax, 6
        lea     r8, [rsi+rax]
        mov     ecx, SCREENWIDTH/64
.x:     mov     r9, [r8]
        mov     [rdi], r9
        mov     r9, [r8+8]
        mov     [rdi+8], r9
        mov     r9, [r8+16]
        mov     [rdi+16], r9
        mov     r9, [r8+24]
        mov     [rdi+24], r9
        mov     r9, [r8+32]
        mov     [rdi+32], r9
        mov     r9, [r8+40]
        mov     [rdi+40], r9
        mov     r9, [r8+48]
        mov     [rdi+48], r9
        mov     r9, [r8+56]
        mov     [rdi+56], r9
        add     rdi, 64
        dec     ecx
        jnz     .x
        inc     edx
        cmp     edx, SCREENHEIGHT-R_SBARHEIGHT
        jl      .y
        ; top and bottom
        xor     ebx, ebx
.tb:    cmp     ebx, [scaledviewwidth]
        jge     .tbd
        mov     edi, [viewwindowx]
        add     edi, ebx
        mov     esi, [viewwindowy]
        sub     esi, 8
        mov     rdx, r_str_brdr_t
        call    r_BorderPatch
        mov     edi, [viewwindowx]
        add     edi, ebx
        mov     esi, [viewwindowy]
        add     esi, [viewheight]
        mov     rdx, r_str_brdr_b
        call    r_BorderPatch
        add     ebx, 8
        jmp     .tb
.tbd:   xor     ebx, ebx
.lr:    cmp     ebx, [viewheight]
        jge     .lrd
        mov     edi, [viewwindowx]
        sub     edi, 8
        mov     esi, [viewwindowy]
        add     esi, ebx
        mov     rdx, r_str_brdr_l
        call    r_BorderPatch
        add     ebx, 8
        jmp     .lr
.lrd:   xor     ebx, ebx
.rr:    cmp     ebx, [viewheight]
        jge     .rrd
        mov     edi, [viewwindowx]
        add     edi, [scaledviewwidth]
        mov     esi, [viewwindowy]
        add     esi, ebx
        mov     rdx, r_str_brdr_r
        call    r_BorderPatch
        add     ebx, 8
        jmp     .rr
.rrd:   mov     edi, [viewwindowx]
        sub     edi, 8
        mov     esi, [viewwindowy]
        sub     esi, 8
        mov     rdx, r_str_brdr_tl
        call    r_BorderPatch
        mov     edi, [viewwindowx]
        add     edi, [scaledviewwidth]
        mov     esi, [viewwindowy]
        sub     esi, 8
        mov     rdx, r_str_brdr_tr
        call    r_BorderPatch
        mov     edi, [viewwindowx]
        sub     edi, 8
        mov     esi, [viewwindowy]
        add     esi, [viewheight]
        mov     rdx, r_str_brdr_bl
        call    r_BorderPatch
        mov     edi, [viewwindowx]
        add     edi, [scaledviewwidth]
        mov     esi, [viewwindowy]
        add     esi, [viewheight]
        mov     rdx, r_str_brdr_br
        call    r_BorderPatch
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; R_DrawViewBorder
R_DrawViewBorder:
        push    rbx
        push    r12
        push    r13
        cmp     dword [scaledviewwidth], SCREENWIDTH
        je      .ret
        mov     ebx, SCREENHEIGHT-R_SBARHEIGHT
        sub     ebx, [viewheight]
        sar     ebx, 1                       ; top
        mov     r12d, SCREENWIDTH
        sub     r12d, [scaledviewwidth]
        sar     r12d, 1                      ; side
        imul    esi, ebx, SCREENWIDTH
        add     esi, r12d
        xor     edi, edi
        call    R_VideoErase
        mov     edi, [viewheight]
        add     edi, ebx
        imul    edi, edi, SCREENWIDTH
        sub     edi, r12d
        imul    esi, ebx, SCREENWIDTH
        add     esi, r12d
        call    R_VideoErase
        imul    r13d, ebx, SCREENWIDTH
        add     r13d, SCREENWIDTH
        sub     r13d, r12d                   ; ofs
        add     r12d, r12d
        mov     ebx, 1
.l:     cmp     ebx, [viewheight]
        jge     .ret
        mov     edi, r13d
        mov     esi, r12d
        call    R_VideoErase
        add     r13d, SCREENWIDTH
        inc     ebx
        jmp     .l
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret
