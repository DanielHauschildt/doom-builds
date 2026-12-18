// hu_stuff.S - messages, chat and map title.  Chapter 10 §0.3, §0.5 (strips behind texts), §2.
.include "doom.inc"

.equ HU_MAXLINE, 80
.equ HU_MSGTIMEOUT, 140
.equ HU_BROADCAST, 5
.equ HU_FONTSTART, '!'
.equ HU_FONTEND, '_'
.equ HU_FONTSIZE, HU_FONTEND - HU_FONTSTART + 1
.equ QUEUESIZE, 128
// a text line: w length, then up to 80 characters and a NUL
.equ HL_LEN, 0
.equ HL_BUF, 4
.equ HL_SIZE, 88

.macro PLYR reg
    ldrw    w9, consoleplayer
    mov     w10, #PLAYER_SIZE
    adrl    \reg, players
    umaddl  \reg, w9, w10, \reg
.endm

// ================================================================ line helpers
// hu_addChar(x0 line, w1 c) -> w0 1 if added
hu_addChar:
    ldr     w2, [x0, #HL_LEN]
    cmp     w2, #HU_MAXLINE
    b.ge    1f
    add     x3, x0, #HL_BUF
    strb    w1, [x3, w2, uxtw]
    add     w2, w2, #1
    str     w2, [x0, #HL_LEN]
    strb    wzr, [x3, w2, uxtw]
    mov     w0, #1
    ret
1:  mov     w0, #0
    ret

// hu_clearLine(x0 line)
hu_clearLine:
    str     wzr, [x0, #HL_LEN]
    strb    wzr, [x0, #HL_BUF]
    ret

// hu_addText(x0 line, x1 text): appends characters until NUL or the line is full
hu_addText:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     x19, x0
    mov     x20, x1
1:  ldrb    w1, [x20], #1
    cbz     w1, 2f
    mov     x0, x19
    bl      hu_addChar
    b       1b
2:  ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// hu_keyInLine(x0 line, w1 c) -> w0 1 if the key is used (§2.4)
hu_keyInLine:
    cmp     w1, #' '
    b.lo    1f
    cmp     w1, #'_'
    b.hi    1f
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    bl      hu_addChar
    ldp     x29, x30, [sp], #16
    mov     w0, #1
    ret
1:  cmp     w1, #KEY_BACKSPACE
    b.ne    2f
    ldr     w2, [x0, #HL_LEN]
    cbz     w2, 3f
    sub     w2, w2, #1
    str     w2, [x0, #HL_LEN]
    add     x3, x0, #HL_BUF
    strb    wzr, [x3, w2, uxtw]
3:  mov     w0, #1
    ret
2:  cmp     w1, #KEY_ENTER
    cset    w0, eq
    ret

// hu_drawLine(x0 line, w1 y, w2 cursor) - §0.3, §2.1
hu_drawLine:
    fenter
    mov     x19, x0
    mov     w20, w1
    mov     w21, w2
    mov     w22, #0                 // x
    mov     w23, #0                 // index
    ldr     w24, [x19, #HL_LEN]
    adrl    x25, hu_font
1:  cmp     w23, w24
    b.ge    5f
    add     x0, x19, #HL_BUF
    ldrb    w0, [x0, w23, uxtw]
    add     w23, w23, #1
    sub     w1, w0, #'a'
    cmp     w1, #25
    b.hi    2f
    sub     w0, w0, #32             // small letters as capitals
2:  cmp     w0, #HU_FONTSTART
    b.lo    4f
    cmp     w0, #HU_FONTEND
    b.hi    4f
    sub     w0, w0, #HU_FONTSTART
    ldr     x3, [x25, w0, uxtw #3]
    ldrsh   w1, [x3]
    add     w26, w22, w1
    cmp     w26, #SCREENWIDTH
    b.gt    5f
    mov     w0, w22
    mov     w1, w20
    mov     w2, #0
    bl      V_DrawPatch
    mov     w22, w26
    b       1b
4:  add     w22, w22, #4
    cmp     w22, #SCREENWIDTH
    b.lt    1b
5:  cbz     w21, 9f
    ldr     x3, [x25, #8*('_' - HU_FONTSTART)]
    ldrsh   w1, [x3]
    add     w1, w1, w22
    cmp     w1, #SCREENWIDTH
    b.gt    9f
    mov     w0, w22
    mov     w1, w20
    mov     w2, #0
    bl      V_DrawPatch
9:  fexit

// ================================================================ HU_Init
func HU_Init
    fenter
    mov     w19, #HU_FONTSTART
    adrl    x20, hu_font
1:  adrl    x0, hu_namebuf
    adrl    x1, .Lhu_f_font
    mov     w2, w19
    bl      M_Sprintf
    adrl    x0, hu_namebuf
    bl      W_CacheLumpName
    str     x0, [x20], #8
    add     w19, w19, #1
    cmp     w19, #HU_FONTEND
    b.ls    1b
    adrl    x0, hu_font
    ldr     x0, [x0]
    ldrsh   w0, [x0, #2]            // font height = height of '!'
    strw    w0, hu_fontheight
    fexit

// ================================================================ HU_Start  (§2.1: the local player's body was created)
func HU_Start
    fenter
    strw    wzr, message_on
    strw    wzr, message_dontfuckwithme
    strw    wzr, hu_nottobefreed
    strw    wzr, chat_on
    PLYR    x19
    str     xzr, [x19, #PL_MESSAGE]  // a waiting message is lost
    adrl    x0, hu_msgline
    bl      hu_clearLine
    adrl    x0, hu_chatline
    bl      hu_clearLine
    mov     w20, #0
1:  adrl    x0, hu_inbuf
    mov     w1, #HL_SIZE
    umaddl  x0, w20, w1, x0
    bl      hu_clearLine
    add     w20, w20, #1
    cmp     w20, #MAXPLAYERS
    b.lo    1b
    // the map title
    adrl    x0, hu_titleline
    bl      hu_clearLine
    ldrw    w0, gamemode
    ldrw    w1, gameepisode
    ldrw    w2, gamemap
    cmp     w0, #GM_COMMERCIAL
    b.ne    2f
    sub     w2, w2, #1
    cmp     w2, #32
    b.hs    9f                      // from MAP33 on: empty
    adrl    x3, .Lhu_titles2
    ldr     x1, [x3, w2, uxtw #3]
    b       8f
2:  cmp     w1, #5
    b.ne    3f
    adrl    x1, txt_title_episode_5
    b       8f
3:  sub     w1, w1, #1
    cmp     w1, #4
    b.hs    9f
    sub     w2, w2, #1
    cmp     w2, #9
    b.hs    9f
    mov     w4, #9
    madd    w1, w1, w4, w2
    adrl    x3, .Lhu_titles1
    ldr     x1, [x3, w1, uxtw #3]
8:  adrl    x0, hu_titleline
    bl      hu_addText
9:  fexit

// ================================================================ HU_Drawer  (§2.1 order: message, chat, title)
func HU_Drawer
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, message_on
    cbz     w0, 1f
    adrl    x0, hu_msgline
    mov     w1, #0
    mov     w2, #0
    bl      hu_drawLine
1:  ldrw    w0, chat_on
    cbz     w0, 2f
    adrl    x0, hu_chatline
    ldrw    w1, hu_fontheight
    add     w1, w1, #1
    mov     w2, #1
    bl      hu_drawLine
2:  ldrw    w0, automapactive
    cbz     w0, 3f
    adrl    x0, hu_titleline
    ldrw    w2, hu_fontheight
    mov     w1, #167
    sub     w1, w1, w2
    mov     w2, #0
    bl      hu_drawLine
3:  ldp     x29, x30, [sp], #16
    ret

// ================================================================ HU_Erase  (§0.5 "behind texts")
// rows of the message line and of the chat line get the border back outside the view
func HU_Erase
    fenter
    ldrw    w0, automapactive
    cbnz    w0, 9f
    ldrw    w21, viewwindowx
    cbz     w21, 9f
    ldrw    w22, hu_fontheight
    add     w22, w22, #1
    lsl     w22, w22, #1            // message rows + chat rows, one after the other
    mov     w19, #0                 // row
    ldrw    w23, viewwindowy
    ldrw    w24, viewheight
    add     w24, w24, w23
    ldrw    w25, viewwidth
1:  cmp     w19, w22
    b.ge    9f
    mov     w0, #SCREENWIDTH
    mul     w20, w19, w0
    cmp     w19, w23
    b.lt    2f
    cmp     w19, w24
    b.ge    2f
    mov     w0, w20
    mov     w1, w21
    bl      R_VideoErase            // left border
    add     w0, w20, w21
    add     w0, w0, w25             // "right" border: left edge + viewwidth (wrong in low detail, kept)
    mov     w1, w21
    bl      R_VideoErase
    b       3f
2:  mov     w0, w20
    mov     w1, #SCREENWIDTH
    bl      R_VideoErase
3:  add     w19, w19, #1
    b       1b
9:  fexit

// ================================================================ HU_Ticker  (§2.2, §2.5)
func HU_Ticker
    fenter
    // 1. countdown
    ldrw    w0, message_counter
    cbz     w0, 1f
    subs    w0, w0, #1
    strw    w0, message_counter
    b.ne    1f
    strw    wzr, message_on
    strw    wzr, hu_nottobefreed
1:  // 2. show a waiting message
    PLYR    x19
    ldrw    w0, showMessages
    ldrw    w20, message_dontfuckwithme
    orr     w0, w0, w20
    cbz     w0, 3f
    ldr     x1, [x19, #PL_MESSAGE]
    cbz     x1, 3f
    ldrw    w0, hu_nottobefreed
    cbz     w0, 2f
    cbz     w20, 3f
2:  adrl    x0, hu_msgline
    bl      hu_clearLine
    adrl    x0, hu_msgline
    ldr     x1, [x19, #PL_MESSAGE]
    bl      hu_addText
    str     xzr, [x19, #PL_MESSAGE]
    mov     w0, #1
    strw    w0, message_on
    mov     w0, #HU_MSGTIMEOUT
    strw    w0, message_counter
    strw    w20, hu_nottobefreed
    strw    wzr, message_dontfuckwithme
3:  // 3. chat letters of the other players
    ldrw    w0, netgame
    cbz     w0, 9f
    mov     w20, #0
4:  adrl    x0, playeringame
    ldr     w0, [x0, w20, uxtw #2]
    cbz     w0, 8f
    ldrw    w0, consoleplayer
    cmp     w0, w20
    b.eq    8f
    adrl    x21, players
    mov     w0, #PLAYER_SIZE
    umaddl  x21, w20, w0, x21
    ldrb    w22, [x21, #PL_CMD_CHAT]
    cbz     w22, 8f
    cmp     w22, #HU_BROADCAST
    b.hi    5f
    adrl    x0, hu_chatdest
    str     w22, [x0, w20, uxtw #2]  // an address
    b       7f
5:  sub     w0, w22, #'a'
    cmp     w0, #25
    b.hi    51f
    sub     w22, w22, #32
51: adrl    x23, hu_inbuf
    mov     w0, #HL_SIZE
    umaddl  x23, w20, w0, x23
    mov     x0, x23
    mov     w1, w22
    bl      hu_keyInLine
    cbz     w0, 7f
    cmp     w22, #KEY_ENTER
    b.ne    7f
    ldr     w0, [x23, #HL_LEN]
    cbz     w0, 6f
    adrl    x0, hu_chatdest
    ldr     w0, [x0, w20, uxtw #2]
    cmp     w0, #HU_BROADCAST
    b.eq    52f
    ldrw    w1, consoleplayer
    add     w1, w1, #1
    cmp     w0, w1
    b.ne    6f
52: adrl    x0, hu_msgline
    bl      hu_clearLine
    adrl    x1, .Lhu_plrnames
    ldr     x1, [x1, w20, uxtw #3]
    adrl    x0, hu_msgline
    bl      hu_addText
    adrl    x0, hu_msgline
    add     x1, x23, #HL_BUF
    bl      hu_addText
    mov     w0, #1
    strw    w0, hu_nottobefreed
    strw    w0, message_on
    mov     w0, #HU_MSGTIMEOUT
    strw    w0, message_counter
    mov     w1, #sfx_tink
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.ne    53f
    mov     w1, #sfx_radio
53: mov     x0, #0
    bl      S_StartSound
6:  mov     x0, x23
    bl      hu_clearLine
7:  strb    wzr, [x21, #PL_CMD_CHAT]
8:  add     w20, w20, #1
    cmp     w20, #MAXPLAYERS
    b.lo    4b
9:  fexit

// ================================================================ chat queue (§2.4)
// hu_queueChatChar(w0 c)
hu_queueChatChar:
    ldrw    w1, hu_qhead
    ldrw    w2, hu_qtail
    add     w3, w1, #1
    and     w3, w3, #QUEUESIZE-1
    cmp     w3, w2
    b.ne    1f
    PLYR    x4
    adrl    x5, txt_chat_unsent
    str     x5, [x4, #PL_MESSAGE]
    ret
1:  adrl    x4, hu_queue
    strb    w0, [x4, w1, uxtw]
    strw    w3, hu_qhead
    ret

// HU_dequeueChatChar() -> w0 next character or 0
func HU_dequeueChatChar
    ldrw    w1, hu_qhead
    ldrw    w2, hu_qtail
    cmp     w1, w2
    b.eq    1f
    adrl    x4, hu_queue
    ldrb    w0, [x4, w2, uxtw]
    add     w2, w2, #1
    and     w2, w2, #QUEUESIZE-1
    strw    w2, hu_qtail
    ret
1:  mov     w0, #0
    ret

// ================================================================ HU_Responder(x0 ev) -> w0 used up  (§2.3, §2.4)
func HU_Responder
    fenter
    mov     w19, #0                 // eatkey
    ldr     w20, [x0, #EV_TYPE]
    ldr     w21, [x0, #EV_DATA1]
    cmp     w21, #KEY_RSHIFT
    b.ne    1f
    cmp     w20, #ev_keydown
    cset    w0, eq
    strw    w0, hu_shiftdown
    b       .Lhr_out
1:  cmp     w21, #KEY_RALT
    b.ne    2f
    cmp     w20, #ev_keydown
    cset    w0, eq
    strw    w0, hu_altdown
    b       .Lhr_out
2:  cmp     w20, #ev_keydown
    b.ne    .Lhr_out
    PLYR    x22
    ldrw    w0, chat_on
    cbnz    w0, .Lhr_typing
    // chat closed
    cmp     w21, #KEY_ENTER
    b.ne    3f
    mov     w0, #1                  // show the last message again
    strw    w0, message_on
    mov     w0, #HU_MSGTIMEOUT
    strw    w0, message_counter
    mov     w19, #1
    b       .Lhr_out
3:  ldrw    w0, netgame
    cbz     w0, .Lhr_out
    cmp     w21, #'t'
    b.ne    4f
    bl      .Lhr_open
    b       .Lhr_out
4:  // players in the game
    adrl    x1, playeringame
    ldr     w0, [x1]
    ldr     w2, [x1, #4]
    add     w0, w0, w2
    ldr     w2, [x1, #8]
    add     w0, w0, w2
    ldr     w2, [x1, #12]
    add     w0, w0, w2
    cmp     w0, #2
    b.le    .Lhr_out
    mov     w23, #0
5:  adrl    x0, .Lhu_destkeys
    ldrb    w0, [x0, w23, uxtw]
    cmp     w21, w0
    b.ne    7f
    ldrw    w1, consoleplayer
    adrl    x0, playeringame
    ldr     w0, [x0, w23, uxtw #2]
    cbz     w0, 6f
    cmp     w23, w1
    b.eq    6f
    bl      .Lhr_open
    b       .Lhr_out
6:  cmp     w23, w1
    b.ne    7f
    // talking to oneself: a message, the key is passed on
    ldrw    w0, hu_nobrainers
    add     w0, w0, #1
    strw    w0, hu_nobrainers
    adrl    x1, txt_chat_to_yourself_1
    cmp     w0, #3
    b.lt    61f
    adrl    x1, txt_chat_to_yourself_2
    cmp     w0, #6
    b.lt    61f
    adrl    x1, txt_chat_to_yourself_3
    cmp     w0, #9
    b.lt    61f
    adrl    x1, txt_chat_to_yourself_4
    cmp     w0, #32
    b.lt    61f
    adrl    x1, txt_chat_to_yourself_5
61: str     x1, [x22, #PL_MESSAGE]
7:  add     w23, w23, #1
    cmp     w23, #MAXPLAYERS
    b.lo    5b
    b       .Lhr_out

.Lhr_typing:
    ldrw    w0, hu_altdown
    cbz     w0, 3f
    // Alt + digit: ready-made text
    sub     w23, w21, #'0'
    cmp     w23, #9
    b.hi    .Lhr_out
    adrl    x0, hu_chatmacros
    ldr     x24, [x0, w23, uxtw #3]
    mov     w0, #KEY_ENTER
    bl      hu_queueChatChar
    mov     x25, x24
1:  ldrb    w0, [x25], #1
    cbz     w0, 2f
    bl      hu_queueChatChar
    b       1b
2:  mov     w0, #KEY_ENTER
    bl      hu_queueChatChar
    strw    wzr, chat_on
    adrl    x0, hu_lastmessage
    bl      hu_clearLine
    adrl    x0, hu_lastmessage
    mov     x1, x24
    bl      hu_addText
    adrl    x0, hu_lastmessage + HL_BUF
    str     x0, [x22, #PL_MESSAGE]
    mov     w19, #1
    b       .Lhr_out
3:  // letters become capitals; with Shift the table
    mov     w23, w21
    sub     w0, w23, #'a'
    cmp     w0, #25
    b.hi    4f
    sub     w23, w23, #32
    b       6f
4:  ldrw    w0, hu_shiftdown
    cbz     w0, 6f
    adrl    x1, .Lhu_shiftfrom
    mov     w2, #0
5:  ldrb    w3, [x1, x2]
    cbz     w3, 6f
    cmp     w3, w23
    b.eq    51f
    add     x2, x2, #1
    b       5b
51: adrl    x1, .Lhu_shiftto
    ldrb    w23, [x1, x2]
6:  adrl    x0, hu_chatline
    mov     w1, w23
    bl      hu_keyInLine
    mov     w19, w0
    cbz     w19, 7f
    mov     w0, w23
    bl      hu_queueChatChar
7:  cmp     w23, #KEY_ENTER
    b.ne    8f
    strw    wzr, chat_on
    adrl    x0, hu_chatline
    ldr     w1, [x0, #HL_LEN]
    cbz     w1, .Lhr_out
    adrl    x0, hu_lastmessage
    bl      hu_clearLine
    adrl    x0, hu_lastmessage
    adrl    x1, hu_chatline + HL_BUF
    bl      hu_addText
    adrl    x0, hu_lastmessage + HL_BUF
    str     x0, [x22, #PL_MESSAGE]
    b       .Lhr_out
8:  cmp     w23, #KEY_ESCAPE
    b.ne    .Lhr_out
    strw    wzr, chat_on
.Lhr_out:
    mov     w0, w19
    fexit

// opening the chat: empty line, address queued (always 5), key used up
.Lhr_open:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w19, #1
    strw    w19, chat_on
    adrl    x0, hu_chatline
    bl      hu_clearLine
    mov     w0, #HU_BROADCAST
    bl      hu_queueChatChar
    ldp     x29, x30, [sp], #16
    ret

// ================================================================ data
    .section .rodata
    .balign 8
.Lhu_titles1:
.irp e,1,2,3,4
.irp m,1,2,3,4,5,6,7,8,9
    .quad txt_title_E\e\()M\m
.endr
.endr
.Lhu_titles2:
.irp m,01,02,03,04,05,06,07,08,09,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32
    .quad txt_title_MAP\m
.endr
.Lhu_plrnames:
    .quad txt_chat_player_0, txt_chat_player_1, txt_chat_player_2, txt_chat_player_3
.Lhu_destkeys:  .ascii "gibr"
.Lhu_shiftfrom: .ascii "',-./\\1234567890;=`"
                .byte 0
.Lhu_shiftto:   .ascii "\"<_>?!!@#$%^&*():+'"
                .byte 0
.Lhu_f_font:    .asciz "STCFN%03d"

    .data
    .balign 8
// chat macros: settings chatmacro0..chatmacro9
hu_chatmacros:
    .quad txt_chat_macro_0, txt_chat_macro_1, txt_chat_macro_2, txt_chat_macro_3, txt_chat_macro_4
    .quad txt_chat_macro_5, txt_chat_macro_6, txt_chat_macro_7, txt_chat_macro_8, txt_chat_macro_9
hu_font:            .space 8*HU_FONTSIZE
hu_namebuf:         .space 16
    .balign 4
hu_msgline:         .space HL_SIZE
hu_chatline:        .space HL_SIZE
hu_titleline:       .space HL_SIZE
hu_lastmessage:     .space HL_SIZE
hu_inbuf:           .space HL_SIZE*MAXPLAYERS
hu_queue:           .space QUEUESIZE
hu_chatdest:        .word 0, 0, 0, 0
hu_fontheight:      .word 7
message_on:         .word 0
message_counter:    .word 0
hu_nottobefreed:    .word 0
hu_shiftdown:       .word 0
hu_altdown:         .word 0
hu_nobrainers:      .word 0
hu_qhead:           .word 0
hu_qtail:           .word 0
    .global message_dontfuckwithme, chat_on
message_dontfuckwithme: .word 0       // set by the menu: the next message has priority
chat_on:            .word 0
