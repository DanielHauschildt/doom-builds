; ---------------------------------------------------------------------------
; display.s -- screen setup (extended background color text mode), status
; bar, title, intermission
;
; The 3D view uses rows 0..19 (40 x 160 "pixels": every character cell is
; split at one row of its 8 into an upper and a lower color).  The status
; bar uses rows 20..24.
; ---------------------------------------------------------------------------
CHARSET = $D000                 ; 64 characters (extended color mode), RAM under I/O
VIEWROWS = 20

; glyph codes: GL_FULL, GL_LO+k-1 (rows k..7 set), GL_HI+k-1 (rows 0..k-1 set)
.segment "RODATA"
glyph_lo: .byte 28,29,30,31,34,35,36       ; k = 1..7: lower part set from row k
glyph_hi: .byte 38,42,43,59,60,61,62       ; k = 1..7: upper rows 0..k-1 set
GL_FULL = 27
; background registers: 0 black, 1 dark grey, 2 grey, 3 light blue
bg_colors: .byte 0, 11, 12, 14
; color -> background register (0..3) or $ff
bg_sel:   .byte 0,$ff,$ff,$ff,$ff,$ff,$ff,$ff,$ff,$ff,$ff,1,2,$ff,3,$ff
; nearest color that is a background register
bg_near:  .byte 0,2,1,2,1,1,0,2,1,1,2,1,2,2,3,2

.segment "CODE"
screen_init:
        sei
        lda #$34
        sta $01
        ; custom glyphs
        ldx #7
        lda #$ff
:       sta CHARSET+GL_FULL*8,x
        dex
        bpl :-
; build glyphs with plain loops (clearer than the above)
make_glyphs:
        ldy #0                  ; k-1
@g:     ldx #0                  ; row
@r:     stx sys_tmp
        lda glyph_lo,y
        jsr glyph_ptr
        tya
        cmp sys_tmp             ; k-1 < row  <=> row >= k
        lda #0
        bcs :+
        lda #$ff
:       jsr glyph_put
        lda glyph_hi,y
        jsr glyph_ptr
        tya
        cmp sys_tmp             ; row <= k-1 -> set
        lda #$ff
        bcs :+
        lda #0
:       jsr glyph_put
        ldx sys_tmp
        inx
        cpx #8
        bne @r
        iny
        cpy #7
        bne @g
        lda #$35
        sta $01
        cli
        ; extended background color mode
        lda #$5b
        sta $d011
        lda #$54                ; screen $D400, characters $D000
        sta $d018
        ldx #3
:       lda bg_colors,x
        sta $d021,x
        dex
        bpl :-
        lda #0
        sta $d020
        jmp cls
; strp = CHARSET + A*8
glyph_ptr: sta strp
        lda #0
        asl strp
        rol
        asl strp
        rol
        asl strp
        rol
        clc
        adc #>CHARSET
        sta strp+1
        rts
glyph_put: stx sys_tmp+1
        sty sys_tmp+2
        ldy sys_tmp
        sta (strp),y
        ldy sys_tmp+2
        ldx sys_tmp+1
        rts

; text color for the next prints
.segment "BSS"
txt_color: .res 1
st_buf:    .res 4
title_auto: .res 1
.segment "CODE"

; set the color of row X, columns 0..39 to A
row_color:
        pha
        ldy #0
        jsr gotoxy
        lda txtp+1
        clc
        adc #>($d800-SCR_TEXT)
        sta strp+1
        lda txtp
        sta strp
        pla
        ldy #39
:       sta (strp),y
        dey
        bpl :-
        rts

; clear row X
clear_row:
        ldy #0
        jsr gotoxy
        php
        sei
        lda #$34
        sta $01
        lda #32
        ldy #39
:       sta (txtp),y
        dey
        bpl :-
        lda #$35
        sta $01
        plp
        rts

; simpler: print 16 bit number in A/X left aligned
put_dec16:
        sta ma
        stx ma+1
        lda #0
        sta ma+2
        sta ma+3
        jmp putdec
; signed 32 bit at (X) zero page? -> use ma
put_dec32:
        jmp putdec

; ---------------------------------------------------------------------------
; status bar (rows 20..24)
; ---------------------------------------------------------------------------
.segment "OVL4"                 ; status bar code and texts live in overlay 4
weapon_names:
        .word wn0, wn1, wn2, wn3, wn4, wn5, wn6, wn7, wn8
wn0: .byte "FIST", 0
wn1: .byte "PISTOL", 0
wn2: .byte "SHOTGUN", 0
wn3: .byte "CHAINGUN", 0
wn4: .byte "ROCKETS", 0
wn5: .byte "PLASMA", 0
wn6: .byte "BFG9000", 0
wn7: .byte "CHAINSAW", 0
wn8: .byte "SSG", 0
key_names: .byte "BYRBYR"
key_cols:  .byte 14, 7, 10, 14, 7, 10

draw_status:
        ; rows are overwritten in place (pad_to blanks the rest), no flicker
        ldx #20
        ldy #0
        jsr gotoxy
        ; row 20: message
        ldx #20
        lda #7
        jsr row_color
        lda pl_message
        ora pl_message+1
        beq @nomsg
        lda pl_message
        cmp msg_cur
        bne @newmsg
        lda pl_message+1
        cmp msg_cur+1
        beq @oldmsg
@newmsg:MOV16 msg_cur, pl_message
        MOV32 msg_tic, gametic
@oldmsg:SUB32 g_tmp, gametic, msg_tic
        UCMPI32 g_tmp, 140
        bcc :+
        CLR16 pl_message
        jmp @nomsg
:       ldx #20
        ldy #0
        jsr gotoxy
        lda pl_message
        ldx pl_message+1
        jsr puts_cut
@nomsg: ldx #20
        ldy #40
        jsr pad_to
        ; row 21: health, armor, ammo
        ldx #21
        lda #1
        jsr row_color
        ldx #21
        ldy #0
        jsr gotoxy
        jsr print
        .byte "HEALTH ", 0
        MOV32 ma, pl_health
        jsr putdec
        jsr print
        .byte "%  ARMOR ", 0
        MOV32 ma, pl_armorpoints
        jsr putdec
        jsr print
        .byte "%  AMMO ", 0
        ldx pl_readyweapon
        lda wp_ammo,x
        cmp #5
        bne :+
        jsr print
        .byte "-", 0
        jmp @r22
:       asl
        tax
        lda pl_ammo,x
        pha
        lda pl_ammo+1,x
        tax
        pla
        jsr put_dec16
@r22:   ldx #21
        ldy #40
        jsr pad_to
        ; row 22: weapon, keys
        ldx #22
        lda #15
        jsr row_color
        ldx #22
        ldy #0
        jsr gotoxy
        lda pl_readyweapon
        asl
        tax
        lda weapon_names,x
        pha
        lda weapon_names+1,x
        tax
        pla
        jsr puts
        ldx #22
        ldy #10
        jsr pad_to
        jsr print
        .byte "KEYS ", 0
        ldx #0
@k:     stx st_buf
        lda pl_cards,x
        beq :+
        lda key_names,x
        jsr putc
        ; color the key letter
        lda txtp
        sec
        sbc #1
        sta strp
        lda txtp+1
        sbc #0
        clc
        adc #>($d800-SCR_TEXT)
        sta strp+1
        ldx st_buf
        lda key_cols,x
        ldy #0
        sta (strp),y
:       ldx st_buf
        inx
        cpx #6
        bne @k
        ldx #22
        ldy #22
        jsr pad_to
        jsr print
        .byte "K", 0
        lda pl_killcount
        ldx pl_killcount+1
        jsr put_dec16
        lda #'/'
        jsr putc
        lda totalkills
        ldx totalkills+1
        jsr put_dec16
        jsr print
        .byte " I", 0
        lda pl_itemcount
        ldx pl_itemcount+1
        jsr put_dec16
        lda #'/'
        jsr putc
        lda totalitems
        ldx totalitems+1
        jsr put_dec16
        ldx #22
        ldy #40
        jsr pad_to
        ; row 23: map, time, state of the turn
        ldx #23
        lda #12
        jsr row_color
        ldx #23
        ldy #0
        jsr gotoxy
        jsr print
        .byte "MAP", 0
        lda gamemap
        jsr put2
        jsr print
        .byte " TIME ", 0
        jsr put_time
        lda #' '
        jsr putc
        lda #' '
        jsr putc
        lda pl_state
        cmp #PST_LIVE
        beq :+
        jsr print
        .byte "DEAD - USE TO RESTART", 0
        jmp @r24
:       lda act_kind
        beq :+
        jsr print
        .byte "ACTING...", 0
        jmp @r24
:       jsr print
        .byte "YOUR MOVE", 0
@r24:   ldx #23
        ldy #40
        jsr pad_to
        ldx #24
        lda #11
        jsr row_color
        ldx #24
        ldy #0
        jsr gotoxy
        jsr print
        .byte "WASD MOVE QE STRAFE RET FIRE SPC USE", 0
        rts

.segment "CODE"
; print string A/X, at most to the end of the row (39 chars)
puts_cut:
        sta strp
        stx strp+1
        ldx #0
@l:     ldy #0
        lda (strp),y
        beq @d
        stx sys_tmp+3
        jsr putc
        ldx sys_tmp+3
        inc strp
        bne :+
        inc strp+1
:       inx
        cpx #40
        bne @l
@d:     rts

; two digit number A
put2:   ldx #'0'
:       cmp #10
        bcc :+
        sbc #10
        inx
        bne :-
:       pha
        txa
        jsr putc
        pla
        ora #'0'
        jmp putc

; level time as minutes:seconds
put_time:
        MOV32 ma, leveltime
        LDI32 mb, 35
        jsr udiv32
        MOV32 ma, mr
        LDI32 mb, 60
        jsr udiv32
        lda mrem
        pha
        MOV32 ma, mr
        jsr putdec
        lda #':'
        jsr putc
        pla
        jmp put2

; ---------------------------------------------------------------------------
; picture: the 3D view only while the world waits (and while dead)
; ---------------------------------------------------------------------------
draw_frame:
        lda need_draw
        beq @r
        lda act_kind
        bne @st                 ; an action is under way: status only
        lda #0
        sta need_draw
        lda #2
        jsr ovl_load
        jsr render_view
        lda #4
        jsr ovl_load
        jsr draw_sprites
        jsr to_screen
@st:    lda #4
        jsr ovl_load
        jmp draw_status
@r:     rts

draw_loading:
        jsr cls
        ldx #10
        ldy #14
        jsr gotoxy
        jsr print
        .byte "LOADING MAP", 0
        lda gamemap
        jmp put2

.segment "OVL3"
title_screen:
        jsr cls
        ldx #3
        ldy #9
        jsr gotoxy
        jsr print
        .byte "TURN-BASED  FREEDOOM", 0
        ldx #5
        ldy #6
        jsr gotoxy
        jsr print
        .byte "COMMODORE 64 + REU EDITION", 0
        ldx #9
        ldy #8
        jsr gotoxy
        jsr print
        .byte "CHOOSE SKILL (1-5):", 0
        ldx #11
        ldy #8
        jsr gotoxy
        jsr print
        .byte "1 I'M TOO YOUNG TO DIE", 0
        ldx #12
        ldy #8
        jsr gotoxy
        jsr print
        .byte "2 HEY, NOT TOO ROUGH", 0
        ldx #13
        ldy #8
        jsr gotoxy
        jsr print
        .byte "3 HURT ME PLENTY", 0
        ldx #14
        ldy #8
        jsr gotoxy
        jsr print
        .byte "4 ULTRA-VIOLENCE", 0
        ldx #15
        ldy #8
        jsr gotoxy
        jsr print
        .byte "5 NIGHTMARE!", 0
        ldx #18
        ldy #4
        jsr gotoxy
        jsr print
        .byte "OTHER KEY / FIRE: HURT ME PLENTY", 0
.ifdef AUTOSKILL
        ldx #AUTOSKILL
        stx title_auto
.endif
        ldx title_auto          ; set by the test driver
        beq :+
        dex
        stx gameskill
        rts
:       jsr wait_key
        lda #2
        sta gameskill
        ldx #0
:       lda keys+K_W1,x
        bne :+
        inx
        cpx #5
        bne :-
        rts
:       stx gameskill
        rts

; ---------------------------------------------------------------------------
; intermission (a plain text page)
; ---------------------------------------------------------------------------
intermission:
        jsr cls
        ldx #4
        ldy #12
        jsr gotoxy
        jsr print
        .byte "MAP", 0
        lda gamemap
        jsr put2
        jsr print
        .byte " FINISHED", 0
        ldx #8
        ldy #10
        jsr gotoxy
        jsr print
        .byte "KILLS   ", 0
        lda pl_killcount
        ldx pl_killcount+1
        jsr put_dec16
        lda #'/'
        jsr putc
        lda totalkills
        ldx totalkills+1
        jsr put_dec16
        ldx #10
        ldy #10
        jsr gotoxy
        jsr print
        .byte "ITEMS   ", 0
        lda pl_itemcount
        ldx pl_itemcount+1
        jsr put_dec16
        lda #'/'
        jsr putc
        lda totalitems
        ldx totalitems+1
        jsr put_dec16
        ldx #12
        ldy #10
        jsr gotoxy
        jsr print
        .byte "SECRETS ", 0
        lda pl_secretcount
        ldx pl_secretcount+1
        jsr put_dec16
        lda #'/'
        jsr putc
        lda totalsecret
        ldx totalsecret+1
        jsr put_dec16
        ldx #14
        ldy #10
        jsr gotoxy
        jsr print
        .byte "TIME    ", 0
        jsr put_time
        lda gamemap
        cmp #30
        beq :+
        ldx #18
        ldy #10
        jsr gotoxy
        jsr print
        .byte "ENTERING MAP", 0
        lda nextmap
        clc
        adc #1
        jsr put2
:       ldx #22
        ldy #8
        jsr gotoxy
        jsr print
        .byte "PRESS A KEY TO GO ON", 0
        jmp wait_key

the_end:
        jsr cls
        ldx #12
        ldy #13
        jsr gotoxy
        jsr print
        .byte "THE END", 0
:       jmp :-
.segment "CODE"
