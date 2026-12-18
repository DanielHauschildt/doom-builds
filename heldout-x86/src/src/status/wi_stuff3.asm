; ===========================================================================
; wi_stuff3.asm - intermission drawing. Spec 10 §5.3-5.7.
; ===========================================================================

%define WI_FB 0

section .text

; wi_drawc(y, patch): centered at y
wi_drawc:
    mov eax, [esp+8]
    movzx ecx, word [eax + patch_t.width]
    mov edx, SCREENWIDTH
    sub edx, ecx
    sar edx, 1
    ccall V_DrawPatch, edx, dword [esp+12], WI_FB, eax
    ret

; WI_drawLF: "finished" - spec 10 §5.3
wi_drawLF:
    push ebx
    mov ebx, 2
    mov ecx, [wi_wbs]
    mov eax, [ecx + wbstartstruct_t.last]
    cmp dword [gamemode], commercial
    jne .nm
    cmp eax, 32
    je .f
    jl .nm
    ccall I_Error, wi_s_bigmap
.nm: ccall wi_lname, eax
    push eax
    ccall wi_drawc, ebx, eax
    pop eax
    movzx eax, word [eax + patch_t.height]
    imul eax, 5
    sar eax, 2
    add ebx, eax
.f: ccall wi_drawc, ebx, dword [wi_finished]
    pop ebx
    ret

; WI_drawEL: "entering"
wi_drawEL:
    push ebx
    ccall wi_drawc, 2, dword [wi_entering]
    mov ecx, [wi_wbs]
    ccall wi_lname, dword [ecx + wbstartstruct_t.next]
    mov ebx, eax
    movzx eax, word [eax + patch_t.height]
    imul eax, 5
    sar eax, 2
    add eax, 2
    ccall wi_drawc, eax, ebx
    pop ebx
    ret

; wi_fits(n, patch) -> eax = 1 if the patch fits at node n (spec 10 §5.7 step 2)
wi_fits:
    mov ecx, [wi_wbs]
    mov ecx, [ecx + wbstartstruct_t.epsd]
    imul ecx, 18
    add ecx, [esp+4]
    add ecx, [esp+4]
    mov edx, [esp+8]
    xor eax, eax
    test edx, edx
    jz .r
    push ebx
    push esi
    mov ebx, [wi_lnodes + ecx*4]        ; x
    movsx esi, word [edx + patch_t.leftoffset]
    sub ebx, esi                        ; left
    js .no
    movzx esi, word [edx + patch_t.width]
    add ebx, esi
    cmp ebx, SCREENWIDTH
    jge .no
    mov ebx, [wi_lnodes + ecx*4 + 4]
    movsx esi, word [edx + patch_t.topoffset]
    sub ebx, esi
    js .no
    movzx esi, word [edx + patch_t.height]
    add ebx, esi
    cmp ebx, SCREENHEIGHT
    jge .no
    mov eax, 1
.no: pop esi
    pop ebx
.r: ret

; wi_drawAt(n, patch)
wi_drawAt:
    mov ecx, [wi_wbs]
    mov ecx, [ecx + wbstartstruct_t.epsd]
    imul ecx, 18
    add ecx, [esp+4]
    add ecx, [esp+4]
    ccall V_DrawPatch, dword [wi_lnodes + ecx*4], dword [wi_lnodes + ecx*4 + 4], WI_FB, dword [esp+8]
    ret

; wi_drawSplat(n)
wi_drawSplat:
    ccall wi_fits, dword [esp+8], dword [wi_splat]
    test eax, eax
    jz .r
    ccall wi_drawAt, dword [esp+8], dword [wi_splat]
.r: ret

; wi_drawYah(n): wiurh0 if it fits, else wiurh1, else nothing
wi_drawYah:
    ccall wi_fits, dword [esp+8], dword [wi_yah]
    test eax, eax
    jz .t1
    ccall wi_drawAt, dword [esp+8], dword [wi_yah]
    ret
.t1: ccall wi_fits, dword [esp+8], dword [wi_yah+4]
    test eax, eax
    jz .r
    ccall wi_drawAt, dword [esp+8], dword [wi_yah+4]
.r: ret

; background and animations
wi_drawBack:
    push ebx
    push esi
    ccall V_DrawPatch, 0, 0, WI_FB, dword [wi_bg]
    cmp dword [gamemode], commercial
    je .r
    mov eax, [wi_wbs]
    mov eax, [eax + wbstartstruct_t.epsd]
    cmp eax, 2
    ja .r
    mov esi, [wi_animtab + eax*4]
    mov ebx, [wi_numanims + eax*4]
.l: mov eax, [esi + wi_anim_t.ctr]
    test eax, eax
    js .n
    ccall V_DrawPatch, dword [esi + wi_anim_t.x], dword [esi + wi_anim_t.y], WI_FB, dword [esi + wi_anim_t.p + eax*4]
.n: add esi, wi_anim_t_size
    dec ebx
    jnz .l
.r: pop esi
    pop ebx
    ret

; wi_drawNum(x, y, n, digits) -> eax = new x
wi_drawNum:
    PROLOGUE 4
    mov eax, [wi_num]
    movzx eax, word [eax + patch_t.width]
    mov [ebp-4], eax                ; fontwidth
    mov ebx, [ebp+16]               ; n
    mov edi, [ebp+20]               ; digits
    test edi, edi
    jns .dg
    mov edi, 1
    test ebx, ebx
    jz .dg
    xor edi, edi
    mov eax, ebx
    mov ecx, 10
.cnt: test eax, eax
    jz .dg
    cdq
    idiv ecx
    inc edi
    jmp .cnt
.dg: xor esi, esi                   ; neg
    test ebx, ebx
    jns .p
    mov esi, 1
    neg ebx
.p: mov eax, [ebp+8]
    cmp ebx, 1994
    je .ret
.l: test edi, edi
    jz .m
    dec edi
    mov eax, [ebp-4]
    sub [ebp+8], eax
    mov eax, ebx
    xor edx, edx
    mov ecx, 10
    div ecx
    mov ebx, eax
    ccall V_DrawPatch, dword [ebp+8], dword [ebp+12], WI_FB, dword [wi_num + edx*4]
    jmp .l
.m: test esi, esi
    jz .x
    sub dword [ebp+8], 8
    mov eax, [wi_minus]
    test eax, eax
    jz .x
    ccall V_DrawPatch, dword [ebp+8], dword [ebp+12], WI_FB, eax
.x: mov eax, [ebp+8]
.ret:
    EPILOGUE

; wi_drawPercent(x, y, p)
wi_drawPercent:
    cmp dword [esp+12], 0
    jl .r
    ccall V_DrawPatch, dword [esp+16], dword [esp+16], WI_FB, dword [wi_percent]
    ccall wi_drawNum, dword [esp+16], dword [esp+16], dword [esp+16], -1
.r: ret

; wi_drawTime(x, y, t)
wi_drawTime:
    PROLOGUE 0
    mov ebx, [ebp+16]               ; t
    test ebx, ebx
    js .r
    cmp ebx, 3599
    jg .sucks
    mov esi, 1                      ; div
.l: mov eax, ebx
    cdq
    idiv esi
    cdq
    mov ecx, 60
    idiv ecx                        ; edx = (t/div)%60
    ccall wi_drawNum, dword [ebp+8], dword [ebp+12], edx, 2
    mov ecx, [wi_colon]
    movzx ecx, word [ecx + patch_t.width]
    sub eax, ecx
    mov [ebp+8], eax
    imul esi, esi, 60
    cmp esi, 60
    je .col
    mov eax, ebx
    cdq
    idiv esi
    test eax, eax
    jz .nc
.col: ccall V_DrawPatch, dword [ebp+8], dword [ebp+12], WI_FB, dword [wi_colon]
.nc: mov eax, ebx
    cdq
    idiv esi
    test eax, eax
    jnz .l
    jmp .r
.sucks:
    mov eax, [wi_sucks]
    movzx ecx, word [eax + patch_t.width]
    mov edx, [ebp+8]
    sub edx, ecx
    ccall V_DrawPatch, edx, dword [ebp+12], WI_FB, eax
.r: EPILOGUE

; single player - spec 10 §5.4
wi_drawStats:
    PROLOGUE 0
    mov eax, [wi_num]
    movzx ebx, word [eax + patch_t.height]
    imul ebx, 3
    sar ebx, 1                      ; lh
    call wi_drawBack
    call wi_drawLF
    ccall V_DrawPatch, 50, 50, WI_FB, dword [wi_kills]
    ccall wi_drawPercent, 270, 50, dword [wi_cnt_kills]
    lea esi, [ebx+50]
    ccall V_DrawPatch, 50, esi, WI_FB, dword [wi_items]
    ccall wi_drawPercent, 270, esi, dword [wi_cnt_items]
    add esi, ebx
    ccall V_DrawPatch, 50, esi, WI_FB, dword [wi_sp_secret]
    ccall wi_drawPercent, 270, esi, dword [wi_cnt_secret]
    ccall V_DrawPatch, 16, 168, WI_FB, dword [wi_time]
    ccall wi_drawTime, 144, 168, dword [wi_cnt_time]
    mov eax, [wi_wbs]
    cmp dword [eax + wbstartstruct_t.epsd], 3
    jge .r
    ccall V_DrawPatch, 176, 168, WI_FB, dword [wi_par]
    ccall wi_drawTime, 304, 168, dword [wi_cnt_par]
.r: EPILOGUE

; cooperative - spec 10 §5.5
wi_drawNetgameStats:
    PROLOGUE 8
    mov eax, [wi_star]
    movzx ebx, word [eax + patch_t.width]
    shr ebx, 1
    add ebx, 32                     ; L
    cmp dword [wi_dofrags], 0
    jne .l
    add ebx, 32
.l: call wi_drawBack
    call wi_drawLF
    mov eax, [wi_kills]
    movzx ecx, word [eax + patch_t.width]
    lea edx, [ebx+64]
    sub edx, ecx
    ccall V_DrawPatch, edx, 50, WI_FB, eax
    mov eax, [wi_obj]
    test eax, eax
    jnz .it
    mov eax, [wi_items]
.it: movzx ecx, word [eax + patch_t.width]
    lea edx, [ebx+128]
    sub edx, ecx
    ccall V_DrawPatch, edx, 50, WI_FB, eax
    mov eax, [wi_secret]
    movzx ecx, word [eax + patch_t.width]
    lea edx, [ebx+192]
    sub edx, ecx
    ccall V_DrawPatch, edx, 50, WI_FB, eax
    cmp dword [wi_dofrags], 0
    je .nf
    mov eax, [wi_frags]
    movzx ecx, word [eax + patch_t.width]
    lea edx, [ebx+256]
    sub edx, ecx
    ccall V_DrawPatch, edx, 50, WI_FB, eax
.nf: mov eax, [wi_kills]
    movzx esi, word [eax + patch_t.height]
    add esi, 50                     ; y
    xor edi, edi
.pl: cmp dword [playeringame + edi*4], 0
    je .pn
    mov eax, [wi_p + edi*4]
    movzx ecx, word [eax + patch_t.width]
    mov edx, ebx
    sub edx, ecx
    mov [ebp-4], edx
    ccall V_DrawPatch, edx, esi, WI_FB, eax
    cmp edi, [wi_me]
    jne .nm
    ccall V_DrawPatch, dword [ebp-4], esi, WI_FB, dword [wi_star]
.nm: mov eax, [wi_percent]
    movzx eax, word [eax + patch_t.width]
    mov [ebp-8], eax                ; pwidth
    lea ecx, [esi+10]
    lea edx, [ebx+64]
    sub edx, eax
    ccall wi_drawPercent, edx, ecx, dword [wi_cnt_kills + edi*4]
    lea ecx, [esi+10]
    lea edx, [ebx+128]
    sub edx, [ebp-8]
    ccall wi_drawPercent, edx, ecx, dword [wi_cnt_items + edi*4]
    lea ecx, [esi+10]
    lea edx, [ebx+192]
    sub edx, [ebp-8]
    ccall wi_drawPercent, edx, ecx, dword [wi_cnt_secret + edi*4]
    cmp dword [wi_dofrags], 0
    je .nf2
    lea ecx, [esi+10]
    lea edx, [ebx+256]
    ccall wi_drawNum, edx, ecx, dword [wi_cnt_frags + edi*4], -1
.nf2: add esi, 33
.pn: inc edi
    cmp edi, MAXPLAYERS
    jb .pl
    EPILOGUE

; deathmatch - spec 10 §5.6
wi_drawDeathmatchStats:
    PROLOGUE 8
    call wi_drawBack
    call wi_drawLF
    mov eax, [wi_total]
    movzx ecx, word [eax + patch_t.width]
    shr ecx, 1
    mov edx, 269
    sub edx, ecx
    ccall V_DrawPatch, edx, 45, WI_FB, eax
    ccall V_DrawPatch, 10, 100, WI_FB, dword [wi_killers]
    ccall V_DrawPatch, 5, 50, WI_FB, dword [wi_victims]
    xor edi, edi
.hl: cmp dword [playeringame + edi*4], 0
    je .hn
    mov eax, [wi_p + edi*4]
    movzx ecx, word [eax + patch_t.width]
    shr ecx, 1
    imul ebx, edi, 40
    add ebx, 82
    sub ebx, ecx                    ; column - w/2
    mov esi, 42
    sub esi, ecx                    ; 42 - w/2
    imul ecx, edi, 33
    add ecx, 68
    mov [ebp-4], ecx                ; row
    ccall V_DrawPatch, ebx, 35, WI_FB, eax
    mov eax, [wi_p + edi*4]
    ccall V_DrawPatch, esi, dword [ebp-4], WI_FB, eax
    cmp edi, [wi_me]
    jne .hn
    ccall V_DrawPatch, ebx, 35, WI_FB, dword [wi_bstar]
    ccall V_DrawPatch, esi, dword [ebp-4], WI_FB, dword [wi_star]
.hn: inc edi
    cmp edi, MAXPLAYERS
    jb .hl
    mov eax, [wi_num]
    movzx eax, word [eax + patch_t.width]
    mov [ebp-8], eax                ; w
    xor edi, edi
.rl: cmp dword [playeringame + edi*4], 0
    je .rn
    imul esi, edi, 33
    add esi, 78                     ; y
    xor ebx, ebx
.cl: cmp dword [playeringame + ebx*4], 0
    je .cn
    imul ecx, ebx, 40
    add ecx, 82
    add ecx, [ebp-8]
    lea eax, [edi*4 + ebx]
    ccall wi_drawNum, ecx, esi, dword [wi_dm_frags + eax*4], 2
.cn: inc ebx
    cmp ebx, MAXPLAYERS
    jb .cl
    mov ecx, 269
    add ecx, [ebp-8]
    ccall wi_drawNum, ecx, esi, dword [wi_dm_totals + edi*4], 2
.rn: inc edi
    cmp edi, MAXPLAYERS
    jb .rl
    EPILOGUE

; map and end phase - spec 10 §5.7
wi_drawShowNextLoc:
    PROLOGUE 0
    call wi_drawBack
    cmp dword [gamemode], commercial
    je .el2
    mov esi, [wi_wbs]
    cmp dword [esi + wbstartstruct_t.epsd], 2
    jg .el
    mov edi, [esi + wbstartstruct_t.last]
    cmp edi, 8
    jne .l
    mov edi, [esi + wbstartstruct_t.next]
    dec edi
.l: xor ebx, ebx
.sl: cmp ebx, edi
    jg .sd
    ccall wi_drawSplat, ebx
    inc ebx
    jmp .sl
.sd: cmp dword [esi + wbstartstruct_t.didsecret], 0
    je .ns
    ccall wi_drawSplat, 8
.ns: cmp dword [wi_pointeron], 0
    je .el
    ccall wi_drawYah, dword [esi + wbstartstruct_t.next]
    jmp .el
.el2:
    mov eax, [wi_wbs]
    cmp dword [eax + wbstartstruct_t.next], 30
    je .r
.el: call wi_drawEL
.r: EPILOGUE

; WI_Drawer
FUNC WI_Drawer
    mov eax, [wi_state]
    cmp eax, WI_STATCOUNT
    jne .n1
    cmp dword [deathmatch], 0
    jne wi_drawDeathmatchStats
    cmp dword [netgame], 0
    jne wi_drawNetgameStats
    jmp wi_drawStats
.n1: cmp eax, WI_SHOWNEXTLOC
    je wi_drawShowNextLoc
    mov dword [wi_pointeron], 1
    jmp wi_drawShowNextLoc

section .data
wi_s_bigmap: db "WI_drawLF: map number above 33", 0
section .text
