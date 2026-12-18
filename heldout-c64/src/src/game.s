; ---------------------------------------------------------------------------
; game.s -- game flow (chapter 01), input, the turn-based variant (VARIANT.md)
; ---------------------------------------------------------------------------
.segment "BSS"
gamemap:        .res 1          ; 1..32
gameskill:      .res 1          ; 0..4
nextmap:        .res 1          ; 0-based "next" of the last completed level
leveltime:      .res 4
gametic:        .res 4
fastparm:       .res 1
nomonsters:     .res 1
respawnmonsters:.res 1
totalkills:     .res 2
totalitems:     .res 2
tb_anchor:      .res 4
gameaction:     .res 1          ; GA_*
secretexit:     .res 1
snd_org:        .res 2
; turn-based state
act_kind:       .res 1          ; 0 none, 1 step, 2 weapon action
act_tic:        .res 1          ; number of the tic of the action (1..)
act_bad:        .res 1          ; a tic ended in a state neither ready nor raise
rep_fwd:        .res 1
rep_side:       .res 1
rep_buttons:    .res 1
tic_ran:        .res 1          ; this tic ran the level
; delivered command
cmd_fwd:        .res 1
cmd_side:       .res 1
cmd_turn:       .res 2
cmd_buttons:    .res 1
turnheld:       .res 1
g_tmp:          .res 4
g_st:           .res 8
msg_tic:        .res 4
msg_cur:        .res 2
need_draw:      .res 1
inject:         .res 8          ; key matrix bits forced on (debugging / tests)
joyinj:         .res 1
clock35:        .res 1          ; 35 Hz time steps not yet turned into commands
ticcount:       .res 2
ntics:          .res 1
irqcount:       .res 2
probe_at:       .res 1          ; tics run since start (statistics)

GA_NOTHING = 0
GA_COMPLETED = 1
GA_RELOAD = 2

.segment "CODE"

; ---------------------------------------------------------------------------
; sounds: this version has no sound output
; ---------------------------------------------------------------------------
sound_cur:
sound_full:
sound_pl:
sound_sec:
sound_spawned:
start_sound:
status_init:
        rts

exit_level:
        lda #0
        sta secretexit
        lda #GA_COMPLETED
        sta gameaction
        rts
secret_exit_level:
        lda #1
        sta secretexit
        lda #GA_COMPLETED
        sta gameaction
        rts

; ---------------------------------------------------------------------------
; 35 Hz clock: CIA 1 timer A interrupt
; ---------------------------------------------------------------------------
timer_init:
        sei
        lda #<irq_tick
        sta $fffe
        lda #>irq_tick
        sta $ffff
        lda #<28150             ; PAL: 985248 / 35
        sta $dc04
        lda #>28150
        sta $dc05
        lda #$81
        sta $dc0d
        lda #$11
        sta $dc0e
        lda $dc0d
        cli
        rts
irq_tick:
        pha
        lda $dc0d
        inc irqcount
        bne :+
        inc irqcount+1
        lda irqcount+1
        cmp probe_at
        bne :+
irq_probe:                      ; monitor breakpoint: every 256*probe_at ticks
        nop
:
        lda clock35
        cmp #3
        bcs :+
        inc clock35
:       pla
        rti

; ---------------------------------------------------------------------------
; main program
; ---------------------------------------------------------------------------
game_main:
        jsr screen_init
        jsr timer_init
        lda #3
        jsr ovl_load
        jsr title_screen
        jsr new_game
@loop:  ; wait for a time step
:       lda clock35
        beq :-
        sei
        lda clock35
        sta ntics
        lda #0
        sta clock35
        cli
@tics:  jsr make_cmd
        jsr run_tic
        dec ntics
        bne @tics
        jsr draw_frame
        jsr dbg_hook
        jmp @loop
; test driver: set the body angle (and the anchor) of the player
.pushseg
.segment "HICODE"
dbg_face_apply:
        lda dbg_tele_on
        beq :+
        lda #0
        sta dbg_tele_on
        MOV16 tm_id, pl_mo
        MOV32 tm_x, dbg_tele
        MOV32 tm_y, dbg_tele+4
        jsr teleport_move
        OGET g_tmp, pl_mo, MO_FLOORZ, 4
        OPUT pl_mo, MO_Z, 4, g_tmp
        lda #1
        sta need_draw
:       lda dbg_face_on
        beq :+
        lda #0
        sta dbg_face_on
        MOV32 tb_anchor, dbg_face
        OPUT pl_mo, MO_ANGLE, 4, dbg_face
        lda #1
        sta need_draw
:       rts
.segment "LOWBSS"
dbg_face_on: .res 1
dbg_face:    .res 4
dbg_tele_on: .res 1
dbg_tele:    .res 8
.popseg
dbg_hook:                       ; a place for monitor breakpoints
        jmp dbg_hook2
.pushseg
.segment "HICODE"
; test driver: copy object record dbg_obj to SSB
dbg_hook2:
.ifdef SIGHTLOG
        lda sl_req
        beq :+
        lda #0
        sta sl_req
        jmp sight_key_test
:
.endif
        lda dbg_reu+3
        beq @o
        lda #0
        sta dbg_reu+3
        ldx #2
:       lda dbg_reu,x
        sta reu_a,x
        dex
        bpl :-
        lda #<SSB
        sta reu_c
        lda #>SSB
        sta reu_c+1
        lda #128
        sta reu_n
        lda #0
        sta reu_n+1
        jmp reu_fetch
@o:     lda dbg_obj
        ora dbg_obj+1
        beq :+
        OGET SSB, dbg_obj, 0, 128
        lda #0
        sta dbg_obj
        sta dbg_obj+1
:       rts
.segment "LOWBSS"
dbg_obj: .res 2
dbg_reu: .res 4
.popseg

; ---------------------------------------------------------------------------
; one tic (chapter 01 §3.1)
; ---------------------------------------------------------------------------
run_tic:
        lda #0
        sta tic_ran
        ; rebirth: reload the level
        lda pl_state
        cmp #PST_REBORN
        bne :+
        lda #GA_RELOAD
        sta gameaction
:       ; pending changes
        lda gameaction
        beq @level
        cmp #GA_RELOAD
        bne :+
        lda #0
        sta gameaction
        jsr start_level
        jmp @level
:       lda #0
        sta gameaction
        jsr level_completed
@level: jsr variant_tic
        INC32 gametic
        rts

; ---------------------------------------------------------------------------
; the turn-based variant: decide whether the level runs (VARIANT §2-§5)
; ---------------------------------------------------------------------------
variant_tic:
        jsr dbg_face_apply
        lda pl_state
        cmp #PST_LIVE
        beq @alive
        ; not alive: every tic runs with the delivered command
        lda #0
        sta act_kind
        jsr cmd_delivered
        jmp level_tic
@alive: lda act_kind
        jne @cont
        ; does the delivered command start an action?
        lda cmd_buttons
        jmi @wait                ; special command
        and #BT_ATTACK|BT_CHANGE
        beq :+
        lda #2
        bne @start
:       lda cmd_fwd
        ora cmd_side
        bne @step
        lda cmd_buttons
        and #BT_USE|BT_WAIT
        bne @step
        ; turn farther than 45 degrees from the anchor?
        OGET g_tmp, pl_mo, MO_ANGLE, 4
        clc
        lda g_tmp+2
        adc cmd_turn
        sta g_tmp+2
        lda g_tmp+3
        adc cmd_turn+1
        sta g_tmp+3
        SUB32 g_tmp, g_tmp, tb_anchor
        UCMPI32 g_tmp, ANG45+1
        jcc @wait
        UCMPI32 g_tmp, ANG270+ANG45
        jcs @wait
@step:  lda #1
@start: sta act_kind
        lda #1
        sta act_tic
        lda #0
        sta act_bad
        lda cmd_fwd
        sta rep_fwd
        lda cmd_side
        sta rep_side
        lda cmd_buttons
        sta rep_buttons
        jsr cmd_delivered
        jmp @run
@cont:  ; later tic of the action: the repeated command
        inc act_tic
        lda rep_fwd
        sta pl_cmd_fwd
        lda rep_side
        sta pl_cmd_side
        lda #0
        sta pl_cmd_turn
        sta pl_cmd_turn+1
        lda rep_buttons
        sta pl_cmd_buttons
        lda act_kind
        cmp #2
        bne @run
        lda act_tic
        cmp #9
        bcc @run
        lda act_bad
        beq @run
        lda pl_cmd_buttons
        and #<~BT_ATTACK
        sta pl_cmd_buttons
@run:   jsr level_tic
        ; end of a running tic: the action and the anchor
        lda pl_state
        cmp #PST_LIVE
        beq :+
        lda #0
        sta act_kind
        rts
:       OGET tb_anchor, pl_mo, MO_ANGLE, 4
        lda act_kind
        cmp #1
        bne @weap
        lda act_tic
        cmp #8
        bcc @r
        lda #0
        sta act_kind
@r:     rts
@weap:  ; weapon action: look at the weapon picture
        lda ps_state
        ora ps_state+1
        beq @notrdy
        RGET g_st, T_STATE, ps_state, 0, 8
        lda g_st+4
        cmp #ACT_WEAPON_READY
        beq @rdy
        cmp #ACT_RAISE_WEAPON
        beq @notrdy2
@notrdy:lda #1
        sta act_bad
@notrdy2:
        lda act_tic
        cmp #105
        bcc @r
        lda #0
        sta act_kind
        rts
@rdy:   lda act_tic
        cmp #8
        bcc @r
        lda #0
        sta act_kind
        rts
@wait:  ; waiting tic: only the free turn
        lda pl_mo
        ora pl_mo+1
        beq :+
        OGET g_tmp, pl_mo, MO_ANGLE, 4
        clc
        lda g_tmp+2
        adc cmd_turn
        sta g_tmp+2
        lda g_tmp+3
        adc cmd_turn+1
        sta g_tmp+3
        OPUT pl_mo, MO_ANGLE, 4, g_tmp
        lda cmd_turn
        ora cmd_turn+1
        beq :+
        inc need_draw
:       rts

cmd_delivered:
        lda cmd_fwd
        sta pl_cmd_fwd
        lda cmd_side
        sta pl_cmd_side
        lda cmd_turn
        sta pl_cmd_turn
        lda cmd_turn+1
        sta pl_cmd_turn+1
        lda cmd_buttons
        sta pl_cmd_buttons
        rts

; the level runs one tic (chapter 01 §3.1 "the level")
level_tic:
        lda #1
        sta tic_ran
        sta need_draw
        jsr player_think
        jsr run_thinkers
        jsr update_specials
        INC32 leveltime
        INC16 ticcount
        rts

; ---------------------------------------------------------------------------
; starting a game and a level
; ---------------------------------------------------------------------------
new_game:
        lda #0
        sta prndindex
        sta rndindex
        sta respawnmonsters
        lda gameskill
        cmp #4
        bne :+
        lda #1
        sta respawnmonsters
        jsr fast_monsters
:       lda #PST_REBORN
        sta pl_state
        lda #1
        sta gamemap
        ; fall through
start_level:
        lda pl_state
        cmp #PST_DEAD
        bne :+
        lda #PST_REBORN
        sta pl_state
:       lda #0
        sta act_kind
        sta gameaction
        CLR16 totalkills
        CLR16 totalitems
        CLR16 pl_killcount
        CLR16 pl_itemcount
        CLR16 pl_secretcount
        CLR32 leveltime
        CLR16 th_first
        CLR16 th_last
        LDI16 next_obj, 1
        jsr sight_changed       ; new level: no cached sight results
        CLR16 pl_mo
        jsr draw_loading
        lda #1
        jsr ovl_load
        jsr setup_level
        jsr spawn_specials
        LDI32 pl_viewz, 1       ; the mark: no tic of the player yet
        lda #1
        sta need_draw
        rts

; nightmare: demons and spectres faster, three missiles faster (chapter 01 §4.4)
fast_monsters:
        LDI16 g_tmp, 477
@l:     RGET g_st, T_STATE, g_tmp, 0, 8
        lda g_st+3
        lsr
        sta g_st+3
        ror g_st+2
        RPUT T_STATE, g_tmp, 0, 8, g_st
        INC16 g_tmp
        lda g_tmp
        cmp #<490
        bne @l
        LDI32 g_st, 20*FRACUNIT
        LDI16 g_tmp, MT_BARON_SHOT
        RPUT T_INFO, g_tmp, MI_SPEED, 4, g_st
        LDI16 g_tmp, MT_CACODEMON_SHOT
        RPUT T_INFO, g_tmp, MI_SPEED, 4, g_st
        LDI16 g_tmp, MT_IMP_SHOT
        RPUT T_INFO, g_tmp, MI_SPEED, 4, g_st
        rts

; ---------------------------------------------------------------------------
; finishing a level (chapter 01 §6)
; ---------------------------------------------------------------------------
level_completed:
        ; the player loses powers and keys
        ldx #4*6-1
        lda #0
:       sta pl_powers,x
        dex
        bpl :-
        ldx #5
:       sta pl_cards,x
        dex
        bpl :-
        sta pl_extralight
        sta pl_fixedcolormap
        CLR32 pl_damagecount
        CLR32 pl_bonuscount
        lda pl_mo
        ora pl_mo+1
        beq :+
        OGET g_tmp, pl_mo, MO_FLAGS, 4
        lda g_tmp+2
        and #<~(MF_SHADOWED >> 16)
        sta g_tmp+2
        OPUT pl_mo, MO_FLAGS, 4, g_tmp
:       ; next map (chapter 01 §6.3), 0-based
        lda secretexit
        beq @normal
        lda gamemap
        cmp #15
        bne :+
        lda #30
        sta nextmap
        jmp @have
:       cmp #31
        bne @have                ; unchanged
        lda #31
        sta nextmap
        jmp @have
@normal:lda gamemap
        cmp #31
        bcc :+
        lda #15
        sta nextmap
        jmp @have
:       sta nextmap              ; gamemap is the 0-based number of the next one
@have:  lda #3
        jsr ovl_load
        jsr intermission
        lda secretexit
        beq :+
        lda #1
        sta pl_didsecret
:       ; text screens, the end
        lda gamemap
        cmp #30
        bne :+
        jmp the_end
:       ldx nextmap
        inx
        stx gamemap
        jmp start_level

; ---------------------------------------------------------------------------
; command (chapter 01 §2.5) from keyboard and joystick in port 2
; ---------------------------------------------------------------------------
K_FWD   = 0
K_BACK  = 1
K_LEFT  = 2
K_RIGHT = 3
K_SLEFT = 4
K_SRIGHT= 5
K_FIRE  = 6
K_USE   = 7
K_WAIT  = 8
K_RUN   = 9
K_STRAFE= 10
K_FIRE2 = 11
K_RUN2  = 12
K_W1    = 13            ; .. 20
NUMKEYS = 21
; keyboard matrix position: column index (keymat), bit
key_col: .byte 1,1,1,2, 7,1, 2,7, 1,1, 5, 0,6, 7,7,1,1,2,2,3,3
key_bit: .byte $02,$20,$04,$04, $40,$40, $20,$10, $10,$80, $80, $02,$10, $01,$08,$01,$08,$01,$08,$01,$08
.segment "BSS"
keys:    .res NUMKEYS
joy:     .res 1
.segment "CODE"

read_input:
        jsr scan_keys
        ldx #7
:       lda keymat,x
        ora inject,x
        sta keymat,x
        dex
        bpl :-
        ldx #NUMKEYS-1
:       ldy key_col,x
        lda keymat,y
        and key_bit,x
        sta keys,x
        dex
        bpl :-
        lda $dc00
        eor #$ff
        and #$1f
        ora joyinj
        sta joy
        rts

make_cmd:
        jsr read_input
        lda #0
        sta cmd_fwd
        sta cmd_side
        sta cmd_turn
        sta cmd_turn+1
        sta cmd_buttons
        ; run (x = 1) and strafe
        ldx #0
        lda keys+K_RUN
        ora keys+K_RUN2
        beq :+
        inx
:       stx g_tmp                ; run
        ; turn held counter
        lda keys+K_LEFT
        ora keys+K_RIGHT
        sta g_tmp+1
        lda joy
        and #$0c
        ora g_tmp+1
        beq :+
        lda turnheld
        cmp #100
        bcs @th
        inc turnheld
        bne @th
:       lda #0
        sta turnheld
@th:    ; turn value
        LDI16 g_tmp+2, 320
        lda turnheld
        cmp #6
        bcc :+
        LDI16 g_tmp+2, 640
        lda g_tmp
        beq :+
        LDI16 g_tmp+2, 1280
:       ; left/right (keys, joystick)
        lda keys+K_STRAFE
        bne @strafe
        lda keys+K_LEFT
        jsr @tl
        lda joy
        and #4
        jsr @tl
        lda keys+K_RIGHT
        jsr @tr
        lda joy
        and #8
        jsr @tr
        jmp @fw
@strafe:lda keys+K_LEFT
        jsr @sl
        lda joy
        and #4
        jsr @sl
        lda keys+K_RIGHT
        jsr @sr
        lda joy
        and #8
        jsr @sr
@fw:    lda keys+K_FWD
        jsr @f
        lda joy
        and #1
        jsr @f
        lda keys+K_BACK
        jsr @b
        lda joy
        and #2
        jsr @b
        lda keys+K_SLEFT
        jsr @sl
        lda keys+K_SRIGHT
        jsr @sr
        ; buttons
        lda keys+K_FIRE
        ora keys+K_FIRE2
        sta g_tmp+1
        lda joy
        and #$10
        ora g_tmp+1
        beq :+
        lda #BT_ATTACK
        sta cmd_buttons
:       lda keys+K_USE
        beq :+
        lda cmd_buttons
        ora #BT_USE
        sta cmd_buttons
:       lda keys+K_WAIT
        beq :+
        lda cmd_buttons
        ora #BT_WAIT
        sta cmd_buttons
:       ; weapon keys: the lowest held one
        ldx #0
:       lda keys+K_W1,x
        bne @wk
        inx
        cpx #8
        bne :-
        beq @lim
@wk:    txa
        asl
        asl
        asl
        ora #BT_CHANGE
        ora cmd_buttons
        sta cmd_buttons
@lim:   ; clamp forward and sideways to 50 (they never get bigger here)
        rts
@tl:    beq @r
        clc
        lda cmd_turn
        adc g_tmp+2
        sta cmd_turn
        lda cmd_turn+1
        adc g_tmp+3
        sta cmd_turn+1
@r:     rts
@tr:    beq @r
        sec
        lda cmd_turn
        sbc g_tmp+2
        sta cmd_turn
        lda cmd_turn+1
        sbc g_tmp+3
        sta cmd_turn+1
        rts
@sl:    beq @r
        ldx g_tmp
        sec
        lda cmd_side
        sbc side_speed,x
        sta cmd_side
        rts
@sr:    beq @r
        ldx g_tmp
        clc
        lda cmd_side
        adc side_speed,x
        sta cmd_side
        rts
@f:     beq @r
        ldx g_tmp
        clc
        lda cmd_fwd
        adc fwd_speed,x
        sta cmd_fwd
        rts
@b:     beq @r
        ldx g_tmp
        sec
        lda cmd_fwd
        sbc fwd_speed,x
        sta cmd_fwd
        rts
fwd_speed:  .byte 25, 50
side_speed: .byte 24, 40

; wait until no key / button is held, then until one is pressed
wait_key:
:       jsr dbg_hook
        jsr read_input
        jsr any_input
        bne :-
:       jsr dbg_hook
        jsr read_input
        jsr any_input
        beq :-
        rts
any_input:
        ldx #7
        lda joy
:       ora keymat,x
        dex
        bpl :-
        cmp #0
        rts
