% Terminal front end: ANSI truecolor picture (half blocks) and keyboard.
% A terminal sends no key-up events, so a key counts as held for a short
% time after each press or repeat.

term_wanted :-
    \+ gv(nodrawers, true), \+ gv(timingdemo, true), \+ arg_present('-noterm'),
    stream_property(user_output, tty(true)), stream_property(user_input, tty(true)).

term_start(Goal) :-
    nb_setval(term_output, true), nb_setval(term_keys, []),
    set_stream(user_input, buffer(false)), set_stream(user_output, encoding(utf8)),
    format(user_output, "\e[?25l\e[2J", []), flush_output(user_output),
    setup_call_cleanup(true, with_tty_raw(Goal),
                       ( format(user_output, "\e[0m\e[?25h\e[2J\e[H", []), flush_output(user_output) )).

% read all pending keys, turn them into events and held keys
term_poll :-
    get_time(Now),
    term_read_keys(Keys),
    nb_getval(term_keys, H0),
    foldl(term_press(Now), Keys, H0, H1),
    include([_-T-N]>>( N > 1 -> Now - T < 0.12 ; Now - T < 0.55 ), H1, H2),
    nb_setval(term_keys, H2),
    findall(G, ( member(K-_-_, H2), game_key(K, G), \+ am_eats(K) ), Gs0), sort(Gs0, Gs),
    nb_setval(keys_held, Gs).

term_press(Now, K, H0, [K-Now-N|H1]) :-
    ( select(K-_-N0, H0, H1) -> N is N0 + 1 ; H1 = H0, N = 1 ),
    ( select(K-_-_, H0, _) -> true ; handle_event(K) ).

term_read_keys(Keys) :-
    (   wait_for_input([user_input], [_|_], 0)
    ->  get_code(user_input, C),
        ( C =:= -1 -> Keys = [] ; term_decode(C, K), term_read_keys(Ks), ( K == none -> Keys = Ks ; Keys = [K|Ks] ) )
    ;   Keys = [] ).

term_decode(27, K) :- !,
    (   wait_for_input([user_input], [_|_], 0.005)
    ->  get_code(user_input, C1),
        (   ( C1 =:= 0'[ ; C1 =:= 0'O ) -> term_csi(K)
        ;   K = escape )
    ;   K = escape ).
term_decode(13, enter) :- !.
term_decode(10, enter) :- !.
term_decode(127, backspace) :- !.
term_decode(8, backspace) :- !.
term_decode(9, tab) :- !.
term_decode(C, c(C)).

term_csi(K) :-
    get_code(user_input, C),
    (   C =:= 0'A -> K = up ; C =:= 0'B -> K = down ; C =:= 0'C -> K = right ; C =:= 0'D -> K = left
    ;   C >= 0'P, C =< 0'S -> N is C - 0'P + 1, atom_concat(f, N, K)
    ;   C >= 0'0, C =< 0'9 -> csi_num(C, 0, N), csi_fkey(N, K)
    ;   K = none ).
csi_num(C, A, N) :-
    ( C >= 0'0, C =< 0'9 -> A1 is A * 10 + C - 0'0, get_code(user_input, C2), csi_num(C2, A1, N) ; N = A ).
csi_fkey(N, K) :- ( nth1(I, [15, 17, 18, 19, 20, 21, 23, 24], N) -> F is I + 4, atom_concat(f, F, K) ; K = none ).

% game controls
game_key(up, up). game_key(down, down). game_key(left, left). game_key(right, right).
game_key(c(0'w), up). game_key(c(0's), down). game_key(c(0'a), strafeleft). game_key(c(0'd), straferight).
game_key(c(0',), strafeleft). game_key(c(0'.), straferight).
game_key(c(0'W), up). game_key(c(0'S), down). game_key(c(0'A), strafeleft). game_key(c(0'D), straferight).
game_key(c(0'W), speed). game_key(c(0'S), speed). game_key(c(0'A), speed). game_key(c(0'D), speed).
game_key(c(0'f), fire). game_key(c(0'j), fire). game_key(c(0'F), fire).
game_key(c(0' ), use). game_key(c(0'q), q). game_key(c(0'e), use).
game_key(c(C), W) :- C >= 0'1, C =< 0'7, N is C - 0'0, atom_concat(weapon, N, W).

% key down: menu, then the game (01 / 10 §4)
handle_event(K) :-
    (   catch(m_responder(K), E, ( print_message(error, E), fail )) -> true
    ;   g_responder(K) ).

g_responder(K) :-
    gv(gamestate, GS),
    (   gv(gameaction, none), \+ nb_current(playdemo_opt, true), ( gv(demoplayback, true) ; GS == demoscreen )
    ->  open_menu, menu_sound(swtchn)
    ;   GS == finale, nb_current(f_cast, true) -> cast_key
    ;   GS == level, K == f12 -> change_view
    ;   GS == level, cheat_responder(K), fail -> true
    ;   GS == level, am_responder(K) -> true
    ;   K == c(0'p) -> sv(sendpause, true)
    ;   true ).

% ---------------------------------------------------------------- output

term_present :-
    ( catch(tty_size(Rows0, Cols0), _, fail) -> true ; Rows0 = 50, Cols0 = 160 ),
    Cols is max(20, min(320, Cols0)), Rows is max(10, min(100, Rows0 - 1)),
    cur_rgb(RGB), nb_getval(screen, S), RM is Rows - 1, CM is Cols - 1,
    with_output_to(string(Str),
        ( write('\e[H'),
          forall(between(0, RM, R),
                 ( YT is (R * 2) * 200 // (Rows * 2), YB is (R * 2 + 1) * 200 // (Rows * 2),
                   nb_setval(term_last, none),
                   forall(between(0, CM, X0),
                          ( X is X0 * 320 // Cols, IT is YT * 320 + X + 1, IB is YB * 320 + X + 1,
                            arg(IT, S, CT), arg(IB, S, CB), term_cell(RGB, CT, CB) )),
                   write('\e[0m\r\n') )) )),
    write(user_output, Str), flush_output(user_output).

term_cell(RGB, CT, CB) :-
    (   nb_getval(term_last, CT-CB) -> write('▀')
    ;   nb_setval(term_last, CT-CB),
        RT is CT * 3 + 1, GT is RT + 1, BT is RT + 2, RB is CB * 3 + 1, GB is RB + 1, BB is RB + 2,
        arg(RT, RGB, A1), arg(GT, RGB, A2), arg(BT, RGB, A3), arg(RB, RGB, B1), arg(GB, RGB, B2), arg(BB, RGB, B3),
        format("\e[38;2;~w;~w;~wm\e[48;2;~w;~w;~wm▀", [A1, A2, A3, B1, B2, B3]) ).

change_view :-
    (   ( gv(deathmatch, 0) ; nb_current(playdemo_opt, true) )
    ->  gv(displayplayer, D0), gv(consoleplayer, CP), cv_next(D0, CP, D), sv(displayplayer, D)
    ;   true ).
cv_next(D0, CP, D) :-
    D1 is (D0 + 1) mod 4, player(D1, P),
    ( ( get(P, p_ingame, 1) ; D1 =:= CP ) -> D = D1 ; cv_next(D1, CP, D) ).

am_eats(K) :- gv(automapactive, true), memberchk(K, [left, right, up, down]), nb_getval(am_follow, false).
