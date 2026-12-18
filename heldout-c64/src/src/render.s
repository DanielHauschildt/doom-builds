; ---------------------------------------------------------------------------
; render.s -- the 3D view (overlay 2, loaded at $C000)
;
; A simplified Doom renderer for 40 columns x 160 rows: BSP front to back,
; walls by column with ceiling/floor clipping as in R_RenderSegLoop, one
; color per texture / flat, things as colored boxes.  Pixels are painted into
; a column-major buffer in the REU (DMA fills), then turned into characters.
; ---------------------------------------------------------------------------
PIXBUF = $9E0000
VIEWW = 40
VIEWH = 160
.ifndef CLEARCOL
CLEARCOL = 0
.endif

.segment "BSS"
.ifdef TSDBG
ts_bad: .res 4
.endif
r_ct:     .res VIEWW         ; first free row from the top
r_fb:     .res VIEWW         ; rows r_ct .. r_fb-1 are open
r_scl_lo: .res VIEWW         ; scale/256 of the wall that closed the column
r_scl_hi: .res VIEWW
r_solid:  .res 1             ; closed columns
rv_x:     .res 4
rv_y:     .res 4
rv_z:     .res 4
rv_ang:   .res 4
rv_sin:   .res 4
rv_cos:   .res 4
r_node:   .res 2
r_side:   .res 1
r_ss:     .res 2
r_ssb:    .res 6             ; num, first, sector
r_i:      .res 2
r_seg:    .res 2
r_sg:     .res 16            ; seg record
r_v1:     .res 8
r_v2:     .res 8
r_vi:     .res 2
r_vx:     .res 8
r_vc:     .res 6
r_frame:  .res 2
r_a1:     .res 4
r_a2:     .res 4
r_t:      .res 4
r_t2:     .res 4
r_span:   .res 4
r_rwa1:   .res 4             ; rw_angle1
r_x1:     .res 1
r_x2:     .res 1
r_x:      .res 1
r_solidw: .res 1             ; the wall closes its columns
r_fs:     .res 14            ; front sector: floor, ceil, floorpic, ceilpic, light
r_bs:     .res 14            ; back sector
r_sd:     .res 16            ; side record
r_sdid:   .res 2
r_hasback:.res 1
r_mid:    .res 1             ; colors ($ff none)
r_top:    .res 1
r_bot:    .res 1
r_ccol:   .res 1             ; ceiling color
r_fcol:   .res 1             ; floor color
r_mceil:  .res 1             ; markceiling
r_mfloor: .res 1
r_light:  .res 1
r_norm:   .res 4
r_dist:   .res 4
r_scale:  .res 4
r_sstep:  .res 4
r_wt:     .res 4             ; heights (units << 15)
r_wb:     .res 4
r_wh:     .res 4
r_wl:     .res 4
r_tf:     .res 4             ; topfrac, bottomfrac, pixhigh, pixlow (20.12)
r_bf:     .res 4
r_ph:     .res 4
r_pl:     .res 4
r_tst:    .res 4             ; steps
r_bst:    .res 4
r_phs:    .res 4
r_pls:    .res 4
r_yl:     .res 2
r_yh:     .res 2
r_ym:     .res 2
r_p0:     .res 1             ; paint range and color
r_p1:     .res 1
r_col:    .res 1
r_bbox:   .res 8
r_bx:     .res 8             ; x1, y1, x2, y2 (fixed: whole only, built as 32 bit)
r_thing:  .res 2
r_mo:     .res MO_SNEXT+2    ; object record up to the sector link
r_tz:     .res 4
r_tx:     .res 4
r_xs:     .res 4
r_cbuf:   .res VIEWH
col_lo:   .res VIEWW
col_hi:   .res VIEWW
NUMVIS = 24
r_nvis:   .res 1
vis_slo:  .res NUMVIS
vis_shi:  .res NUMVIS
vis_x1:   .res NUMVIS
vis_x2:   .res NUMVIS
vis_y1:   .res NUMVIS
vis_y2:   .res NUMVIS
vis_col:  .res NUMVIS
vis_done: .res NUMVIS
SECBITS = icf0               ; 2048 bits: sector things already added

.segment "OVL2"

bit_tab: .byte 1,2,4,8,16,32,64,128
; darker color for dim sectors
dark_tab: .byte 0,15,9,14,6,11,0,8,9,11,2,11,11,5,6,12
clipangle: .dword $20080000
clip2:     .dword $40100000
c_8000:    .dword 80<<12
c_fff:     .dword $fff
c_proj:    .dword VIEWW/2*FRACUNIT
c_minz:    .dword 4*FRACUNIT
c_ang90:   .dword ANG90

render_view:
        INC16 r_frame
        ISZ16 r_frame
        bne :+
        INC16 r_frame
:
        ; ---- view
        OGET rv_x, pl_mo, MO_X, 8
        OGET rv_ang, pl_mo, MO_ANGLE, 4
        MOV32 rv_z, pl_viewz
        ; before the player's first tic the eye height holds the mark 1:
        ; show the view from the standing eye height instead
        lda rv_z+3
        ora rv_z+2
        ora rv_z+1
        bne :+
        OGET rv_z, pl_mo, MO_Z, 4
        ADD32 rv_z, rv_z, pl_viewheight
:
        MOV32 ma, rv_ang
        jsr angle_to_fine
        jsr fine_sincos
        MOV32 rv_sin, fsin
        MOV32 rv_cos, fcos
        MOV32 px, rv_x
        MOV32 py, rv_y
        ; ---- columns
        lda #0
        sta r_t
        sta r_t+1
        tax
:       lda r_t
        sta col_lo,x
        clc
        adc #<VIEWH
        sta r_t
        lda r_t+1
        sta col_hi,x
        adc #0
        sta r_t+1
        inx
        cpx #VIEWW
        bne :-
        ldx #VIEWW-1
:       lda #0
        sta r_ct,x
        sta r_scl_lo,x
        sta r_scl_hi,x
        lda #VIEWH
        sta r_fb,x
        dex
        bpl :-
        lda #0
        sta r_solid
        sta r_nvis
        tax
:       sta SECBITS,x
        inx
        bne :-
        ; ---- clear the pixel buffer (black)
        lda #CLEARCOL
        sta r_col
        sta REU_RL
        sta REU_RM
        lda #<(PIXBUF >> 16)
        sta REU_RB
        lda #<(VIEWW*VIEWH)
        sta REU_LENL
        lda #>(VIEWW*VIEWH)
        sta REU_LENH
        jsr fill_go
        ; ---- walk the BSP tree
        ISZ16 numnodes
        bne :+
        LDI16 r_node, $8000
        jmp :++
:       SUB16 r_node, numnodes, one16
:       jmp bsp

; ---------------------------------------------------------------------------
; BSP traversal (R_RenderBSPNode)
; ---------------------------------------------------------------------------
bsp:
        lda r_solid
        cmp #VIEWW
        bcc :+
        rts
:       lda r_node+1
        bpl :+
        jmp subsector
:       RGET nd_buf, T_NODE, r_node, 0, 28
        jsr node_side
        sta r_side
        PUSHV r_node, 3
        lda r_side
        asl
        tax
        lda nd_buf+ND_CHILD,x
        sta r_node
        lda nd_buf+ND_CHILD+1,x
        sta r_node+1
        jsr bsp
        POPV r_node, 3
        RGET nd_buf, T_NODE, r_node, 0, 28
        ; bbox of the back side
        lda r_side
        eor #1
        sta r_side
        asl
        asl
        asl
        tax
        ldy #0
:       lda nd_buf+ND_BBOX,x
        sta r_bbox,y
        inx
        iny
        cpy #8
        bne :-
        jsr check_bbox
        bcs :+
        rts
:       lda r_side
        asl
        tax
        lda nd_buf+ND_CHILD,x
        sta r_node
        lda nd_buf+ND_CHILD+1,x
        sta r_node+1
        jmp bsp

; checkcoord[boxpos]: x1, y1, x2, y2 as bbox indices (0 top 1 bottom 2 left 3 right)
checkcoord:
        .byte 3,0,2,1, 3,0,2,0, 3,1,2,0, 0,0,0,0
        .byte 2,0,2,1, 0,0,0,0, 3,1,3,0, 0,0,0,0
        .byte 2,0,3,1, 2,1,3,1, 2,1,3,0, 0,0,0,0

; carry set if some part of r_bbox (int16 top, bottom, left, right) may be seen
check_bbox:
        ; boxx
        ITOF16 r_t, r_bbox+4            ; left
        ldx #0
        BLE32 rv_x, r_t, @bx
        ITOF16 r_t, r_bbox+6            ; right
        ldx #1
        BLT32 rv_x, r_t, @bx
        ldx #2
@bx:    stx r_x1
        ITOF16 r_t, r_bbox              ; top
        ldx #0
        BGE32 rv_y, r_t, @by
        ITOF16 r_t, r_bbox+2            ; bottom
        ldx #4
        BGT32 rv_y, r_t, @by
        ldx #8
@by:    txa
        clc
        adc r_x1
        cmp #5
        bne :+
        sec
        rts
:       asl
        asl
        tax
        ; corner 1
        ldy checkcoord,x
        jsr bb_coord
        MOV16 r_bx, r_t
        ldy checkcoord+1,x
        jsr bb_coord
        MOV16 r_bx+2, r_t
        ldy checkcoord+2,x
        jsr bb_coord
        MOV16 r_bx+4, r_t
        ldy checkcoord+3,x
        jsr bb_coord
        MOV16 r_bx+6, r_t
        ITOF16 r_t, r_bx
        SUB32 ang_x, r_t, rv_x
        ITOF16 r_t, r_bx+2
        SUB32 ang_y, r_t, rv_y
        jsr point_to_angle
        SUB32 r_a1, ang_r, rv_ang
        ITOF16 r_t, r_bx+4
        SUB32 ang_x, r_t, rv_x
        ITOF16 r_t, r_bx+6
        SUB32 ang_y, r_t, rv_y
        jsr point_to_angle
        SUB32 r_a2, ang_r, rv_ang
        SUB32 r_span, r_a1, r_a2
        lda r_span+3
        bpl :+
        sec                     ; span >= ANG180: the viewer is inside
        rts
:       jsr clip_angles
        bcs :+
        rts
:       ; any open column in x1 .. x2-1?
        ldx r_x1
@c:     cpx r_x2
        bcs @no
        lda r_ct,x
        cmp r_fb,x
        bcc @yes
        inx
        bne @c
@no:    clc
        rts
@yes:   sec
        rts
bb_coord:
        tya
        asl
        tay
        lda r_bbox,y
        sta r_t
        lda r_bbox+1,y
        sta r_t+1
        rts

; clip r_a1/r_a2 (relative angles, span in r_span) to the field of view and
; get the columns r_x1, r_x2.  Carry clear: not visible.
clip_angles:
        ADD32 r_t, r_a1, clipangle
        UCMP32 clip2, r_t
        bcs @a2                 ; tspan <= 2*clip
        SUB32 r_t, r_t, clip2
        UCMP32 r_t, r_span
        bcc :+
        clc
        rts
:       MOV32 r_a1, clipangle
@a2:    SUB32 r_t, clipangle, r_a2
        UCMP32 clip2, r_t
        bcs @x
        SUB32 r_t, r_t, clip2
        UCMP32 r_t, r_span
        bcc :+
        clc
        rts
:       NEGTO32 r_a2, clipangle
@x:     ADD32 r_t, r_a1, c_ang90
        jsr ang_col
        sta r_x1
        ADD32 r_t, r_a2, c_ang90
        jsr ang_col
        sta r_x2
        cmp r_x1
        bne :+
        clc
        rts
:       sec
        rts
; A = viewangletox[r_t >> 19]
ang_col:
        lda r_t+3
        sta r_t2+1
        lda r_t+2
        ldx #3
:       lsr r_t2+1
        ror a
        dex
        bne :-
        sta r_t2
        RGET r_t2+2, T_VA2X, r_t2, 0, 1
        lda r_t2+2
        rts

; ---------------------------------------------------------------------------
; a subsector: things of its sector, then its segs
; ---------------------------------------------------------------------------
subsector:
        lda r_node+1
        and #$7f
        sta r_ss+1
        lda r_node
        sta r_ss
        RGET r_ssb, T_SSEC, r_ss, 0, 6
        ; things, once per sector
        lda r_ssb+5
        sta r_t+1
        lda r_ssb+4
        sta r_t
        and #7
        tax
        lsr r_t+1
        ror r_t
        lsr r_t+1
        ror r_t
        lsr r_t+1
        ror r_t
        ldy r_t
        lda SECBITS,y
        and bit_tab,x
        bne :+
        lda SECBITS,y
        ora bit_tab,x
        sta SECBITS,y
        jsr add_sprites
:       ; segs
        MOV16 r_seg, r_ssb+2
        MOV16 r_i, r_ssb
@l:     ISZ16 r_i
        beq @d
        jsr add_line
        INC16 r_seg
        DEC16 r_i
        jmp @l
@d:     rts

; ---------------------------------------------------------------------------
; R_AddLine
; ---------------------------------------------------------------------------
add_line:
        RGET r_sg, T_SEG, r_seg, 0, 16
        ; the viewer must be on the seg's front side
        RGET LB, T_LINE, r_sg+SG_LINE, 0, 24
        jsr point_on_line_side
        cmp r_sg+SG_SIDE
        beq :+
        rts
:       RGET r_v1, T_VERT, r_sg+SG_V1, 0, 8
        RGET r_v2, T_VERT, r_sg+SG_V2, 0, 8
        MOV16 r_vi, r_sg+SG_V1
        MOV32 r_vx, r_v1
        MOV32 r_vx+4, r_v1+4
        jsr vert_angle
        MOV32 r_a1, ang_r
        MOV16 r_vi, r_sg+SG_V2
        MOV32 r_vx, r_v2
        MOV32 r_vx+4, r_v2+4
        jsr vert_angle
        MOV32 r_a2, ang_r
        SUB32 r_span, r_a1, r_a2
        lda r_span+3
        bpl :+
        rts                     ; back side
:       MOV32 r_rwa1, r_a1
        SUB32 r_a1, r_a1, rv_ang
        SUB32 r_a2, r_a2, rv_ang
        jsr clip_angles
        bcs :+
        rts
:       ; sectors
        RGET r_fs, T_SEC, r_sg+SG_FRONT, 0, 14
        lda #0
        sta r_hasback
        sta r_solidw
        lda r_sg+SG_BACK+1
        bmi @solid
        inc r_hasback
        RGET r_bs, T_SEC, r_sg+SG_BACK, 0, 14
        ; closed door?
        SCMP32 r_fs+SC_FLOOR, r_bs+SC_CEIL      ; backceil <= frontfloor
        bpl @solid
        SCMP32 r_bs+SC_FLOOR, r_fs+SC_CEIL      ; backfloor >= frontceil
        bpl @solid
        EQ32 r_bs+SC_CEIL, r_fs+SC_CEIL
        bne @pass
        EQ32 r_bs+SC_FLOOR, r_fs+SC_FLOOR
        bne @pass
        ; same heights: an empty line unless pictures / light / middle texture differ
        lda r_bs+SC_CEILPIC
        cmp r_fs+SC_CEILPIC
        bne @pass
        lda r_bs+SC_FLOORPIC
        cmp r_fs+SC_FLOORPIC
        bne @pass
        lda r_bs+SC_LIGHT
        cmp r_fs+SC_LIGHT
        bne @pass
        jsr load_side
        lda r_sd+SD_MID
        ora r_sd+SD_MID+1
        bne @pass2
        rts
@solid: inc r_solidw
@pass:  jsr load_side
@pass2: jmp store_wall

; ang_r = angle of vertex r_vi (coordinates r_vx) seen from the viewer, cached per frame
vert_angle:
        RGET r_vc, T_VANG, r_vi, 0, 6
        EQ16 r_vc, r_frame
        bne :+
        MOV32 ang_r, r_vc+2
        rts
:       SUB32 ang_x, r_vx, rv_x
        SUB32 ang_y, r_vx+4, rv_y
        jsr point_to_angle
        MOV16 r_vc, r_frame
        MOV32 r_vc+2, ang_r
        RPUT T_VANG, r_vi, 0, 6, r_vc
        rts

load_side:
        lda r_sg+SG_SIDE
        asl
        clc
        adc #LN_SIDE0
        sta @f
        lda r_sg+SG_LINE
        ldx r_sg+SG_LINE+1
        jsr rget
        .byte T_LINE
@f:     .byte LN_SIDE0, 2
        .word r_sdid
        RGET r_sd, T_SIDE, r_sdid, 0, 16
        rts

; colors
tex_color:                      ; A/X texture number -> A color, or $ff for none
        cmp #0
        bne :+
        cpx #0
        bne :+
        lda #$ff
        rts
:       RGETAX r_t2, T_TEXCOL, 0, 1
        lda r_t2
        jmp shade
flat_color:                     ; A/X flat number -> A color
        cmp #<SKYFLATNUM
        bne :+
        cpx #>SKYFLATNUM
        bne :+
        lda #14
        rts
:       RGETAX r_t2, T_FLATCOL, 0, 1
        lda r_t2
shade:  ldx r_light
        cpx #128
        bcs :+
        tax
        lda dark_tab,x
:       rts

; ---------------------------------------------------------------------------
; R_StoreWallRange for columns r_x1 .. r_x2-1
; ---------------------------------------------------------------------------
store_wall:
        dec r_x2
        lda r_fs+SC_LIGHT
        sta r_light
        lda r_fs+SC_LIGHT+1
        beq :+
        lda #255
        sta r_light
:       ; distance
        lda r_sg+SG_ANGLE
        sta r_norm+2
        lda r_sg+SG_ANGLE+1
        clc
        adc #$40                ; + ANG90
        sta r_norm+3
        lda #0
        sta r_norm
        sta r_norm+1
        ; distance to the seg's line: |(view - v1) . (cos, sin)(normal)|
        MOV32 ma, r_norm
        jsr angle_to_fine
        jsr fine_sincos
        SUB32 r_t, rv_x, r_v1
        FMUL r_dist, r_t, fcos
        SUB32 r_t, rv_y, r_v1+4
        FMUL r_t, r_t, fsin
        ADD32 r_dist, r_dist, r_t
        lda r_dist+3
        bpl :+
        NEG32 r_dist
:
        ; scales
        ldx r_x1
        jsr scale_at
        MOV32 r_scale, r_t
        CLR32 r_sstep
        lda r_x2
        cmp r_x1
        beq @one
        ldx r_x2
        jsr scale_at
        SUB32 ma, r_t, r_scale
        sec
        lda r_x2
        sbc r_x1
        sta mb
        lda #0
        sta mb+1
        sta mb+2
        sta mb+3
        jsr idiv32
        MOV32 r_sstep, mr
@one:   ; heights
        SUB32 r_wt, r_fs+SC_CEIL, rv_z
        SUB32 r_wb, r_fs+SC_FLOOR, rv_z
        lda #$ff
        sta r_mid
        sta r_top
        sta r_bot
        lda r_hasback
        jeq @onesided
        lda r_solidw
        jne @onesided2
        SUB32 r_wh, r_bs+SC_CEIL, rv_z
        SUB32 r_wl, r_bs+SC_FLOOR, rv_z
        ; sky hack
        lda r_fs+SC_CEILPIC
        cmp #<SKYFLATNUM
        bne :+
        lda r_bs+SC_CEILPIC
        cmp #<SKYFLATNUM
        bne :+
        MOV32 r_wt, r_wh
:       ; marks
        lda #0
        sta r_mfloor
        sta r_mceil
        EQ32 r_wl, r_wb
        bne @mf
        lda r_bs+SC_FLOORPIC
        cmp r_fs+SC_FLOORPIC
        bne @mf
        lda r_bs+SC_LIGHT
        cmp r_fs+SC_LIGHT
        beq :+
@mf:    inc r_mfloor
:       EQ32 r_wh, r_wt
        bne @mc
        lda r_bs+SC_CEILPIC
        cmp r_fs+SC_CEILPIC
        bne @mc
        lda r_bs+SC_LIGHT
        cmp r_fs+SC_LIGHT
        beq :+
@mc:    inc r_mceil
:       ; upper and lower walls
        BGE32 r_wh, r_wt, :+
        lda r_sd+SD_TOP
        ldx r_sd+SD_TOP+1
        jsr tex_color
        sta r_top
        cmp #$ff
        bne :+
        lda #11                 ; missing texture: grey
        jsr shade
        sta r_top
:       BLE32 r_wl, r_wb, :+
        lda r_sd+SD_BOTTOM
        ldx r_sd+SD_BOTTOM+1
        jsr tex_color
        sta r_bot
        cmp #$ff
        bne :+
        lda #11
        jsr shade
        sta r_bot
:       jmp @marks
@onesided2:
        ; closed door: draw as a wall with the upper or lower texture
        lda r_sd+SD_TOP
        ldx r_sd+SD_TOP+1
        jsr tex_color
        cmp #$ff
        bne :+
        lda r_sd+SD_BOTTOM
        ldx r_sd+SD_BOTTOM+1
        jsr tex_color
        cmp #$ff
        bne :+
        lda #12
:       sta r_mid
        jmp @both
@onesided:
        lda r_sd+SD_MID
        ldx r_sd+SD_MID+1
        jsr tex_color
        cmp #$ff
        bne :+
        lda #12
:       sta r_mid
        lda #1
        sta r_solidw
@both:  lda #1
        sta r_mceil
        sta r_mfloor
@marks: ; planes above / below the eye can't be seen
        BLT32 r_fs+SC_FLOOR, rv_z, :+
        lda #0
        sta r_mfloor
:       BGT32 r_fs+SC_CEIL, rv_z, :+
        lda r_fs+SC_CEILPIC
        cmp #<SKYFLATNUM
        beq :+
        lda #0
        sta r_mceil
:       ; plane colors
        lda r_fs+SC_CEILPIC
        ldx r_fs+SC_CEILPIC+1
        jsr flat_color
        sta r_ccol
        lda r_fs+SC_FLOORPIC
        ldx r_fs+SC_FLOORPIC+1
        jsr flat_color
        sta r_fcol
        ; fractions (units << 15 for 8 rows per column width)
        ASR32 r_wt
        ASR32 r_wb
        ASR32 r_wh
        ASR32 r_wl
        FMUL r_t, r_wt, r_scale
        SUB32 r_tf, c_8000, r_t
        FMUL r_t, r_sstep, r_wt
        NEGTO32 r_tst, r_t
        FMUL r_t, r_wb, r_scale
        SUB32 r_bf, c_8000, r_t
        FMUL r_t, r_sstep, r_wb
        NEGTO32 r_bst, r_t
        lda r_top
        cmp #$ff
        beq :+
        FMUL r_t, r_wh, r_scale
        SUB32 r_ph, c_8000, r_t
        FMUL r_t, r_sstep, r_wh
        NEGTO32 r_phs, r_t
:       lda r_bot
        cmp #$ff
        beq :+
        FMUL r_t, r_wl, r_scale
        SUB32 r_pl, c_8000, r_t
        FMUL r_t, r_sstep, r_wl
        NEGTO32 r_pls, r_t
:       ; columns
        lda r_x1
        sta r_x
@col:   ldx r_x
        lda r_ct,x
        cmp r_fb,x
        bcs @next
        jsr seg_column
@next:  lda r_x
        cmp r_x2
        beq @done
        inc r_x
        ADD32 r_scale, r_scale, r_sstep
        ADD32 r_tf, r_tf, r_tst
        ADD32 r_bf, r_bf, r_bst
        ADD32 r_ph, r_ph, r_phs
        ADD32 r_pl, r_pl, r_pls
        jmp @col
@done:  rts

; r_t = R_ScaleFromGlobalAngle(viewangle + xtoviewangle[X])
scale_at:
        txa
        asl
        asl
        tax
        ldy #0
:       lda x2va,x
        sta r_t,y
        inx
        iny
        cpy #4
        bne :-
        ; anglea = ANG90 + xtoviewangle ; angleb = ANG90 + visangle - normal
        ADD32 r_t2, r_t, rv_ang         ; visangle
        ADD32 ma, r_t, c_ang90
        jsr angle_to_fine
        jsr fine_sin
        MOV32 r_xs, fsin                ; sinea
        ADD32 ma, r_t2, c_ang90
        SUB32 ma, ma, r_norm
        jsr angle_to_fine
        jsr fine_sin                    ; sineb
        FMUL r_t, c_proj, fsin          ; num
        FMUL r_t2, r_dist, r_xs         ; den
        ; if den > num >> 16
        lda r_t+3
        sta ma
        lda #0
        sta ma+1
        sta ma+2
        sta ma+3
        lda r_t+3
        bpl :+
        lda #$ff
        sta ma+1
        sta ma+2
        sta ma+3
:       BLE32 r_t2, ma, @max
        FDIV r_t, r_t, r_t2
        UCMPI32 r_t, 64*FRACUNIT+1
        bcs @max
        UCMPI32 r_t, 256
        bcs :+
        LDI32 r_t, 256
:       rts
@max:   LDI32 r_t, 64*FRACUNIT
        rts

; ---------------------------------------------------------------------------
; one column of a wall (R_RenderSegLoop), column r_x (X) is open
; ---------------------------------------------------------------------------
; A = clamp(16 bit signed r_t2) to 0..160
clamp_row:
        lda r_t2+1
        bmi @z
        bne @m
        lda r_t2
        cmp #VIEWH+1
        bcs @m
        rts
@z:     lda #0
        rts
@m:     lda #VIEWH
        rts
; r_t2 (16 bit) = (r_t >> 12)
sh12:   lda r_t+1
        sta r_t2
        lda r_t+2
        sta r_t2+1
        lda r_t+3
        ldx #4
:       cmp #$80
        ror a
        ror r_t2+1
        ror r_t2
        dex
        bne :-
        ; saturate if the value does not fit 16 bits
        tax
        lda r_t2+1
        bmi @neg
        cpx #0
        beq @ok
        lda #$7f
        sta r_t2+1
        lda #$ff
        sta r_t2
        rts
@neg:   cpx #$ff
        beq @ok
        lda #$80
        sta r_t2+1
        lda #0
        sta r_t2
@ok:    rts

seg_column:
        ; yl = (topfrac + fff) >> 12, at least ct
        ADD32 r_t, r_tf, c_fff
        jsr sh12
        jsr clamp_row
        ldx r_x
        cmp r_ct,x
        bcs :+
        lda r_ct,x
:       sta r_yl
        ; yh = bottomfrac >> 12, at most fb-1   (kept as yh+1 in r_yh)
        MOV32 r_t, r_bf
        jsr sh12
        INC16 r_t2
        jsr clamp_row
        ldx r_x
        cmp r_fb,x
        bcc :+
        lda r_fb,x
:       sta r_yh                ; = yh + 1
        ; ceiling
        lda r_mceil
        beq :+
        lda r_ct,x
        sta r_p0
        lda r_yl
        cmp r_fb,x
        bcc *+5
        lda r_fb,x
        sec
        sbc #1
        sta r_p1
        lda r_yl
        beq :+
        lda r_ccol
        sta r_col
        jsr paint
:       ; floor
        lda r_mfloor
        beq :+
        ldx r_x
        lda r_yh
        cmp r_ct,x
        bcs *+5
        lda r_ct,x
        sta r_p0
        lda r_fb,x
        sec
        sbc #1
        sta r_p1
        lda r_fb,x
        beq :+
        lda r_fcol
        sta r_col
        jsr paint
:       ldx r_x
        lda r_mid
        cmp #$ff
        beq @two
        ; a solid wall
        sta r_col
        lda r_yl
        sta r_p0
        lda r_yh
        beq :+
        sec
        sbc #1
        sta r_p1
        jsr paint
:       jmp @close
@two:   ; upper wall
        lda r_top
        cmp #$ff
        beq @notop
        MOV32 r_t, r_ph
        jsr sh12
        INC16 r_t2
        jsr clamp_row           ; mid + 1
        ldx r_x
        cmp r_fb,x
        bcc :+
        lda r_fb,x
:       sta r_ym
        cmp r_yl
        beq @ct_yl
        bcc @ct_yl
        lda r_yl
        sta r_p0
        ldy r_ym
        dey
        sty r_p1
        lda r_top
        sta r_col
        jsr paint
        ldx r_x
        lda r_ym
        sta r_ct,x
        jmp @lower
@notop: lda r_mceil
        beq @lower
@ct_yl: ldx r_x
        lda r_yl
        sta r_ct,x
@lower: ldx r_x
        lda r_bot
        cmp #$ff
        beq @nobot
        ADD32 r_t, r_pl, c_fff
        jsr sh12
        jsr clamp_row           ; mid
        ldx r_x
        cmp r_ct,x
        bcs :+
        lda r_ct,x
:       sta r_ym
        cmp r_yh
        bcs @fb_yh
        sta r_p0
        ldy r_yh
        dey
        sty r_p1
        lda r_bot
        sta r_col
        jsr paint
        ldx r_x
        lda r_ym
        sta r_fb,x
        jmp @chk
@nobot: lda r_mfloor
        beq @chk
@fb_yh: ldx r_x
        lda r_yh
        sta r_fb,x
@chk:   ldx r_x
        lda r_solidw
        bne @close
        lda r_ct,x
        cmp r_fb,x
        bcs @closed
        rts
@close: lda #VIEWH
        sta r_ct,x
        lda #0
        sta r_fb,x
@closed:inc r_solid
        lda r_scale+1
        sta r_scl_lo,x
        lda r_scale+2
        sta r_scl_hi,x
        lda r_scale+3
        beq :+
        lda #$ff
        sta r_scl_lo,x
        sta r_scl_hi,x
:       rts

; ---------------------------------------------------------------------------
; things (R_AddSprites / R_ProjectSprite), sector in r_ssb+4
; ---------------------------------------------------------------------------
add_sprites:
        RGET r_thing, T_SEC, r_ssb+4, SC_THINGS, 2
        RGET r_light, T_SEC, r_ssb+4, SC_LIGHT, 1
@l:     ISZ16 r_thing
        bne :+
        rts
:       OGET r_mo, r_thing, 0, MO_SNEXT+2
        jsr project
        MOV16 r_thing, r_mo+MO_SNEXT
        jmp @l

project:
        EQ16 r_thing, pl_mo
        bne :+
@r:     rts
:       lda r_nvis
        cmp #NUMVIS
        bcs @r
        SUB32 r_t, r_mo+MO_X, rv_x
        SUB32 r_t2, r_mo+MO_Y, rv_y
        FMUL r_tz, r_t, rv_cos
        FMUL r_xs, r_t2, rv_sin
        ADD32 r_tz, r_tz, r_xs
        BLT32 r_tz, c_minz, @r
        FMUL r_tx, r_t, rv_sin
        FMUL r_xs, r_t2, rv_cos
        SUB32 r_tx, r_tx, r_xs
        ; |tx| > 4 tz: outside
        MOV32 r_t, r_tx
        lda r_t+3
        bpl :+
        NEG32 r_t
:       MOV32 r_t2, r_tz
        ASL32 r_t2
        ASL32 r_t2
        JGT32 r_t, r_t2, @r
        FDIV r_xs, c_proj, r_tz
        ; columns
        SUB32 r_t, r_tx, r_mo+MO_RADIUS
        FMUL r_t, r_t, r_xs
        ADD32 r_t, r_t, c_proj
        lda r_t+3
        bmi @x1z
        jne @r
        lda r_t+2
        cmp #VIEWW
        jcs @r
        .byte $2c
@x1z:   lda #0
        ldx r_nvis
        sta vis_x1,x
        ADD32 r_t, r_tx, r_mo+MO_RADIUS
        FMUL r_t, r_t, r_xs
        ADD32 r_t, r_t, c_proj
        lda r_t+3
        jmi @r
        bne @x2m
        lda r_t+2
        jeq @r                  ; x2 = -1
        cmp #VIEWW+1
        bcc :+
@x2m:   lda #VIEWW
:       sec
        sbc #1
        ldx r_nvis
        sta vis_x2,x
        ; rows
        ADD32 r_t, r_mo+MO_Z, r_mo+MO_HEIGHT
        SUB32 r_t, r_t, rv_z
        ASR32 r_t
        FMUL r_t, r_t, r_xs
        SUB32 r_t, c_8000, r_t
        jsr sh12
        jsr clamp_row
        ldx r_nvis
        sta vis_y1,x
        SUB32 r_t, r_mo+MO_Z, rv_z
        ASR32 r_t
        FMUL r_t, r_t, r_xs
        SUB32 r_t, c_8000, r_t
        jsr sh12
        jsr clamp_row
        ldx r_nvis
        cmp vis_y1,x
        bne :+
        rts
:       sec
        sbc #1
        sta vis_y2,x
        lda r_xs+1
        sta vis_slo,x
        lda r_xs+2
        sta vis_shi,x
        lda r_xs+3
        beq :+
        lda #$ff
        sta vis_slo,x
        sta vis_shi,x
:       lda #0
        sta vis_done,x
        ; color
        lda r_mo+MO_FLAGS+2
        and #>(MF_SHADOWED >> 8)
        beq :+
        lda #11
        bne @c
:       lda r_mo+MO_SPRITE
        ldx #0
        RGETAX r_t2, T_SPRCOL, 0, 1
        lda r_t2
        jsr shade
@c:     ldx r_nvis
        sta vis_col,x
        inc r_nvis
        rts

.segment "OVL4"
; draw the things from far to near
draw_sprites:
@next:  ldx #0
        ldy #$ff                ; best
        lda #$ff
        sta r_t
        sta r_t+1
@f:     cpx r_nvis
        bcs @have
        lda vis_done,x
        bne @n
        lda vis_shi,x
        cmp r_t+1
        bcc @take
        bne @n
        lda vis_slo,x
        cmp r_t
        bcs @n
@take:  stx r_t+2
        ldy r_t+2
        lda vis_slo,x
        sta r_t
        lda vis_shi,x
        sta r_t+1
@n:     inx
        bne @f
@have:  cpy #$ff
        bne :+
        rts
:       lda #1
        sta vis_done,y
        sty r_t+2
        lda vis_col,y
        sta r_col
        lda vis_y1,y
        sta r_p0
        lda vis_y2,y
        sta r_p1
        lda vis_x1,y
        sta r_x
@col:   ldx r_x
        ldy r_t+2
        ; visible if the thing's scale is above the closing wall's
        lda vis_shi,y
        cmp r_scl_hi,x
        bcc @skip
        bne @draw
        lda vis_slo,y
        cmp r_scl_lo,x
        bcc @skip
        beq @skip
@draw:  jsr paint
        ldy r_t+2
@skip:  lda r_x
        cmp vis_x2,y
        jcs @next
        inc r_x
        jmp @col

; ---------------------------------------------------------------------------
; pixel buffer -> characters
; ---------------------------------------------------------------------------
scr_lo:
.repeat VIEWROWS, I
        .byte <(SCR_TEXT+I*40)
.endrepeat
scr_hi:
.repeat VIEWROWS, I
        .byte >(SCR_TEXT+I*40)
.endrepeat

to_screen:
        php
        sei
        jsr @go
        plp
        rts
@go:    lda #0
        sta r_x
@col:   ; fetch the column
        ldx r_x
        lda col_lo,x
        sta reu_a
        lda col_hi,x
        sta reu_a+1
        lda #<(PIXBUF >> 16)
        sta reu_a+2
        lda #<r_cbuf
        sta reu_c
        lda #>r_cbuf
        sta reu_c+1
        lda #VIEWH
        sta reu_n
        lda #0
        sta reu_n+1
        jsr reu_fetch
        ldx #0                  ; buffer index
        lda #0
        sta r_p0                ; row
@cell:  lda r_cbuf,x
        sta r_t                 ; A color
        lda r_cbuf+7,x
        sta r_t+1               ; B color
.ifdef TSDBG
        lda r_t
        ora r_t+1
        cmp #16
        bcc :+
        lda r_x
        sta ts_bad
        lda r_p0
        sta ts_bad+1
        lda r_t
        sta ts_bad+2
        lda r_t+1
        sta ts_bad+3
:
.endif
        ldy #1
@k:     lda r_cbuf+1,x
        cmp r_t
        bne @split
        inx
        iny
        cpy #8
        bne @k
        ; uniform
        lda #GL_FULL
        ldy r_t
        jmp @put
@split: ; skip to the next cell start: x += 8 - y + 1 ... (x was advanced y-1 times)
        sty r_t+2               ; k
        txa
        clc
        adc #9
        sec
        sbc r_t+2
        tax
        dex
        stx r_p1                ; = start of the next cell - 1 ... restored below
        ldy r_t
        lda bg_sel,y
        cmp #$ff
        beq @tb
        ; upper color is a background
        lsr
        ror
        ror                     ; sel << 6
        ldy r_t+2
        ora glyph_lo-1,y
        ldy r_t+1
        jmp @put1
@tb:    ldy r_t+1
        lda bg_sel,y
        cmp #$ff
        beq @near
        lsr
        ror
        ror
        ldy r_t+2
        ora glyph_hi-1,y
        ldy r_t
        jmp @put1
@near:  ldy r_t
        lda bg_near,y
        lsr
        ror
        ror
        ldy r_t+2
        ora glyph_lo-1,y
        ldy r_t+1
@put1:  ldx r_p1
        inx
        jmp @put2
@put:   inx                     ; x was advanced 7 times: next cell
@put2:  stx r_t+3
.ifdef TSDBG
        pha
        and #63
        cmp #63
        bne :+
        lda r_t
        sta ts_bad
        lda r_t+1
        sta ts_bad+1
        lda r_t+2
        sta ts_bad+2
        sty ts_bad+3
:       pla
.endif
        sta r_t+2               ; code
        sty r_col               ; color
        ldx r_p0
        lda scr_lo,x
        sta strp
        lda scr_hi,x
        sta strp+1
        ldy r_x
        lda r_t+2
        ldx #$34
        stx $01
        sta (strp),y
        ldx #$35
        stx $01
        lda strp+1
        clc
        adc #>($d800-SCR_TEXT)
        sta strp+1
        lda r_col
        sta (strp),y
        ldx r_t+3
        inc r_p0
        lda r_p0
        cmp #VIEWROWS
        jne @cell
        inc r_x
        lda r_x
        cmp #VIEWW
        beq :+
        jmp @col
:       rts
.segment "CODE"
; DMA fill with r_col; REU address and length are set
fill_go:
        lda #<r_col
        sta REU_C64L
        lda #>r_col
        sta REU_C64H
        lda #$80
        sta REU_CTRL
        lda #CMD_STASH
        sta REU_CMD
        lda #0
        sta REU_CTRL
        rts

; paint rows r_p0..r_p1 of column r_x with r_col (nothing if r_p0 > r_p1)
paint:
        lda r_p1
        cmp r_p0
        bcc @r
        sec
        sbc r_p0
        adc #0                  ; +1 (carry set)
        sta REU_LENL
        lda #0
        sta REU_LENH
        ldx r_x
        clc
        lda col_lo,x
        adc r_p0
        sta REU_RL
        lda col_hi,x
        adc #0
        sta REU_RM
        lda #<(PIXBUF >> 16)
        sta REU_RB
        jmp fill_go
@r:     rts

