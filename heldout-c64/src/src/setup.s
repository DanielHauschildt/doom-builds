; ---------------------------------------------------------------------------
; setup.s -- loading a level into the REU working area (chapter 03)
; ---------------------------------------------------------------------------
.segment "BSS"
maphdr:     .res 64
numthings:  .res 2
numlines:   .res 2
numsides:   .res 2
numverts:   .res 2
numsegs:    .res 2
numssecs:   .res 2
numnodes:   .res 2
numsectors: .res 2
rejlen:     .res 4
bmlen:      .res 4          ; words
a_things:   .res 4
a_lines:    .res 4
a_sides:    .res 4
a_verts:    .res 4
a_segs:     .res 4
a_ssecs:    .res 4
a_nodes:    .res 4
a_secs:     .res 4
a_rej:      .res 4
a_bm:       .res 4
bmaporgx:   .res 4
bmaporgy:   .res 4
bmapwidth:  .res 2
bmapheight: .res 2
numcells:   .res 2
w_next:     .res 3
st_ptr:     .res 3
strec:      .res 64         ; stream record buffer
wrec:       .res 64         ; working record buffer
su_i:       .res 2
su_j:       .res 2
su_t:       .res 4
su_t2:      .res 4
su_sec:     .res 2
su_side:    .res 2
totallines: .res 2
su_box:     .res 16
reject_full:.res 4
.segment "OVL1"

SU_COUNT = icf0             ; 256 byte buffer for the reject copy

; stream: fetch X bytes from st_ptr into strec, advance
st_read:
        stx reu_n
        lda #0
        sta reu_n+1
        MOV16 reu_a, st_ptr
        lda st_ptr+2
        sta reu_a+2
        lda #<strec
        sta reu_c
        lda #>strec
        sta reu_c+1
        jsr reu_fetch
        txa
        clc
        adc st_ptr
        sta st_ptr
        bcc :+
        inc st_ptr+1
        bne :+
        inc st_ptr+2
:       rts

.macro ST_OPEN addr
        lda addr
        sta st_ptr
        lda addr+1
        sta st_ptr+1
        lda addr+2
        sta st_ptr+2
.endmacro

; allocate n records (n in su_t, 16 bit) of 2^shift bytes for table t
.macro WALLOC t, nvar, shift
        lda w_next
        sta tb_lo+t
        lda w_next+1
        sta tb_mid+t
        lda w_next+2
        sta tb_bank+t
        lda #shift
        sta tb_shift+t
        MOV16 su_t, nvar
        lda #0
        sta su_t+2
        ldx #shift
        jsr walloc_adv
.endmacro
walloc_adv:
        cpx #0
        beq @a
@s:     asl su_t
        rol su_t+1
        rol su_t+2
        dex
        bne @s
@a:     clc
        lda w_next
        adc su_t
        sta w_next
        lda w_next+1
        adc su_t+1
        sta w_next+1
        lda w_next+2
        adc su_t+2
        sta w_next+2
        ; round up to 256
        lda w_next
        beq :+
        lda #0
        sta w_next
        inc w_next+1
        bne :+
        inc w_next+2
:       rts

; loop helper: su_i from 0 to nvar-1
.macro FOR_I nvar, body
        .local lp, done
        CLR16 su_i
lp:     EQ16 su_i, nvar
        jeq done
        jsr body
        INC16 su_i
        jmp lp
done:
.endmacro

; ---------------------------------------------------------------------------
; P_SetupLevel: gamemap -> loaded working area
; ---------------------------------------------------------------------------
setup_level:
        ; map header
        lda gamemap
        asl
        asl
        sta reu_a
        lda #>REU_MAPDIR
        sta reu_a+1
        lda #<(REU_MAPDIR >> 16)
        sta reu_a+2
        lda #<su_t
        sta reu_c
        lda #>su_t
        sta reu_c+1
        lda #4
        sta reu_n
        lda #0
        sta reu_n+1
        jsr reu_fetch
        ISZ32 su_t
        bne :+
        FATAL $10
:       MOV32 reu_a, su_t
        lda #<maphdr
        sta reu_c
        lda #>maphdr
        sta reu_c+1
        lda #64
        sta reu_n
        jsr reu_fetch
        ldx #0
:       lda maphdr,x
        sta numthings,x
        inx
        cpx #64
        bne :-
        ; working area
        lda #0
        sta w_next
        sta w_next+1
        lda #<(REU_WORK >> 16)
        sta w_next+2
        WALLOC T_LINE, numlines, 6
        WALLOC T_SIDE, numsides, 4
        WALLOC T_VERT, numverts, 3
        WALLOC T_SEG, numsegs, 4
        WALLOC T_SSEC, numssecs, 3
        WALLOC T_NODE, numnodes, 5
        WALLOC T_SEC, numsectors, 6
        ; blockmap is read in place from the archive
        lda a_bm
        sta tb_lo+T_BMAP
        lda a_bm+1
        sta tb_mid+T_BMAP
        lda a_bm+2
        sta tb_bank+T_BMAP
        lda #1
        sta tb_shift+T_BMAP
        ; ---- vertexes
        ST_OPEN a_verts
        FOR_I numverts, su_vert
        ; ---- sectors
        ST_OPEN a_secs
        FOR_I numsectors, su_sector
        ; ---- sides
        ST_OPEN a_sides
        FOR_I numsides, su_sidedef
        ; ---- lines
        ST_OPEN a_lines
        FOR_I numlines, su_line
        ; ---- subsectors (raw) and segs
        ST_OPEN a_segs
        FOR_I numsegs, su_seg
        ST_OPEN a_ssecs
        FOR_I numssecs, su_ssec
        ; ---- nodes
        ST_OPEN a_nodes
        FOR_I numnodes, su_node
        ; ---- blockmap header
        RGETI su_t, T_BMAP, 0, 0, 8
        ITOF16 bmaporgx, su_t
        ITOF16 bmaporgy, su_t+2
        MOV16 bmapwidth, su_t+4
        MOV16 bmapheight, su_t+6
        ; cells = w*h
        MOV16 ma, bmapwidth
        CLR16 ma+2
        MOV16 mb, bmapheight
        CLR16 mb+2
        jsr imul32
        MOV16 numcells, mr
        WALLOC T_BLINK, numcells, 1
        lda tb_lo+T_BLINK
        sta reu_a
        lda tb_mid+T_BLINK
        sta reu_a+1
        lda tb_bank+T_BLINK
        sta reu_a+2
        MOV16 reu_n, numcells
        ASL reu_n
        rol reu_n+1
        jsr reu_zero
        ; ---- sight seg table
        WALLOC T_SSEG, numsegs, 4
        FOR_I numsegs, su_sseg
        ; ---- sector line lists, centers, block boxes
        jsr group_lines
        ; ---- reject: copy with the padding rule
        jsr setup_reject
        ; ---- things
        ST_OPEN a_things
        FOR_I numthings, su_thing
        rts

su_thing:
        ldx #10
        jsr st_read
        ldx #9
:       lda strec,x
        sta mt_rec,x
        dex
        bpl :-
        jmp spawn_map_thing

; sight record of seg su_i (see sight.s)
su_sseg:
        RGET su_j, T_SEG, su_i, SG_LINE, 2
        RGET wrec, T_LINE, su_j, 0, 54
        MOV16 strec, wrec+LN_V1X+2
        MOV16 strec+2, wrec+LN_V1Y+2
        MOV16 strec+4, wrec+LN_DX+2
        MOV16 strec+6, wrec+LN_DY+2
        lda #0
        sta strec+9
        ldx wrec+LN_SIDE1+1
        bmi :+
        lda wrec+LN_FLAGS
        and #ML_TWOSIDED
:       sta strec+8
        MOV16 strec+10, wrec+LN_FRONT
        MOV16 strec+12, wrec+LN_BACK
        MOV16 strec+14, su_j
        RPUT T_SSEG, su_i, 0, 16, strec
        rts

; vertex: x,y int16 -> fixed
su_vert:
        ldx #4
        jsr st_read
        ITOF16 wrec, strec
        ITOF16 wrec+4, strec+2
        RPUT T_VERT, su_i, 0, 8, wrec
        rts

; sector: floor,ceil,floorpic,ceilpic,light,special,tag
su_sector:
        ldx #14
        jsr st_read
        ldx #63
        lda #0
:       sta wrec,x
        dex
        bpl :-
        ITOF16 wrec+SC_FLOOR, strec
        ITOF16 wrec+SC_CEIL, strec+2
        ldx #9
:       lda strec+4,x
        sta wrec+SC_FLOORPIC,x
        dex
        bpl :-
        RPUT T_SEC, su_i, 0, 64, wrec
        rts

; side: xoff,yoff,top,bottom,mid,sector
su_sidedef:
        ldx #12
        jsr st_read
        ITOF16 wrec+SD_XOFF, strec
        ITOF16 wrec+SD_YOFF, strec+2
        ldx #7
:       lda strec+4,x
        sta wrec+SD_TOP,x
        dex
        bpl :-
        RPUT T_SIDE, su_i, 0, 16, wrec
        rts

; line: v1,v2,flags,special,tag,side0,side1
su_line:
        ldx #14
        jsr st_read
        ldx #63
        lda #0
:       sta wrec,x
        dex
        bpl :-
        RGET wrec+LN_V1X, T_VERT, strec, 0, 8
        RGET wrec+LN_V2X, T_VERT, strec+2, 0, 8
        MOV16 wrec+LN_V1, strec
        MOV16 wrec+LN_V2, strec+2
        ldx #9
:       lda strec+4,x
        sta wrec+LN_FLAGS,x
        dex
        bpl :-
        SUB32 wrec+LN_DX, wrec+LN_V2X, wrec+LN_V1X
        SUB32 wrec+LN_DY, wrec+LN_V2Y, wrec+LN_V1Y
        ; slope
        ISZ32 wrec+LN_DX
        bne :+
        lda #ST_VERTICAL
        jmp @sl
:       ISZ32 wrec+LN_DY
        bne :+
        lda #ST_HORIZONTAL
        jmp @sl
:       FDIV su_t, wrec+LN_DY, wrec+LN_DX
        SCMPI32 su_t, 1
        bmi :+
        lda #ST_POSITIVE
        jmp @sl
:       lda #ST_NEGATIVE
@sl:    sta wrec+LN_SLOPE
        ; bbox
        BLT32 wrec+LN_V1X, wrec+LN_V2X, @x1
        MOV32 wrec+LN_LEFT, wrec+LN_V2X
        MOV32 wrec+LN_RIGHT, wrec+LN_V1X
        jmp @y
@x1:    MOV32 wrec+LN_LEFT, wrec+LN_V1X
        MOV32 wrec+LN_RIGHT, wrec+LN_V2X
@y:     BLT32 wrec+LN_V1Y, wrec+LN_V2Y, @y1
        MOV32 wrec+LN_BOTTOM, wrec+LN_V2Y
        MOV32 wrec+LN_TOP, wrec+LN_V1Y
        jmp @s
@y1:    MOV32 wrec+LN_BOTTOM, wrec+LN_V1Y
        MOV32 wrec+LN_TOP, wrec+LN_V2Y
@s:     ; sectors of the sides
        lda wrec+LN_SIDE0+1
        bmi @nof
        RGET wrec+LN_FRONT, T_SIDE, wrec+LN_SIDE0, SD_SECTOR, 2
        jmp @b
@nof:   FATAL $11
@b:     lda wrec+LN_SIDE1+1
        bmi @nob
        RGET wrec+LN_BACK, T_SIDE, wrec+LN_SIDE1, SD_SECTOR, 2
        jmp @w
@nob:   lda #$ff
        sta wrec+LN_BACK
        sta wrec+LN_BACK+1
@w:     RPUT T_LINE, su_i, 0, 64, wrec
        rts

; seg: v1,v2,angle,line,side,offset -> + front, back sector
su_seg:
        ldx #12
        jsr st_read
        ldx #11
:       lda strec,x
        sta wrec,x
        dex
        bpl :-
        RGET su_t, T_LINE, wrec+SG_LINE, LN_FLAGS, 2
        RGET su_t2, T_LINE, wrec+SG_LINE, LN_SIDE0, 4      ; side0, side1
        lda wrec+SG_SIDE
        beq :+
        ; side 1: front from side1, other is side0
        MOV16 su_side, su_t2+2
        MOV16 su_t2+2, su_t2
        jmp @f
:       MOV16 su_side, su_t2
@f:     lda su_side+1
        bpl :+
        FATAL $12
:       RGET wrec+SG_FRONT, T_SIDE, su_side, SD_SECTOR, 2
        lda #$ff
        sta wrec+SG_BACK
        sta wrec+SG_BACK+1
        lda su_t
        and #ML_TWOSIDED
        beq @w
        lda su_t2+3
        bmi @made
        RGET wrec+SG_BACK, T_SIDE, su_t2+2, SD_SECTOR, 2
        jmp @w
@made:  lda #$fe
        sta wrec+SG_BACK
@w:     RPUT T_SEG, su_i, 0, 16, wrec
        rts

su_ssec:
        ldx #4
        jsr st_read
        MOV32 wrec, strec
        RGET wrec+SS_SECTOR, T_SEG, wrec+SS_FIRST, SG_FRONT, 2
        RPUT T_SSEC, su_i, 0, 8, wrec
        rts

su_node:
        ldx #28
        jsr st_read
        RPUT T_NODE, su_i, 0, 28, strec
        rts

; ---------------------------------------------------------------------------
; P_GroupLines: sector line lists (in line order), sound origins, block boxes
; ---------------------------------------------------------------------------
group_lines:
        ; clear counters (REU scratch table, 2 bytes per sector)
        lda #0
        sta tb_lo+T_SCR
        sta tb_mid+T_SCR
        sta reu_a
        sta reu_a+1
        sta reu_n
        lda #$9F
        sta tb_bank+T_SCR
        sta reu_a+2
        lda #1
        sta tb_shift+T_SCR
        lda #$10
        sta reu_n+1
        jsr reu_zero
        ; count
        CLR16 totallines
        FOR_I numlines, gl_count
        ; prefix sums -> sector linecount and start index
        WALLOC T_LBUF, totallines, 1
        CLR16 su_t                  ; running index
        FOR_I numsectors, gl_prefix
        ; fill: the counters now hold the next write index per sector
        FOR_I numlines, gl_fill
        ; boxes
        FOR_I numsectors, gl_box
        rts

gl_count:
        RGET su_t2, T_LINE, su_i, LN_FRONT, 4
        MOV16 su_sec, su_t2
        jsr gl_inc
        lda su_t2+3
        bmi @d
        EQ16 su_t2, su_t2+2
        beq @d
        MOV16 su_sec, su_t2+2
        jsr gl_inc
@d:     rts
gl_inc: RGET su_j, T_SCR, su_sec, 0, 2
        INC16 su_j
        RPUT T_SCR, su_sec, 0, 2, su_j
        INC16 totallines
        rts

gl_prefix:
        RGET su_t2, T_SCR, su_i, 0, 2
        RPUT T_SEC, su_i, SC_LINECNT, 2, su_t2
        RPUT T_SEC, su_i, SC_LINES, 2, su_t
        RPUT T_SCR, su_i, 0, 2, su_t
        ADD16 su_t, su_t, su_t2
        rts

gl_fill:
        RGET su_t2, T_LINE, su_i, LN_FRONT, 4
        MOV16 su_sec, su_t2
        jsr gl_put
        lda su_t2+3
        bmi @d
        EQ16 su_t2, su_t2+2
        beq @d
        MOV16 su_sec, su_t2+2
        jsr gl_put
@d:     rts
gl_put: RGET su_j, T_SCR, su_sec, 0, 2
        RPUT T_LBUF, su_j, 0, 2, su_i
        INC16 su_j
        RPUT T_SCR, su_sec, 0, 2, su_j
        rts

; bbox of a sector, center and block box
gl_box:
        ; box: top,bottom = -MAX.., left,right
        LDI32 su_box+BOXTOP, $80000000
        LDI32 su_box+BOXRIGHT, $80000000
        LDI32 su_box+BOXBOTTOM, $7FFFFFFF
        LDI32 su_box+BOXLEFT, $7FFFFFFF
        RGET su_t, T_SEC, su_i, SC_LINECNT, 4    ; count, start
        MOV16 su_j, su_t+2
@lp:    ISZ16 su_t
        jeq @done
        RGET su_sec, T_LBUF, su_j, 0, 2           ; line number
        RGET wrec, T_LINE, su_sec, LN_V1X, 16
        MOV32 su_t2, wrec
        MOV32 wrec+32, wrec+4
        jsr gl_addbox
        MOV32 su_t2, wrec+8
        MOV32 wrec+32, wrec+12
        jsr gl_addbox
        INC16 su_j
        DEC16 su_t
        jmp @lp
@done:  ; soundorg
        ADD32 su_t2, su_box+BOXRIGHT, su_box+BOXLEFT
        jsr div2t
        RPUT T_SEC, su_i, SC_ORGX, 4, su_t2
        ADD32 su_t2, su_box+BOXTOP, su_box+BOXBOTTOM
        jsr div2t
        RPUT T_SEC, su_i, SC_ORGY, 4, su_t2
        ; block box
        SUB32 su_t2, su_box+BOXTOP, bmaporgy
        ADDI32 su_t2, su_t2, MAXRADIUS
        jsr blk_shift
        MOV16 wrec, bmapheight
        jsr clamp_hi
        MOV16 wrec+32+BOXTOP/2, su_t2        ; use wrec+32.. as int16 box
        SUB32 su_t2, su_box+BOXBOTTOM, bmaporgy
        SUBI32 su_t2, su_t2, MAXRADIUS
        jsr blk_shift
        jsr clamp_lo
        MOV16 wrec+32+BOXBOTTOM/2, su_t2
        SUB32 su_t2, su_box+BOXRIGHT, bmaporgx
        ADDI32 su_t2, su_t2, MAXRADIUS
        jsr blk_shift
        MOV16 wrec, bmapwidth
        jsr clamp_hi
        MOV16 wrec+32+BOXRIGHT/2, su_t2
        SUB32 su_t2, su_box+BOXLEFT, bmaporgx
        SUBI32 su_t2, su_t2, MAXRADIUS
        jsr blk_shift
        jsr clamp_lo
        MOV16 wrec+32+BOXLEFT/2, su_t2
        RPUT T_SEC, su_i, SC_BBOX, 8, wrec+32
        rts

; M_AddToBox (su_t2 = x, wrec+32 = y)
gl_addbox:
        BLT32 su_t2, su_box+BOXLEFT, @l
        BGT32 su_t2, su_box+BOXRIGHT, @r
        jmp @y
@l:     MOV32 su_box+BOXLEFT, su_t2
        jmp @y
@r:     MOV32 su_box+BOXRIGHT, su_t2
@y:     BLT32 wrec+32, su_box+BOXBOTTOM, @b
        BGT32 wrec+32, su_box+BOXTOP, @t
        rts
@b:     MOV32 su_box+BOXBOTTOM, wrec+32
        rts
@t:     MOV32 su_box+BOXTOP, wrec+32
        rts

; su_t2 = su_t2 / 2 cut toward zero
div2t:
        lda su_t2+3
        bpl :+
        INC32 su_t2
:       ASR32 su_t2
        rts
; su_t2 >>= 23 (arithmetic) -> 16 bit in su_t2
blk_shift:
        lda su_t2+2
        asl
        lda su_t2+3
        rol
        sta su_t2
        lda #0
        bcc :+
        lda #$ff
:       sta su_t2+1
        rts
clamp_hi:   ; if su_t2 >= wrec (signed 16) -> wrec-1
        SCMP16 su_t2, wrec
        bmi :+
        sec
        lda wrec
        sbc #1
        sta su_t2
        lda wrec+1
        sbc #0
        sta su_t2+1
:       rts
clamp_lo:
        lda su_t2+1
        bpl :+
        lda #0
        sta su_t2
        sta su_t2+1
:       rts

; ---------------------------------------------------------------------------
; reject: copy into the working area, padded per chapter 03 §2.9
; ---------------------------------------------------------------------------
setup_reject:
        ; full size = (numsectors^2 + 7) / 8
        MOV16 ma, numsectors
        CLR16 ma+2
        MOV16 mb, numsectors
        CLR16 mb+2
        jsr imul32
        ADDI32 reject_full, mr, 7
        LSR32 reject_full
        LSR32 reject_full
        LSR32 reject_full
        lda w_next
        sta tb_lo+T_REJ
        lda w_next+1
        sta tb_mid+T_REJ
        lda w_next+2
        sta tb_bank+T_REJ
        lda #0
        sta tb_shift+T_REJ
        ; zero the full area (+16)
        MOV32 su_t, reject_full
        ADDI32 su_t, su_t, 16+255
        lda #0
        sta su_t
        ; zero in pages
        lda w_next
        sta reu_a
        lda w_next+1
        sta reu_a+1
        lda w_next+2
        sta reu_a+2
@z:     ISZ16 su_t+1
        beq @zd
        lda #0
        sta reu_n
        lda #1
        sta reu_n+1
        jsr reu_zero
        DEC16 su_t+1
        jmp @z
@zd:    ; copy the lump in pages through strec-sized chunks (use SU_COUNT scratch)
        MOV32 su_t, rejlen
        CLR16 su_t2                 ; offset
        CLR16 su_t2+2
@cp:    ISZ32 su_t
        jeq @pad
        ; chunk = min(256, remaining)
        lda su_t+1
        ora su_t+2
        ora su_t+3
        beq :+
        lda #0
        sta reu_n
        lda #1
        sta reu_n+1
        jmp :++
:       lda su_t
        sta reu_n
        lda #0
        sta reu_n+1
:       ; fetch from archive
        clc
        lda a_rej
        adc su_t2
        sta reu_a
        lda a_rej+1
        adc su_t2+1
        sta reu_a+1
        lda a_rej+2
        adc su_t2+2
        sta reu_a+2
        lda #<SU_COUNT
        sta reu_c
        lda #>SU_COUNT
        sta reu_c+1
        jsr reu_fetch
        clc
        lda tb_lo+T_REJ
        adc su_t2
        sta reu_a
        lda tb_mid+T_REJ
        adc su_t2+1
        sta reu_a+1
        lda tb_bank+T_REJ
        adc su_t2+2
        sta reu_a+2
        jsr reu_stash
        ; advance
        clc
        lda su_t2
        adc reu_n
        sta su_t2
        lda su_t2+1
        adc reu_n+1
        sta su_t2+1
        bcc :+
        inc su_t2+2
:       sec
        lda su_t
        sbc reu_n
        sta su_t
        lda su_t+1
        sbc reu_n+1
        sta su_t+1
        lda su_t+2
        sbc #0
        sta su_t+2
        lda su_t+3
        sbc #0
        sta su_t+3
        jmp @cp
@pad:   ; if rejlen < full: write the 16 bytes after the end
        UCMP32 rejlen, reject_full
        jcs @done
        ; 4*totallines + 24, 0, 50, 0x1D4A11
        CLR32 strec
        MOV16 strec, totallines
        ASL32 strec
        ASL32 strec
        ADDI32 strec, strec, 24
        CLR32 strec+4
        LDI32 strec+8, 50
        LDI32 strec+12, $1D4A11
        clc
        lda tb_lo+T_REJ
        adc rejlen
        sta reu_a
        lda tb_mid+T_REJ
        adc rejlen+1
        sta reu_a+1
        lda tb_bank+T_REJ
        adc rejlen+2
        sta reu_a+2
        lda #<strec
        sta reu_c
        lda #>strec
        sta reu_c+1
        lda #16
        sta reu_n
        lda #0
        sta reu_n+1
        jsr reu_stash
@done:  rts
