% Cheats (01 §9).

% cheat_step(+Name, +Code, -Result): Result is done(Args) when it completes, else none
cheat_step(Name, Code, Result) :-
    atom_concat(cht_, Name, K),
    ( nb_current(K, St) -> true ; St = p(0, []) ),
    cheat_code(Name, Str), string_codes(Str, Cs), length(Cs, Len),
    ( memberchk(Name, [music, clev]) -> NArgs = 2 ; NArgs = 0 ),
    St = p(I, Args),
    (   I < Len
    ->  nth0(I, Cs, Want),
        (   Code =:= Want
        ->  I1 is I + 1,
            ( I1 =:= Len, NArgs =:= 0 -> nb_setval(K, p(0, [])), Result = done([]) ; nb_setval(K, p(I1, [])), Result = none )
        ;   nb_setval(K, p(0, [])), Result = none )
    ;   append(Args, [Code], Args1), length(Args1, NA),
        ( NA =:= NArgs -> nb_setval(K, p(0, [])), Result = done(Args1) ; nb_setval(K, p(I, Args1)), Result = none ) ).

cheat_responder(Key) :-
    (   gv(netgame, true) -> true
    ;   ( Key = c(C0) -> ( C0 >= 0'A, C0 =< 0'Z -> C is C0 + 32 ; C = C0 ) ; C = -1 ),
        gv(consoleplayer, CP), player(CP, P),
        (   gv(gameskill, 4) -> true
        ;   ( gv(gamemode, commercial) -> NC = noclip2 ; NC = noclip1 ),
            first_cheat([god, fa, kfa, music, NC], C, P),
            forall(member(B, [beholdv, beholds, beholdi, beholdr, beholda, beholdl]),
                   ( cheat_step(B, C, R), ( R = done(A) -> cheat_do(B, A, P) ; true ) )),
            first_cheat([behold, choppers, mypos], C, P) ),
        cheat_step(clev, C, RC), ( RC = done(AC) -> cheat_do(clev, AC, P) ; true ) ).

first_cheat([], _, _).
first_cheat([N|Ns], C, P) :-
    cheat_step(N, C, R),
    ( R = done(A) -> cheat_do(N, A, P) ; first_cheat(Ns, C, P) ).

cheat_msg(P, Key) :- txt(Key, T), set_message_text(P, T).

cheat_do(god, _, P) :-
    get(P, p_cheats, Ch0), Ch is Ch0 xor 2, set(P, p_cheats, Ch),
    (   Ch /\ 2 =\= 0
    ->  set(P, p_health, 100), ( get(P, p_mo, Id), Id =\= 0, thinker(Id, M) -> set(M, m_health, 100) ; true ),
        cheat_msg(P, 'cheat god mode on')
    ;   cheat_msg(P, 'cheat god mode off') ).
cheat_do(fa, _, P) :- cheat_arms(P), cheat_msg(P, 'cheat weapons').
cheat_do(kfa, _, P) :- cheat_arms(P), forall(between(0, 5, K), seta(P, p_cards, K, 1)), cheat_msg(P, 'cheat weapons and keys').
cheat_do(N, _, P) :-
    memberchk(N, [noclip1, noclip2]), !,
    get(P, p_cheats, Ch0), Ch is Ch0 xor 1, set(P, p_cheats, Ch),
    ( Ch /\ 1 =\= 0 -> cheat_msg(P, 'cheat no clipping on') ; cheat_msg(P, 'cheat no clipping off') ).
cheat_do(B, _, P) :-
    nth0(Pw, [beholdv, beholds, beholdi, beholdr, beholda, beholdl], B), !,
    (   geta(P, p_powers, Pw, 0) -> ignore(give_power(P, Pw))
    ;   Pw =:= 1 -> seta(P, p_powers, 1, 0)
    ;   seta(P, p_powers, Pw, 1) ),
    cheat_msg(P, 'cheat power-up toggled').
cheat_do(behold, _, P) :- cheat_msg(P, 'cheat power-up list').
cheat_do(choppers, _, P) :- seta(P, p_owned, 7, 1), seta(P, p_powers, 0, 1), cheat_msg(P, 'cheat chainsaw').
cheat_do(mypos, _, P) :-
    get(P, p_mo, Id), thinker(Id, M), get(M, m_angle, A), get(M, m_x, X), get(M, m_y, Y),
    X1 is X /\ 0xFFFFFFFF, Y1 is Y /\ 0xFFFFFFFF,
    format(atom(T), "ang=0x~16r;x,y=(0x~16r,0x~16r)", [A, X1, Y1]), set_message_text(P, T).
cheat_do(music, [A0, B0], P) :-
    A is A0 - 0'0, B is B0 - 0'0,
    (   ( gv(gamemode, commercial) ; \+ gv(gameversion, ultimate) )
    ->  N is 10 * A + B, ( N > 35 -> Bad = true ; Bad = false, musicinfo(R, runnin), I is R + N - 1 )
    ;   N is 9 * (A - 1) + (B - 1), ( N > 31 -> Bad = true ; Bad = false, musicinfo(R, e1m1), I is R + N ) ),
    (   Bad == true -> cheat_msg(P, 'cheat no such music')
    ;   cheat_msg(P, 'cheat music'),
        ( musicinfo(I, Name), I > 0 -> change_music(Name, true) ; fatal('Bad music number') ) ).
cheat_do(clev, [A0, B0], P) :-
    A is A0 - 0'0, B is B0 - 0'0,
    (   gv(gamemode, commercial)
    ->  M is 10 * A + B, ( M >= 1, M =< 40 -> E = 1, OK = true ; OK = false )
    ;   E = A, M = B, ( gv(gameversion, ultimate) -> ME = 4 ; ME = 3 ),
        ( E >= 1, E =< ME, M >= 1, M =< 9 -> OK = true ; OK = false ) ),
    (   OK == true
    ->  cheat_msg(P, 'cheat changing level'), gv(gameskill, Sk),
        nb_setval(newgame_args, g(Sk, E, M)), sv(gameaction, newgame)
    ;   true ).

cheat_arms(P) :-
    set(P, p_armorpoints, 200), set(P, p_armortype, 2),
    forall(between(0, 8, W), seta(P, p_owned, W, 1)),
    forall(between(0, 3, K), ( geta(P, p_maxammo, K, Mx), seta(P, p_ammo, K, Mx) )).
