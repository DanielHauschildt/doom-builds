; play.asm -- shared constants, macros and strucs of module p1_
; (sorted before the other play*.asm files)

%define P1_PT_ADDLINES  1
%define P1_PT_ADDTHINGS 2
%define P1_PT_EARLYOUT  4
%define P1_MAXINTERCEPTS 65536
%define P1_MAXSPECHIT   65536
struc p1_intercept
  .frac:    resd 1
  .isaline: resd 1
  .d:       resd 1
endstruc

%macro P1_ABS 2
        mov     %2, %1
        sar     %2, 31
        xor     %1, %2
        sub     %1, %2
%endmacro

%define P1_MT_PLAYER   0
%define P1_MT_BRUISER  15
%define P1_MT_KNIGHT   17
%define P1_MT_SKULL    18
%define P1_MT_SPIDER   19
%define P1_MT_CYBORG   21
%define P1_MT_PUFF     37
%define P1_MT_BLOOD    38
%define P1_MT_TFOG     39
%define P1_MT_IFOG     40
%define P1_MT_INV      56
%define P1_MT_INS      58
%define P1_S_PLAY      149
%define P1_S_PLAY_RUN1 150
%define P1_S_BLOOD2    91
%define P1_S_BLOOD3    92
%define P1_S_PUFF3     95
%define P1_S_GIBS      895
%define P1_sfx_oof     34
%define P1_sfx_telept  35
%define P1_sfx_noway   81
%define P1_sfx_itmbk   90
%define P1_ITEMQUESIZE 128
%define P1_STOPSPEED   0x1000
%define P1_FRICTION    0xe800
%define P1_MAXBOB 0x100000
%define P1_ANG5   0x038E38E3
%define P1_INVERSECOLORMAP 32
%define P1_ML_THINGS   1
%define P1_ML_LINEDEFS 2
%define P1_ML_SIDEDEFS 3
%define P1_ML_VERTEXES 4
%define P1_ML_SEGS     5
%define P1_ML_SSECTORS 6
%define P1_ML_NODES    7
%define P1_ML_SECTORS  8
%define P1_ML_REJECT   9
%define P1_ML_BLOCKMAP 10
