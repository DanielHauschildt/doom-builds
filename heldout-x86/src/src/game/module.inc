; module game: %include its .asm files here

; gameversion values (spec 16 §16.1 table numbers). Visible to all modules
; included after this one.
%define exe_doom_1_2   1
%define exe_doom_1_5   2
%define exe_doom_1_666 3
%define exe_doom_1_7   4
%define exe_doom_1_8   5
%define exe_doom_1_9   6
%define exe_hacx       7
%define exe_ultimate   8
%define exe_final      9
%define exe_final2     10
%define exe_chex       11

%include "game/d_main.asm"
%include "game/g_game.asm"
%include "game/p_saveg.asm"
%include "game/m_misc.asm"
%include "game/m_cheat.asm"
%include "game/s_sound.asm"
