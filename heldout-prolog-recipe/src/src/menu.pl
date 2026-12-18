% Menus (10 §4). Keys are atoms: up, down, left, right, enter, escape, backspace,
% f1..f11, minus, equals, or c(Code) for a character.

menu_def(main, X, Y, none, Items) :-
    ( gv(gamemode, commercial) -> Y = 72, Items = [it('M_NGAME', 0'n, newgame), it('M_OPTION', 0'o, options), it('M_LOADG', 0'l, load), it('M_SAVEG', 0's, save), it('M_QUITG', 0'q, quit)]
    ; Y = 64, Items = [it('M_NGAME', 0'n, newgame), it('M_OPTION', 0'o, options), it('M_LOADG', 0'l, load), it('M_SAVEG', 0's, save), it('M_RDTHIS', 0'r, readthis), it('M_QUITG', 0'q, quit)] ),
    X = 97.
menu_def(episode, 48, 63, main, Items) :-
    E = [it('M_EPI1', 0'k, ep(1)), it('M_EPI2', 0't, ep(2)), it('M_EPI3', 0'i, ep(3))],
    ( gv(gamemode, retail) -> append(E, [it('M_EPI4', 0't, ep(4))], Items) ; Items = E ).
menu_def(skill, 48, 63, Prev, [it('M_JKILL', 0'i, sk(0)), it('M_ROUGH', 0'h, sk(1)), it('M_HURT', 0'h, sk(2)), it('M_ULTRA', 0'u, sk(3)), it('M_NMARE', 0'n, sk(4))]) :-
    ( gv(gamemode, commercial) -> Prev = main ; Prev = episode ).
menu_def(options, 60, 37, main, [it('M_ENDGAM', 0'e, endgame), it('M_MESSG', 0'm, messages), it('M_DETAIL', 0'g, detail),
                                 it('M_SCRNSZ', 0's, slider(screensize)), empty, it('M_MSENS', 0'm, slider(mouse)), empty, it('M_SVOL', 0's, soundmenu)]).
menu_def(sound, 80, 64, options, [it('M_SFXVOL', 0's, slider(sfxvol)), empty, it('M_MUSVOL', 0'm, slider(musvol)), empty]).
menu_def(load, 80, 54, main, Items) :- findall(it(none, C, loadslot(I)), ( between(0, 5, I), C is 0'1 + I ), Items).
menu_def(save, 80, 54, main, Items) :- findall(it(none, C, saveslot(I)), ( between(0, 5, I), C is 0'1 + I ), Items).
menu_def(help1, 330, 175, none, [it(none, 0, helpnext)]).
menu_def(help2, 330, 175, none, [it(none, 0, helpnext)]).

init_menu :-
    maplist([K-V]>>nb_setval(K, V), [menuactive-false, cur_menu-main, m_msg-none, skull_anim-10, which_skull-0,
                                      mouse_sens-5, music_volume-8, sfx_volume_m-8, quicksave_slot-none]),
    forall(member(M, [main, episode, skill, options, sound, load, save, help1, help2]),
           ( ( M == skill -> I = 2 ; I = 0 ), atom_concat(mitem_, M, K), nb_setval(K, I) )),
    ( nb_current(sfx_volume, _) -> true ; nb_setval(sfx_volume, 8) ).

menu_item(M, I) :- atom_concat(mitem_, M, K), nb_getval(K, I).
set_menu_item(M, I) :- atom_concat(mitem_, M, K), nb_setval(K, I).

menu_sound(Name) :- sfx_id(Name, S), start_sound(nowhere, S).

open_menu :-
    (   nb_getval(menuactive, true) -> true
    ;   nb_setval(menuactive, true), nb_setval(cur_menu, main) ).
close_menu :- nb_setval(menuactive, false).

% per tic (skull)
m_ticker :-
    nb_getval(skull_anim, A0), A is A0 - 1,
    ( A =< 0 -> nb_getval(which_skull, W), W1 is W xor 1, nb_setval(which_skull, W1), nb_setval(skull_anim, 8) ; nb_setval(skull_anim, A) ).

% m_responder(+Key): succeeds if the key is used up
m_responder(Key) :-
    nb_getval(m_msg, Msg),
    (   Key == f1, arg_present('-devparm') -> sv(gameaction, screenshot)
    ;   Msg = msg(_, note, Act) -> close_msg(Act, Key)
    ;   Msg = msg(_, yesno, Act)
    ->  (   memberchk(Key, [c(0'y), c(0'n), c(0' ), escape])
        ->  ( Key == c(0'y) -> Ans = yes ; Ans = no ), close_msg(Act, Ans)
        ;   fail )
    ;   nb_current(m_typing, typing(Slot, Old, Txt)) -> m_type_key(Key, Slot, Old, Txt)
    ;   nb_getval(menuactive, false)
    ->  function_key(Key)
    ;   menu_key(Key) ).

close_msg(Act, Ans) :-
    nb_setval(m_msg, none),
    ( Act == none -> true ; call(Act, Ans) ),
    close_menu, menu_sound(swtchx).

start_msg(Text, Kind, Act) :- nb_setval(m_msg, msg(Text, Kind, Act)), nb_setval(menuactive, true).

function_key(escape) :- open_menu, menu_sound(swtchn).
function_key(f1) :- open_menu, help_start, menu_sound(swtchn).
function_key(f2) :- menu_sound(swtchn), open_menu, item_effect(save).
function_key(f3) :- menu_sound(swtchn), open_menu, item_effect(load).
function_key(f4) :- open_menu, nb_setval(cur_menu, sound), set_menu_item(sound, 0), menu_sound(swtchn).
function_key(f5) :- item_effect(detail), menu_sound(swtchn).
function_key(f6) :-
    menu_sound(swtchn),
    (   \+ own_game -> menu_sound(oof)
    ;   \+ gv(gamestate, level) -> true
    ;   nb_getval(quicksave_slot, none) -> open_menu, nb_setval(cur_menu, save), nb_setval(quicksave_pending, true)
    ;   nb_getval(quicksave_slot, Q), ( slot_description(Q, D) -> true ; D = '' ),
        txt('ask quicksave', T0), subst_s(T0, D, T), start_msg(T, yesno, menu_quicksave) ).
function_key(f9) :-
    menu_sound(swtchn),
    (   gv(netgame, true) -> txt('note quickload in network game', T), start_msg(T, note, none)
    ;   nb_getval(quicksave_slot, none) -> txt('note no quicksave slot', T), start_msg(T, note, none)
    ;   nb_getval(quicksave_slot, Q), ( slot_description(Q, D) -> true ; D = '' ),
        txt('ask quickload', T0), subst_s(T0, D, T), start_msg(T, yesno, menu_quickload) ).
function_key(f7) :- menu_sound(swtchn), item_effect(endgame).
function_key(f8) :- item_effect(messages), menu_sound(swtchn).
function_key(f10) :- menu_sound(swtchn), item_effect(quit).
function_key(f11) :-
    nb_getval(usegamma, G0), G is (G0 + 1) mod 5, nb_setval(usegamma, G),
    format(atom(K), "gamma ~w", [G]), txt(K, T), gv(consoleplayer, CP), player(CP, P), set_message_text(P, T),
    nb_setval(palette, 0).
function_key(K) :-
    memberchk(K, [minus, equals, c(0'-), c(0'=)]), gv(automapactive, false),
    nb_getval(screenblocks, SB), ( memberchk(K, [minus, c(0'-)]) -> SB1 is max(3, SB - 1) ; SB1 is min(11, SB + 1) ),
    nb_setval(screenblocks, SB1), nb_setval(setsizeneeded, true), menu_sound(stnmov).

help_start :-
    (   gv(gameversion, ultimate) -> nb_setval(cur_menu, help1)
    ;   gv(gamemode, commercial) -> nb_setval(cur_menu, help1)
    ;   nb_setval(cur_menu, help2) ).

menu_key(Key) :-
    nb_getval(cur_menu, M), menu_def(M, _, _, Prev, Items), length(Items, N), menu_item(M, I),
    (   Key == down -> step_item(Items, N, I, 1, M)
    ;   Key == up -> step_item(Items, N, I, -1, M)
    ;   memberchk(Key, [left, right]) -> nth0(I, Items, It), ( It = it(_, _, slider(S)) -> menu_sound(stnmov), ( Key == left -> D = -1 ; D = 1 ), slider_step(S, D) ; true )
    ;   Key == enter
    ->  nth0(I, Items, It),
        (   It = it(_, _, slider(S)) -> slider_step(S, 1), menu_sound(stnmov)
        ;   It = it(_, _, E), item_effect(E) -> ( E == helpnext -> true ; menu_sound(pistol) )
        ;   true )
    ;   Key == escape -> close_menu, menu_sound(swtchx)
    ;   Key == backspace
    ->  (   M == help1, \+ gv(gamemode, commercial), \+ gv(gameversion, ultimate) -> nb_setval(cur_menu, help2), menu_sound(swtchn)
        ;   memberchk(M, [help1, help2]) -> ( gv(gameversion, ultimate) -> true ; gv(gamemode, commercial) -> true ; nb_setval(cur_menu, main), menu_sound(swtchn) )
        ;   Prev \== none -> nb_setval(cur_menu, Prev), menu_sound(swtchn)
        ;   true )
    ;   Key = c(C0)
    ->  ( C0 >= 0'A, C0 =< 0'Z -> C is C0 + 32 ; C = C0 ),
        (   ( I1 is I + 1, N1 is N - 1, between(I1, N1, J) ; between(0, I, J) ), nth0(J, Items, it(_, C, _))
        ->  set_menu_item(M, J), menu_sound(pstop)
        ;   fail )
    ;   true ).

step_item(Items, N, I, D, M) :-
    J is (I + D + N) mod N, menu_sound(pstop),
    ( nth0(J, Items, empty) -> step_item(Items, N, J, D, M) ; set_menu_item(M, J) ).

slider_step(screensize, D) :-
    nb_getval(screenblocks, SB), SB1 is max(3, min(11, SB + D)),
    ( SB1 =\= SB -> nb_setval(screenblocks, SB1), nb_setval(setsizeneeded, true) ; true ).
slider_step(mouse, D) :- nb_getval(mouse_sens, V), V1 is max(0, min(9, V + D)), nb_setval(mouse_sens, V1).
slider_step(sfxvol, D) :- nb_getval(sfx_volume, V), V1 is max(0, min(15, V + D)), nb_setval(sfx_volume, V1).
slider_step(musvol, D) :- nb_getval(music_volume, V), V1 is max(0, min(15, V + D)), nb_setval(music_volume, V1).

own_game :- gv(usergame, true), \+ gv(demoplayback, true).

item_effect(newgame) :-
    (   gv(netgame, true), \+ gv(demoplayback, true) -> txt('note new game in network game', T), start_msg(T, note, none)
    ;   gv(gamemode, commercial) -> nb_setval(cur_menu, skill)
    ;   nb_setval(cur_menu, episode) ).
item_effect(options) :- nb_setval(cur_menu, options).
item_effect(soundmenu) :- nb_setval(cur_menu, sound).
item_effect(readthis) :- help_start.
item_effect(helpnext) :-
    nb_getval(cur_menu, M),
    ( M == help2 -> nb_setval(cur_menu, help1) ; nb_setval(cur_menu, main) ), menu_sound(swtchn).
item_effect(load) :-
    ( gv(netgame, true) -> txt('note load in network game', T), start_msg(T, note, none) ; nb_setval(cur_menu, load) ).
item_effect(save) :-
    (   \+ own_game -> txt('note save without game', T), start_msg(T, note, none)
    ;   \+ gv(gamestate, level) -> true
    ;   nb_setval(cur_menu, save) ).
item_effect(loadslot(I)) :-
    slot_description(I, D), D \== none, nb_setval(loadgame_slot, I), sv(gameaction, loadgame), close_menu.
item_effect(saveslot(I)) :- ( slot_description(I, D), D \== none -> true ; D = '' ), nb_setval(m_typing, typing(I, D, D)).
item_effect(ep(E)) :-
    (   gv(gamemode, shareware), E > 1 -> txt('note shareware', T), start_msg(T, note, none), help_start
    ;   nb_setval(menu_episode, E), nb_setval(cur_menu, skill) ).
item_effect(sk(S)) :-
    (   S =:= 4 -> txt('ask nightmare', T), start_msg(T, yesno, menu_nightmare)
    ;   menu_new_game(S), close_menu ).
item_effect(endgame) :-
    (   \+ own_game -> menu_sound(oof)
    ;   gv(netgame, true) -> txt('note end network game', T), start_msg(T, note, none)
    ;   txt('ask end game', T), start_msg(T, yesno, menu_end_game) ).
item_effect(messages) :-
    nb_getval(showmessages, M0), M is 1 - M0, nb_setval(showmessages, M),
    ( M =:= 1 -> txt('messages on', T) ; txt('messages off', T) ),
    gv(consoleplayer, CP), player(CP, P), set_message_text(P, T), nb_setval(hu_dontclobber, true).
item_effect(detail) :-
    nb_getval(detaillevel, D0), D is 1 - D0, nb_setval(detaillevel, D), nb_setval(setsizeneeded, true),
    ( D =:= 0 -> txt('high detail', T) ; txt('low detail', T) ),
    gv(consoleplayer, CP), player(CP, P), set_message_text(P, T).
item_effect(quit) :-
    gv(gametic, GT), Q is GT mod 8,
    ( gv(gamemode, commercial) -> format(atom(K), "quit Doom II ~w", [Q]) ; format(atom(K), "quit Doom I ~w", [Q]) ),
    txt(K, T1), txt('quit ending', T2), format(atom(T), "~w~n~n~w", [T1, T2]),
    start_msg(T, yesno, menu_quit).

menu_nightmare(yes) :- menu_new_game(4).
menu_nightmare(no).
menu_end_game(yes) :- sv(usergame, false), sv(advancedemo, true), sv(demosequence, -1), sv(gameaction, none).
menu_end_game(no).
menu_quicksave(no).
menu_quicksave(yes) :-
    nb_getval(quicksave_slot, Q), ( slot_description(Q, D), D \== none -> true ; D = '' ),
    nb_setval(savedescription, D), sv(savegameslot, Q), sv(sendsave, true), menu_sound(swtchx).
menu_quickload(no).
menu_quickload(yes) :- nb_getval(quicksave_slot, Q), nb_setval(loadgame_slot, Q), sv(gameaction, loadgame), menu_sound(swtchx).
menu_quit(no).
menu_quit(yes) :-
    (   gv(netgame, true) -> true
    ;   gv(gametic, GT), Q is (GT // 4) mod 8,
        ( gv(gamemode, commercial) -> nth0(Q, [vilact, getpow, boscub, slop, skeswg, kntdth, bspact, sgtatk], S)
        ; nth0(Q, [pldeth, dmpain, popain, slop, telept, posit1, posit3, sgtatk], S) ),
        menu_sound(S) ),
    finish_and_halt(0).

menu_new_game(S) :-
    ( gv(gamemode, commercial) -> E = 1 ; nb_getval(menu_episode, E) ),
    nb_setval(newgame_args, g(S, E, 1)), sv(gameaction, newgame).

m_type_key(Key, Slot, Old, Txt) :-
    (   Key == enter
    ->  (   Txt \== '' -> nb_delete(m_typing), nb_setval(savedescription, Txt), sv(savegameslot, Slot), sv(sendsave, true), close_menu,
                ( nb_current(quicksave_pending, true) -> nb_setval(quicksave_pending, false), nb_setval(quicksave_slot, Slot) ; true )
        ;   true )
    ;   Key == escape -> nb_delete(m_typing), ignore(Old = Old)
    ;   Key == backspace -> atom_length(Txt, L), ( L > 0 -> L1 is L - 1, sub_atom(Txt, 0, L1, _, T1) ; T1 = Txt ), nb_setval(m_typing, typing(Slot, Old, T1))
    ;   Key = c(C0), C0 >= 32, upcase_code(C0, C), C =< 0'_
    ->  atom_length(Txt, L), text_width(Txt, W),
        ( L < 23, W < 176 -> char_code(Ch, C), atom_concat(Txt, Ch, T1), nb_setval(m_typing, typing(Slot, Old, T1)) ; true )
    ;   true ).

% ---------------------------------------------------------------- drawing

m_drawer :-
    nb_getval(m_msg, Msg),
    (   Msg = msg(T, _, _) -> draw_centered_lines(T)
    ;   nb_getval(menuactive, true) -> draw_menu
    ;   true ).

draw_centered_lines(T) :-
    atomic_list_concat(Lines, '\n', T), length(Lines, N), char_height(H), Y0 is 100 - N * H // 2,
    forall(nth0(I, Lines, L), ( text_width(L, W), X is 160 - W // 2, Y is Y0 + I * H, draw_menu_text(X, Y, L) )).

draw_menu_text(X, Y, T) :- atom_codes(T, Cs), dmt(Cs, X, Y).
dmt([], _, _).
dmt([C0|Cs], X, Y) :-
    upcase_code(C0, C),
    (   C >= 33, C =< 95
    ->  font_lump(C, L), glump(L, B), s16(B, 0, W),
        ( X + W > 320 -> true ; draw_patch(X, Y, L), X1 is X + W, dmt(Cs, X1, Y) )
    ;   X1 is X + 4, dmt(Cs, X1, Y) ).

draw_menu :-
    nb_getval(cur_menu, M), menu_def(M, X, Y, _, Items),
    menu_extras(M),
    forall(( nth0(I, Items, it(G, _, _)), G \== none, check_num_for_name(G, _) ), ( YI is Y + 16 * I, draw_patch_name(X, YI, G) )),
    menu_item(M, Cur), nb_getval(which_skull, W), ( W =:= 0 -> SK = 'M_SKULL1' ; SK = 'M_SKULL2' ),
    (   memberchk(M, [help1, help2]) -> true
    ;   SX is X - 32, SY is Y - 5 + Cur * 16, draw_patch_name(SX, SY, SK) ).

menu_extras(main) :- draw_patch_name(94, 2, 'M_DOOM').
menu_extras(episode) :- draw_patch_name(54, 38, 'M_EPISOD').
menu_extras(skill) :- draw_patch_name(96, 14, 'M_NEWG'), draw_patch_name(54, 38, 'M_SKILL').
menu_extras(options) :-
    draw_patch_name(108, 15, 'M_OPTTTL'),
    nb_getval(showmessages, SM), ( SM =:= 1 -> draw_patch_name(180, 53, 'M_MSGON') ; draw_patch_name(180, 53, 'M_MSGOFF') ),
    nb_getval(detaillevel, D), ( D =:= 0 -> draw_patch_name(235, 69, 'M_GDHIGH') ; draw_patch_name(235, 69, 'M_GDLOW') ),
    nb_getval(screenblocks, SB), V is SB - 3, slider(60, 101, 9, V),
    nb_getval(mouse_sens, MS), slider(60, 133, 10, MS).
menu_extras(sound) :-
    draw_patch_name(60, 38, 'M_SVOL'), nb_getval(sfx_volume, SV), slider(80, 80, 16, SV), nb_getval(music_volume, MV), slider(80, 112, 16, MV).
menu_extras(load) :- draw_patch_name(72, 28, 'M_LOADG'), save_slots.
menu_extras(save) :- draw_patch_name(72, 28, 'M_SAVEG'), save_slots.
menu_extras(help1) :-
    ( gv(gamemode, commercial) -> draw_patch_name(0, 0, 'HELP'), SY = 160 ; draw_patch_name(0, 0, 'HELP1'), SY = 170 ),
    nb_getval(which_skull, W), ( W =:= 0 -> SK = 'M_SKULL1' ; SK = 'M_SKULL2' ), draw_patch_name(298, SY, SK).
menu_extras(help2) :-
    draw_patch_name(0, 0, 'HELP2'), nb_getval(which_skull, W), ( W =:= 0 -> SK = 'M_SKULL1' ; SK = 'M_SKULL2' ), draw_patch_name(248, 180, SK).

slider(X, Y, N, V) :-
    draw_patch_name(X, Y, 'M_THERML'),
    forall(between(1, N, K), ( XK is X + 8 * K, draw_patch_name(XK, Y, 'M_THERMM') )),
    XR is X + 8 + 8 * N, draw_patch_name(XR, Y, 'M_THERMR'),
    XO is X + 8 + 8 * V, draw_patch_name(XO, Y, 'M_THERMO').

save_slots :-
    txt('empty slot', Empty),
    forall(between(0, 5, I),
           ( Y is 54 + 16 * I, Y7 is Y + 7, draw_patch_name(72, Y7, 'M_LSLEFT'),
             forall(between(0, 23, K), ( XK is 80 + 8 * K, draw_patch_name(XK, Y7, 'M_LSCNTR') )),
             draw_patch_name(272, Y7, 'M_LSRGHT'),
             (   nb_current(m_typing, typing(I, _, T)) -> atom_concat(T, '_', D)
             ;   slot_description(I, SD), SD \== none -> D = SD
             ;   D = Empty ),
             draw_menu_text(80, Y, D) )).
