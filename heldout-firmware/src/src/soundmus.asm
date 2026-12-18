; =====================================================================
; soundmus.asm -- music (chapter 11 §5, §7, §8): MUS lumps played on the
; OPL2 FM chip (QEMU -device adlib, ports 0x388/0x389) with the GENMIDI
; instruments, advanced 140 times per second from the timer hook.
; MIDI (MThd) lumps are played by the MIDI file player below.
; =====================================================================

%define S_OPL_ADDR 0x388
%define S_OPL_DATA 0x389
%define S_NVOICES  9

struc s_voice
  .ch:      resd 1      ; MUS channel (15 = percussion)
  .key:     resd 1      ; note of the event
  .note:    resd 1      ; note played
  .instr:   resd 1      ; -> GENMIDI instrument
  .which:   resd 1      ; 0 first voice, 1 second voice
  .notevol: resd 1
  .freq:    resd 1
  .regvol:  resd 1
endstruc

section .data
s_mu_msgopl:   db 'S_Init: OPL FM chip found',13,10,0
s_mu_msgnoopl: db 'S_Init: no OPL FM chip or no GENMIDI, music silent',13,10,0
s_mu_genname:  db 'GENMIDI',0
s_mu_opoff:    db 0, 1, 2, 8, 9, 10, 16, 17, 18
align 4
s_mu_lastvol:  times 16 dd 127      ; last note volume per MIDI channel
s_mu_vmap:     ; volume mapping M (chapter 11 §8.2)
        db 0,1,3,5,6,8,10,11,13,14,16,17,19,20,22,23
        db 25,26,27,29,30,32,33,34,36,37,39,41,43,45,47,49
        db 50,52,54,55,57,59,60,61,63,64,66,67,68,69,71,72
        db 73,74,75,76,77,79,80,81,82,83,84,84,85,86,87,88
        db 89,90,91,92,92,93,94,95,96,96,97,98,99,99,100,101
        db 101,102,103,103,104,105,105,106,107,107,108,109,109,110,110,111
        db 112,112,113,113,114,114,115,115,116,117,117,118,118,119,119,120
        db 120,121,121,122,122,123,123,123,124,124,125,125,126,126,127,127
align 2
s_mu_freqtab:   ; 306.8 * 2^(i/384), index 667 = 876
	dw 307, 307, 308, 308, 309, 310, 310, 311, 311, 312, 312, 313, 314, 314, 315, 315
	dw 316, 316, 317, 318, 318, 319, 319, 320, 320, 321, 322, 322, 323, 323, 324, 324
	dw 325, 326, 326, 327, 327, 328, 329, 329, 330, 330, 331, 332, 332, 333, 333, 334
	dw 335, 335, 336, 336, 337, 338, 338, 339, 339, 340, 341, 341, 342, 343, 343, 344
	dw 344, 345, 346, 346, 347, 347, 348, 349, 349, 350, 351, 351, 352, 353, 353, 354
	dw 354, 355, 356, 356, 357, 358, 358, 359, 360, 360, 361, 362, 362, 363, 364, 364
	dw 365, 366, 366, 367, 367, 368, 369, 369, 370, 371, 371, 372, 373, 374, 374, 375
	dw 376, 376, 377, 378, 378, 379, 380, 380, 381, 382, 382, 383, 384, 384, 385, 386
	dw 387, 387, 388, 389, 389, 390, 391, 391, 392, 393, 394, 394, 395, 396, 396, 397
	dw 398, 399, 399, 400, 401, 401, 402, 403, 404, 404, 405, 406, 407, 407, 408, 409
	dw 410, 410, 411, 412, 412, 413, 414, 415, 415, 416, 417, 418, 418, 419, 420, 421
	dw 422, 422, 423, 424, 425, 425, 426, 427, 428, 428, 429, 430, 431, 432, 432, 433
	dw 434, 435, 435, 436, 437, 438, 439, 439, 440, 441, 442, 443, 443, 444, 445, 446
	dw 447, 447, 448, 449, 450, 451, 451, 452, 453, 454, 455, 456, 456, 457, 458, 459
	dw 460, 461, 461, 462, 463, 464, 465, 466, 466, 467, 468, 469, 470, 471, 471, 472
	dw 473, 474, 475, 476, 477, 477, 478, 479, 480, 481, 482, 483, 484, 484, 485, 486
	dw 487, 488, 489, 490, 491, 491, 492, 493, 494, 495, 496, 497, 498, 499, 499, 500
	dw 501, 502, 503, 504, 505, 506, 507, 508, 509, 509, 510, 511, 512, 513, 514, 515
	dw 516, 517, 518, 519, 520, 521, 522, 523, 523, 524, 525, 526, 527, 528, 529, 530
	dw 531, 532, 533, 534, 535, 536, 537, 538, 539, 540, 541, 542, 543, 544, 545, 546
	dw 547, 548, 549, 550, 551, 552, 553, 554, 555, 556, 557, 558, 559, 560, 561, 562
	dw 563, 564, 565, 566, 567, 568, 569, 570, 571, 572, 573, 574, 575, 576, 577, 578
	dw 579, 580, 581, 582, 583, 584, 585, 587, 588, 589, 590, 591, 592, 593, 594, 595
	dw 596, 597, 598, 599, 600, 602, 603, 604, 605, 606, 607, 608, 609, 610, 611, 612
	dw 614, 615, 616, 617, 618, 619, 620, 621, 623, 624, 625, 626, 627, 628, 629, 630
	dw 632, 633, 634, 635, 636, 637, 638, 640, 641, 642, 643, 644, 645, 647, 648, 649
	dw 650, 651, 652, 654, 655, 656, 657, 658, 660, 661, 662, 663, 664, 666, 667, 668
	dw 669, 670, 672, 673, 674, 675, 676, 678, 679, 680, 681, 683, 684, 685, 686, 688
	dw 689, 690, 691, 692, 694, 695, 696, 698, 699, 700, 701, 703, 704, 705, 706, 708
	dw 709, 710, 711, 713, 714, 715, 717, 718, 719, 721, 722, 723, 724, 726, 727, 728
	dw 730, 731, 732, 734, 735, 736, 738, 739, 740, 742, 743, 744, 746, 747, 748, 750
	dw 751, 752, 754, 755, 757, 758, 759, 761, 762, 763, 765, 766, 768, 769, 770, 772
	dw 773, 774, 776, 777, 779, 780, 782, 783, 784, 786, 787, 789, 790, 791, 793, 794
	dw 796, 797, 799, 800, 802, 803, 804, 806, 807, 809, 810, 812, 813, 815, 816, 818
	dw 819, 821, 822, 824, 825, 826, 828, 829, 831, 832, 834, 835, 837, 839, 840, 842
	dw 843, 845, 846, 848, 849, 851, 852, 854, 855, 857, 858, 860, 862, 863, 865, 866
	dw 868, 869, 871, 872, 874, 876, 877, 879, 880, 882, 884, 885, 887, 888, 890, 892
	dw 893, 895, 896, 898, 900, 901, 903, 905, 906, 908, 909, 911, 913, 914, 916, 918
	dw 919, 921, 923, 924, 926, 928, 929, 931, 933, 934, 936, 938, 939, 941, 943, 945
	dw 946, 948, 950, 951, 953, 955, 957, 958, 960, 962, 964, 965, 967, 969, 971, 972
	dw 974, 976, 978, 979, 981, 983, 985, 986, 988, 990, 992, 994, 995, 997, 999, 1001
	dw 1003, 1004, 1006, 1008, 1010, 1012, 1013, 1015, 1017, 1019, 1021, 876

section .bss
alignb 4
s_mu_opl:      resd 1           ; chip present and GENMIDI loaded
s_mu_inited:   resd 1
s_mu_gen:      resd 1           ; -> first GENMIDI instrument (lump+8)
s_mu_on:       resd 1
s_mu_paused:   resd 1
s_mu_loop:     resd 1
s_mu_ptr:      resd 1
s_mu_len:      resd 1
s_mu_score:    resd 1
s_mu_pos:      resd 1
s_mu_wait:     resd 1
s_mu_vol:      resd 1           ; current music volume 0..127
s_mu_startvol: resd 1           ; music volume at start of track / repetition
s_mu_nextmidi: resd 1
s_mu_cinstr:   resd 16
s_mu_cvol:     resd 16
s_mu_cvolbase: resd 16
s_mu_cbend:    resd 16
s_mu_cmidi:    resd 16
s_mu_voices:   resb S_NVOICES*s_voice_size
s_mu_free:     resd S_NVOICES
s_mu_nfree:    resd 1
s_mu_alloc:    resd S_NVOICES
s_mu_nalloc:   resd 1
s_mu_tmpa:     resd S_NVOICES
s_mu_tmpb:     resd S_NVOICES
; MIDI file player (chapter 11 §7: MThd lumps shorter than 98304 bytes)
%define S_MI_MAXTR 64
alignb 8
s_mi_acc:      resq 1           ; time accumulator, unit 1/(140*1e6) of a quarter * division
s_mi_midi:     resd 1           ; current song is a MIDI file
s_mi_ntr:      resd 1
s_mi_div:      resd 1           ; ticks per quarter note
s_mi_tempo:    resd 1           ; microseconds per quarter note
s_mi_hold:     resd 1           ; timer ticks to wait before a repetition starts
s_mi_tstart:   resd S_MI_MAXTR  ; track data start
s_mi_tend:     resd S_MI_MAXTR  ; track data end
s_mi_tptr:     resd S_MI_MAXTR
s_mi_twait:    resd S_MI_MAXTR  ; MIDI ticks until the next event
s_mi_tstat:    resd S_MI_MAXTR  ; running status
s_mi_tdone:    resd S_MI_MAXTR

section .text

; s_mu_w(edi = register, esi = value)
s_mu_w:
        push    rcx
        mov     edx, S_OPL_ADDR
        mov     eax, edi
        out     dx, al
        mov     ecx, 6
.d1:    in      al, dx
        dec     ecx
        jnz     .d1
        inc     edx
        mov     eax, esi
        out     dx, al
        dec     edx
        mov     ecx, 35
.d2:    in      al, dx
        dec     ecx
        jnz     .d2
        pop     rcx
        ret

; ---------------------------------------------------------------------
; I_InitMusic: detect OPL, load GENMIDI, clear the chip (idempotent)
; ---------------------------------------------------------------------
I_InitMusic:
        cmp     dword [s_mu_inited], 0
        jne     .r
        mov     dword [s_mu_inited], 1
        push    rbx
        mov     edi, 4
        mov     esi, 0x60
        call    s_mu_w
        mov     edi, 4
        mov     esi, 0x80
        call    s_mu_w
        mov     dx, S_OPL_ADDR
        in      al, dx
        cmp     al, 0xff
        je      .no
        lea     rdi, [s_mu_genname]
        call    W_CheckNumForName
        test    eax, eax
        js      .no
        mov     ebx, eax
        mov     edi, eax
        call    W_LumpLength
        cmp     eax, 8+175*36
        jl      .no
        mov     edi, ebx
        call    W_CacheLumpNum
        add     eax, 8
        mov     [s_mu_gen], eax
        ; clear the chip
        mov     ebx, 0x20
.c1:    mov     edi, ebx
        xor     esi, esi
        cmp     ebx, 0x40
        jb      .c2
        cmp     ebx, 0x55
        ja      .c2
        mov     esi, 0x3f
.c2:    call    s_mu_w
        inc     ebx
        cmp     ebx, 0xf5
        jbe     .c1
        mov     edi, 1
        mov     esi, 0x20
        call    s_mu_w
        mov     edi, 8
        mov     esi, 0x40
        call    s_mu_w
        mov     edi, 0xbd
        xor     esi, esi
        call    s_mu_w
        call    s_mu_resetvoices
        mov     dword [s_mu_opl], 1
        lea     rdi, [s_mu_msgopl]
        call    I_Print
        pop     rbx
        ret
.no:    mov     dword [s_mu_opl], 0
        lea     rdi, [s_mu_msgnoopl]
        call    I_Print
        pop     rbx
.r:     ret

; all voices key off and free
s_mu_resetvoices:
        push    rbx
        xor     ebx, ebx
.l:     lea     edi, [rbx+0xb0]
        xor     esi, esi
        cmp     dword [s_mu_opl], 0
        je      .n
        call    s_mu_w
.n:     mov     [s_mu_free+rbx*4], ebx
        inc     ebx
        cmp     ebx, S_NVOICES
        jb      .l
        mov     dword [s_mu_nfree], S_NVOICES
        mov     dword [s_mu_nalloc], 0
        pop     rbx
        ret

; rax = voice pointer for edi = voice index
%macro S_MU_VP 2
        imul    %1, %2, s_voice_size
        add     %1, s_mu_voices
%endmacro

; s_mu_keyoff(edi = voice index)
s_mu_keyoff:
        S_MU_VP eax, edi
        mov     esi, [rax+s_voice.freq]
        shr     esi, 8
        add     edi, 0xb0
        jmp     s_mu_w

; s_mu_release(edi = voice index): move from the allocated list to the end of the free list
s_mu_release:
        mov     ecx, [s_mu_nalloc]
        xor     edx, edx
.f:     cmp     edx, ecx
        jae     .add
        cmp     [s_mu_alloc+rdx*4], edi
        je      .rm
        inc     edx
        jmp     .f
.rm:    dec     ecx
        mov     [s_mu_nalloc], ecx
.sh:    cmp     edx, ecx
        jae     .add
        mov     eax, [s_mu_alloc+rdx*4+4]
        mov     [s_mu_alloc+rdx*4], eax
        inc     edx
        jmp     .sh
.add:   mov     eax, [s_mu_nfree]
        mov     [s_mu_free+rax*4], edi
        inc     dword [s_mu_nfree]
        ret

; rax = gm voice pointer (instr+4+which*16) for rbx = voice pointer
%macro S_MU_GV 0
        mov     eax, [rbx+s_voice.which]
        shl     eax, 4
        add     eax, [rbx+s_voice.instr]
        add     eax, 4
%endmacro

; s_mu_setvol(edi = voice index)
s_mu_setvol:
        push    rbx
        push    r12
        push    r13
        mov     r12d, edi
        S_MU_VP ebx, edi
        mov     eax, [rbx+s_voice.ch]
        mov     eax, [s_mu_cvol+rax*4]
        movzx   ecx, byte [s_mu_vmap+rax]
        inc     ecx
        add     ecx, ecx
        mov     eax, [rbx+s_voice.notevol]
        movzx   eax, byte [s_mu_vmap+rax]
        imul    eax, ecx
        shr     eax, 9
        mov     ecx, 63
        sub     ecx, eax                ; carrier level
        mov     eax, [rbx+s_voice.regvol]
        and     eax, 0x3f
        cmp     eax, ecx
        je      .r
        mov     r13d, ecx
        S_MU_GV
        movzx   esi, byte [rax+11]
        and     esi, 0xc0
        or      esi, ecx
        mov     [rbx+s_voice.regvol], esi
        movzx   edi, byte [s_mu_opoff+r12]
        add     edi, 0x43
        call    s_mu_w
        S_MU_GV
        test    byte [rax+6], 1
        jz      .r
        movzx   esi, byte [rax+5]
        cmp     esi, 0x3f
        je      .r
        cmp     esi, r13d
        jae     .m
        mov     esi, r13d
.m:     movzx   ecx, byte [rax+4]
        and     ecx, 0xc0
        or      esi, ecx
        movzx   edi, byte [s_mu_opoff+r12]
        add     edi, 0x40
        call    s_mu_w
.r:     pop     r13
        pop     r12
        pop     rbx
        ret

; s_mu_updfreq(edi = voice index)
s_mu_updfreq:
        push    rbx
        push    r12
        mov     r12d, edi
        S_MU_VP ebx, edi
        mov     ecx, [rbx+s_voice.note]
        mov     edx, [rbx+s_voice.instr]
        test    byte [rdx], 1
        jnz     .fx
        S_MU_GV
        movsx   eax, word [rax+14]
        add     ecx, eax
.fx:
.lo:    test    ecx, ecx
        jns     .hi
        add     ecx, 12
        jmp     .lo
.hi:    cmp     ecx, 95
        jle     .ok
        sub     ecx, 12
        jmp     .hi
.ok:    shl     ecx, 5
        add     ecx, 64
        mov     eax, [rbx+s_voice.ch]
        add     ecx, [s_mu_cbend+rax*4]
        cmp     dword [rbx+s_voice.which], 0
        je      .w0
        movzx   eax, byte [rdx+2]
        shr     eax, 1
        add     ecx, eax
        sub     ecx, 64
.w0:    test    ecx, ecx
        jns     .p
        xor     ecx, ecx
.p:     cmp     ecx, 284
        jae     .oct
        movzx   eax, word [s_mu_freqtab+rcx*2]
        jmp     .f
.oct:   lea     eax, [rcx-284]
        xor     edx, edx
        mov     ecx, 384
        div     ecx
        cmp     eax, 7
        jbe     .o7
        mov     eax, 7
.o7:    shl     eax, 10
        movzx   edx, word [s_mu_freqtab+rdx*2+284*2]
        or      eax, edx
.f:     cmp     eax, [rbx+s_voice.freq]
        je      .r
        mov     [rbx+s_voice.freq], eax
        lea     edi, [r12+0xa0]
        movzx   esi, al
        call    s_mu_w
        mov     esi, [rbx+s_voice.freq]
        shr     esi, 8
        or      esi, 0x20
        lea     edi, [r12+0xb0]
        call    s_mu_w
.r:     pop     r12
        pop     rbx
        ret

; s_mu_wop(edi = op offset + reg base, esi = value) helper is s_mu_w

; s_mu_voiceon(edi = ch, rsi = instr, edx = which, ecx = note, r8d = key, r9d = vol)
s_mu_voiceon:
        mov     eax, [s_mu_nfree]
        test    eax, eax
        jz      .ret
        push    rbx
        push    r12
        push    r13
        push    r14
        ; take free[0]
        mov     r12d, [s_mu_free]
        dec     eax
        mov     [s_mu_nfree], eax
        xor     r10d, r10d
.sh:    cmp     r10d, eax
        jae     .sd
        mov     r11d, [s_mu_free+r10*4+4]
        mov     [s_mu_free+r10*4], r11d
        inc     r10d
        jmp     .sh
.sd:    mov     eax, [s_mu_nalloc]
        mov     [s_mu_alloc+rax*4], r12d
        inc     dword [s_mu_nalloc]
        S_MU_VP ebx, r12d
        mov     [rbx+s_voice.ch], edi
        mov     [rbx+s_voice.key], r8d
        mov     [rbx+s_voice.instr], esi
        mov     [rbx+s_voice.which], edx
        mov     [rbx+s_voice.notevol], r9d
        test    byte [rsi], 1
        jz      .nf
        movzx   ecx, byte [rsi+3]
.nf:    mov     [rbx+s_voice.note], ecx
        ; load the instrument voice
        S_MU_GV
        mov     r13d, eax               ; gv
        movzx   r14d, byte [s_mu_opoff+r12]
        ; carrier
        lea     edi, [r14+0x43]
        movzx   esi, byte [r13+11]
        or      esi, 0x3f
        mov     [rbx+s_voice.regvol], esi
        call    s_mu_w
        lea     edi, [r14+0x23]
        movzx   esi, byte [r13+7]
        call    s_mu_w
        lea     edi, [r14+0x63]
        movzx   esi, byte [r13+8]
        call    s_mu_w
        lea     edi, [r14+0x83]
        movzx   esi, byte [r13+9]
        call    s_mu_w
        lea     edi, [r14+0xe3]
        movzx   esi, byte [r13+10]
        call    s_mu_w
        ; modulator
        lea     edi, [r14+0x40]
        movzx   esi, byte [r13+4]
        test    byte [r13+6], 1
        jz      .mod
        or      esi, 0x3f
        jmp     .mw
.mod:   movzx   eax, byte [r13+5]
        or      esi, eax
.mw:    call    s_mu_w
        lea     edi, [r14+0x20]
        movzx   esi, byte [r13+0]
        call    s_mu_w
        lea     edi, [r14+0x60]
        movzx   esi, byte [r13+1]
        call    s_mu_w
        lea     edi, [r14+0x80]
        movzx   esi, byte [r13+2]
        call    s_mu_w
        lea     edi, [r14+0xe0]
        movzx   esi, byte [r13+3]
        call    s_mu_w
        lea     edi, [r12+0xc0]
        movzx   esi, byte [r13+6]
        or      esi, 0x30
        call    s_mu_w
        mov     edi, r12d
        call    s_mu_setvol
        mov     dword [rbx+s_voice.freq], 0
        mov     edi, r12d
        call    s_mu_updfreq
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
.ret:   ret

; s_mu_notesoff(edi = ch, esi = key or -1 for all): key off and release matching voices
s_mu_notesoff:
        push    rbx
        push    r12
        push    r13
        mov     r12d, edi
        mov     r13d, esi
        xor     ebx, ebx
.l:     cmp     ebx, [s_mu_nalloc]
        jae     .r
        mov     edi, [s_mu_alloc+rbx*4]
        S_MU_VP eax, edi
        cmp     [rax+s_voice.ch], r12d
        jne     .n
        cmp     r13d, -1
        je      .k
        cmp     [rax+s_voice.key], r13d
        jne     .n
.k:     push    rdi
        call    s_mu_keyoff
        pop     rdi
        call    s_mu_release
        jmp     .l
.n:     inc     ebx
        jmp     .l
.r:     pop     r13
        pop     r12
        pop     rbx
        ret

; s_mu_noteon(edi = ch, esi = key, edx = vol)
s_mu_noteon:
        test    edx, edx
        jz      s_mu_notesoff
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12d, edi
        mov     r13d, esi
        mov     r14d, edx
        mov     ecx, esi                ; note
        cmp     edi, 15
        jne     .mel
        cmp     esi, 35
        jl      .r
        cmp     esi, 81
        jg      .r
        lea     eax, [rsi+128-35]
        mov     ecx, 60
        jmp     .ins
.mel:   mov     eax, [s_mu_cinstr+rdi*4]
.ins:   imul    eax, eax, 36
        add     eax, [s_mu_gen]
        mov     r15d, eax               ; instrument
        mov     ebx, ecx                ; note
        cmp     dword [s_mu_nfree], 0
        jne     .free
        ; replace: longest used first, keep the last second voice or higher-or-equal channel
        mov     edi, [s_mu_alloc]
        xor     ecx, ecx
.rl:    cmp     ecx, [s_mu_nalloc]
        jae     .rd
        mov     esi, [s_mu_alloc+rcx*4]
        S_MU_VP eax, esi
        S_MU_VP edx, edi
        cmp     dword [rax+s_voice.which], 0
        jne     .rk
        mov     r8d, [rax+s_voice.ch]
        cmp     r8d, [rdx+s_voice.ch]
        jl      .rn
.rk:    mov     edi, esi
.rn:    inc     ecx
        jmp     .rl
.rd:    push    rdi
        call    s_mu_keyoff
        pop     rdi
        call    s_mu_release
.free:  mov     edi, r12d
        mov     esi, r15d
        xor     edx, edx
        mov     ecx, ebx
        mov     r8d, r13d
        mov     r9d, r14d
        call    s_mu_voiceon
        test    byte [r15], 4
        jz      .r
        mov     edi, r12d
        mov     esi, r15d
        mov     edx, 1
        mov     ecx, ebx
        mov     r8d, r13d
        mov     r9d, r14d
        call    s_mu_voiceon
.r:     pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; s_mu_bend(edi = ch): update the channel's voices, move them to the end of the list
s_mu_bend:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     r12d, edi
        xor     ebx, ebx
        xor     r13d, r13d              ; count A (others)
        xor     r14d, r14d              ; count B (updated)
.l:     cmp     ebx, [s_mu_nalloc]
        jae     .m
        mov     edi, [s_mu_alloc+rbx*4]
        S_MU_VP eax, edi
        cmp     [rax+s_voice.ch], r12d
        jne     .a
        mov     [s_mu_tmpb+r14*4], edi
        inc     r14d
        call    s_mu_updfreq
        jmp     .n
.a:     mov     [s_mu_tmpa+r13*4], edi
        inc     r13d
.n:     inc     ebx
        jmp     .l
.m:     xor     ecx, ecx
.ca:    cmp     ecx, r13d
        jae     .cb0
        mov     eax, [s_mu_tmpa+rcx*4]
        mov     [s_mu_alloc+rcx*4], eax
        inc     ecx
        jmp     .ca
.cb0:   xor     edx, edx
.cb:    cmp     edx, r14d
        jae     .r
        mov     eax, [s_mu_tmpb+rdx*4]
        mov     [s_mu_alloc+rcx*4], eax
        inc     ecx
        inc     edx
        jmp     .cb
.r:     pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; s_mu_chvoicesvol(edi = ch or -1 for all)
s_mu_chvoicesvol:
        push    rbx
        push    r12
        mov     r12d, edi
        xor     ebx, ebx
.l:     cmp     ebx, [s_mu_nalloc]
        jae     .r
        mov     edi, [s_mu_alloc+rbx*4]
        cmp     r12d, -1
        je      .u
        S_MU_VP eax, edi
        cmp     [rax+s_voice.ch], r12d
        jne     .n
.u:     call    s_mu_setvol
.n:     inc     ebx
        jmp     .l
.r:     pop     r12
        pop     rbx
        ret

; s_mu_ctlvol(edi = ch, edx = controller value): volume controller
s_mu_ctlvol:
        cmp     edx, 127
        jbe     .a
        mov     edx, 127
.a:     mov     [s_mu_cvolbase+rdi*4], edx
        cmp     edx, [s_mu_vol]
        jbe     .b
        mov     edx, [s_mu_vol]
.b:     cmp     edx, [s_mu_startvol]
        jbe     .c
        mov     edx, [s_mu_startvol]
.c:     mov     [s_mu_cvol+rdi*4], edx
        jmp     s_mu_chvoicesvol

; channel defaults at the start of a track and of each repetition
s_mu_initchans:
        mov     eax, [s_mu_vol]
        mov     [s_mu_startvol], eax
        cmp     eax, 100
        jbe     .v
        mov     eax, 100
.v:     xor     ecx, ecx
.l:     mov     dword [s_mu_cinstr+rcx*4], 0
        mov     dword [s_mu_cvolbase+rcx*4], 100
        mov     [s_mu_cvol+rcx*4], eax
        mov     dword [s_mu_cbend+rcx*4], 0
        inc     ecx
        cmp     ecx, 16
        jb      .l
        ret

; s_mu_validate(rdi = lump, esi = length) -> eax 1 valid, edx = score offset
s_mu_validate:
        cmp     esi, 16
        jl      .bad
        movzx   ecx, word [rdi+6]
        mov     r8d, ecx
.ev:    cmp     ecx, esi
        jae     .bad
        movzx   eax, byte [rdi+rcx]
        inc     ecx
        mov     r9d, eax
        shr     eax, 4
        and     eax, 7
        cmp     eax, 6
        je      .ok
        cmp     eax, 4
        ja      .bad
        cmp     ecx, esi
        jae     .bad
        movzx   edx, byte [rdi+rcx]
        inc     ecx
        cmp     eax, 1
        jne     .t3
        test    dl, 0x80
        jz      .dl
        cmp     ecx, esi
        jae     .bad
        inc     ecx
        jmp     .dl
.t3:    cmp     eax, 3
        jne     .t4
        cmp     edx, 10
        jb      .bad
        cmp     edx, 14
        ja      .bad
        jmp     .dl
.t4:    cmp     eax, 4
        jne     .dl
        cmp     edx, 9
        ja      .bad
        cmp     ecx, esi
        jae     .bad
        inc     ecx
.dl:    test    r9b, 0x80
        jz      .ev
.vl:    cmp     ecx, esi
        jae     .bad
        movzx   eax, byte [rdi+rcx]
        inc     ecx
        test    al, 0x80
        jnz     .vl
        jmp     .ev
.ok:    mov     eax, 1
        mov     edx, r8d
        ret
.bad:   xor     eax, eax
        ret

; stop the song (interrupts already off)
s_mu_stopint:
        mov     dword [s_mu_on], 0
        mov     dword [s_mu_paused], 0
        jmp     s_mu_resetvoices

; ---------------------------------------------------------------------
; s_mus_play(rdi = lump, esi = length, edx = looping)
; ---------------------------------------------------------------------
s_mus_play:
        push    rbx
        push    r12
        push    r13
        pushfq
        cli
        mov     rbx, rdi
        mov     r12d, esi
        mov     r13d, edx
        call    s_mu_stopint
        cmp     dword [s_mu_opl], 0
        je      .out
        cmp     r12d, 4
        jl      .mus
        cmp     dword [rbx], 'MThd'
        jne     .mus
        cmp     r12d, 98304
        jge     .mus
        mov     rdi, rbx
        mov     esi, r12d
        call    s_mi_parse
        test    eax, eax
        jz      .out
        mov     [s_mu_loop], r13d
        mov     dword [s_mi_midi], 1
        call    s_mu_initchans
        mov     dword [s_mu_on], 1
        jmp     .out
.mus:   mov     rdi, rbx
        mov     esi, r12d
        call    s_mu_validate
        test    eax, eax
        jz      .out
        mov     dword [s_mi_midi], 0
        mov     [s_mu_ptr], ebx
        mov     [s_mu_len], r12d
        mov     [s_mu_loop], r13d
        mov     [s_mu_score], edx
        mov     [s_mu_pos], edx
        mov     dword [s_mu_wait], 0
        mov     dword [s_mu_nextmidi], 0
        xor     ecx, ecx
.m:     mov     dword [s_mu_cmidi+rcx*4], -1
        inc     ecx
        cmp     ecx, 16
        jb      .m
        call    s_mu_initchans
        mov     dword [s_mu_on], 1
.out:   popfq
        pop     r13
        pop     r12
        pop     rbx
        ret

s_mus_stop:
        pushfq
        cli
        cmp     dword [s_mu_inited], 0
        je      .r
        call    s_mu_stopint
.r:     popfq
        ret

; pause: melodic voices stop, percussion fades out
s_mus_pause:
        push    rbx
        pushfq
        cli
        cmp     dword [s_mu_on], 0
        je      .r
        mov     dword [s_mu_paused], 1
        xor     ebx, ebx
.l:     cmp     ebx, [s_mu_nalloc]
        jae     .r
        mov     edi, [s_mu_alloc+rbx*4]
        S_MU_VP eax, edi
        cmp     dword [rax+s_voice.ch], 15
        je      .n
        call    s_mu_keyoff
.n:     inc     ebx
        jmp     .l
.r:     popfq
        pop     rbx
        ret

s_mus_resume:
        mov     dword [s_mu_paused], 0
        ret

; s_mus_setvolume(edi = volume 0..127)
s_mus_setvolume:
        pushfq
        cli
        mov     [s_mu_vol], edi
        xor     ecx, ecx
.l:     mov     eax, edi
        cmp     ecx, 15
        je      .p
        mov     eax, [s_mu_cvolbase+rcx*4]
        cmp     eax, edi
        jbe     .s
        mov     eax, edi
        jmp     .s
.p:     mov     [s_mu_cvolbase+rcx*4], eax
.s:     mov     [s_mu_cvol+rcx*4], eax
        inc     ecx
        cmp     ecx, 16
        jb      .l
        cmp     dword [s_mu_on], 0
        je      .r
        mov     edi, -1
        call    s_mu_chvoicesvol
.r:     popfq
        ret

; ---------------------------------------------------------------------
; s_mus_tick: one 1/140 s step of the score (timer interrupt)
; ---------------------------------------------------------------------
s_mus_tick:
        cmp     dword [s_mu_on], 0
        je      .ret
        cmp     dword [s_mu_paused], 0
        jne     .ret
        cmp     dword [s_mi_midi], 0
        jne     s_mi_tick
        cmp     dword [s_mu_wait], 0
        je      .go
        dec     dword [s_mu_wait]
        jnz     .ret
.go:    push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12d, [s_mu_ptr]
        mov     r13d, [s_mu_pos]
.ev:    movzx   r15d, byte [r12+r13]
        inc     r13d
        mov     ebx, r15d
        and     ebx, 15                 ; channel
        mov     eax, r15d
        shr     eax, 4
        and     eax, 7
        cmp     eax, 6
        je      .end
        mov     r14d, eax
        ; MIDI channel of this MUS channel (first appearance)
        cmp     dword [s_mu_cmidi+rbx*4], 0
        jge     .mapped
        mov     eax, 9
        cmp     ebx, 15
        je      .mp
        mov     eax, [s_mu_nextmidi]
        cmp     eax, 9
        jne     .mp0
        inc     eax
.mp0:   lea     ecx, [rax+1]
        mov     [s_mu_nextmidi], ecx
.mp:    mov     [s_mu_cmidi+rbx*4], eax
        mov     edi, ebx
        mov     esi, -1
        call    s_mu_notesoff
.mapped:
        movzx   esi, byte [r12+r13]
        inc     r13d
        cmp     r14d, 0
        jne     .t1
        and     esi, 0x7f
        mov     edi, ebx
        call    s_mu_notesoff
        jmp     .delay
.t1:    cmp     r14d, 1
        jne     .t2
        mov     eax, [s_mu_cmidi+rbx*4]
        test    sil, 0x80
        jz      .nv
        movzx   ecx, byte [r12+r13]
        inc     r13d
        and     ecx, 0x7f
        mov     [s_mu_lastvol+rax*4], ecx
.nv:    mov     edx, [s_mu_lastvol+rax*4]
        and     esi, 0x7f
        mov     edi, ebx
        call    s_mu_noteon
        jmp     .delay
.t2:    cmp     r14d, 2
        jne     .t3
        shr     esi, 1
        sub     esi, 64
        mov     [s_mu_cbend+rbx*4], esi
        mov     edi, ebx
        call    s_mu_bend
        jmp     .delay
.t3:    cmp     r14d, 3
        jne     .t4
        cmp     esi, 11
        jne     .delay
        mov     edi, ebx
        mov     esi, -1
        call    s_mu_notesoff
        jmp     .delay
.t4:    movzx   edx, byte [r12+r13]     ; controller value
        inc     r13d
        test    esi, esi
        jnz     .c3
        and     edx, 0x7f
        mov     [s_mu_cinstr+rbx*4], edx
        jmp     .delay
.c3:    cmp     esi, 3
        jne     .delay
        mov     edi, ebx
        call    s_mu_ctlvol
.delay: test    r15b, 0x80
        jz      .ev
        xor     ecx, ecx
.vl:    movzx   eax, byte [r12+r13]
        inc     r13d
        shl     ecx, 7
        mov     edx, eax
        and     edx, 0x7f
        add     ecx, edx
        test    al, 0x80
        jnz     .vl
        test    ecx, ecx
        jz      .ev
        mov     [s_mu_wait], ecx
        mov     [s_mu_pos], r13d
        jmp     .out
.end:   cmp     dword [s_mu_loop], 0
        je      .stop
        call    s_mu_resetvoices
        call    s_mu_initchans
        mov     eax, [s_mu_score]
        mov     [s_mu_pos], eax
        mov     dword [s_mu_wait], 1
        jmp     .out
.stop:  call    s_mu_stopint
.out:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
.ret:   ret

; =====================================================================
; MIDI file player (format 0/1, ticks per quarter note). MIDI channel 9
; is played as MUS channel 15 (percussion) and 15 as 9 (chapter 11 §8.2).
; =====================================================================

; s_mi_vl(rsi = ptr, r8 = end) -> eax variable length number, rsi advanced,
; CF set if the data ends early. Clobbers ecx, edx.
s_mi_vl:
        xor     eax, eax
        mov     ecx, 4
.l:     cmp     rsi, r8
        jae     .bad
        movzx   edx, byte [rsi]
        inc     rsi
        shl     eax, 7
        and     edx, 0x7f
        or      eax, edx
        test    byte [rsi-1], 0x80
        jz      .ok
        dec     ecx
        jnz     .l
.ok:    clc
        ret
.bad:   stc
        ret

; s_mi_parse(rdi = lump, esi = length) -> eax 1 if playable (tracks set up)
s_mi_parse:
        cmp     esi, 14
        jl      .bad
        mov     eax, [rdi+4]
        bswap   eax
        cmp     eax, 6
        jb      .bad
        cmp     eax, 0x10000
        ja      .bad
        lea     r9d, [rax+8]            ; position of the first chunk
        movzx   eax, word [rdi+12]
        rol     ax, 8
        test    eax, eax
        jz      .bad
        test    eax, 0x8000             ; SMPTE time: not supported
        jnz     .bad
        mov     [s_mi_div], eax
        xor     r10d, r10d              ; tracks found
.ch:    lea     eax, [r9+8]
        cmp     eax, esi
        ja      .eoc
        cmp     r10d, S_MI_MAXTR
        jae     .eoc
        mov     ecx, [rdi+r9+4]
        bswap   ecx
        mov     r11d, eax               ; data start offset
        mov     edx, esi
        sub     edx, eax                ; bytes left
        cmp     ecx, edx
        jbe     .cl
        mov     ecx, edx
.cl:    cmp     dword [rdi+r9], 'MTrk'
        jne     .nx
        lea     eax, [rdi+r11]
        mov     [s_mi_tstart+r10*4], eax
        add     eax, ecx
        mov     [s_mi_tend+r10*4], eax
        inc     r10d
.nx:    lea     r9d, [r11+rcx]
        jmp     .ch
.eoc:   test    r10d, r10d
        jz      .bad
        mov     [s_mi_ntr], r10d
        call    s_mi_rewind
        mov     eax, 1
        ret
.bad:   xor     eax, eax
        ret

; all tracks to their beginning, default tempo
s_mi_rewind:
        mov     dword [s_mi_tempo], 500000
        mov     qword [s_mi_acc], 0
        mov     dword [s_mi_hold], 0
        xor     r9d, r9d
.l:     cmp     r9d, [s_mi_ntr]
        jae     .r
        mov     esi, [s_mi_tstart+r9*4]
        mov     r8d, [s_mi_tend+r9*4]
        mov     dword [s_mi_tstat+r9*4], 0
        mov     dword [s_mi_tdone+r9*4], 0
        call    s_mi_vl
        jnc     .ok
        mov     dword [s_mi_tdone+r9*4], 1
.ok:    mov     [s_mi_tptr+r9*4], esi
        mov     [s_mi_twait+r9*4], eax
        inc     r9d
        jmp     .l
.r:     ret

; s_mi_tick: one 1/140 s step (jumped to from s_mus_tick)
s_mi_tick:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        cmp     dword [s_mi_hold], 0
        je      .run
        dec     dword [s_mi_hold]
        jnz     .out
.run:   mov     eax, [s_mi_div]
        imul    rax, rax, 1000000
        add     [s_mi_acc], rax
.loop:  mov     r12d, -1                ; smallest wait
        xor     r13d, r13d              ; active tracks
        xor     ebx, ebx
.mn:    cmp     ebx, [s_mi_ntr]
        jae     .mnd
        cmp     dword [s_mi_tdone+rbx*4], 0
        jne     .mnn
        inc     r13d
        mov     eax, [s_mi_twait+rbx*4]
        cmp     eax, r12d
        jae     .mnn
        mov     r12d, eax
.mnn:   inc     ebx
        jmp     .mn
.mnd:   test    r13d, r13d
        jz      .end
        test    r12d, r12d
        jz      .proc
        mov     ecx, [s_mi_tempo]
        imul    rcx, rcx, 140           ; accumulator units per MIDI tick
        mov     rax, [s_mi_acc]
        xor     edx, edx
        div     rcx
        test    rax, rax
        jz      .out
        cmp     rax, r12
        jae     .full
        mov     r12, rax                ; advance only part of the way
.full:  mov     rax, r12
        imul    rax, rcx
        sub     [s_mi_acc], rax
        xor     ebx, ebx
.sb:    cmp     ebx, [s_mi_ntr]
        jae     .proc
        sub     [s_mi_twait+rbx*4], r12d
        inc     ebx
        jmp     .sb
.proc:  xor     ebx, ebx
        xor     r13d, r13d              ; events played
.pl:    cmp     ebx, [s_mi_ntr]
        jae     .pd
        cmp     dword [s_mi_tdone+rbx*4], 0
        jne     .pn
        cmp     dword [s_mi_twait+rbx*4], 0
        jne     .pn
        call    s_mi_track
        inc     r13d
.pn:    inc     ebx
        jmp     .pl
.pd:    test    r13d, r13d
        jnz     .loop
        jmp     .out
.end:   cmp     dword [s_mu_loop], 0
        je      .stop
        call    s_mu_resetvoices
        call    s_mu_initchans
        call    s_mi_rewind
        mov     dword [s_mi_hold], 1    ; the repetition starts one step later
        jmp     .out
.stop:  call    s_mu_stopint
.out:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; s_mi_track(ebx = track): play its events until one waits (or the track ends)
s_mi_track:
        mov     r13d, [s_mi_tptr+rbx*4]
        mov     r14d, [s_mi_tend+rbx*4]
.ev:    cmp     r13, r14
        jae     .done
        movzx   eax, byte [r13]
        inc     r13
        test    al, al
        js      .st
        mov     r15d, [s_mi_tstat+rbx*4]        ; running status
        test    r15d, r15d
        jz      .done
        dec     r13
        jmp     .chn
.st:    cmp     eax, 0xf0
        jae     .sys
        mov     r15d, eax
        mov     [s_mi_tstat+rbx*4], eax
.chn:   mov     r12d, r15d
        and     r12d, 15
        cmp     r12d, 9
        jne     .m1
        mov     r12d, 15
        jmp     .m2
.m1:    cmp     r12d, 15
        jne     .m2
        mov     r12d, 9
.m2:    cmp     r13, r14
        jae     .done
        movzx   esi, byte [r13]
        inc     r13
        and     esi, 0x7f
        mov     eax, r15d
        shr     eax, 4
        cmp     eax, 0xc
        je      .prog
        cmp     eax, 0xd
        je      .delta
        cmp     r13, r14
        jae     .done
        movzx   edx, byte [r13]
        inc     r13
        and     edx, 0x7f
        mov     edi, r12d
        cmp     eax, 8
        je      .off
        cmp     eax, 9
        je      .on
        cmp     eax, 0xb
        je      .ctl
        cmp     eax, 0xe
        jne     .delta
        sub     edx, 64                 ; bend: upper 7 bits - 64
        mov     [s_mu_cbend+rdi*4], edx
        call    s_mu_bend
        jmp     .delta
.off:   call    s_mu_notesoff
        jmp     .delta
.on:    call    s_mu_noteon
        jmp     .delta
.ctl:   cmp     esi, 7
        jne     .c2
        call    s_mu_ctlvol
        jmp     .delta
.c2:    cmp     esi, 123
        jne     .delta
        mov     esi, -1
        call    s_mu_notesoff
        jmp     .delta
.prog:  mov     [s_mu_cinstr+r12*4], esi
        jmp     .delta
.sys:   cmp     eax, 0xff
        je      .meta
        cmp     eax, 0xf0
        je      .sx
        cmp     eax, 0xf7
        jne     .done
.sx:    mov     rsi, r13
        mov     r8, r14
        call    s_mi_vl
        jc      .done
        lea     r13, [rsi+rax]
        jmp     .delta
.meta:  cmp     r13, r14
        jae     .done
        movzx   r12d, byte [r13]        ; meta type
        inc     r13
        mov     rsi, r13
        mov     r8, r14
        call    s_mi_vl
        jc      .done
        mov     r13, rsi
        cmp     r12d, 0x2f              ; end of track
        je      .done
        cmp     r12d, 0x51              ; tempo
        jne     .skip
        cmp     eax, 3
        jb      .skip
        lea     rcx, [r13+3]
        cmp     rcx, r14
        ja      .done
        movzx   ecx, byte [r13]
        shl     ecx, 16
        movzx   edx, byte [r13+1]
        shl     edx, 8
        or      ecx, edx
        movzx   edx, byte [r13+2]
        or      ecx, edx
        jnz     .tp
        inc     ecx
.tp:    mov     [s_mi_tempo], ecx
.skip:  add     r13, rax
.delta: mov     rsi, r13
        mov     r8, r14
        call    s_mi_vl
        jc      .done
        mov     r13, rsi
        mov     [s_mi_twait+rbx*4], eax
        test    eax, eax
        jz      .ev
        mov     [s_mi_tptr+rbx*4], r13d
        ret
.done:  mov     dword [s_mi_tdone+rbx*4], 1
        ret
