% Automap (10 §3).

am_init_globals :-
    maplist([K-V]>>nb_setval(K, V), [am_follow-true, am_grid-false, am_cheat-0, am_overview-false, am_lastlevel-none,
                                      am_marks-[], am_markidx-0, am_pan-p(0, 0), am_zoom-0, am_feedcheat-false,
                                      am_lastpos-none, am_scale-0, am_iscale-0, am_win-w(0, 0, 0, 0), am_saved-w(0, 0, 0, 0)]).

am_ftom(F, M) :- nb_getval(am_iscale, I), fixmul(F << 16, I, M).
am_mtof(M, F) :- nb_getval(am_scale, S), fixmul(M, S, R), F is R >> 16.

am_set_scale(S) :-
    nb_setval(am_scale, S), fixdiv(65536, S, I), nb_setval(am_iscale, I).

am_size :- nb_getval(am_win, w(X, Y, _, _)), am_ftom(320, W), am_ftom(168, H), nb_setval(am_win, w(X, Y, W, H)).

am_rescale(S) :-
    nb_getval(am_win, w(X, Y, W, H)), CX is X + W // 2, CY is Y + H // 2,
    am_set_scale(S), am_ftom(320, W1), am_ftom(168, H1), X1 is CX - W1 // 2, Y1 is CY - H1 // 2,
    nb_setval(am_win, w(X1, Y1, W1, H1)).

am_level_limits :-
    nb_getval(vertexes, V), functor(V, _, N),
    Big = 0x7FFFFFFF, Neg is -Big,
    am_lim(1, N, V, Big, Neg, Big, Neg, MinX, MaxX, MinY, MaxY),
    nb_setval(am_limits, l(MinX, MaxX, MinY, MaxY)),
    W is MaxX - MinX, H is MaxY - MinY,
    fixdiv(320 << 16, W, A), fixdiv(168 << 16, H, B), Min is min(A, B), nb_setval(am_minscale, Min).
am_lim(I, N, _, X0, X1, Y0, Y1, X0, X1, Y0, Y1) :- I > N, !.
am_lim(I, N, V, X0, X1, Y0, Y1, A, B, C, D) :-
    arg(I, V, v(X, Y)),
    ( X < X0 -> X0n = X, X1n = X1 ; X > X1 -> X0n = X0, X1n = X ; X0n = X0, X1n = X1 ),
    ( Y < Y0 -> Y0n = Y, Y1n = Y1 ; Y > Y1 -> Y0n = Y0, Y1n = Y ; Y0n = Y0, Y1n = Y1 ),
    I1 is I + 1, am_lim(I1, N, V, X0n, X1n, Y0n, Y1n, A, B, C, D).

am_player(M) :-
    gv(consoleplayer, CP), player(CP, P),
    ( get(P, p_ingame, 1) -> true ; between(0, 3, I), player(I, P), get(P, p_ingame, 1) ),
    get(P, p_mo, Id), Id =\= 0, thinker(Id, M), !.

am_start :-
    sv(automapactive, true),
    ( nb_getval(am_feedcheat, true) -> nb_setval(am_feedcheat, false), cheat_responder(c(0)) ; true ),
    gv(gamemap, Map), gv(gameepisode, Ep),
    (   nb_getval(am_lastlevel, Ep-Map) -> true
    ;   nb_setval(am_lastlevel, Ep-Map), nb_setval(am_marks, []), nb_setval(am_markidx, 0),
        am_level_limits, nb_getval(am_minscale, Min), fixdiv(Min, 45875, S0),
        ( S0 > 344064 -> S = Min ; S = S0 ), am_set_scale(S) ),
    nb_setval(am_pan, p(0, 0)), nb_setval(am_zoom, 0),
    am_size, ( am_player(M) -> get(M, m_x, PX), get(M, m_y, PY) ; PX = 0, PY = 0 ),
    nb_getval(am_win, w(_, _, W, H)), X is PX - W // 2, Y is PY - H // 2,
    nb_setval(am_win, w(X, Y, W, H)), am_clamp_center, nb_getval(am_win, Win), nb_setval(am_saved, Win),
    nb_setval(am_lastpos, none),
    nb_setval(st_refresh, true).

am_stop :- am_stop(normal).
am_stop(How) :-
    (   gv(automapactive, true)
    ->  sv(automapactive, false),
        ( How == newgame -> nb_setval(am_feedcheat, true) ; cheat_responder(c(0)) )
    ;   true ).

am_clamp_center :-
    nb_getval(am_win, w(X, Y, W, H)), nb_getval(am_limits, l(MinX, MaxX, MinY, MaxY)),
    HW is W // 2, HH is H // 2, CX is X + HW, CY is Y + HH,
    CX1 is max(MinX, min(MaxX, CX)), CY1 is max(MinY, min(MaxY, CY)),
    X1 is CX1 - HW, Y1 is CY1 - HH, nb_setval(am_win, w(X1, Y1, W, H)).

% keys (§3.3); succeeds if used up
am_responder(K) :-
    gv(automapactive, false), !,
    K == tab, gv(gamestate, level), am_start, sv(viewactive, false).
am_responder(K) :-
    am_cheat_key(K, Done),
    (   K == tab -> nb_setval(am_overview, false), sv(viewactive, true), am_stop
    ;   memberchk(K, [left, right, up, down]), nb_getval(am_follow, false) -> true
    ;   K == c(0'0)
    ->  (   nb_getval(am_overview, false)
        ->  nb_setval(am_overview, true), nb_getval(am_win, Win), nb_setval(am_saved, Win), nb_getval(am_minscale, Min), am_rescale(Min)
        ;   nb_setval(am_overview, false), nb_getval(am_saved, w(SX, SY, SW, SH)),
            (   nb_getval(am_follow, true), am_player(M)
            ->  get(M, m_x, PX), get(M, m_y, PY), X is PX - SW // 2, Y is PY - SH // 2
            ;   X = SX, Y = SY ),
            nb_setval(am_win, w(X, Y, SW, SH)), fixdiv(320 << 16, SW, S), am_set_scale(S) )
    ;   K == c(0'f)
    ->  nb_getval(am_follow, F), ( F == true -> F1 = false, T = 'follow mode off' ; F1 = true, T = 'follow mode on' ),
        nb_setval(am_follow, F1), nb_setval(am_lastpos, none), am_msg(T)
    ;   K == c(0'g)
    ->  nb_getval(am_grid, G), ( G == true -> G1 = false, T = 'grid off' ; G1 = true, T = 'grid on' ), nb_setval(am_grid, G1), am_msg(T)
    ;   K == c(0'm)
    ->  nb_getval(am_markidx, N), nb_getval(am_win, w(X, Y, W, H)), CX is X + W // 2, CY is Y + H // 2,
        txt('marked spot', T0), format(atom(T), "~w ~w", [T0, N]), am_msg_raw(T),
        nb_getval(am_marks, Ms0), ( select(N-_, Ms0, Ms1) -> true ; Ms1 = Ms0 ), nb_setval(am_marks, [N-(CX-CY)|Ms1]),
        N1 is (N + 1) mod 10, nb_setval(am_markidx, N1)
    ;   K == c(0'c) -> nb_setval(am_marks, []), nb_setval(am_markidx, 0), am_msg('marks cleared')
    ;   Done == true -> fail
    ;   fail ).

am_cheat_key(K, Done) :-
    (   gv(deathmatch, 0), K = c(C)
    ->  cheat_code(automap, Str), string_codes(Str, Cs), length(Cs, L),
        ( nb_current(am_cheatprog, I) -> true ; I = 0 ),
        (   nth0(I, Cs, C) -> I1 is I + 1,
            ( I1 =:= L -> nb_setval(am_cheatprog, 0), nb_getval(am_cheat, S0), S is (S0 + 1) mod 3, nb_setval(am_cheat, S), Done = true
            ; nb_setval(am_cheatprog, I1), Done = false )
        ;   nb_setval(am_cheatprog, 0), Done = false )
    ;   Done = false ).

am_msg(Key) :- txt(Key, T), am_msg_raw(T).
am_msg_raw(T) :- gv(consoleplayer, CP), player(CP, P), set_message_text(P, T).

% each tic (§3.4); held keys come from the front end
am_ticker :-
    (   gv(automapactive, true)
    ->  (   nb_getval(am_follow, true), am_player(M)
        ->  get(M, m_x, PX), get(M, m_y, PY),
            (   nb_getval(am_lastpos, PX-PY) -> true
            ;   nb_setval(am_lastpos, PX-PY), nb_getval(am_win, w(_, _, W, H)),
                am_mtof(PX, FX), am_ftom(FX, UX), am_mtof(PY, FY), am_ftom(FY, UY),
                X is UX - W // 2, Y is UY - H // 2, nb_setval(am_win, w(X, Y, W, H)) )
        ;   true ),
        ( nb_current(term_keys, TK) -> findall(K, member(K-_-_, TK), Held) ; Held = [] ),
        (   ( memberchk(c(0'=), Held) -> Z = 66846 ; memberchk(c(0'-), Held) -> Z = 64250 ; fail )
        ->  nb_getval(am_scale, S0), fixmul(S0, Z, S1), nb_getval(am_minscale, Mn),
            S2 is max(Mn, min(344064, S1)), am_rescale(S2)
        ;   true ),
        (   nb_getval(am_follow, false),
            am_ftom(4, Step),
            ( memberchk(right, Held) -> DX = Step ; memberchk(left, Held) -> DX is -Step ; DX = 0 ),
            ( memberchk(up, Held) -> DY = Step ; memberchk(down, Held) -> DY is -Step ; DY = 0 ),
            ( DX =\= 0 ; DY =\= 0 )
        ->  nb_getval(am_win, w(X0, Y0, W0, H0)), X1 is X0 + DX, Y1 is Y0 + DY,
            nb_setval(am_win, w(X1, Y1, W0, H0)), am_clamp_center
        ;   true )
    ;   true ).

% ---------------------------------------------------------------- drawing (§3.5)

am_drawer :-
    nb_getval(screen, S),
    forall(between(1, 53760, I), nb_setarg(I, S, 0)),
    ( nb_getval(am_grid, true) -> am_grid ; true ),
    am_lines,
    am_players,
    ( nb_getval(am_cheat, 2) -> am_things ; true ),
    am_pixel(160, 84, 96),
    nb_getval(am_marks, Ms),
    forall(( between(0, 9, N), memberchk(N-(MX-MY), Ms) ),
           ( am_col(MX, C), am_row(MY, R), ( C >= 0, C =< 315, R >= 0, R =< 162 -> atom_concat('AMMNUM', N, G), draw_patch_name(C, R, G) ; true ) )).

am_col(X, C) :- nb_getval(am_win, w(L, _, _, _)), am_mtof(X - L, C0), C = C0.
am_row(Y, R) :- nb_getval(am_win, w(_, B, _, _)), D is Y - B, am_mtof(D, R0), R is 168 - R0.

am_pixel(X, Y, C) :- nb_getval(screen, S), I is Y * 320 + X + 1, nb_setarg(I, S, C).

am_grid :-
    nb_getval(am_win, w(L, B, W, H)), nb_getval(bmaporgx, OX), nb_getval(bmaporgy, OY),
    R is L + W, T is B + H, G is 128 << 16,
    Rx is (L - OX) rem G, ( Rx =\= 0 -> X0 is L + G - Rx ; X0 = L ), am_vgrid(X0, R, G, B, T),
    Ry is (B - OY) rem G, ( Ry =\= 0 -> Y0 is B + G - Ry ; Y0 = B ), am_hgrid(Y0, T, G, L, R).
am_vgrid(X, R, G, B, T) :- ( X < R -> am_mline(X, B, X, T, 104), X1 is X + G, am_vgrid(X1, R, G, B, T) ; true ).
am_hgrid(Y, T, G, L, R) :- ( Y < T -> am_mline(L, Y, R, Y, 104), Y1 is Y + G, am_hgrid(Y1, T, G, L, R) ; true ).

am_lines :-
    nb_getval(am_cheat, Ch), nb_getval(numlines, NL), NL1 is NL - 1,
    gv(consoleplayer, CP), player(CP, P), ( geta(P, p_powers, 4, Pw), Pw =\= 0 -> AM = true ; AM = false ),
    forall(between(0, NL1, I),
           ( line(I, Ln), get(Ln, l_flags, F),
             (   am_line_color(Ch, F, Ln, AM, Col)
             ->  get(Ln, l_v1x, X1), get(Ln, l_v1y, Y1), get(Ln, l_v2x, X2), get(Ln, l_v2y, Y2), am_mline(X1, Y1, X2, Y2, Col)
             ;   true ) )).

am_line_color(Ch, F, Ln, AM, Col) :-
    (   Ch =:= 0, F /\ 128 =\= 0 -> fail
    ;   Ch =:= 0, F /\ 256 =:= 0 -> AM == true, Col = 99
    ;   get(Ln, l_back, Bk), Bk < 0 -> Col = 176
    ;   get(Ln, l_special, 39) -> Col = 184
    ;   F /\ 32 =\= 0 -> Col = 176
    ;   get(Ln, l_front, Fr), get(Ln, l_back, Bk), sector(Fr, FS), sector(Bk, BS),
        get(FS, s_floorh, FF), get(BS, s_floorh, BF), get(FS, s_ceilh, FC), get(BS, s_ceilh, BC),
        ( FF =\= BF -> Col = 64 ; FC =\= BC -> Col = 231 ; Ch >= 1 -> Col = 96 ; fail ) ).

arrow_shape([(-1048576)-0-1198372-0, 1198372-0-599186-299593, 1198372-0-599186-(-299593), (-1048576)-0-(-1348168)-299593,
             (-1048576)-0-(-1348168)-(-299593), (-748983)-0-(-1048576)-299593, (-748983)-0-(-1048576)-(-299593)]).
cheat_arrow_shape([(-1048576)-0-1198372-0, 1198372-0-599186-199728, 1198372-0-599186-(-199728), (-1048576)-0-(-1348168)-199728,
                   (-1048576)-0-(-1348168)-(-199728), (-748983)-0-(-1048576)-199728, (-748983)-0-(-1048576)-(-199728),
                   (-599186)-0-(-599186)-(-199728), (-599186)-(-199728)-(-399458)-(-199728), (-399458)-(-199728)-(-399458)-299593,
                   (-199728)-0-(-199728)-(-199728), (-199728)-(-199728)-0-(-199728), 0-(-199728)-0-299593,
                   199728-299593-199728-(-171196), 199728-(-171196)-237177-(-208645), 237177-(-208645)-319565-(-171196)]).
thing_shape([(-524288)-(-734000)-1048576-0, 1048576-0-(-524288)-734000, (-524288)-734000-(-524288)-(-734000)]).

am_shape(Shape, X, Y, A, Col) :-
    FI is A >> 19, fsin(FI, Sn), fcos(FI, Cs),
    forall(member(AX-AY-BX-BY, Shape),
           ( am_rot(AX, AY, A, Sn, Cs, X, Y, X1, Y1), am_rot(BX, BY, A, Sn, Cs, X, Y, X2, Y2), am_mline(X1, Y1, X2, Y2, Col) )).
am_rot(PX, PY, A, Sn, Cs, X, Y, RX, RY) :-
    (   A =:= 0 -> RX is PX + X, RY is PY + Y
    ;   fixmul(PX, Cs, A1), fixmul(PY, Sn, A2), fixmul(PX, Sn, B1), fixmul(PY, Cs, B2),
        RX is A1 - A2 + X, RY is B1 + B2 + Y ).

am_players :-
    (   gv(netgame, false)
    ->  ( am_player(M) -> get(M, m_x, X), get(M, m_y, Y), get(M, m_angle, A),
          ( nb_getval(am_cheat, 0) -> arrow_shape(Sh) ; cheat_arrow_shape(Sh) ), am_shape(Sh, X, Y, A, 209) ; true )
    ;   gv(deathmatch, DM), DM =\= 0, \+ gv(singledemo, true)
    ->  ( am_player(M) -> get(M, m_x, X), get(M, m_y, Y), get(M, m_angle, A), arrow_shape(Sh), am_shape(Sh, X, Y, A, 209) ; true )
    ;   arrow_shape(Sh),
        forall(( between(0, 3, I), player(I, P), get(P, p_ingame, 1), get(P, p_mo, Id), Id =\= 0, thinker(Id, M) ),
               ( ( geta(P, p_powers, 2, Iv), Iv =\= 0 -> Col = 246 ; nth0(I, [112, 96, 64, 176], Col) ),
                 get(M, m_x, X), get(M, m_y, Y), get(M, m_angle, A), am_shape(Sh, X, Y, A, Col) )) ).

am_things :-
    thing_shape(Sh), nb_getval(numsectors, NS), NS1 is NS - 1,
    forall(between(0, NS1, I), ( sector(I, S), get(S, s_thinglist, T), am_thing_list(T, Sh) )).
am_thing_list(0, _) :- !.
am_thing_list(Id, Sh) :-
    thinker(Id, M), get(M, m_x, X), get(M, m_y, Y), get(M, m_angle, A), am_shape(Sh, X, Y, A, 112),
    get(M, m_snext, N), am_thing_list(N, Sh).

% line in map units (§3.7)
am_mline(X1, Y1, X2, Y2, Col) :-
    nb_getval(am_win, w(L, B, W, H)), R is L + W, T is B + H,
    (   ( Y1 > T, Y2 > T ; Y1 < B, Y2 < B ; X1 < L, X2 < L ; X1 > R, X2 > R ) -> true
    ;   am_col(X1, C1), am_row(Y1, R1), am_col(X2, C2), am_row(Y2, R2),
        am_clip(C1, R1, C2, R2, Col) ).

am_out(C, R, O) :-
    O0 = 0, ( R < 0 -> O1 is O0 \/ 1 ; R >= 168 -> O1 is O0 \/ 2 ; O1 = O0 ),
    ( C >= 320 -> O2 is O1 \/ 4 ; C < 0 -> O2 is O1 \/ 8 ; O2 = O1 ), O = O2.

am_clip(C1, R1, C2, R2, Col) :-
    am_out(C1, R1, O1), am_out(C2, R2, O2),
    (   O1 /\ O2 =\= 0 -> true
    ;   O1 =:= 0, O2 =:= 0 -> am_draw(C1, R1, C2, R2, Col)
    ;   ( O1 =\= 0 -> O = O1 ; O = O2 ),
        (   O /\ 1 =\= 0 -> NC is C1 + (C2 - C1) * R1 // (R1 - R2) , NR = 0
        ;   O /\ 2 =\= 0 -> NC is C1 + (C2 - C1) * (R1 - 168) // (R1 - R2), NR = 167
        ;   O /\ 4 =\= 0 -> NR is R1 + (R2 - R1) * (319 - C1) // (C2 - C1), NC = 319
        ;   NR is R1 + (R2 - R1) * (0 - C1) // (C2 - C1), NC = 0 ),
        ( O1 =\= 0 -> am_clip(NC, NR, C2, R2, Col) ; am_clip(C1, R1, NC, NR, Col) ) ).

am_draw(X1, Y1, X2, Y2, Col) :-
    DX is X2 - X1, DY is Y2 - Y1, A is 2 * abs(DX), B is 2 * abs(DY),
    SX is sign(DX), SY is sign(DY), nb_getval(screen, S),
    (   A > B -> D is B - A // 2, am_xmaj(X1, Y1, X2, D, A, B, SX, SY, Col, S)
    ;   D is A - B // 2, am_ymaj(X1, Y1, Y2, D, A, B, SX, SY, Col, S) ).
am_xmaj(X, Y, X2, D, A, B, SX, SY, Col, S) :-
    I is Y * 320 + X + 1, nb_setarg(I, S, Col),
    (   X =:= X2 -> true
    ;   ( D >= 0 -> Y1 is Y + SY, D1 is D - A ; Y1 = Y, D1 = D ),
        X1 is X + SX, D2 is D1 + B, am_xmaj(X1, Y1, X2, D2, A, B, SX, SY, Col, S) ).
am_ymaj(X, Y, Y2, D, A, B, SX, SY, Col, S) :-
    I is Y * 320 + X + 1, nb_setarg(I, S, Col),
    (   Y =:= Y2 -> true
    ;   ( D >= 0 -> X1 is X + SX, D1 is D - B ; X1 = X, D1 = D ),
        Y1 is Y + SY, D2 is D1 + A, am_ymaj(X1, Y1, Y2, D2, A, B, SX, SY, Col, S) ).
