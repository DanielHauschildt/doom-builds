; =====================================================================
; ui_hu.asm -- messages and chat (linuxdoom hu_stuff.c + hu_lib.c), u1_
; Spec: chapter 10 §0.3, §0.5, §2.
; =====================================================================

%define u1_HU_FONTSTART  '!'
%define u1_HU_FONTSIZE   63
%define u1_HU_MAXLINE    80
%define u1_HU_MSGTIMEOUT 140
%define u1_HU_BROADCAST  5
%define u1_QUEUESIZE     128

; a text line
struc u1_tl
  .x:   resd 1
  .y:   resd 1
  .len: resd 1
  .buf: resb 84
endstruc

section .data
u1_n_font:      db 'STCFN000',0
; shift translation (§2.4): pairs key, shifted; 0 ends
u1_shift_pairs: db "'", '"', ',', '<', '-', '_', '.', '>', '/', '?'
                db '0', ')', '1', '!', '2', '@', '3', '#', '4', '$'
                db '5', '%', '6', '^', '7', '&', '8', '*', '9', '('
                db ';', ':', '=', '+', '\', '!', '`', "'", 0, 0
u1_destkeys:    db 'g', 'i', 'b', 'r'

section .bss
alignb 4
hu_font:                    resd u1_HU_FONTSIZE
u1_fonth:                   resd 1
chat_on:                    resd 1
message_on:                 resd 1
message_dontfuckwithme:     resd 1
message_nottobefuckedwith:  resd 1
message_counter:            resd 1
headsupactive:              resd 1
u1_hu_plr:                  resd 1
u1_shiftdown:               resd 1
u1_altdown:                 resd 1
u1_num_nobrainers:          resd 1
u1_chat_dest:               resd MAXPLAYERS
u1_cq_head:                 resd 1
u1_cq_tail:                 resd 1
u1_chatchars:               resb u1_QUEUESIZE
alignb 4
u1_w_message:               resb u1_tl_size
u1_w_chat:                  resb u1_tl_size
u1_w_title:                 resb u1_tl_size
u1_w_input:                 resb u1_tl_size*MAXPLAYERS
u1_lastmessage:             resb 84

section .text

; ---------------------------------------------------------------------
; HU_Init: load the font
; ---------------------------------------------------------------------
HU_Init:
        push    rbx
        mov     ebx, u1_HU_FONTSTART
.l:     mov     eax, ebx
        xor     edx, edx
        mov     ecx, 10
        div     ecx
        add     dl, '0'
        mov     [u1_n_font+7], dl
        xor     edx, edx
        div     ecx
        add     dl, '0'
        mov     [u1_n_font+6], dl
        add     al, '0'
        mov     [u1_n_font+5], al
        lea     rdi, [u1_n_font]
        call    W_CacheLumpName
        mov     [hu_font+rbx*4-u1_HU_FONTSTART*4], eax
        inc     ebx
        cmp     ebx, u1_HU_FONTSTART+u1_HU_FONTSIZE
        jb      .l
        mov     eax, [hu_font]
        movzx   eax, word [rax+patch_t.height]
        mov     [u1_fonth], eax
        pop     rbx
        ret

; u1_clearLine(rdi = line)
u1_clearLine:
        mov     dword [rdi+u1_tl.len], 0
        mov     byte [rdi+u1_tl.buf], 0
        ret

; u1_addChar(rdi = line, esi = char) -> eax 1 if added
u1_addChar:
        mov     eax, [rdi+u1_tl.len]
        cmp     eax, u1_HU_MAXLINE
        jae     .full
        mov     [rdi+u1_tl.buf+rax], sil
        inc     eax
        mov     [rdi+u1_tl.len], eax
        mov     byte [rdi+u1_tl.buf+rax], 0
        mov     eax, 1
        ret
.full:  xor     eax, eax
        ret

; u1_addString(rdi = line, rsi = zstring): append up to the line limit
u1_addString:
        test    rsi, rsi
        jz      .r
.l:     movzx   eax, byte [rsi]
        test    eax, eax
        jz      .r
        push    rsi
        push    rdi
        mov     esi, eax
        call    u1_addChar
        pop     rdi
        pop     rsi
        inc     rsi
        jmp     .l
.r:     ret

; u1_keyIn(rdi = line, esi = char byte) -> eax ate
u1_keyIn:
        cmp     esi, ' '
        jb      .nc
        cmp     esi, '_'
        ja      .nc
        call    u1_addChar
        mov     eax, 1
        ret
.nc:    cmp     esi, KEY_BACKSPACE
        jne     .ne
        mov     eax, [rdi+u1_tl.len]
        test    eax, eax
        jz      .ate
        dec     eax
        mov     [rdi+u1_tl.len], eax
        mov     byte [rdi+u1_tl.buf+rax], 0
.ate:   mov     eax, 1
        ret
.ne:    xor     eax, eax
        cmp     esi, KEY_ENTER
        sete    al
        ret

; u1_shiftx(edi = char byte) -> eax
u1_shiftx:
        mov     eax, edi
        cmp     eax, 'a'
        jb      .t
        cmp     eax, 'z'
        ja      .t
        sub     eax, 32
        ret
.t:     lea     rcx, [u1_shift_pairs]
.l:     mov     dl, [rcx]
        test    dl, dl
        jz      .r
        cmp     dl, al
        je      .f
        add     rcx, 2
        jmp     .l
.f:     movzx   eax, byte [rcx+1]
.r:     ret

; ---------------------------------------------------------------------
; HU_Start: the local player's body was created
; ---------------------------------------------------------------------
HU_Start:
        push    rbx
        imul    eax, [consoleplayer], player_size
        add     eax, players
        mov     [u1_hu_plr], eax
        mov     dword [rax+player.message], 0       ; a waiting message is lost
        xor     eax, eax
        mov     [message_on], eax
        mov     [message_dontfuckwithme], eax
        mov     [message_nottobefuckedwith], eax
        mov     [chat_on], eax
        ; message line
        lea     rdi, [u1_w_message]
        mov     dword [rdi+u1_tl.x], 0
        mov     dword [rdi+u1_tl.y], 0
        call    u1_clearLine
        ; chat line
        lea     rdi, [u1_w_chat]
        mov     dword [rdi+u1_tl.x], 0
        mov     eax, [u1_fonth]
        inc     eax
        mov     [rdi+u1_tl.y], eax
        call    u1_clearLine
        ; input buffers
        xor     ebx, ebx
.ib:    imul    edi, ebx, u1_tl_size
        add     rdi, u1_w_input
        call    u1_clearLine
        inc     ebx
        cmp     ebx, MAXPLAYERS
        jb      .ib
        ; map title
        lea     rdi, [u1_w_title]
        mov     dword [rdi+u1_tl.x], 0
        mov     eax, 167
        sub     eax, [u1_fonth]
        mov     [rdi+u1_tl.y], eax
        call    u1_clearLine
        xor     esi, esi                        ; slot address or 0
        mov     ecx, [gamemap]
        cmp     dword [gamemode], commercial
        jne     .d1
        dec     ecx
        cmp     ecx, 32
        jae     .tt
        lea     rsi, [txt_title_map01+rcx*4]
        cmp     dword [gamemission], pack_tnt
        jne     .np
        lea     rsi, [txt_title_tnt_map01+rcx*4]
.np:    cmp     dword [gamemission], pack_plut
        jne     .tt
        lea     rsi, [txt_title_plutonia_map01+rcx*4]
        jmp     .tt
.d1:    dec     ecx
        cmp     ecx, 9
        jae     .tt
        mov     eax, [gameepisode]
        cmp     eax, 5
        jne     .d2
        lea     rsi, [txt_title_episode_5]
        jmp     .tt
.d2:    dec     eax
        cmp     eax, 4
        jae     .tt
        imul    eax, eax, 9
        add     eax, ecx
        lea     rsi, [txt_title_e1m1+rax*4]
.tt:    test    rsi, rsi
        jz      .nt
        mov     esi, [rsi]
        lea     rdi, [u1_w_title]
        call    u1_addString
.nt:    mov     dword [headsupactive], 1
        pop     rbx
        ret

; ---------------------------------------------------------------------
; u1_drawLine(rdi = line, esi = draw cursor)
; ---------------------------------------------------------------------
u1_drawLine:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        mov     rbx, rdi
        mov     r14d, esi
        mov     r12d, [rbx+u1_tl.x]
        xor     r13d, r13d
.l:     cmp     r13d, [rbx+u1_tl.len]
        jae     .cur
        movzx   eax, byte [rbx+u1_tl.buf+r13]
        inc     r13d
        cmp     eax, 'a'
        jb      .up
        cmp     eax, 'z'
        ja      .up
        sub     eax, 32
.up:    cmp     eax, u1_HU_FONTSTART
        jb      .sp
        cmp     eax, '_'
        ja      .sp
        mov     ecx, [hu_font+rax*4-u1_HU_FONTSTART*4]
        movzx   ebp, word [rcx+patch_t.width]
        lea     eax, [r12+rbp]
        cmp     eax, SCREENWIDTH
        jg      .cur
        mov     edi, r12d
        mov     esi, [rbx+u1_tl.y]
        xor     edx, edx
        call    V_DrawPatchDirect
        add     r12d, ebp
        jmp     .l
.sp:    add     r12d, 4
        cmp     r12d, SCREENWIDTH
        jl      .l
.cur:   test    r14d, r14d
        jz      .r
        mov     ecx, [hu_font+('_'-u1_HU_FONTSTART)*4]
        movzx   eax, word [rcx+patch_t.width]
        add     eax, r12d
        cmp     eax, SCREENWIDTH
        jg      .r
        mov     edi, r12d
        mov     esi, [rbx+u1_tl.y]
        xor     edx, edx
        call    V_DrawPatchDirect
.r:     pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; HU_Drawer
; ---------------------------------------------------------------------
HU_Drawer:
        cmp     dword [message_on], 0
        je      .c
        lea     rdi, [u1_w_message]
        xor     esi, esi
        call    u1_drawLine
.c:     cmp     dword [chat_on], 0
        je      .t
        lea     rdi, [u1_w_chat]
        mov     esi, 1
        call    u1_drawLine
.t:     cmp     dword [automapactive], 0
        je      .r
        lea     rdi, [u1_w_title]
        xor     esi, esi
        call    u1_drawLine
.r:     ret

; ---------------------------------------------------------------------
; HU_Erase: restore the view border behind message and chat lines (§0.5)
; ---------------------------------------------------------------------
HU_Erase:
        cmp     dword [automapactive], 0
        jne     .r
        cmp     dword [viewwindowx], 0
        je      .r
        mov     edi, [u1_w_message+u1_tl.y]
        call    u1_eraseRows
        mov     edi, [u1_w_chat+u1_tl.y]
        call    u1_eraseRows
.r:     ret

; u1_eraseRows(edi = first row): font height + 1 rows
u1_eraseRows:
        push    rbx
        push    r12
        push    r13
        mov     ebx, edi
        mov     r12d, [u1_fonth]
        lea     r12d, [rbx+r12+1]               ; end row
.l:     cmp     ebx, r12d
        jge     .r
        imul    r13d, ebx, SCREENWIDTH
        mov     eax, [viewwindowy]
        cmp     ebx, eax
        jl      .full
        add     eax, [viewheight]
        cmp     ebx, eax
        jge     .full
        mov     edi, r13d
        mov     esi, [viewwindowx]
        call    R_VideoErase
        mov     edi, r13d
        add     edi, [viewwindowx]
        add     edi, [viewwidth]                ; low detail: half width (original mistake)
        mov     esi, [viewwindowx]
        call    R_VideoErase
        jmp     .n
.full:  mov     edi, r13d
        mov     esi, SCREENWIDTH
        call    R_VideoErase
.n:     inc     ebx
        jmp     .l
.r:     pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; u1_showMessage(rdi = prefix or 0, rsi = text): replace the message line
; ---------------------------------------------------------------------
u1_showMessage:
        push    rbx
        push    rsi
        mov     rbx, rdi
        lea     rdi, [u1_w_message]
        call    u1_clearLine
        lea     rdi, [u1_w_message]
        mov     rsi, rbx
        call    u1_addString
        pop     rsi
        lea     rdi, [u1_w_message]
        call    u1_addString
        pop     rbx
        ret

; ---------------------------------------------------------------------
; HU_Ticker
; ---------------------------------------------------------------------
HU_Ticker:
        push    rbx
        push    r12
        push    r13
        mov     eax, [message_counter]
        test    eax, eax
        jz      .m1
        dec     eax
        mov     [message_counter], eax
        jnz     .m1
        mov     dword [message_on], 0
        mov     dword [message_nottobefuckedwith], 0
.m1:    mov     ebx, [u1_hu_plr]
        test    ebx, ebx
        jz      .out
        mov     eax, [showMessages]
        or      eax, [message_dontfuckwithme]
        jz      .chat
        mov     esi, [rbx+player.message]
        test    esi, esi
        jz      .chat
        cmp     dword [message_nottobefuckedwith], 0
        je      .show
        cmp     dword [message_dontfuckwithme], 0
        je      .chat
.show:  push    rsi
        push    rsi
        mov     rdi, rsi                ; messages also go to the serial port
        call    I_Print
        mov     rdi, s_nl
        call    I_Print
        pop     rsi
        pop     rsi
        xor     edi, edi
        call    u1_showMessage
        mov     dword [rbx+player.message], 0
        mov     dword [message_on], 1
        mov     dword [message_counter], u1_HU_MSGTIMEOUT
        mov     eax, [message_dontfuckwithme]
        mov     [message_nottobefuckedwith], eax
        mov     dword [message_dontfuckwithme], 0
.chat:  cmp     dword [netgame], 0
        je      .out
        xor     r12d, r12d
.pl:    cmp     dword [playeringame+r12*4], 0
        je      .next
        cmp     r12d, [consoleplayer]
        je      .next
        imul    r13d, r12d, player_size
        add     r13, players
        movsx   eax, byte [r13+player.cmd+ticcmd.chatchar]
        test    eax, eax
        jz      .next
        cmp     eax, u1_HU_BROADCAST
        jg      .letter
        mov     [u1_chat_dest+r12*4], eax
        jmp     .clr
.letter:
        movzx   esi, al
        cmp     esi, 'a'
        jb      .k
        cmp     esi, 'z'
        ja      .k
        sub     esi, 32
.k:     mov     ebx, esi
        imul    edi, r12d, u1_tl_size
        add     rdi, u1_w_input
        call    u1_keyIn
        test    eax, eax
        jz      .clr
        cmp     ebx, KEY_ENTER
        jne     .clr
        imul    edi, r12d, u1_tl_size
        add     rdi, u1_w_input
        cmp     dword [rdi+u1_tl.len], 0
        je      .reset
        mov     eax, [u1_chat_dest+r12*4]
        cmp     eax, u1_HU_BROADCAST
        je      .msg
        mov     ecx, [consoleplayer]
        inc     ecx
        cmp     eax, ecx
        jne     .reset
.msg:   lea     rsi, [rdi+u1_tl.buf]
        mov     edi, [txt_chat_player_0+r12*4]
        call    u1_showMessage
        mov     dword [message_nottobefuckedwith], 1
        mov     dword [message_on], 1
        mov     dword [message_counter], u1_HU_MSGTIMEOUT
        mov     esi, 87                         ; sfx_tink
        cmp     dword [gamemode], commercial
        jne     .snd
        mov     esi, 108                        ; sfx_radio
.snd:   xor     edi, edi
        call    S_StartSound
.reset: imul    edi, r12d, u1_tl_size
        add     rdi, u1_w_input
        call    u1_clearLine
.clr:   mov     byte [r13+player.cmd+ticcmd.chatchar], 0
.next:  inc     r12d
        cmp     r12d, MAXPLAYERS
        jb      .pl
.out:   pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; HU_queueChatChar(edi = char), HU_dequeueChatChar() -> eax
; ---------------------------------------------------------------------
HU_queueChatChar:
        mov     eax, [u1_cq_head]
        lea     ecx, [rax+1]
        and     ecx, u1_QUEUESIZE-1
        cmp     ecx, [u1_cq_tail]
        jne     .put
        mov     eax, [u1_hu_plr]
        test    eax, eax
        jz      .r
        mov     edx, [txt_chat_unsent]
        mov     [rax+player.message], edx
        ret
.put:   mov     [u1_chatchars+rax], dil
        mov     [u1_cq_head], ecx
.r:     ret

HU_dequeueChatChar:
        mov     ecx, [u1_cq_tail]
        xor     eax, eax
        cmp     ecx, [u1_cq_head]
        je      .r
        movzx   eax, byte [u1_chatchars+rcx]
        inc     ecx
        and     ecx, u1_QUEUESIZE-1
        mov     [u1_cq_tail], ecx
.r:     ret

; u1_setLastMessage(rsi = text): copy to lastmessage, give it to the player
u1_setLastMessage:
        lea     rdi, [u1_lastmessage]
        mov     ecx, u1_HU_MAXLINE
.l:     mov     al, [rsi]
        mov     [rdi], al
        test    al, al
        jz      .d
        inc     rsi
        inc     rdi
        dec     ecx
        jnz     .l
        mov     byte [rdi], 0
.d:     mov     eax, [u1_hu_plr]
        test    eax, eax
        jz      .r
        mov     dword [rax+player.message], u1_lastmessage
.r:     ret

; ---------------------------------------------------------------------
; HU_Responder(rdi = event) -> eax eaten
; ---------------------------------------------------------------------
HU_Responder:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        xor     r12d, r12d                      ; eatkey
        mov     eax, [rbx+event.data1]
        cmp     eax, KEY_RSHIFT
        jne     .alt
        xor     ecx, ecx
        cmp     dword [rbx+event.type], ev_keydown
        sete    cl
        mov     [u1_shiftdown], ecx
        jmp     .ret
.alt:   cmp     eax, KEY_RALT
        jne     .kd
        xor     ecx, ecx
        cmp     dword [rbx+event.type], ev_keydown
        sete    cl
        mov     [u1_altdown], ecx
        jmp     .ret
.kd:    cmp     dword [rbx+event.type], ev_keydown
        jne     .ret
        cmp     dword [chat_on], 0
        jne     .typing
        ; ---- chat closed ----
        cmp     eax, KEY_ENTER
        jne     .tog
        mov     dword [message_on], 1
        mov     dword [message_counter], u1_HU_MSGTIMEOUT
        mov     r12d, 1
        jmp     .ret
.tog:   cmp     dword [netgame], 0
        je      .ret
        cmp     eax, 't'
        jne     .dest
.open:  mov     r12d, 1
        mov     dword [chat_on], 1
        lea     rdi, [u1_w_chat]
        call    u1_clearLine
        mov     edi, u1_HU_BROADCAST            ; the address is always 5 (§2.4)
        call    HU_queueChatChar
        jmp     .ret
.dest:  ; more than two players?
        mov     ecx, [playeringame]
        add     ecx, [playeringame+4]
        add     ecx, [playeringame+8]
        add     ecx, [playeringame+12]
        cmp     ecx, 2
        jle     .ret
        xor     ecx, ecx
.dl:    movzx   edx, byte [u1_destkeys+rcx]
        cmp     eax, edx
        jne     .dn
        cmp     ecx, [consoleplayer]
        je      .self
        cmp     dword [playeringame+rcx*4], 0
        jne     .open
        jmp     .dn
.self:  mov     edx, [u1_num_nobrainers]
        inc     edx
        mov     [u1_num_nobrainers], edx
        mov     esi, [txt_chat_to_yourself_1]
        cmp     edx, 3
        jl      .sm
        mov     esi, [txt_chat_to_yourself_2]
        cmp     edx, 6
        jl      .sm
        mov     esi, [txt_chat_to_yourself_3]
        cmp     edx, 9
        jl      .sm
        mov     esi, [txt_chat_to_yourself_4]
        cmp     edx, 32
        jl      .sm
        mov     esi, [txt_chat_to_yourself_5]
.sm:    mov     edx, [u1_hu_plr]
        test    edx, edx
        jz      .dn
        mov     [rdx+player.message], esi
.dn:    inc     ecx
        cmp     ecx, MAXPLAYERS
        jb      .dl
        jmp     .ret
        ; ---- typing ----
.typing:
        movzx   r13d, al                        ; c = unsigned char
        cmp     dword [u1_altdown], 0
        je      .plain
        sub     r13d, '0'
        and     r13d, 0xff
        cmp     r13d, 9
        ja      .ret
        mov     edi, KEY_ENTER
        call    HU_queueChatChar
        mov     ebx, [txt_chat_macro_0+r13*4]
.mq:    movzx   edi, byte [rbx]
        test    edi, edi
        jz      .mqe
        call    HU_queueChatChar
        inc     rbx
        jmp     .mq
.mqe:   mov     edi, KEY_ENTER
        call    HU_queueChatChar
        mov     dword [chat_on], 0
        mov     esi, [txt_chat_macro_0+r13*4]
        call    u1_setLastMessage
        mov     r12d, 1
        jmp     .ret
.plain: cmp     dword [u1_shiftdown], 0
        jne     .sx
        cmp     r13d, 'a'
        jb      .ns
        cmp     r13d, 'z'
        ja      .ns
.sx:    mov     edi, r13d
        call    u1_shiftx
        mov     r13d, eax
.ns:    lea     rdi, [u1_w_chat]
        mov     esi, r13d
        call    u1_keyIn
        mov     r12d, eax
        test    eax, eax
        jz      .ne
        mov     edi, r13d
        call    HU_queueChatChar
.ne:    cmp     r13d, KEY_ENTER
        jne     .esc
        mov     dword [chat_on], 0
        cmp     dword [u1_w_chat+u1_tl.len], 0
        je      .ret
        lea     rsi, [u1_w_chat+u1_tl.buf]
        call    u1_setLastMessage
        jmp     .ret
.esc:   cmp     r13d, KEY_ESCAPE
        jne     .ret
        mov     dword [chat_on], 0
.ret:   mov     eax, r12d
        pop     r13
        pop     r12
        pop     rbx
        ret
