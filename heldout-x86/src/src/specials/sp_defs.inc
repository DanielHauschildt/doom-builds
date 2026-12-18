; specials: shared private constants (included first by module.inc)
%define MAXCEILINGS 30
%define MAXPLATS    30
%define MAXBUTTONS  16
%define MAXSWITCHES 50
%define BUTTONTIME  35

; button_t (our layout, see p_switch.asm / spec 08 §10, 13.2 #29):
; the return-sound origin of place i is &place[i+1].bt_timer - 12, so that its
; x is the next place's timer and its y the next place's (always 0) bt_zero.
%define bt_timer    0
%define bt_zero     4
%define bt_line     8
%define bt_where    12
%define bt_texture  16
%define bt_soundorg 20
%define button_size 24

; T_MovePlane results
%define res_ok       0
%define res_crushed  1
%define res_pastdest 2
