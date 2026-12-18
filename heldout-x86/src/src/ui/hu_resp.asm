; ===========================================================================
; hu_resp.asm - HU_Responder: Enter refresh, chat typing (10 §2.3, §2.4)
; (included from hu_stuff.asm)
; ===========================================================================

; HU_Responder(event_t*) -> 1 if the key was used up
FUNC HU_Responder
    PROLOGUE 4
    mov esi, [ebp+8]
    mov ebx, [esi+event_t.data1]
    xor edi, edi                        ; eatkey
    mov eax, [esi+event_t.type]
    cmp ebx, KEY_RSHIFT
    jne .nshift
    xor ecx, ecx
    cmp eax, ev_keydown
    sete cl
    mov [hu_shiftdown], ecx
    jmp .ret
.nshift:
    cmp ebx, KEY_RALT
    jne .nalt
    xor ecx, ecx
    cmp eax, ev_keydown
    sete cl
    mov [hu_altdown], ecx
    jmp .ret
.nalt:
    cmp eax, ev_keydown
    jne .ret
    mov ecx, [consoleplayer]
    imul ecx, ecx, player_t_size
    add ecx, players
    mov [ebp-4], ecx                    ; plr
    cmp dword [chat_on], 0
    jne .chat
    ; ---- chat closed
    cmp ebx, KEY_ENTER
    jne .nrefresh
    mov dword [hu_message_on], 1
    mov dword [hu_message_counter], HU_MSGTIMEOUT
    mov edi, 1
    jmp .ret
.nrefresh:
    cmp dword [netgame], 0
    je .ret
    cmp ebx, 't'
    jne .ndest
    mov eax, HU_BROADCAST
    jmp .open
.ndest:
    ; count players
    xor ecx, ecx
    xor eax, eax
.cnt:
    add eax, [playeringame + ecx*4]
    inc ecx
    cmp ecx, MAXPLAYERS
    jb .cnt
    cmp eax, 2
    jle .ret
    xor ecx, ecx
.dk:
    cmp ebx, [hu_destkeys + ecx*4]
    jne .dkn
    cmp ecx, [consoleplayer]
    je .self
    cmp dword [playeringame + ecx*4], 0
    je .dkn
    lea eax, [ecx+1]
    jmp .open
.self:
    mov eax, [hu_num_nobrainers]
    inc eax
    mov [hu_num_nobrainers], eax
    xor edx, edx
    cmp eax, 3
    jl .ts
    inc edx
    cmp eax, 6
    jl .ts
    inc edx
    cmp eax, 9
    jl .ts
    inc edx
    cmp eax, 32
    jl .ts
    inc edx
.ts:
    mov eax, [hu_talkself + edx*4]
    mov ecx, [ebp-4]
    mov [ecx+player_t.message], eax
    jmp .ret
.dkn:
    inc ecx
    cmp ecx, MAXPLAYERS
    jb .dk
    jmp .ret
.open:
    mov edi, 1
    mov dword [chat_on], 1
    push eax
    ccall hutl_clear, hu_w_chat
    call HU_queueChatChar
    add esp, 4
    jmp .ret
    ; ---- chat open
.chat:
    cmp dword [hu_altdown], 0
    je .typing
    lea eax, [ebx-'0']
    cmp eax, 9
    ja .ret                             ; other keys with Alt passed on
    mov esi, [chat_macros + eax*4]
    mov [ebp-4], esi
    ccall HU_queueChatChar, KEY_ENTER
.mq:
    movzx eax, byte [esi]
    test eax, eax
    jz .mqd
    ccall HU_queueChatChar, eax
    inc esi
    jmp .mq
.mqd:
    ccall HU_queueChatChar, KEY_ENTER
    mov dword [chat_on], 0
    ccall strncpy, hu_lastmessage, dword [ebp-4], HU_MAXLINE
    mov byte [hu_lastmessage+HU_MAXLINE], 0
    call hu_plrmsg_last
    mov edi, 1
    jmp .ret
.typing:
    cmp dword [hu_shiftdown], 0
    jne .sx
    cmp ebx, 'a'
    jb .nsx
    cmp ebx, 'z'
    ja .nsx
.sx:
    ccall hu_shiftx, ebx
    mov ebx, eax
.nsx:
    ccall hutl_keyin, hu_w_chat, ebx
    mov edi, eax
    test eax, eax
    jz .nq
    ccall HU_queueChatChar, ebx
.nq:
    cmp ebx, KEY_ENTER
    jne .nent
    mov dword [chat_on], 0
    cmp dword [hu_w_chat+hutl_t.len], 0
    je .ret
    ccall strcpy, hu_lastmessage, hu_w_chat+hutl_t.l
    call hu_plrmsg_last
    jmp .ret
.nent:
    cmp ebx, KEY_ESCAPE
    jne .ret
    mov dword [chat_on], 0
.ret:
    mov eax, edi
    EPILOGUE

; local player's message = hu_lastmessage
hu_plrmsg_last:
    mov eax, [consoleplayer]
    imul eax, eax, player_t_size
    mov dword [players + eax + player_t.message], hu_lastmessage
    ret

section .text
