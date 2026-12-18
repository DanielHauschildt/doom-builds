; ===========================================================================
; hu_stuff.asm - heads-up text: font, message line, chat, map title
; (hu_lib + hu_stuff, spec 10 §0.3, §2)
; ===========================================================================

%define HU_FONTSTART  '!'
%define HU_FONTSIZE   63
%define HU_MAXLINE    80
%define HU_MSGTIMEOUT (4*TICRATE)
%define HU_BROADCAST  5
%define HU_QUEUESIZE  128

struc hutl_t                    ; hu_textline_t (font is always hu_font)
  .x           resd 1
  .y           resd 1
  .len         resd 1
  .needsupdate resd 1
  .l           resb HU_MAXLINE+4
endstruc

section .data
align 4
GLOBAL_DATA chat_macros
    dd txt_CHAT_MACRO_0, txt_CHAT_MACRO_1, txt_CHAT_MACRO_2, txt_CHAT_MACRO_3
    dd txt_CHAT_MACRO_4, txt_CHAT_MACRO_5, txt_CHAT_MACRO_6, txt_CHAT_MACRO_7
    dd txt_CHAT_MACRO_8, txt_CHAT_MACRO_9
GLOBAL_DATA player_names
    dd txt_CHAT_PLAYER_0, txt_CHAT_PLAYER_1, txt_CHAT_PLAYER_2, txt_CHAT_PLAYER_3
hu_destkeys: dd 'g', 'i', 'b', 'r'
hu_talkself: dd txt_CHAT_TO_YOURSELF_1, txt_CHAT_TO_YOURSELF_2, txt_CHAT_TO_YOURSELF_3
             dd txt_CHAT_TO_YOURSELF_4, txt_CHAT_TO_YOURSELF_5
; shift table (10 §2.4), pairs of (key, shifted)
hu_shiftpairs: db "'", '"', ',', '<', '-', '_', '.', '>', '/', '?', '\', '!'
               db '1', '!', '2', '@', '3', '#', '4', '$', '5', '%', '6', '^'
               db '7', '&', '8', '*', '9', '(', '0', ')', ';', ':', '=', '+'
               db '`', "'", '^', '"', 0
hu_fontfmt:  db "STCFN%03d", 0
hu_msgfmt:   db "%s", 10, 0

; map title tables (10 §2.1)
align 4
hu_titles1:
%assign e 1
%rep 4
%assign m 1
%rep 9
    dd txt_TITLE_E%[e]M%[m]
%assign m m+1
%endrep
%assign e e+1
%endrep
hu_titles2:
%assign m 1
%rep 32
%if m < 10
    dd txt_TITLE_MAP0%[m]
%else
    dd txt_TITLE_MAP%[m]
%endif
%assign m m+1
%endrep
hu_empty: db 0

section .bss
alignb 4
GLOBAL_DATA hu_font
    resd HU_FONTSIZE
GLOBAL_DATA chat_on
    resd 1
GLOBAL_DATA message_dontfuckwithme
    resd 1
hu_message_on:     resd 1
hu_nottobefw:      resd 1
hu_message_counter: resd 1
hu_msg_laston:     resd 1
hu_chat_laston:    resd 1
hu_headsupactive:  resd 1
hu_shiftdown:      resd 1
hu_altdown:        resd 1
hu_num_nobrainers: resd 1
hu_chat_dest:      resd MAXPLAYERS
hu_qhead:          resd 1
hu_qtail:          resd 1
hu_queue:          resb HU_QUEUESIZE
hu_lastmessage:    resb HU_MAXLINE+4
alignb 4
hu_w_message:      resb hutl_t_size
hu_w_chat:         resb hutl_t_size
hu_w_title:        resb hutl_t_size
hu_w_input:        resb hutl_t_size*MAXPLAYERS
hu_namebuf:        resb 12

section .text

; ---------------------------------------------------------------- hu_lib
; hutl_clear(line) - empty a line, mark for update
hutl_clear:
    mov eax, [esp+4]
    mov dword [eax+hutl_t.len], 0
    mov byte [eax+hutl_t.l], 0
    mov dword [eax+hutl_t.needsupdate], 1
    ret

; hutl_addchar(line, c) -> 0 if full
hutl_addchar:
    mov eax, [esp+4]
    mov edx, [eax+hutl_t.len]
    cmp edx, HU_MAXLINE
    je .full
    mov ecx, [esp+8]
    mov [eax+hutl_t.l+edx], cl
    inc edx
    mov [eax+hutl_t.len], edx
    mov byte [eax+hutl_t.l+edx], 0
    mov dword [eax+hutl_t.needsupdate], 4
    mov eax, 1
    ret
.full:
    xor eax, eax
    ret

; hutl_addstr(line, str)
hutl_addstr:
    push esi
    mov esi, [esp+12]
.l: movzx eax, byte [esi]
    test eax, eax
    jz .d
    push eax
    push dword [esp+12]
    call hutl_addchar
    add esp, 8
    inc esi
    jmp .l
.d: pop esi
    ret

; hutl_keyin(line, c) -> 1 if eaten (HUlib_keyInIText)
hutl_keyin:
    mov eax, [esp+4]
    mov ecx, [esp+8]
    cmp ecx, ' '
    jb .notch
    cmp ecx, '_'
    ja .notch
    push ecx
    push eax
    call hutl_addchar
    add esp, 8
    mov eax, 1
    ret
.notch:
    cmp ecx, KEY_BACKSPACE
    jne .notbs
    mov edx, [eax+hutl_t.len]
    test edx, edx
    jz .yes
    dec edx
    mov [eax+hutl_t.len], edx
    mov byte [eax+hutl_t.l+edx], 0
    mov dword [eax+hutl_t.needsupdate], 4
.yes:
    mov eax, 1
    ret
.notbs:
    cmp ecx, KEY_ENTER
    je .yes
    xor eax, eax
    ret

; hutl_draw(line, drawcursor) - HUlib_drawTextLine (10 §2.1)
hutl_draw:
    push ebx
    push esi
    push edi
    mov esi, [esp+16]
    mov ebx, [esi+hutl_t.x]
    xor edi, edi
.ch:
    cmp edi, [esi+hutl_t.len]
    jge .cursor
    movzx eax, byte [esi+hutl_t.l+edi]
    push eax
    call toupper
    add esp, 4
    cmp eax, ' '
    je .space
    sub eax, HU_FONTSTART
    jb .space
    cmp eax, HU_FONTSIZE
    jae .space
    mov eax, [hu_font + eax*4]
    movzx edx, word [eax+patch_t.width]
    add edx, ebx
    cmp edx, SCREENWIDTH
    jg .cursor
    push edx
    ccall V_DrawPatchDirect, ebx, dword [esi+hutl_t.y], 0, eax
    pop ebx
    inc edi
    jmp .ch
.space:
    add ebx, 4
    cmp ebx, SCREENWIDTH
    jge .cursor
    inc edi
    jmp .ch
.cursor:
    cmp dword [esp+20], 0
    je .done
    mov eax, [hu_font + ('_'-HU_FONTSTART)*4]
    movzx edx, word [eax+patch_t.width]
    add edx, ebx
    cmp edx, SCREENWIDTH
    jg .done
    ccall V_DrawPatchDirect, ebx, dword [esi+hutl_t.y], 0, eax
.done:
    pop edi
    pop esi
    pop ebx
    ret

; hutl_erase(line) - HUlib_eraseTextLine: border back behind the text
; (10 §0.5, incl. the low-detail mistake: right strip at viewwindowx+viewwidth)
hutl_erase:
    push ebx
    push esi
    push edi
    mov esi, [esp+16]
    cmp dword [automapactive], 0
    jne .skip
    cmp dword [viewwindowx], 0
    je .skip
    cmp dword [esi+hutl_t.needsupdate], 0
    je .skip
    mov ebx, [esi+hutl_t.y]
    mov eax, [hu_font]
    movzx edi, word [eax+patch_t.height]
    add edi, ebx
    inc edi                             ; end row (exclusive)
.row:
    cmp ebx, edi
    jge .skip
    mov eax, ebx
    imul eax, eax, SCREENWIDTH
    cmp ebx, [viewwindowy]
    jl .whole
    mov edx, [viewwindowy]
    add edx, [viewheight]
    cmp ebx, edx
    jge .whole
    push eax
    ccall R_VideoErase, eax, dword [viewwindowx]
    pop eax
    add eax, [viewwindowx]
    add eax, [viewwidth]
    ccall R_VideoErase, eax, dword [viewwindowx]
    jmp .next
.whole:
    ccall R_VideoErase, eax, SCREENWIDTH
.next:
    inc ebx
    jmp .row
.skip:
    cmp dword [esi+hutl_t.needsupdate], 0
    je .d
    dec dword [esi+hutl_t.needsupdate]
.d:
    pop edi
    pop esi
    pop ebx
    ret

; ---------------------------------------------------------------- hu_stuff
; HU_Init() - load the font stcfn033..stcfn095 (10 §0.3)
FUNC HU_Init
    PROLOGUE
    xor ebx, ebx
.l:
    lea eax, [ebx + HU_FONTSTART]
    ccall M_Sprintf, hu_namebuf, hu_fontfmt, eax
    ccall W_CacheLumpName, hu_namebuf, PU_STATIC
    mov [hu_font + ebx*4], eax
    inc ebx
    cmp ebx, HU_FONTSIZE
    jb .l
    EPILOGUE

FUNC HU_Stop
    mov dword [hu_headsupactive], 0
    ret

; HU_Start() - called when the local player's body is created (10 §2.1)
FUNC HU_Start
    PROLOGUE
    mov eax, [consoleplayer]
    imul eax, eax, player_t_size
    mov dword [players + eax + player_t.message], 0     ; waiting message lost
    xor eax, eax
    mov [hu_message_on], eax
    mov [message_dontfuckwithme], eax
    mov [hu_nottobefw], eax
    mov [chat_on], eax
    mov eax, [hu_font]
    movzx ebx, word [eax+patch_t.height]                ; font height
    ; message line (0,0)
    mov dword [hu_w_message+hutl_t.x], 0
    mov dword [hu_w_message+hutl_t.y], 0
    ccall hutl_clear, hu_w_message
    ; title line (0, 167 - fh)
    mov dword [hu_w_title+hutl_t.x], 0
    mov eax, 167
    sub eax, ebx
    mov [hu_w_title+hutl_t.y], eax
    ccall hutl_clear, hu_w_title
    call hu_titlestr
    ccall hutl_addstr, hu_w_title, eax
    ; chat line (0, fh+1)
    mov dword [hu_w_chat+hutl_t.x], 0
    lea eax, [ebx+1]
    mov [hu_w_chat+hutl_t.y], eax
    ccall hutl_clear, hu_w_chat
    xor ebx, ebx
.ib:
    mov eax, ebx
    imul eax, eax, hutl_t_size
    add eax, hu_w_input
    ccall hutl_clear, eax
    inc ebx
    cmp ebx, MAXPLAYERS
    jb .ib
    mov dword [hu_headsupactive], 1
    EPILOGUE

; hu_titlestr -> eax = map title text (10 §2.1, 16 §16.6 version 1.9)
hu_titlestr:
    mov eax, [gamemap]
    cmp dword [gamemode], commercial
    jne .d1
    dec eax
    cmp eax, 32
    jae .empty
    mov eax, [hu_titles2 + eax*4]
    ret
.d1:
    mov edx, [gameepisode]
    cmp edx, 5
    je .ep5
    dec edx
    cmp edx, 4
    jae .empty
    dec eax
    cmp eax, 9
    jae .empty
    imul edx, edx, 9
    add eax, edx
    mov eax, [hu_titles1 + eax*4]
    ret
.ep5:
    mov eax, txt_TITLE_EPISODE_5
    ret
.empty:
    mov eax, hu_empty
    ret

; HU_Drawer() - message, chat, map title (10 §2.1)
FUNC HU_Drawer
    cmp dword [hu_message_on], 0
    je .nomsg
    ccall hutl_draw, hu_w_message, 0
.nomsg:
    cmp dword [chat_on], 0
    je .nochat
    ccall hutl_draw, hu_w_chat, 1
.nochat:
    cmp dword [automapactive], 0
    je .d
    ccall hutl_draw, hu_w_title, 0
.d: ret

; HU_Erase() - 10 §0.5 behind texts
FUNC HU_Erase
    cmp dword [hu_msg_laston], 0
    je .m1
    cmp dword [hu_message_on], 0
    jne .m1
    mov dword [hu_w_message+hutl_t.needsupdate], 4
.m1:
    ccall hutl_erase, hu_w_message
    mov eax, [hu_message_on]
    mov [hu_msg_laston], eax
    cmp dword [hu_chat_laston], 0
    je .c1
    cmp dword [chat_on], 0
    jne .c1
    mov dword [hu_w_chat+hutl_t.needsupdate], 4
.c1:
    ccall hutl_erase, hu_w_chat
    mov eax, [chat_on]
    mov [hu_chat_laston], eax
    ccall hutl_erase, hu_w_title
    ret

; hu_showmsg(prefix, text) - put a message on the message line
hu_showmsg:
    ccall hutl_clear, hu_w_message
    mov dword [hu_w_message+hutl_t.needsupdate], 4
    mov eax, [esp+4]
    test eax, eax
    jz .np
    ccall hutl_addstr, hu_w_message, eax
.np:
    ccall hutl_addstr, hu_w_message, dword [esp+8]
    ccall I_Printf, hu_msgfmt, hu_w_message+hutl_t.l
    ret

; HU_Ticker() - 10 §2.2
FUNC HU_Ticker
    PROLOGUE 4
    mov eax, [hu_message_counter]
    test eax, eax
    jz .s2
    dec eax
    mov [hu_message_counter], eax
    jnz .s2
    mov dword [hu_message_on], 0
    mov dword [hu_nottobefw], 0
.s2:
    mov ebx, [consoleplayer]
    imul ebx, ebx, player_t_size
    add ebx, players
    cmp dword [showMessages], 0
    jne .s2a
    cmp dword [message_dontfuckwithme], 0
    je .s3
.s2a:
    mov eax, [ebx+player_t.message]
    test eax, eax
    jz .s3
    cmp dword [hu_nottobefw], 0
    je .show
    cmp dword [message_dontfuckwithme], 0
    je .s3
.show:
    ccall hu_showmsg, 0, eax
    mov dword [ebx+player_t.message], 0
    mov dword [hu_message_on], 1
    mov dword [hu_message_counter], HU_MSGTIMEOUT
    mov eax, [message_dontfuckwithme]
    mov [hu_nottobefw], eax
    mov dword [message_dontfuckwithme], 0
.s3:
    ; receiving chat (10 §2.5)
    cmp dword [netgame], 0
    je .done
    xor ebx, ebx
.pl:
    cmp dword [playeringame + ebx*4], 0
    je .next
    cmp ebx, [consoleplayer]
    je .next
    mov esi, ebx
    imul esi, esi, player_t_size
    add esi, players
    movzx edi, byte [esi + player_t.cmd + ticcmd_t.chatchar]
    test edi, edi
    jz .next
    cmp edi, HU_BROADCAST
    ja .letter
    mov [hu_chat_dest + ebx*4], edi
    jmp .clr
.letter:
    cmp edi, 'a'
    jb .nl
    cmp edi, 'z'
    ja .nl
    sub edi, 32
.nl:
    mov eax, ebx
    imul eax, eax, hutl_t_size
    add eax, hu_w_input
    mov [ebp-4], eax
    ccall hutl_keyin, eax, edi
    test eax, eax
    jz .clr
    cmp edi, KEY_ENTER
    jne .clr
    mov eax, [ebp-4]
    cmp dword [eax+hutl_t.len], 0
    je .reset
    mov ecx, [hu_chat_dest + ebx*4]
    cmp ecx, HU_BROADCAST
    je .recv
    mov edx, [consoleplayer]
    inc edx
    cmp ecx, edx
    jne .reset
.recv:
    add eax, hutl_t.l
    ccall hu_showmsg, dword [player_names + ebx*4], eax
    mov dword [hu_nottobefw], 1
    mov dword [hu_message_on], 1
    mov dword [hu_message_counter], HU_MSGTIMEOUT
    mov eax, sfx_radio
    cmp dword [gamemode], commercial
    je .snd
    cmp dword [gameversion], exe_doom_1_2
    je .reset
    mov eax, sfx_tink
.snd:
    ccall S_StartSound, 0, eax
.reset:
    ccall hutl_clear, dword [ebp-4]
.clr:
    mov byte [esi + player_t.cmd + ticcmd_t.chatchar], 0
.next:
    inc ebx
    cmp ebx, MAXPLAYERS
    jb .pl
.done:
    EPILOGUE

; HU_queueChatChar(c)
FUNC HU_queueChatChar
    mov eax, [hu_qhead]
    lea edx, [eax+1]
    and edx, HU_QUEUESIZE-1
    cmp edx, [hu_qtail]
    jne .ok
    mov eax, [consoleplayer]
    imul eax, eax, player_t_size
    mov dword [players + eax + player_t.message], txt_CHAT_UNSENT
    ret
.ok:
    mov ecx, [esp+4]
    mov [hu_queue + eax], cl
    mov [hu_qhead], edx
    ret

; HU_dequeueChatChar() -> next character or 0
FUNC HU_dequeueChatChar
    mov edx, [hu_qtail]
    xor eax, eax
    cmp edx, [hu_qhead]
    je .d
    movzx eax, byte [hu_queue + edx]
    inc edx
    and edx, HU_QUEUESIZE-1
    mov [hu_qtail], edx
.d: ret

; hu_shiftx(c) -> c changed by the shift table
hu_shiftx:
    mov eax, [esp+4]
    cmp eax, 'a'
    jb .t
    cmp eax, 'z'
    ja .t
    sub eax, 32
    ret
.t: mov edx, hu_shiftpairs
.l: mov cl, [edx]
    test cl, cl
    jz .d
    cmp al, cl
    jne .n
    cmp eax, 256
    jae .d
    movzx eax, byte [edx+1]
    ret
.n: add edx, 2
    jmp .l
.d: ret

%include "ui/hu_resp.asm"

section .text
