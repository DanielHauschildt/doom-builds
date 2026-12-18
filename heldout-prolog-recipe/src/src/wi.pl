% Intermission (10 §5) and finale (10 §6).

% ---------------------------------------------------------------- intermission

wi_start :-
    gv(gamemap, Map), gv(gameepisode, Ep), gv(wmnext, Next), gv(partime, Par),
    gv(consoleplayer, CP), player(CP, LP), get(LP, p_didsecret, DS),
    gv(totalkills, TK), gv(totalitems, TI), gv(totalsecret, TS), gv(leveltime, LT),
    findall(pl(I, In, K, It, Sc, LT, Fr),
            ( between(0, 3, I), player(I, P), get(P, p_ingame, In), get(P, p_kills, K), get(P, p_items, It),
              get(P, p_secrets, Sc), findall(F, ( between(0, 3, J), geta(P, p_frags, J, F) ), Fr) ), Pls),
    nb_setval(wbs, wb(Ep, Map, Next, DS, TK, TI, TS, Par, CP, Pls)),
    nb_setval(wi_clock, 0), nb_setval(wi_hurry, false),
    ( gv(gamemode, commercial) -> change_music(dm2int, true) ; change_music(inter, true) ),
    forall(between(0, 3, I), ( player(I, P), get(P, p_attackdown, A), get(P, p_usedown, U), nb_setval(wi_dummy, A-U) )),
    (   gv(deathmatch, DM), DM =\= 0 -> init_dm_stats
    ;   gv(netgame, true) -> init_coop_stats
    ;   init_sp_stats ),
    nb_setval(wi_state, stats),
    init_wi_anims.

% one tic (10 §5.2)
wi_ticker :-
    nb_getval(wi_clock, C0), C is C0 + 1, nb_setval(wi_clock, C),
    forall(( between(0, 3, I), player(I, P), get(P, p_ingame, 1) ),
           ( get(P, p_buttons, B),
             ( B /\ 1 =\= 0 -> ( get(P, p_attackdown, 0) -> nb_setval(wi_hurry, true) ; true ), set(P, p_attackdown, 1) ; set(P, p_attackdown, 0) ),
             ( B /\ 2 =\= 0 -> ( get(P, p_usedown, 0) -> nb_setval(wi_hurry, true) ; true ), set(P, p_usedown, 1) ; set(P, p_usedown, 0) ) )),
    nb_getval(wi_state, St),
    (   St == stats -> update_wi_anims, wi_count
    ;   St == showmap
    ->  update_wi_anims,
        nb_getval(wi_cnt, N0), N is N0 - 1, nb_setval(wi_cnt, N),
        (   ( N =:= 0 ; nb_getval(wi_hurry, true) ) -> wi_init_end
        ;   ( N mod 32 < 20 -> nb_setval(wi_pointer, true) ; nb_setval(wi_pointer, false) ) )
    ;   St == done
    ->  update_wi_anims,
        nb_getval(wi_cnt, N0), N is N0 - 1, nb_setval(wi_cnt, N),
        ( N =:= 0 -> world_done ; true )
    ;   true ).

wi_init_end :- nb_setval(wi_state, done), nb_setval(wi_cnt, 10), nb_setval(wi_hurry, false), nb_setval(wi_pointer, true).

wi_init_showmap :-
    (   gv(gamemode, commercial) -> wi_init_end
    ;   nb_setval(wi_state, showmap), nb_setval(wi_cnt, 140), nb_setval(wi_hurry, false),
        ( nb_current(wi_pointer, _) -> true ; nb_setval(wi_pointer, false) ),
        init_wi_anims ).

wi_sound(Name) :- sfx_id(Name, S), start_sound_mo(0, S).

wi_pct(V, T, P) :- ( T =:= 0 -> T1 = 1 ; T1 = T ), P is V * 100 // T1.

% single player (10 §5.4)
init_sp_stats :-
    nb_getval(wbs, wb(_, _, _, _, TK, TI, TS, Par, CP, Pls)),
    member(pl(CP, _, K, It, Sc, LT, _), Pls),
    wi_pct(K, TK, GK), wi_pct(It, TI, GI), wi_pct(Sc, TS, GS), GT is LT // 35, GP is Par // 35,
    nb_setval(sp_goal, g(GK, GI, GS, GT, GP)),
    nb_setval(sp_vals, v(-1, -1, -1, -1, -1)),
    nb_setval(sp_state, 1), nb_setval(wi_pause, 35), nb_setval(wi_mode, sp).

wi_count :-
    nb_getval(wi_mode, M),
    ( M == sp -> sp_count ; M == coop -> coop_count ; dm_count ).

sp_count :-
    nb_getval(sp_goal, G), nb_getval(sp_vals, V), nb_getval(sp_state, St),
    (   nb_getval(wi_hurry, true), St =\= 10
    ->  nb_setval(wi_hurry, false),
        G = g(A, B, C, D, E), nb_setval(sp_vals, v(A, B, C, D, E)), wi_sound(barexp), nb_setval(sp_state, 10)
    ;   St =:= 2 -> pct_step(1, G, V, St)
    ;   St =:= 4 -> pct_step(2, G, V, St)
    ;   St =:= 6 -> pct_step(3, G, V, St)
    ;   St =:= 8
    ->  ( nb_getval(wi_clock, C), C /\ 3 =:= 0 -> wi_sound(pistol) ; true ),
        G = g(_, _, _, GT, GP), arg(4, V, T0), arg(5, V, P0),
        T1 is min(GT, T0 + 3), P1 is min(GP, P0 + 3), nb_setarg(4, V, T1), nb_setarg(5, V, P1),
        ( T1 >= GT, P1 >= GP -> wi_sound(barexp), St1 is St + 1, nb_setval(sp_state, St1) ; true )
    ;   St =:= 10
    ->  ( nb_getval(wi_hurry, true) -> wi_sound(sgcock), wi_init_showmap ; true )
    ;   St /\ 1 =:= 1
    ->  nb_getval(wi_pause, Pz), Pz1 is Pz - 1, nb_setval(wi_pause, Pz1),
        ( Pz1 =:= 0 -> St1 is St + 1, nb_setval(sp_state, St1), nb_setval(wi_pause, 35) ; true )
    ;   true ).

pct_step(K, G, V, St) :-
    ( nb_getval(wi_clock, C), C /\ 3 =:= 0 -> wi_sound(pistol) ; true ),
    arg(K, V, X0), X1 is X0 + 2, arg(K, G, Goal),
    (   X1 >= Goal -> nb_setarg(K, V, Goal), wi_sound(barexp), St1 is St + 1, nb_setval(sp_state, St1)
    ;   nb_setarg(K, V, X1) ).

% cooperative (10 §5.5)
init_coop_stats :-
    nb_getval(wbs, wb(_, _, _, _, TK, TI, TS, _, _, Pls)),
    findall(I-g(GK, GI, GS, GF), ( member(pl(I, 1, K, It, Sc, _, Fr), Pls), wi_pct(K, TK, GK), wi_pct(It, TI, GI), wi_pct(Sc, TS, GS), frags_of(I, Fr, Pls, GF) ), Goals),
    nb_setval(coop_goals, Goals),
    findall(I-v(0, 0, 0, 0), member(I-_, Goals), Vals0), compound_name_arguments(VT, vals, Vals0), nb_setval(coop_vals, VT),
    findall(F, member(_-g(_, _, _, F), Goals), Fs), sum_list(Fs, FS0),
    ( nb_current(dofrags_last, true) -> FS = FS0 + 1 ; FS = FS0 ),
    ( FS =\= 0 -> DoFrags = true ; DoFrags = false ), nb_setval(dofrags_last, DoFrags), nb_setval(dofrags, DoFrags),
    nb_setval(sp_state, 1), nb_setval(wi_pause, 35), nb_setval(wi_mode, coop).

frags_of(I, Fr, Pls, F) :-
    findall(V, ( member(pl(J, 1, _, _, _, _, _), Pls), J =\= I, nth0(J, Fr, V) ), Vs), sum_list(Vs, S),
    nth0(I, Fr, Self), F is S - Self.

coop_count :-
    nb_getval(sp_state, St), nb_getval(coop_goals, Goals), nb_getval(coop_vals, VT),
    (   nb_getval(wi_hurry, true), St =\= 10
    ->  nb_setval(wi_hurry, false),
        forall(( arg(K, VT, I-V), memberchk(I-g(A, B, C, D), Goals) ), ( nb_setarg(1, V, A), nb_setarg(2, V, B), nb_setarg(3, V, C), nb_setarg(4, V, D), ignore(K = K) )),
        wi_sound(barexp), nb_setval(sp_state, 10)
    ;   member(St-F, [2-1, 4-2, 6-3])
    ->  ( nb_getval(wi_clock, C), C /\ 3 =:= 0 -> wi_sound(pistol) ; true ),
        nb_setval(coop_more, false),
        forall(( arg(_, VT, I-V), memberchk(I-G, Goals) ),
               ( arg(F, V, X0), X1 is X0 + 2, arg(F, G, Goal), ( X1 >= Goal -> nb_setarg(F, V, Goal) ; nb_setarg(F, V, X1), nb_setval(coop_more, true) ) )),
        (   nb_getval(coop_more, false)
        ->  wi_sound(barexp),
            ( St =:= 6, nb_getval(dofrags, false) -> St1 = 9 ; St1 is St + 1 ), nb_setval(sp_state, St1)
        ;   true )
    ;   St =:= 8
    ->  ( nb_getval(wi_clock, C), C /\ 3 =:= 0 -> wi_sound(pistol) ; true ),
        nb_setval(coop_more, false),
        forall(( arg(_, VT, I-V), memberchk(I-G, Goals) ),
               ( arg(4, V, X0), arg(4, G, Goal), X1 is X0 + 1, ( X1 >= Goal -> nb_setarg(4, V, Goal) ; nb_setarg(4, V, X1), nb_setval(coop_more, true) ) )),
        ( nb_getval(coop_more, false) -> wi_sound(pldeth), nb_setval(sp_state, 9) ; true )
    ;   St =:= 10
    ->  ( nb_getval(wi_hurry, true) -> wi_sound(sgcock), wi_init_showmap ; true )
    ;   St /\ 1 =:= 1
    ->  nb_getval(wi_pause, Pz), Pz1 is Pz - 1, nb_setval(wi_pause, Pz1),
        ( Pz1 =:= 0 -> St1 is St + 1, nb_setval(sp_state, St1), nb_setval(wi_pause, 35) ; true )
    ;   true ).

% deathmatch (10 §5.6)
init_dm_stats :-
    nb_getval(wbs, wb(_, _, _, _, _, _, _, _, _, Pls)),
    findall(I-J-F, ( member(pl(I, 1, _, _, _, _, Fr), Pls), member(pl(J, 1, _, _, _, _, _), Pls), nth0(J, Fr, F) ), Gs),
    nb_setval(dm_goals, Gs),
    findall(I-J-0, member(I-J-_, Gs), Vs0), compound_name_arguments(VT, dmv, Vs0), nb_setval(dm_vals, VT),
    findall(I-S, ( member(pl(I, 1, _, _, _, _, Fr), Pls), frags_of(I, Fr, Pls, S) ), TGs), nb_setval(dm_total_goals, TGs),
    findall(I-0, member(I-_, TGs), Ts0), nb_setval(dm_totals, Ts0),
    nb_setval(sp_state, 1), nb_setval(wi_pause, 35), nb_setval(wi_mode, dm).

dm_count :-
    nb_getval(sp_state, St), nb_getval(dm_goals, Gs), nb_getval(dm_vals, VT),
    (   nb_getval(wi_hurry, true), St =\= 4
    ->  nb_setval(wi_hurry, false),
        forall(( arg(K, VT, I-J-_), memberchk(I-J-G, Gs) ), nb_setarg(K, VT, I-J-G)),
        nb_getval(dm_total_goals, TGs), nb_setval(dm_totals, TGs),
        wi_sound(barexp), nb_setval(sp_state, 4)
    ;   St =:= 2
    ->  ( nb_getval(wi_clock, C), C /\ 3 =:= 0 -> wi_sound(pistol) ; true ),
        nb_setval(coop_more, false),
        forall(( arg(K, VT, I-J-V), memberchk(I-J-G, Gs), V =\= G ),
               ( ( G < 0 -> V1 is V - 1 ; V1 is V + 1 ), V2 is max(-99, min(99, V1)), nb_setarg(K, VT, I-J-V2), nb_setval(coop_more, true) )),
        nb_getval(dm_total_goals, TGs), findall(I-T, ( member(I-T0, TGs), T is max(-99, min(99, T0)) ), Ts), nb_setval(dm_totals, Ts),
        ( nb_getval(coop_more, false) -> wi_sound(barexp), nb_setval(sp_state, 3) ; true )
    ;   St =:= 4
    ->  ( nb_getval(wi_hurry, true) -> wi_sound(slop), wi_init_showmap ; true )
    ;   St /\ 1 =:= 1
    ->  nb_getval(wi_pause, Pz), Pz1 is Pz - 1, nb_setval(wi_pause, Pz1),
        ( Pz1 =:= 0 -> St1 is St + 1, nb_setval(sp_state, St1), nb_setval(wi_pause, 35) ; true )
    ;   true ).

% animations (10 §5.7)
wi_anim_defs(1, L) :- findall(a(N, 3, 11, P), nth0(N, [224-104, 184-160, 112-136, 72-112, 88-96, 64-48, 192-40, 136-16, 80-16, 64-24], P), L).
wi_anim_defs(2, L) :- findall(a(N, 1, 0, 128-136), between(0, 6, N), L0), append(L0, [a(7, 3, 11, 192-144), a(8, 1, 0, 128-136)], L).
wi_anim_defs(3, L) :- findall(a(N, 3, T, P), ( nth0(N, [104-168, 40-136, 160-96, 104-80, 120-32, 40-0], P), ( N =:= 5 -> T = 8 ; T = 11 ) ), L).

init_wi_anims :-
    nb_getval(wbs, wb(Ep, _, _, _, _, _, _, _, _, _)),
    (   \+ gv(gamemode, commercial), Ep >= 1, Ep =< 3
    ->  wi_anim_defs(Ep, Defs),
        nb_getval(wi_clock, C),
        findall(S, ( member(a(N, NP, T, _), Defs), anim_setup(Ep, N, NP, T, C, S) ), Ss),
        compound_name_arguments(AT, anims, Ss), nb_setval(wi_anims, AT)
    ;   nb_setval(wi_anims, none) ).

% state: s(Pic (-1 invisible), NextTic)
anim_setup(Ep, N, _, T, C, s(-1, Next)) :-
    (   Ep =:= 2 -> Next is C + 1
    ;   m_random(R), Next is C + 1 + R mod T ), ignore(N = N).

update_wi_anims :-
    nb_getval(wi_anims, AT),
    (   AT == none -> true
    ;   nb_getval(wbs, wb(Ep, _, Next, _, _, _, _, _, _, _)), wi_anim_defs(Ep, Defs), nb_getval(wi_clock, C),
        nb_getval(wi_state, St),
        forall(nth1(K, Defs, a(N, NP, T, _)),
               ( arg(K, AT, S), S = s(Pic, NT),
                 (   C =:= NT
                 ->  (   Ep =:= 2
                     ->  (   N =< 6 -> ( Next =:= N + 1 -> nb_setarg(1, S, 0) ; true ), nb_setarg(2, S, -1)
                         ;   N =:= 7 -> ( St == stats -> nb_setarg(2, S, C) , NT1 is C + 1, nb_setarg(2, S, NT1)
                                        ; Next =:= 8 -> ( Pic < NP - 1 -> P1 is Pic + 1, nb_setarg(1, S, P1), NT1 is C + T, nb_setarg(2, S, NT1) ; true )
                                        ; nb_setarg(2, S, -1) )
                         ;   ( Next =:= 8 -> nb_setarg(1, S, 0) ; true ), nb_setarg(2, S, -1) )
                     ;   P1 is (Pic + 1) mod NP, nb_setarg(1, S, P1), NT1 is C + T, nb_setarg(2, S, NT1) )
                 ;   true ) )) ).

% ---------------------------------------------------------------- intermission drawing

wi_drawer :-
    nb_getval(wbs, wb(Ep, Map, Next, _, _, _, _, _, CP, _)),
    (   \+ gv(gamemode, commercial), Ep >= 1, Ep =< 3 -> E1 is Ep - 1, atom_concat('WIMAP', E1, BGN) ; BGN = 'INTERPIC' ),
    draw_patch_name(0, 0, BGN),
    draw_wi_anims(Ep),
    nb_getval(wi_state, St),
    (   St == stats
    ->  nb_getval(wi_mode, M),
        ( M == sp -> draw_finished(Map), draw_sp_stats ; M == coop -> draw_finished(Map), draw_coop_stats(CP) ; draw_finished(Map), draw_dm_stats(CP) )
    ;   draw_wi_map(Ep, Map, Next), draw_entering(Next) ).

wi_map_name(M0, Name) :-
    ( gv(gamemode, commercial) -> format(atom(Name), "CWILV~|~`0t~d~2+", [M0])
    ; nb_getval(wbs, wb(Ep, _, _, _, _, _, _, _, _, _)), E is Ep - 1, format(atom(Name), "WILV~w~w", [E, M0]) ).

centered(Name, Y) :- get_num_for_name(Name, L), glump(L, B), s16(B, 0, W), X is (320 - W) // 2, draw_patch(X, Y, L).
patch_height(Name, H) :- get_num_for_name(Name, L), glump(L, B), s16(B, 2, H).
patch_width(Name, W) :- get_num_for_name(Name, L), glump(L, B), s16(B, 0, W).

draw_finished(Map) :-
    (   gv(gamemode, commercial), Map =:= 33 -> centered('WIF', 2)
    ;   gv(gamemode, commercial), Map > 33 -> fatal('WI: bad map')
    ;   M0 is Map - 1, wi_map_name(M0, N), centered(N, 2), patch_height(N, H), Y is 2 + 5 * H // 4, centered('WIF', Y) ).

draw_entering(Next) :-
    (   gv(gamemode, commercial), Next =:= 30 -> true
    ;   centered('WIENTER', 2), wi_map_name(Next, N), patch_height(N, H), Y is 2 + 5 * H // 4, centered(N, Y) ).

wi_num(X, Y, V, Digits) :-
    patch_width('WINUM0', W),
    (   V =:= 1994 -> true
    ;   V < 0 -> V1 is -V, wi_digits(V1, Digits, X, Y, W, LX), ( check_num_for_name('WIMINUS', ML) -> MX is LX - 8, draw_patch(MX, Y, ML) ; true )
    ;   wi_digits(V, Digits, X, Y, W, _) ).
wi_digits(V, D, X, Y, W, LX) :-
    (   D < 0 -> ( V =:= 0 -> N = 1 ; number_codes(V, Cs), length(Cs, N) ) ; N = D ),
    wi_dl(N, V, X, Y, W, LX).
wi_dl(0, _, X, _, _, X) :- !.
wi_dl(N, V, X, Y, W, LX) :- D is V mod 10, X1 is X - W, atom_concat('WINUM', D, Nm), draw_patch_name(X1, Y, Nm), V1 is V // 10, N1 is N - 1, wi_dl(N1, V1, X1, Y, W, LX).

wi_percent(X, Y, P) :- ( P < 0 -> true ; draw_patch_name(X, Y, 'WIPCNT'), wi_num(X, Y, P, -1) ).

wi_time(X, Y, T) :-
    (   T < 0 -> true
    ;   T =< 3599
    ->  patch_width('WICOLON', CW),
        S is T mod 60, wi_num(X, Y, S, 2), patch_width('WINUM0', W), X1 is X - 2 * W - CW, draw_patch_name(X1, Y, 'WICOLON'),
        M is T // 60, ( M > 0 -> wi_num(X1, Y, M, 2) ; true )
    ;   patch_width('WISUCKS', SW), X1 is X - SW, draw_patch_name(X1, Y, 'WISUCKS') ).

draw_sp_stats :-
    nb_getval(sp_vals, v(K, I, S, T, P)), patch_height('WINUM0', NH), H is 3 * NH // 2,
    draw_patch_name(50, 50, 'WIOSTK'), wi_percent(270, 50, K),
    Y2 is 50 + H, draw_patch_name(50, Y2, 'WIOSTI'), wi_percent(270, Y2, I),
    Y3 is 50 + 2 * H, draw_patch_name(50, Y3, 'WISCRT2'), wi_percent(270, Y3, S),
    draw_patch_name(16, 168, 'WITIME'), wi_time(144, 168, T),
    nb_getval(wbs, wb(Ep, _, _, _, _, _, _, _, _, _)),
    ( ( gv(gamemode, commercial) ; Ep < 4 ) -> draw_patch_name(176, 168, 'WIPAR'), wi_time(304, 168, P) ; true ).

draw_coop_stats(CP) :-
    patch_width('STFST01', FW), nb_getval(dofrags, DF),
    ( DF == true -> L is 32 + FW // 2 ; L is 32 + FW // 2 + 32 ),
    ( check_num_for_name('WIOBJ', _) -> IN = 'WIOBJ' ; IN = 'WIOSTI' ),
    forall(member(N-O, ['WIOSTK'-64, IN-128, 'WIOSTS'-192]), ( patch_width(N, W), X is L + O - W, draw_patch_name(X, 50, N) )),
    ( DF == true -> patch_width('WIFRGS', FrW), FX is L + 256 - FrW, draw_patch_name(FX, 50, 'WIFRGS') ; true ),
    patch_height('WIOSTK', KH), Y0 is 50 + KH, patch_width('WIPCNT', PW),
    nb_getval(coop_vals, VT), functor(VT, _, N),
    forall(between(1, N, K),
           ( arg(K, VT, I-v(A, B, C, D)), Y is Y0 + (K - 1) * 33,
             atom_concat('STPB', I, PB), patch_width(PB, PBW), PX is L - PBW, draw_patch_name(PX, Y, PB),
             ( I =:= CP -> draw_patch_name(PX, Y, 'STFST01') ; true ),
             Y10 is Y + 10, X1 is L + 64 - PW, X2 is L + 128 - PW, X3 is L + 192 - PW,
             wi_percent(X1, Y10, A), wi_percent(X2, Y10, B), wi_percent(X3, Y10, C),
             ( DF == true -> X4 is L + 256, wi_num(X4, Y10, D, -1) ; true ) )).

draw_dm_stats(CP) :-
    patch_width('WIMSTT', MW), MX is 269 - MW // 2, draw_patch_name(MX, 45, 'WIMSTT'),
    draw_patch_name(10, 100, 'WIKILRS'), draw_patch_name(5, 50, 'WIVCTMS'),
    nb_getval(wbs, wb(_, _, _, _, _, _, _, _, _, Pls)), patch_width('WINUM0', NW),
    forall(member(pl(I, 1, _, _, _, _, _), Pls),
           ( Col is 82 + 40 * I, Row is 68 + 33 * I, atom_concat('STPB', I, PB), patch_width(PB, PBW),
             X1 is Col - PBW // 2, X2 is 42 - PBW // 2, draw_patch_name(X1, 35, PB), draw_patch_name(X2, Row, PB),
             ( I =:= CP -> draw_patch_name(X1, 35, 'STFDEAD0'), draw_patch_name(X2, Row, 'STFST01') ; true ) )),
    nb_getval(dm_vals, VT),
    forall(member(pl(I, 1, _, _, _, _, _), Pls),
           ( Row is 68 + 33 * I + 10,
             forall(( arg(_, VT, I-J-V) ), ( Col is 82 + 40 * J + NW, wi_num(Col, Row, V, 2) )),
             nb_getval(dm_totals, Ts), memberchk(I-S, Ts),
             SX is 269 + NW, wi_num(SX, Row, S, 2) )).

draw_wi_anims(Ep) :-
    nb_getval(wi_anims, AT),
    (   AT == none -> true
    ;   wi_anim_defs(Ep, Defs), E1 is Ep - 1,
        forall(( nth1(K, Defs, a(N, _, _, X-Y)), arg(K, AT, s(Pic, _)), Pic >= 0 ),
               ( ( Ep =:= 2, N =:= 8 -> AN = 4 ; AN = N ),
                 format(atom(Nm), "WIA~w~|~`0t~d~2+~|~`0t~d~2+", [E1, AN, Pic]), draw_patch_name(X, Y, Nm) )) ).

wi_spots(1, [185-164, 148-143, 69-122, 209-102, 116-89, 166-55, 71-56, 135-29, 71-24]).
wi_spots(2, [254-25, 97-50, 188-64, 128-78, 214-92, 133-130, 208-136, 148-140, 235-158]).
wi_spots(3, [156-168, 48-154, 174-95, 265-75, 130-48, 279-23, 198-48, 140-25, 281-136]).

draw_wi_map(Ep, Map, Next) :-
    (   \+ gv(gamemode, commercial), Ep >= 1, Ep =< 3
    ->  wi_spots(Ep, Spots), nb_getval(wbs, wb(_, _, _, DS, _, _, _, _, _, _)),
        ( Map =:= 9 -> Last is Next - 1 ; Last is Map - 1 ),
        forall(( between(0, Last, I), nth0(I, Spots, X-Y) ), splat(X, Y)),
        ( DS =\= 0 -> nth0(8, Spots, SX-SY), splat(SX, SY) ; true ),
        (   nb_getval(wi_pointer, true)
        ->  nth0(Next, Spots, PX-PY),
            ( fits('WIURH0', PX, PY) -> draw_patch_name(PX, PY, 'WIURH0') ; fits('WIURH1', PX, PY) -> draw_patch_name(PX, PY, 'WIURH1') ; true )
        ;   true )
    ;   true ).
splat(X, Y) :- ( fits('WISPLAT', X, Y) -> draw_patch_name(X, Y, 'WISPLAT') ; true ).
fits(Name, X, Y) :-
    get_num_for_name(Name, L), glump(L, B), patch_info(B, W, H, LO, TO),
    L0 is X - LO, T0 is Y - TO, L0 >= 0, T0 >= 0, L0 + W < 320, T0 + H < 200.

% ---------------------------------------------------------------- finale (10 §6)

start_finale :-
    sv(gameaction, none), sv(gamestate, finale), sv(viewactive, false), sv(automapactive, false),
    gv(gamemap, M), gv(gameepisode, E),
    (   gv(gamemode, commercial)
    ->  change_music(read_m, true),
        ( M =:= 6 -> K = 'finale MAP06', F = 'SLIME16'-'BGFLAT06' ; M =:= 11 -> K = 'finale MAP11', F = 'RROCK14'-'BGFLAT11'
        ; M =:= 20 -> K = 'finale MAP20', F = 'RROCK07'-'BGFLAT20' ; M =:= 30 -> K = 'finale MAP30', F = 'RROCK17'-'BGFLAT30'
        ; M =:= 15 -> K = 'finale MAP15', F = 'RROCK13'-'BGFLAT15' ; M =:= 31 -> K = 'finale MAP31', F = 'RROCK19'-'BGFLAT31'
        ; K = 'finale MAP06', F = 'SLIME16'-'BGFLAT06' )
    ;   change_music(victor, true),
        ( E =:= 1 -> K = 'finale E1', F = 'FLOOR4_8'-'BGFLATE1' ; E =:= 2 -> K = 'finale E2', F = 'SFLR6_1'-'BGFLATE2'
        ; E =:= 3 -> K = 'finale E3', F = 'MFLR8_4'-'BGFLATE3' ; E =:= 4 -> K = 'finale E4', F = 'MFLR8_3'-'BGFLATE4' ; K = 'finale E1', F = 'FLOOR4_8'-'BGFLATE1' ) ),
    txt(K, Text), nb_setval(f_text, Text), bgflat(F, F1), nb_setval(f_flat, F1),
    nb_setval(f_stage, 0), nb_setval(f_count, 0), nb_setval(f_cast, false).

bgflat(F0-M, F1) :- ( bgflat_override(M, F2) -> F1 = F2 ; F1 = F0 ).

f_ticker :-
    (   gv(gamemode, commercial), nb_getval(f_count, C), C > 50,
        between(0, 3, I), player(I, P), get(P, p_buttons, B), B =\= 0
    ->  ( gv(gamemap, 30) -> start_cast ; sv(gameaction, worlddone) )
    ;   true ),
    nb_getval(f_count, C0), C1 is C0 + 1, nb_setval(f_count, C1),
    ( nb_getval(f_cast, true) -> cast_ticker ; true ),
    (   \+ gv(gamemode, commercial), nb_getval(f_stage, 0),
        nb_getval(f_text, T), atom_length(T, Len), C1 > Len * 3 + 250
    ->  nb_setval(f_count, 0), nb_setval(f_stage, 1), sv(wipe, true),
        ( gv(gameepisode, 3) -> change_music(bunny, false) ; true )
    ;   true ).

f_drawer :-
    (   nb_getval(f_cast, true) -> cast_drawer
    ;   nb_getval(f_stage, 0) -> f_text_drawer
    ;   gv(gameepisode, E),
        (   E =:= 1 -> ( gv(gameversion, ultimate) -> draw_patch_name(0, 0, 'CREDIT') ; draw_patch_name(0, 0, 'HELP2') )
        ;   E =:= 2 -> draw_patch_name(0, 0, 'VICTORY2')
        ;   E =:= 3 -> bunny_scroll
        ;   E =:= 4 -> draw_patch_name(0, 0, 'ENDPIC')
        ;   true ) ).

f_text_drawer :-
    nb_getval(f_flat, F), fill_flat(F, 0, 0, 319, 199),
    nb_getval(f_text, T), nb_getval(f_count, C), N is max(0, (C - 10) // 3),
    atom_codes(T, Cs), ftd(Cs, N, 10, 10).
ftd([], _, _, _) :- !.
ftd(_, 0, _, _) :- !.
ftd([C0|Cs], N, X, Y) :-
    N1 is N - 1,
    (   C0 =:= 10 -> Y1 is Y + 11, ftd(Cs, N1, 10, Y1)
    ;   upcase_code(C0, C),
        (   C >= 33, C =< 95
        ->  font_lump(C, L), glump(L, B), s16(B, 0, W),
            ( X + W > 320 -> true ; draw_patch(X, Y, L), X1 is X + W, ftd(Cs, N1, X1, Y) )
        ;   X1 is X + 4, ftd(Cs, N1, X1, Y) ) ).

bunny_scroll :-
    nb_getval(f_count, C), S0 is 320 - (C - 230) // 2, Scrolled is max(0, min(320, S0)),
    get_num_for_name('PFUB2', L2), get_num_for_name('PFUB1', L1), glump(L2, B2), glump(L1, B1), nb_getval(screen, S),
    forall(between(0, 319, X),
           ( SX is X + Scrolled, ( SX < 320 -> B = B2, PX = SX ; B = B1, PX is SX - 320 ),
             O is 8 + PX * 4, s32(B, O, CO), raw_posts(B, CO, X, S) )),
    (   C >= 1130
    ->  (   C < 1180 -> draw_patch_name(108, 68, 'END0'), nb_setval(f_laststage, 0)
        ;   St is min(6, (C - 1180) // 5),
            ( ( nb_current(f_laststage, LS) -> true ; LS = 0 ), St > LS -> wi_sound(pistol), nb_setval(f_laststage, St) ; true ),
            atom_concat('END', St, EN), draw_patch_name(108, 68, EN) )
    ;   true ).
raw_posts(B, Off, X, S) :-
    I is Off + 1, arg(I, B, Top),
    (   Top =:= 255 -> true
    ;   I2 is Off + 2, arg(I2, B, Len), Len1 is Len - 1,
        forall(between(0, Len1, K), ( Y is Top + K, Y < 200, SI is Off + 4 + K, arg(SI, B, Col), D is Y * 320 + X + 1, nb_setarg(D, S, Col) ; true )),
        Off1 is Off + Len + 4, raw_posts(B, Off1, X, S) ).

% the cast (10 §6.3)
cast_list([2-'cast zombieman', 3-'cast shotgun guy', 11-'cast chaingunner', 12-'cast imp', 13-'cast demon',
           19-'cast lost soul', 15-'cast cacodemon', 18-'cast hell knight', 16-'cast baron',
           21-'cast arachnotron', 23-'cast pain elemental', 6-'cast revenant', 9-'cast mancubus',
           4-'cast arch-vile', 20-'cast spider mastermind', 22-'cast cyberdemon', 1-'cast player']).

start_cast :-
    sv(wipe, true), nb_setval(f_cast, true), nb_setval(cast_num, 0),
    cast_type(0, T), minfo(T, seestate, S), cast_state(S),
    nb_setval(cast_death, false), nb_setval(cast_frames, 0), nb_setval(cast_onmelee, 0), nb_setval(cast_attacking, false),
    change_music(evil, true).

cast_type(N, T) :- cast_list(L), nth0(N, L, T1-_), T is T1 - 1.
cast_state(S) :- nb_setval(cast_state, S), stinfo(S, tics, T), nb_setval(cast_tics, T).

cast_ticker :-
    nb_getval(cast_tics, T0), T1 is T0 - 1, nb_setval(cast_tics, T1),
    (   T1 > 0 -> true
    ;   nb_getval(cast_state, S), stinfo(S, tics, ST), stinfo(S, next, NS),
        nb_getval(cast_num, CN), cast_type(CN, Ty),
        (   ( ST =:= -1 ; NS =:= 0 )
        ->  CN1 is (CN + 1) mod 17, nb_setval(cast_num, CN1), nb_setval(cast_death, false),
            cast_type(CN1, Ty1), minfo(Ty1, seesound, SS), ( SS =\= 0 -> start_sound_mo(0, SS) ; true ),
            minfo(Ty1, seestate, See), nb_setval(cast_state, See), nb_setval(cast_frames, 0)
        ;   S =:= 154 -> cast_stop_attack(Ty), Skip = true
        ;   nb_setval(cast_state, NS), nb_getval(cast_frames, F0), F1 is F0 + 1, nb_setval(cast_frames, F1),
            ( cast_sound(NS, Snd) -> sfx_id(Snd, SN), start_sound_mo(0, SN) ; true ) ),
        (   var(Skip)
        ->  nb_getval(cast_num, CN2), cast_type(CN2, Ty2),
            (   nb_getval(cast_frames, 12)
            ->  nb_setval(cast_attacking, true), nb_getval(cast_onmelee, OM),
                ( OM =:= 1 -> minfo(Ty2, meleestate, A1), minfo(Ty2, missilestate, A2) ; minfo(Ty2, missilestate, A1), minfo(Ty2, meleestate, A2) ),
                OM1 is OM xor 1, nb_setval(cast_onmelee, OM1),
                ( A1 =:= 0 -> ( OM1 =:= 1 -> true ; true ), nb_setval(cast_state, A2) ; nb_setval(cast_state, A1) )
            ;   true ),
            (   nb_getval(cast_attacking, true)
            ->  nb_getval(cast_state, CS), minfo(Ty2, seestate, See2),
                ( ( nb_getval(cast_frames, 24) ; CS =:= See2 ) -> cast_stop_attack(Ty2) ; true )
            ;   true )
        ;   true ),
        nb_getval(cast_state, CS2), stinfo(CS2, tics, NT), ( NT =:= -1 -> nb_setval(cast_tics, 15) ; nb_setval(cast_tics, NT) ) ).

cast_stop_attack(Ty) :- nb_setval(cast_attacking, false), nb_setval(cast_frames, 0), minfo(Ty, seestate, S), nb_setval(cast_state, S).

cast_sound(154, dshtgn). cast_sound(185, pistol). cast_sound(218, shotgn). cast_sound(256, vilatk).
cast_sound(336, skeswg). cast_sound(338, skepch). cast_sound(340, skeatk).
cast_sound(377, firsht). cast_sound(380, firsht). cast_sound(383, firsht).
cast_sound(417, shotgn). cast_sound(418, shotgn). cast_sound(419, shotgn).
cast_sound(454, claw). cast_sound(486, sgtatk). cast_sound(505, firsht). cast_sound(538, firsht). cast_sound(567, firsht).
cast_sound(590, sklatk). cast_sound(616, shotgn). cast_sound(617, shotgn). cast_sound(648, plasma).
cast_sound(685, rlaunc). cast_sound(687, rlaunc). cast_sound(689, rlaunc). cast_sound(710, sklatk).

% a key during the cast
cast_key :-
    (   nb_getval(cast_death, true) -> true
    ;   nb_setval(cast_death, true), nb_getval(cast_num, CN), cast_type(CN, Ty),
        minfo(Ty, deathstate, D), cast_state(D), nb_setval(cast_frames, 0), nb_setval(cast_attacking, false),
        minfo(Ty, deathsound, DS), ( DS =\= 0 -> start_sound_mo(0, DS) ; true ) ).

cast_drawer :-
    ( bgflat_override('BGCASTCALL', BG) -> true ; BG = 'BOSSBACK' ), draw_patch_name(0, 0, BG),
    nb_getval(cast_num, CN), cast_list(L), nth0(CN, L, _-K), txt(K, Name),
    text_width(Name, W), X is 160 - W // 2, draw_text_line(X, 180, Name),
    nb_getval(cast_state, S), stinfo(S, sprite, Spr), stinfo(S, frame, Fr), FrN is Fr /\ 0x7FFF,
    sprite_frame(Spr, FrN, f(_, Lumps, Flips)), arg(1, Lumps, Lump), arg(1, Flips, Flip),
    ( Flip =:= 1 -> draw_patch_flipped(160, 170, Lump) ; draw_patch(160, 170, Lump) ).
