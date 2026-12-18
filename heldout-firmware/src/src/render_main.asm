; =====================================================================
; render_main.asm -- r_main.c (+ all renderer storage and constants)
; Module r_ (renderer).  See ARCH.md.  Chapter 09.
; =====================================================================

; ---------------- renderer constants (equ: usable before/after) ------
R_SBARHEIGHT    equ 32
R_MAXDRAWSEGS   equ 256
R_MAXVISPLANES  equ 128
R_MAXOPENINGS   equ 320*64          ; 20480
R_MAXVISSPRITES equ 128
R_SOLIDSEGS_N   equ 1024            ; generous: the overflow is checked per subsector
R_LIGHTLEVELS   equ 16
R_MAXLIGHTSCALE equ 48
R_MAXLIGHTZ     equ 128
R_HEIGHTUNIT    equ 4096
R_MINZ          equ 4*65536
R_SIL_BOTTOM    equ 1
R_SIL_TOP       equ 2
R_SIL_BOTH      equ 3

; drawseg_t
R_DS_CURLINE    equ 0
R_DS_X1         equ 4
R_DS_X2         equ 8
R_DS_SCALE1     equ 12
R_DS_SCALE2     equ 16
R_DS_SCALESTEP  equ 20
R_DS_SIL        equ 24
R_DS_BSIL       equ 28
R_DS_TSIL       equ 32
R_DS_TOPCLIP    equ 36             ; -> dw array (indexed by column)
R_DS_BOTCLIP    equ 40
R_DS_MASKED     equ 44             ; -> dw array of texture columns or 0
R_DS_SIZE       equ 48

; visplane_t (byte layout of the original, pads included)
R_VP_HEIGHT     equ 0
R_VP_PICNUM     equ 4
R_VP_LIGHT      equ 8
R_VP_MINX       equ 12
R_VP_MAXX       equ 16
R_VP_TOP        equ 21             ; pad1 at 20
R_VP_BOTTOM     equ 343            ; pad2 341, pad3 342
R_VP_SIZE       equ 664            ; pad4 at 663

; vissprite_t
R_VS_X1         equ 0
R_VS_X2         equ 4
R_VS_GX         equ 8
R_VS_GY         equ 12
R_VS_GZ         equ 16
R_VS_GZT        equ 20
R_VS_STARTFRAC  equ 24
R_VS_SCALE      equ 28
R_VS_XISCALE    equ 32
R_VS_TEXMID     equ 36
R_VS_PATCH      equ 40
R_VS_COLORMAP   equ 44
R_VS_FLAGS      equ 48
R_VS_SIZE       equ 64

; spriteframe_t: rotate dd, lump dd[8], flip dd[8]  (68 bytes)
; spritedef_t:   numframes dd, spriteframes dd       (8 bytes)
R_SF_ROTATE     equ 0
R_SF_LUMP       equ 4
R_SF_FLIP       equ 36
R_SF_SIZE       equ 68

; texture (private): name[8], width, height, patchcount, patches[] (originx, originy, lump)
R_TX_NAME       equ 0
R_TX_WIDTH      equ 8
R_TX_HEIGHT     equ 12
R_TX_PATCHCOUNT equ 16
R_TX_PATCHES    equ 20

%macro R_SLOPE 2        ; eax = SlopeDiv(%1, %2) (unsigned); clobbers ecx, edx
        mov     eax, SLOPERANGE
        cmp     %2, 512
        jb      %%done
        mov     ecx, %2
        shr     ecx, 8
        mov     eax, %1
        shl     eax, 3
        xor     edx, edx
        div     ecx
        cmp     eax, SLOPERANGE
        jbe     %%done
        mov     eax, SLOPERANGE
%%done:
%endmacro

; ---------------- initialized data ----------------
section .data
align 4
validcount:     dd 1
setblocks:      dd 9
setdetail:      dd 0
r_checkcoord:   ; [boxpos][4]
        dd 3,0,2,1, 3,0,2,0, 3,1,2,0, 0,0,0,0
        dd 2,0,2,1, 0,0,0,0, 3,1,3,0, 0,0,0,0
        dd 2,0,3,1, 2,1,3,1, 2,1,3,0, 0,0,0,0
r_str_skyflat:  db 'F_SKY1',0,0
r_str_ssover:   db 'R_Subsector: solidsegs overflow',0
r_str_noplanes: db 'R_FindPlane: no more visplanes',0
r_str_opover:   db 'R_DrawPlanes: opening overflow',0

; ---------------- zero data ----------------
section .bss
alignb 16
; globals (linuxdoom names)
viewx:          resd 1
viewy:          resd 1
viewz:          resd 1
viewangle:      resd 1
viewcos:        resd 1
viewsin:        resd 1
viewplayer:     resd 1
viewangleoffset: resd 1
extralight:     resd 1
fixedcolormap:  resd 1
colormaps:      resd 1
viewwidth:      resd 1
viewheight:     resd 1
scaledviewwidth: resd 1
viewwindowx:    resd 1
viewwindowy:    resd 1
detailshift:    resd 1
setsizeneeded:  resd 1
centerx:        resd 1
centery:        resd 1
centerxfrac:    resd 1
centeryfrac:    resd 1
projection:     resd 1
clipangle:      resd 1
framecount:     resd 1
sscount:        resd 1
pspritescale:   resd 1
pspriteiscale:  resd 1
walllights:     resd 1
spritelights:   resd 1
skytexture:     resd 1
skyflatnum:     resd 1
skytexturemid:  resd 1
colfunc:        resd 1
basecolfunc:    resd 1
fuzzcolfunc:    resd 1
transcolfunc:   resd 1
spanfunc:       resd 1
r_colfunclow:   resd 1          ; 1 in low detail
; r_bsp / r_segs state
frontsector:    resd 1
backsector:     resd 1
curline:        resd 1
newend:         resd 1
ds_p:           resd 1
rw_x:           resd 1
rw_stopx:       resd 1
rw_angle1:      resd 1
rw_normalangle: resd 1
rw_distance:    resd 1
rw_scale:       resd 1
rw_scalestep:   resd 1
rw_offset:      resd 1
rw_centerangle: resd 1
rw_midtexturemid: resd 1
rw_toptexturemid: resd 1
rw_bottomtexturemid: resd 1
r_sidedef:      resd 1
r_linedef:      resd 1
segtextured:    resd 1
markfloor:      resd 1
markceiling:    resd 1
maskedtexture:  resd 1
toptexture:     resd 1
bottomtexture:  resd 1
midtexture:     resd 1
maskedtexturecol: resd 1
worldtop:       resd 1
worldbottom:    resd 1
worldhigh:      resd 1
worldlow:       resd 1
pixhigh:        resd 1
pixlow:         resd 1
pixhighstep:    resd 1
pixlowstep:     resd 1
topfrac:        resd 1
topstep:        resd 1
bottomfrac:     resd 1
bottomstep:     resd 1
r_hyp:          resd 1
; r_plane
floorplane:     resd 1
ceilingplane:   resd 1
lastvisplane:   resd 1
lastopening:    resd 1
basexscale:     resd 1
baseyscale:     resd 1
planeheight:    resd 1
planezlight:    resd 1
; r_draw
dc_x:           resd 1
dc_yl:          resd 1
dc_yh:          resd 1
dc_iscale:      resd 1
dc_texturemid:  resd 1
dc_source:      resd 1
dc_colormap:    resd 1
dc_translation: resd 1
ds_y:           resd 1
ds_x1:          resd 1
ds_x2:          resd 1
ds_colormap:    resd 1
ds_xfrac:       resd 1
ds_yfrac:       resd 1
ds_xstep:       resd 1
ds_ystep:       resd 1
ds_source:      resd 1
fuzzpos:        resd 1
translationtables: resd 1
; r_things
vissprite_p:    resd 1
mfloorclip:     resd 1
mceilingclip:   resd 1
spryscale:      resd 1
sprtopscreen:   resd 1
r_maskedlimit:  resd 1
sprites:        resd 1
numsprites:     resd 1
r_spritesdone:  resd 1
r_sprmaxframe:  resd 1
r_sprname:      resd 1
; r_data
textures:       resd 1
numtextures:    resd 1
texturetranslation: resd 1
textureheight:  resd 1
texturewidthmask: resd 1
texturecompositesize: resd 1
texturecolumnlump: resd 1
texturecolumnofs: resd 1
texturecomposite: resd 1
r_patchcopy:    resd 1
flattranslation: resd 1
firstflat:      resd 1
lastflat:       resd 1
numflats:       resd 1
firstpatch:     resd 1
firstspritelump: resd 1
lastspritelump: resd 1
numspritelumps: resd 1
spritewidth:    resd 1
spriteoffset:   resd 1
spritetopoffset: resd 1

alignb 16
solidsegs:      resd 2*R_SOLIDSEGS_N
drawsegs:       resb R_DS_SIZE*R_MAXDRAWSEGS
visplanes:      resb R_VP_SIZE*(R_MAXVISPLANES+1)
alignb 16
openings:       resw R_MAXDRAWSEGS*SCREENWIDTH*3+64
floorclip:      resw SCREENWIDTH
ceilingclip:    resw SCREENWIDTH
screenheightarray: resw SCREENWIDTH
negonearray:    resw SCREENWIDTH
r_cliptop:      resw SCREENWIDTH
r_clipbot:      resw SCREENWIDTH
spanstart:      resd SCREENHEIGHT
yslope:         resd SCREENHEIGHT
distscale:      resd SCREENWIDTH
viewangletox:   resd FINEANGLES/2
xtoviewangle:   resd SCREENWIDTH+1
scalelight:     resd R_LIGHTLEVELS*R_MAXLIGHTSCALE
scalelightfixed: resd R_MAXLIGHTSCALE
zlight:         resd R_LIGHTLEVELS*R_MAXLIGHTZ
ylookup:        resd SCREENHEIGHT
columnofs:      resd SCREENWIDTH
vissprites:     resb R_VS_SIZE*R_MAXVISSPRITES
r_vsorder:      resd R_MAXVISSPRITES
r_avis:         resb R_VS_SIZE
r_sprtemp:      resb R_SF_SIZE*29
r_errbuf:       resb 128

section .text

; ---------------------------------------------------------------------
; R_PointToAngle(edi=x, esi=y) -> eax  (from viewx, viewy)
; ---------------------------------------------------------------------
R_PointToAngle:
        sub     edi, [viewx]
        sub     esi, [viewy]
r_PointToAngleD:                     ; edi = dx, esi = dy
        mov     eax, edi
        or      eax, esi
        jz      .ret
        mov     r8d, edi
        mov     r9d, esi
        test    r8d, r8d
        js      .xneg
        test    r9d, r9d
        js      .q4
        ; x >= 0, y >= 0
        cmp     r8d, r9d
        jle     .q1b
        R_SLOPE r9d, r8d
        mov     eax, [tantoangle+rax*4]
        ret
.q1b:   R_SLOPE r8d, r9d
        mov     ecx, [tantoangle+rax*4]
        mov     eax, ANG90-1
        sub     eax, ecx
        ret
.q4:    neg     r9d
        cmp     r8d, r9d
        jle     .q4b
        R_SLOPE r9d, r8d
        mov     eax, [tantoangle+rax*4]
        neg     eax
        ret
.q4b:   R_SLOPE r8d, r9d
        mov     eax, [tantoangle+rax*4]
        add     eax, ANG270
        ret
.xneg:  neg     r8d
        test    r9d, r9d
        js      .q3
        cmp     r8d, r9d
        jle     .q2b
        R_SLOPE r9d, r8d
        mov     ecx, [tantoangle+rax*4]
        mov     eax, ANG180-1
        sub     eax, ecx
        ret
.q2b:   R_SLOPE r8d, r9d
        mov     eax, [tantoangle+rax*4]
        add     eax, ANG90
        ret
.q3:    neg     r9d
        cmp     r8d, r9d
        jle     .q3b
        R_SLOPE r9d, r8d
        mov     eax, [tantoangle+rax*4]
        add     eax, ANG180
        ret
.q3b:   R_SLOPE r8d, r9d
        mov     ecx, [tantoangle+rax*4]
        mov     eax, ANG270-1
        sub     eax, ecx
        ret
.ret:   xor     eax, eax
        ret

; R_PointToAngle2(x1, y1, x2, y2) -> eax  (sets viewx/viewy like the original)
R_PointToAngle2:
        mov     [viewx], edi
        mov     [viewy], esi
        mov     edi, edx
        mov     esi, ecx
        jmp     R_PointToAngle

; R_PointToDist(edi=x, esi=y) -> eax (chapter 02 §7)
R_PointToDist:
        sub     edi, [viewx]
        mov     eax, edi
        neg     eax
        cmovs   eax, edi
        mov     r8d, eax             ; |dx|
        sub     esi, [viewy]
        mov     eax, esi
        neg     eax
        cmovs   eax, esi
        mov     r9d, eax             ; |dy|
        cmp     r9d, r8d
        jle     .noswap
        xchg    r8d, r9d
.noswap:
        mov     eax, r8d
        or      eax, r9d
        jz      .zero
        push    rbx
        mov     ebx, r8d
        mov     edi, r9d
        mov     esi, r8d
        call    FixedDiv
        sar     eax, DBITS
        movsxd  rax, eax
        mov     eax, [tantoangle+rax*4]
        add     eax, ANG90
        shr     eax, ANGLETOFINESHIFT
        mov     esi, [finesine+rax*4]
        mov     edi, ebx
        call    FixedDiv
        pop     rbx
        ret
.zero:  xor     eax, eax
        ret

; R_PointOnSide(edi=x, esi=y, rdx=node) -> eax 0 front / 1 back
R_PointOnSide:
        mov     r8d, [rdx+node.x]
        mov     r9d, [rdx+node.y]
        mov     r10d, [rdx+node.dx]
        mov     r11d, [rdx+node.dy]
r_PointOnSideCommon:
        test    r10d, r10d
        jnz     .notvert
        xor     eax, eax
        cmp     edi, r8d
        jg      .xg
        test    r11d, r11d
        setg    al
        ret
.xg:    test    r11d, r11d
        setl    al
        ret
.notvert:
        test    r11d, r11d
        jnz     .diag
        xor     eax, eax
        cmp     esi, r9d
        jg      .yg
        test    r10d, r10d
        setl    al
        ret
.yg:    test    r10d, r10d
        setg    al
        ret
.diag:  sub     edi, r8d
        sub     esi, r9d
        mov     eax, r11d
        xor     eax, r10d
        xor     eax, edi
        xor     eax, esi
        jns     .mul
        mov     eax, r11d
        xor     eax, edi
        shr     eax, 31
        ret
.mul:   mov     eax, r11d
        sar     eax, 16
        imul    edi
        shrd    eax, edx, 16
        mov     ecx, eax             ; left
        mov     eax, r10d
        sar     eax, 16
        imul    esi
        shrd    eax, edx, 16         ; right
        cmp     eax, ecx
        setge   al
        movzx   eax, al
        ret

; R_PointOnSegSide(edi=x, esi=y, rdx=seg) -> eax
R_PointOnSegSide:
        mov     eax, [rdx+seg_t.v1]
        mov     ecx, [rdx+seg_t.v2]
        mov     r8d, [rax+vertex.x]
        mov     r9d, [rax+vertex.y]
        mov     r10d, [rcx+vertex.x]
        sub     r10d, r8d
        mov     r11d, [rcx+vertex.y]
        sub     r11d, r9d
        jmp     r_PointOnSideCommon

; R_PointInSubsector(edi=x, esi=y) -> rax subsector
R_PointInSubsector:
        push    rbx
        push    r12
        push    r13
        mov     r12d, edi
        mov     r13d, esi
        mov     ebx, [numnodes]
        test    ebx, ebx
        jz      .first
        dec     ebx
.loop:  test    ebx, NF_SUBSECTOR
        jnz     .found
        imul    edx, ebx, node_size
        add     edx, [nodes]
        mov     edi, r12d
        mov     esi, r13d
        push    rdx
        call    R_PointOnSide
        pop     rdx
        mov     ebx, [rdx+node.children+rax*4]
        jmp     .loop
.found: and     ebx, NF_SUBSECTOR-1
        imul    eax, ebx, subsector_size
        add     eax, [subsectors]
        jmp     .out
.first: mov     eax, [subsectors]
.out:   pop     r13
        pop     r12
        pop     rbx
        ret

; R_ScaleFromGlobalAngle(edi=visangle) -> eax
R_ScaleFromGlobalAngle:
        mov     eax, edi
        sub     eax, [viewangle]
        add     eax, ANG90
        shr     eax, ANGLETOFINESHIFT
        mov     r8d, [finesine+rax*4]        ; sinea
        mov     eax, edi
        sub     eax, [rw_normalangle]
        add     eax, ANG90
        shr     eax, ANGLETOFINESHIFT
        mov     r9d, [finesine+rax*4]        ; sineb
        mov     eax, [projection]
        imul    r9d
        shrd    eax, edx, 16
        mov     ecx, [detailshift]
        shl     eax, cl
        mov     r10d, eax                    ; num
        mov     eax, [rw_distance]
        imul    r8d
        shrd    eax, edx, 16
        mov     r11d, eax                    ; den
        mov     eax, r10d
        sar     eax, 16
        cmp     r11d, eax
        jle     .max
        mov     edi, r10d
        mov     esi, r11d
        call    FixedDiv
        cmp     eax, 64*FRACUNIT
        jg      .max
        cmp     eax, 256
        jge     .r
        mov     eax, 256
.r:     ret
.max:   mov     eax, 64*FRACUNIT
        ret

; ---------------------------------------------------------------------
; R_InitTextureMapping
; ---------------------------------------------------------------------
R_InitTextureMapping:
        push    rbx
        push    r12
        push    r13
        mov     edi, [centerxfrac]
        mov     esi, [finetangent+3072*4]
        call    FixedDiv
        mov     r12d, eax                    ; focallength
        xor     ebx, ebx
.l1:    mov     eax, [finetangent+rbx*4]
        cmp     eax, 2*FRACUNIT
        jle     .n1
        mov     eax, -1
        jmp     .st
.n1:    cmp     eax, -2*FRACUNIT
        jge     .n2
        mov     eax, [viewwidth]
        inc     eax
        jmp     .st
.n2:    imul    r12d
        shrd    eax, edx, 16
        mov     ecx, [centerxfrac]
        sub     ecx, eax
        add     ecx, FRACUNIT-1
        sar     ecx, 16
        mov     eax, ecx
        cmp     eax, -1
        jge     .n3
        mov     eax, -1
        jmp     .st
.n3:    mov     ecx, [viewwidth]
        inc     ecx
        cmp     eax, ecx
        jle     .st
        mov     eax, ecx
.st:    mov     [viewangletox+rbx*4], eax
        inc     ebx
        cmp     ebx, FINEANGLES/2
        jl      .l1
        ; xtoviewangle
        xor     ebx, ebx                     ; x
.l2:    xor     ecx, ecx
.l2i:   cmp     [viewangletox+rcx*4], ebx
        jle     .l2f
        inc     ecx
        jmp     .l2i
.l2f:   mov     eax, ecx
        shl     eax, ANGLETOFINESHIFT
        sub     eax, ANG90
        mov     [xtoviewangle+rbx*4], eax
        inc     ebx
        cmp     ebx, [viewwidth]
        jle     .l2
        ; fix -1 / viewwidth+1
        xor     ebx, ebx
        mov     edx, [viewwidth]
        lea     r8d, [rdx+1]
.l3:    mov     eax, [viewangletox+rbx*4]
        cmp     eax, -1
        jne     .l3a
        mov     dword [viewangletox+rbx*4], 0
        jmp     .l3n
.l3a:   cmp     eax, r8d
        jne     .l3n
        mov     [viewangletox+rbx*4], edx
.l3n:   inc     ebx
        cmp     ebx, FINEANGLES/2
        jl      .l3
        mov     eax, [xtoviewangle]
        mov     [clipangle], eax
        pop     r13
        pop     r12
        pop     rbx
        ret

; R_InitLightTables: zlight
R_InitLightTables:
        push    rbx
        xor     r8d, r8d                     ; i
.li:    mov     r9d, 15
        sub     r9d, r8d
        shl     r9d, 2                       ; startmap
        xor     ebx, ebx                     ; j
.lj:    mov     eax, 80
        xor     edx, edx
        lea     ecx, [rbx+1]
        div     ecx
        mov     ecx, r9d
        sub     ecx, eax
        jge     .p
        xor     ecx, ecx
.p:     cmp     ecx, 31
        jle     .q
        mov     ecx, 31
.q:     shl     ecx, 8
        add     ecx, [colormaps]
        mov     eax, r8d
        shl     eax, 7
        add     eax, ebx
        mov     [zlight+rax*4], ecx
        inc     ebx
        cmp     ebx, R_MAXLIGHTZ
        jl      .lj
        inc     r8d
        cmp     r8d, R_LIGHTLEVELS
        jl      .li
        pop     rbx
        ret

; R_SetViewSize(blocks, detail)
R_SetViewSize:
        mov     dword [setsizeneeded], 1
        mov     [setblocks], edi
        mov     [setdetail], esi
        ret

; R_InitBuffer(width, height)
R_InitBuffer:
        xor     eax, eax
        xor     ecx, ecx
        cmp     edi, SCREENWIDTH
        je      .full
        mov     eax, SCREENWIDTH
        sub     eax, edi
        shr     eax, 1
        mov     ecx, SCREENHEIGHT-R_SBARHEIGHT
        sub     ecx, esi
        sar     ecx, 1
.full:  mov     [viewwindowx], eax
        mov     [viewwindowy], ecx
        xor     edx, edx
.c:     lea     r8d, [rax+rdx]
        mov     [columnofs+rdx*4], r8d
        inc     edx
        cmp     edx, edi
        jl      .c
        xor     edx, edx
.y:     lea     r8d, [rcx+rdx]
        imul    r8d, r8d, SCREENWIDTH
        mov     [ylookup+rdx*4], r8d
        inc     edx
        cmp     edx, esi
        jl      .y
        ret

; R_ExecuteSetViewSize
R_ExecuteSetViewSize:
        push    rbx
        push    r12
        push    r13
        mov     dword [setsizeneeded], 0
        mov     eax, [setblocks]
        cmp     eax, 11
        jne     .small
        mov     dword [scaledviewwidth], SCREENWIDTH
        mov     dword [viewheight], SCREENHEIGHT
        jmp     .sized
.small: mov     ecx, eax
        shl     ecx, 5
        mov     [scaledviewwidth], ecx
        imul    eax, eax, 168
        cdq
        mov     ecx, 10
        idiv    ecx
        and     eax, ~7
        mov     [viewheight], eax
.sized: mov     ecx, [setdetail]
        mov     [detailshift], ecx
        mov     eax, [scaledviewwidth]
        sar     eax, cl
        mov     [viewwidth], eax
        mov     edx, eax
        sar     edx, 1
        mov     [centerx], edx
        shl     edx, 16
        mov     [centerxfrac], edx
        mov     [projection], edx
        mov     edx, [viewheight]
        sar     edx, 1
        mov     [centery], edx
        shl     edx, 16
        mov     [centeryfrac], edx
        test    ecx, ecx
        jnz     .low
        mov     dword [colfunc], R_DrawColumn
        mov     dword [basecolfunc], R_DrawColumn
        mov     dword [fuzzcolfunc], R_DrawFuzzColumn
        mov     dword [transcolfunc], R_DrawTranslatedColumn
        mov     dword [spanfunc], R_DrawSpan
        mov     dword [r_colfunclow], 0
        jmp     .fn
.low:   mov     dword [colfunc], R_DrawColumnLow
        mov     dword [basecolfunc], R_DrawColumnLow
        mov     dword [fuzzcolfunc], R_DrawFuzzColumnLow
        mov     dword [transcolfunc], R_DrawTranslatedColumnLow
        mov     dword [spanfunc], R_DrawSpanLow
        mov     dword [r_colfunclow], 1
.fn:    mov     edi, [scaledviewwidth]
        mov     esi, [viewheight]
        call    R_InitBuffer
        call    R_InitTextureMapping
        ; psprite scales
        mov     eax, [viewwidth]
        shl     eax, 16
        cdq
        mov     ecx, SCREENWIDTH
        idiv    ecx
        mov     [pspritescale], eax
        mov     eax, SCREENWIDTH*FRACUNIT
        cdq
        idiv    dword [viewwidth]
        mov     [pspriteiscale], eax
        ; screenheightarray / negonearray
        xor     ecx, ecx
        mov     eax, [viewheight]
.sh:    mov     [screenheightarray+rcx*2], ax
        mov     word [negonearray+rcx*2], -1
        inc     ecx
        cmp     ecx, SCREENWIDTH
        jl      .sh
        ; yslope
        xor     ebx, ebx
.ys:    mov     eax, [viewheight]
        sar     eax, 1
        mov     ecx, ebx
        sub     ecx, eax
        shl     ecx, 16
        add     ecx, FRACUNIT/2
        mov     eax, ecx
        neg     eax
        cmovs   eax, ecx
        mov     esi, eax
        mov     eax, [viewwidth]
        mov     ecx, [detailshift]
        shl     eax, cl
        cdq
        mov     ecx, 2
        idiv    ecx
        shl     eax, 16
        mov     edi, eax
        call    FixedDiv
        mov     [yslope+rbx*4], eax
        inc     ebx
        cmp     ebx, [viewheight]
        jl      .ys
        ; distscale
        xor     ebx, ebx
.dsl:   mov     eax, [xtoviewangle+rbx*4]
        shr     eax, ANGLETOFINESHIFT
        mov     ecx, [finecosine+rax*4]
        mov     eax, ecx
        neg     eax
        cmovs   eax, ecx
        mov     esi, eax
        mov     edi, FRACUNIT
        call    FixedDiv
        mov     [distscale+rbx*4], eax
        inc     ebx
        cmp     ebx, [viewwidth]
        jl      .dsl
        ; scalelight
        mov     eax, [viewwidth]
        mov     ecx, [detailshift]
        shl     eax, cl
        mov     r13d, eax                    ; viewwidth<<detailshift
        xor     r12d, r12d                   ; i
.sli:   mov     r8d, 15
        sub     r8d, r12d
        shl     r8d, 2                       ; startmap
        xor     ebx, ebx
.slj:   imul    eax, ebx, SCREENWIDTH
        cdq
        idiv    r13d
        sar     eax, 1                       ; /DISTMAP (positive)
        mov     ecx, r8d
        sub     ecx, eax
        jge     .s1
        xor     ecx, ecx
.s1:    cmp     ecx, 31
        jle     .s2
        mov     ecx, 31
.s2:    shl     ecx, 8
        add     ecx, [colormaps]
        imul    eax, r12d, R_MAXLIGHTSCALE
        add     eax, ebx
        mov     [scalelight+rax*4], ecx
        inc     ebx
        cmp     ebx, R_MAXLIGHTSCALE
        jl      .slj
        inc     r12d
        cmp     r12d, R_LIGHTLEVELS
        jl      .sli
        pop     r13
        pop     r12
        pop     rbx
        ret

; R_Init
R_Init:
        call    R_InitData
        call    R_InitLightTables
        call    R_InitSkyMap
        call    R_InitTranslationTables
        mov     rdi, sprnames
        call    R_InitSprites
        mov     rdi, r_str_skyflat
        call    R_FlatNumForName
        mov     [skyflatnum], eax
        mov     edi, [screenblocks]
        mov     esi, [detailLevel]
        call    R_SetViewSize
        ; make the view variables valid early (D_Display executes it again)
        mov     eax, [setblocks]
        sub     eax, 3
        cmp     eax, 8
        ja      .noexec
        cmp     dword [setdetail], 1
        ja      .noexec
        call    R_ExecuteSetViewSize
        mov     dword [setsizeneeded], 1
.noexec:
        mov     dword [framecount], 0
        ret

; R_SetupFrame(rdi = player)
R_SetupFrame:
        mov     [viewplayer], edi
        mov     eax, [rdi+player.mo]
        mov     ecx, [rax+mobj.x]
        mov     [viewx], ecx
        mov     ecx, [rax+mobj.y]
        mov     [viewy], ecx
        mov     ecx, [rax+mobj.angle]
        add     ecx, [viewangleoffset]
        mov     [viewangle], ecx
        mov     eax, [rdi+player.extralight]
        mov     [extralight], eax
        mov     eax, [rdi+player.viewz]
        mov     [viewz], eax
        shr     ecx, ANGLETOFINESHIFT
        mov     eax, [finesine+rcx*4]
        mov     [viewsin], eax
        mov     eax, [finecosine+rcx*4]
        mov     [viewcos], eax
        mov     dword [sscount], 0
        mov     eax, [rdi+player.fixedcolormap]
        test    eax, eax
        jz      .nofix
        shl     eax, 8
        add     eax, [colormaps]
        mov     [fixedcolormap], eax
        mov     dword [walllights], scalelightfixed
        xor     ecx, ecx
.f:     mov     [scalelightfixed+rcx*4], eax
        inc     ecx
        cmp     ecx, R_MAXLIGHTSCALE
        jl      .f
        jmp     .done
.nofix: mov     dword [fixedcolormap], 0
.done:  inc     dword [framecount]
        inc     dword [validcount]
        ret

; R_RenderPlayerView(rdi = player)
R_RenderPlayerView:
        call    R_SetupFrame
        call    R_ClearClipSegs
        call    R_ClearDrawSegs
        call    R_ClearPlanes
        call    R_ClearSprites
        mov     edi, [numnodes]
        dec     edi
        call    R_RenderBSPNode
        call    R_DrawPlanes
        call    R_DrawMasked
        ret

; R_PrecacheLevel: everything is in memory already
R_PrecacheLevel:
        ret

; r_ErrorName(rdi = prefix zstring, rsi = name (up to 8 chars) or 0): fatal
r_ErrorName:
        mov     rdx, r_errbuf
.c1:    mov     al, [rdi]
        test    al, al
        jz      .c2
        mov     [rdx], al
        inc     rdi
        inc     rdx
        jmp     .c1
.c2:    test    rsi, rsi
        jz      .end
        mov     ecx, 8
.c3:    mov     al, [rsi]
        test    al, al
        jz      .end
        mov     [rdx], al
        inc     rsi
        inc     rdx
        dec     ecx
        jnz     .c3
.end:   mov     byte [rdx], 0
        mov     rdi, r_errbuf
        call    I_Error
