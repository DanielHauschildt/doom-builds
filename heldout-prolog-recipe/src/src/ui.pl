% Status bar, messages, view border, display order, melt (chapter 10 §0-§2, §7; 09 §13-§14).

init_ui :-
    init_screen, init_sprites, nb_setval(rframe, 0), init_render,
    forall(member(K-V, [st_facetime-0, st_rank-0, st_firecount-none, st_face-0, st_oldhealth-(-1),
                        st_oldweapons-[], st_refresh-true, st_drawn-[], st_lastface-none,
                        st_lastkeys-[-1,-1,-1], st_palette-(-1), hu_msgon-false, hu_counter-0, hu_noclobber-false,
                        hu_dontclobber-false, hu_text-'', hu_title-'', showmessages-1, oldgamestate-demoscreen,
                        wipegamestate-demoscreen, menuactivestate-false, viewactivestate-false, fullscreen-false,
                        automaphidesview-false, inhelpscreens-false, inhelpscreensstate-false, menuactive-false, startplayer-0, framecount-0]),
           nb_setval(K, V)),
    gv(consoleplayer, CP), nb_setval(startplayer, CP),
    init_stbar_bg, init_menu, am_init_globals.

menu_active :- nb_getval(menuactive, true).

% ---------------------------------------------------------------- empty bar buffer

init_stbar_bg :-
    nb_getval(screen, S), duplicate_term(S, Saved),
    ( check_num_for_name('STBAR', _) -> draw_patch_name(0, 168, 'STBAR')
    ; draw_patch_name(0, 168, 'STMBARL'), draw_patch_name(104, 168, 'STMBARR') ),
    functor(BG, stbg, 10240),
    forall(between(1, 10240, I), ( J is 168 * 320 + I, arg(J, S, V), nb_setarg(I, BG, V) )),
    nb_setval(stbg_plain, BG),
    forall(between(1, 64000, I), ( arg(I, Saved, V), nb_setarg(I, S, V) )).

% background with the face background for network games
stbar_bg(BG) :-
    (   gv(netgame, true)
    ->  ( nb_current(stbg_net, BG0) -> BG = BG0
        ; nb_getval(stbg_plain, P), duplicate_term(P, BGn),
          nb_getval(startplayer, SP), atom_concat('STFB', SP, FBN), get_num_for_name(FBN, FBL),
          patch_into(BGn, 143, 0, FBL), nb_setval(stbg_net, BGn), nb_getval(stbg_net, BG) )
    ;   nb_getval(stbg_plain, BG) ).

% draw a patch into a 320x32 buffer
patch_into(Buf, X0, Y0, Lump) :-
    glump(Lump, B), patch_info(B, W, _, LO, TO), X is X0 - LO, Y is Y0 - TO, W1 is W - 1,
    forall(between(0, W1, C), ( O is 8 + C * 4, s32(B, O, CO), SX is X + C, buf_posts(B, CO, SX, Y, Buf) )).
buf_posts(B, Off, X, Y, Buf) :-
    I is Off + 1, arg(I, B, Top),
    (   Top =:= 255 -> true
    ;   I2 is Off + 2, arg(I2, B, Len), Len1 is Len - 1,
        forall(between(0, Len1, K), ( SI is Off + 4 + K, arg(SI, B, C), D is (Y + Top + K) * 320 + X + 1, ( D >= 1, D =< 10240 -> nb_setarg(D, Buf, C) ; true ) )),
        Off1 is Off + Len + 4, buf_posts(B, Off1, X, Y, Buf) ).

% restore a rectangle of the bar from the empty bar
st_restore(X, Y, W, H) :-
    stbar_bg(BG), nb_getval(screen, S), X2 is X + W - 1, Y2 is Y + H - 1,
    forall(between(Y, Y2, YY), forall(between(X, X2, XX),
        ( I is (YY - 168) * 320 + XX + 1, ( I >= 1, I =< 10240 -> arg(I, BG, V), D is YY * 320 + XX + 1, nb_setarg(D, S, V) ; true ) ))).

patch_field(Name, X, Y, FX, FY, W, H) :-
    get_num_for_name(Name, L), glump(L, B), patch_info(B, W, H, LO, TO), FX is X - LO, FY is Y - TO.

% ---------------------------------------------------------------- the face (10 §1.4)

st_start :-
    gv(consoleplayer, CP), player(CP, P),
    nb_setval(st_face, f(st, 0, 0)), nb_setval(st_oldhealth, -1),
    owned_list(P, OW), nb_setval(st_oldweapons, OW),
    nb_setval(st_refresh, true), nb_setval(st_drawn, []), nb_setval(st_lastface, none),
    nb_setval(st_palette, -1), nb_setval(palette, 0).

owned_list(P, L) :- findall(V, ( between(0, 8, K), geta(P, p_owned, K, V) ), L).

st_ticker :-
    m_random(R),
    gv(consoleplayer, CP), player(CP, P), get(P, p_health, H),
    ( H > 100 -> HC = 100 ; HC = H ), Pain is (100 - HC) * 5 // 101,
    nb_getval(st_rank, Rk0),
    (   Rk0 < 10, H =:= 0 -> set_face(dead, 9, 1) ; true ),
    nb_getval(st_rank, Rk1),
    (   Rk1 < 9, get(P, p_bonuscount, BC), BC =\= 0
    ->  owned_list(P, OW), nb_getval(st_oldweapons, Old), nb_setval(st_oldweapons, OW),
        ( OW \== Old -> set_face(f(evl, Pain, 0), 8, 70) ; true )
    ;   true ),
    nb_getval(st_rank, Rk2), nb_getval(st_oldhealth, OH),
    (   Rk2 < 8, get(P, p_damagecount, DC), DC =\= 0, get(P, p_attacker, AId), AId =\= 0, get(P, p_mo, MId), AId =\= MId,
        thinker(AId, A)
    ->  (   H - OH > 20 -> set_face(f(ouch, Pain, 0), 7, 35)
        ;   thinker(MId, M), get(M, m_x, MX), get(M, m_y, MY), get(A, m_x, AX), get(A, m_y, AY),
            point_to_angle2(MX, MY, AX, AY, BA), get(M, m_angle, MA),
            ( BA > MA -> Diff is BA - MA, Right = true ; Diff is MA - BA, Right = false ),
            (   Diff < 0x20000000 -> F = f(kill, Pain, 0)
            ;   Right == true -> ( Diff > 0x80000000 -> F = f(tr, Pain, 0) ; F = f(tl, Pain, 0) )
            ;   ( Diff =< 0x80000000 -> F = f(tr, Pain, 0) ; F = f(tl, Pain, 0) ) ),
            set_face(F, 7, 35) )
    ;   true ),
    nb_getval(st_rank, Rk3),
    (   Rk3 < 7, get(P, p_damagecount, DC2), DC2 =\= 0
    ->  ( H - OH > 20 -> set_face(f(ouch, Pain, 0), 7, 35) ; set_face(f(kill, Pain, 0), 6, 35) )
    ;   true ),
    nb_getval(st_rank, Rk4),
    (   Rk4 < 6
    ->  (   get(P, p_attackdown, AD), AD =\= 0
        ->  nb_getval(st_firecount, FCn),
            (   FCn == none -> nb_setval(st_firecount, 70)
            ;   FC1 is FCn - 1, nb_setval(st_firecount, FC1),
                ( FC1 =:= 0 -> set_face(f(kill, Pain, 0), 5, 1), nb_setval(st_firecount, 1) ; true ) )
        ;   nb_setval(st_firecount, none) )
    ;   true ),
    nb_getval(st_rank, Rk5),
    (   Rk5 < 5, ( get(P, p_cheats, Ch), Ch /\ 2 =\= 0 ; geta(P, p_powers, 0, Iv), Iv =\= 0 )
    ->  set_face(god, 4, 1) ; true ),
    (   nb_getval(st_facetime, 0) -> Num is R mod 3, set_face(f(st, Pain, Num), 0, 17) ; true ),
    nb_getval(st_facetime, T), T1 is T - 1, nb_setval(st_facetime, T1),
    nb_setval(st_oldhealth, H).

set_face(F, Rank, Time) :- nb_setval(st_face, F), nb_setval(st_rank, Rank), nb_setval(st_facetime, Time).

face_name(dead, 'STFDEAD0') :- !.
face_name(god, 'STFGOD0') :- !.
face_name(f(st, P, N), Name) :- !, format(atom(Name), "STFST~w~w", [P, N]).
face_name(f(tr, P, _), Name) :- !, format(atom(Name), "STFTR~w0", [P]).
face_name(f(tl, P, _), Name) :- !, format(atom(Name), "STFTL~w0", [P]).
face_name(f(ouch, P, _), Name) :- !, format(atom(Name), "STFOUCH~w", [P]).
face_name(f(evl, P, _), Name) :- !, format(atom(Name), "STFEVL~w", [P]).
face_name(f(kill, P, _), Name) :- format(atom(Name), "STFKILL~w", [P]).

% ---------------------------------------------------------------- drawing the bar (10 §1.2)

st_drawer(Complete0) :-
    st_palette_stuff,
    gv(consoleplayer, CP), player(CP, P),
    ( nb_getval(st_refresh, true) -> Complete = true ; Complete = Complete0 ),
    nb_setval(st_refresh, false),
    (   Complete == true
    ->  stbar_bg(BG), nb_getval(screen, S),
        forall(between(1, 10240, I), ( arg(I, BG, V), D is 168 * 320 + I, nb_setarg(D, S, V) ))
    ;   true ),
    gv(deathmatch, DM),
    % ammo
    get(P, p_ready, Wp),
    ( Wp >= 0, Wp =< 8, winfo(Wp, ammo, AT), AT =\= 5 -> geta(P, p_ammo, AT, AmV) ; AmV = 1994 ),
    ( Complete == true -> true ; true ),
    st_num(44, 171, AmV, 3, tall),
    forall(member(K-Y, [0-173, 1-179, 3-185, 2-191]),
           ( geta(P, p_ammo, K, AV), geta(P, p_maxammo, K, MV), st_num(288, Y, AV, 3, small), st_num(314, Y, MV, 3, small) )),
    ( Complete == true -> draw_patch_name(90, 171, 'STTPRCNT') ; true ),
    get(P, p_health, HV), st_num(90, 171, HV, 3, tall),
    ( Complete == true -> draw_patch_name(221, 171, 'STTPRCNT') ; true ),
    get(P, p_armorpoints, ArV), st_num(221, 171, ArV, 3, tall),
    (   DM =:= 0
    ->  ( Complete == true -> draw_patch_name(104, 168, 'STARMS') ; true ),
        forall(nth0(I, [111-172, 123-172, 135-172, 111-182, 123-182, 135-182], X-Y),
               ( WN is I + 2, WK is I + 1, geta(P, p_owned, WK, Own),
                 ( Own =\= 0 -> format(atom(G), "STYSNUM~w", [WN]) ; format(atom(G), "STGNUM~w", [WN]) ),
                 st_multi(weapon(I), X, Y, G, Complete) ))
    ;   true ),
    nb_getval(st_face, F), face_name(F, FN), st_multi(face, 143, 168, FN, Complete),
    forall(between(0, 2, K),
           ( K3 is K + 3, geta(P, p_cards, K, C1), geta(P, p_cards, K3, C2),
             ( C2 =\= 0 -> KI = K3 ; C1 =\= 0 -> KI = K ; KI = -1 ),
             Y is 171 + K * 10,
             ( KI >= 0 -> format(atom(KN), "STKEYS~w", [KI]), st_multi(key(K), 239, Y, KN, Complete) ; true ) )),
    (   DM =\= 0
    ->  findall(V, ( between(0, 3, J), geta(P, p_frags, J, V0), ( J =:= CP -> V is -V0 ; V = V0 ) ), Fs), sum_list(Fs, FV),
        st_num(138, 171, FV, 2, tall)
    ;   true ).

% a graphic that changes (weapon numbers, face, keys)
st_multi(Key, X, Y, Name, Complete) :-
    nb_getval(st_drawn, Drawn),
    (   memberchk(Key-Old, Drawn) -> true ; Old = none ),
    (   Complete == false, Old == Name -> true
    ;   ( Old \== none -> patch_field(Old, X, Y, FX, FY, W, H), st_restore(FX, FY, W, H) ; true ),
        draw_patch_name(X, Y, Name),
        ( selectchk(Key-_, Drawn, D1) -> true ; D1 = Drawn ),
        nb_setval(st_drawn, [Key-Name|D1]) ).

% numbers (10 §1.3)
st_num(X, Y, V0, Digits, Font) :-
    ( Font == tall -> Pre = 'STTNUM' ; Pre = 'STYSNUM' ),
    atom_concat(Pre, '0', Z), get_num_for_name(Z, ZL), glump(ZL, ZB), patch_info(ZB, W, H, _, _),
    FX is X - Digits * W, st_restore(FX, Y, Digits * W, H),
    (   V0 =:= 1994 -> true
    ;   ( V0 < 0 -> Neg = true, ( Digits =:= 2 -> V1 is max(V0, -9) ; V1 is max(V0, -99) ), V is -V1 ; Neg = false, V = V0 ),
        (   V =:= 0 -> X1 is X - W, draw_patch(X1, Y, ZL), LX = X1
        ;   st_digits(V, Digits, X, Y, Pre, W, LX) ),
        ( Neg == true, check_num_for_name('STTMINUS', ML) -> MX is LX - 8, draw_patch(MX, Y, ML) ; true ) ).

st_digits(V, N, X, _, _, _, X) :- ( V =:= 0 ; N =:= 0 ), !.
st_digits(V, N, X, Y, Pre, W, LX) :-
    D is V mod 10, X1 is X - W, atom_concat(Pre, D, Nm), draw_patch_name(X1, Y, Nm),
    V1 is V // 10, N1 is N - 1, st_digits(V1, N1, X1, Y, Pre, W, LX).

% palette (10 §1.5)
st_palette_stuff :-
    gv(consoleplayer, CP), player(CP, P),
    get(P, p_damagecount, DC), geta(P, p_powers, 1, Bz),
    ( Bz =\= 0 -> B is 12 - (Bz >> 6), Cnt is max(DC, B) ; Cnt = DC ),
    (   Cnt > 0 -> Pal is min(7, (Cnt + 7) >> 3) + 1
    ;   get(P, p_bonuscount, BC), BC =\= 0 -> Pal is min(3, (BC + 7) >> 3) + 9
    ;   geta(P, p_powers, 3, RS), ( RS > 128 ; RS /\ 8 =\= 0 ) -> Pal = 13
    ;   Pal = 0 ),
    ( nb_getval(st_palette, Pal) -> true ; nb_setval(st_palette, Pal), nb_setval(palette, Pal) ).

% ---------------------------------------------------------------- messages (10 §2)

hu_start :-
    nb_setval(hu_msgon, false), nb_setval(hu_text, ''), nb_setval(hu_noclobber, false), nb_setval(hu_dontclobber, false),
    gv(consoleplayer, CP), player(CP, P), set(P, p_message, 0),
    level_title(T), nb_setval(hu_title, T).

level_title(T) :-
    gv(gamemap, M),
    (   gv(gamemode, commercial) -> ( M > 32 -> T = '' ; format(atom(K), "title MAP~|~`0t~d~2+", [M]), txt(K, T) )
    ;   gv(gameepisode, E), ( E =:= 5 -> txt('title episode 5', T) ; format(atom(K), "title E~wM~w", [E, M]), txt(K, T) ) ).

hu_ticker :-
    nb_getval(hu_counter, C),
    ( C > 0 -> C1 is C - 1, nb_setval(hu_counter, C1), ( C1 =:= 0 -> nb_setval(hu_msgon, false), nb_setval(hu_noclobber, false) ; true ) ; true ),
    gv(consoleplayer, CP), player(CP, P),
    nb_getval(showmessages, SM), nb_getval(hu_dontclobber, DC),
    (   ( SM =:= 1 ; DC == true ), get(P, p_message, 1), ( nb_getval(hu_noclobber, false) ; DC == true )
    ->  atom_concat(pmsg, CP, K), nb_getval(K, Text),
        nb_setval(hu_text, Text), nb_setval(hu_msgon, true), nb_setval(hu_counter, 140),
        nb_setval(hu_noclobber, DC), nb_setval(hu_dontclobber, false), set(P, p_message, 0)
    ;   true ).

set_message_text(P, T) :- player_index(P, I), nb_setval_msg(I, T).

hu_drawer :-
    ( nb_getval(hu_msgon, true) -> nb_getval(hu_text, T), draw_text_line(0, 0, T) ; true ),
    (   gv(automapactive, true)
    ->  char_height(FH), Y is 167 - FH, nb_getval(hu_title, Ti), draw_text_line(0, Y, Ti)
    ;   true ).

char_height(H) :- get_num_for_name('STCFN033', L), glump(L, B), s16(B, 2, H).

draw_text_line(X0, Y, Text) :-
    atom_codes(Text, Cs0), ( length(Cs0, N), N > 80 -> length(Cs, 80), append(Cs, _, Cs0) ; Cs = Cs0 ),
    dtl(Cs, X0, Y).
dtl([], _, _).
dtl([C0|Cs], X, Y) :-
    upcase_code(C0, C),
    (   C >= 33, C =< 95
    ->  font_lump(C, L), glump(L, B), s16(B, 0, W),
        ( X + W > 320 -> true ; draw_patch(X, Y, L), X1 is X + W, dtl(Cs, X1, Y) )
    ;   X1 is X + 4, ( X1 >= 320 -> true ; dtl(Cs, X1, Y) ) ).

% ---------------------------------------------------------------- view border (09 §14.1)

draw_view_border :-
    nb_getval(scaledviewwidth, SVW), nb_getval(viewheight, VH),
    (   SVW =:= 320 -> true
    ;   nb_getval(viewwindowx, L), nb_getval(viewwindowy, T),
        ( gv(gamemode, commercial) -> Fl = 'GRNROCK' ; Fl = 'FLOOR7_2' ),
        R is L + SVW - 1, B is T + VH - 1,
        % pattern outside the view, rows 0..167
        get_num_for_name(Fl, FL), glump(FL, F), nb_getval(screen, S),
        forall(between(0, 167, Y),
               ( Base is Y * 320 + 1, FR is (Y /\ 63) * 64 + 1,
                 ( Y >= T, Y =< B -> forall(( between(0, 319, X), ( X < L ; X > R ) ), ( FI is FR + (X /\ 63), arg(FI, F, C), D is Base + X, nb_setarg(D, S, C) ))
                 ; forall(between(0, 319, X), ( FI is FR + (X /\ 63), arg(FI, F, C), D is Base + X, nb_setarg(D, S, C) )) ) )),
        T8 is T - 8, B1 is B + 1, L8 is L - 8, R1 is R + 1,
        forall(( between(L, R, X0), (X0 - L) mod 8 =:= 0 ), ( draw_patch_name(X0, T8, 'BRDR_T'), draw_patch_name(X0, B1, 'BRDR_B') )),
        forall(( between(T, B, Y0), (Y0 - T) mod 8 =:= 0 ), ( draw_patch_name(L8, Y0, 'BRDR_L'), draw_patch_name(R1, Y0, 'BRDR_R') )),
        draw_patch_name(L8, T8, 'BRDR_TL'), draw_patch_name(R1, T8, 'BRDR_TR'),
        draw_patch_name(L8, B1, 'BRDR_BL'), draw_patch_name(R1, B1, 'BRDR_BR') ).

% strips behind message and chat lines (10 §0.5)
restore_text_strips :-
    char_height(FH), H is FH + 1, Y2 is FH + 1,
    restore_border_rows(0, H), restore_border_rows(Y2, H).
restore_border_rows(Y0, H) :-
    nb_getval(viewwindowx, L), nb_getval(viewwindowy, T), nb_getval(scaledviewwidth, SVW), nb_getval(viewheight, VH),
    nb_getval(detailshift, DS),
    ( gv(gamemode, commercial) -> Fl = 'GRNROCK' ; Fl = 'FLOOR7_2' ),
    get_num_for_name(Fl, FL), glump(FL, F), nb_getval(screen, S),
    Y1 is Y0 + H - 1, B is T + VH - 1,
    forall(between(Y0, Y1, Y),
           ( Base is Y * 320 + 1, FR is (Y /\ 63) * 64 + 1,
             (   Y >= T, Y =< B
             ->  RS is L + SVW, ( DS =:= 1 -> RX is L + SVW // 2 ; RX = RS ),
                 LW is L,
                 forall(between(0, 319, X),
                        ( ( X < L ; X >= RX, X < RX + LW ) -> FI is FR + (X /\ 63), arg(FI, F, C), D is Base + X, nb_setarg(D, S, C) ; true ))
             ;   forall(between(0, 319, X), ( FI is FR + (X /\ 63), arg(FI, F, C), D is Base + X, nb_setarg(D, S, C) )) ) )).

% ---------------------------------------------------------------- one picture (10 §0.4)

display_frame :-
    (   nb_getval(setsizeneeded, true) -> execute_set_view_size, nb_setval(setsizeneeded, false), nb_setval(bordercount, 3), nb_setval(sizechanged, true)
    ;   nb_setval(sizechanged, false) ),
    update_sounds,
    gv(gamestate, GS), nb_getval(wipegamestate, WGS),
    (   ( GS \== WGS ; gv(wipe, true) ) -> Wipe = true, sv(wipe, false), nb_getval(screen, S0), duplicate_term(S0, OldScreen)
    ;   Wipe = false ),
    nb_getval(scaledviewwidth, SVW),
    (   GS == level, gv(automapactive, false), SVW < 320, gv(gametic, GT0), GT0 > 0 -> restore_text_strips ; true ),
    (   GS == level
    ->  (   gv(gametic, 0) -> true
        ;   ( gv(automapactive, true) -> am_drawer ; true ),
            nb_getval(viewheight, VH),
            ( ( Wipe == true ; VH =\= 200, nb_getval(fullscreen, true) ; nb_getval(inhelpscreensstate, true), nb_getval(inhelpscreens, false) )
              -> Redraw = true ; Redraw = false ),
            ( ( VH =\= 200 ; gv(automapactive, true) ) -> st_drawer(Redraw) ; st_palette_stuff ),
            ( VH =:= 200 -> nb_setval(fullscreen, true) ; nb_setval(fullscreen, false) ),
            ( gv(automapactive, false) -> gv(displayplayer, DP), player(DP, P), render_player_view(P) ; true ),
            hu_drawer )
    ;   GS == intermission -> wi_drawer
    ;   GS == finale -> f_drawer
    ;   gv(pagename, PN), draw_patch_name(0, 0, PN) ),
    nb_getval(oldgamestate, OGS),
    ( GS \== OGS, GS \== level -> nb_setval(palette, 0), nb_setval(st_palette, -1) ; true ),
    (   GS == level, gv(automapactive, false), SVW < 320
    ->  (   ( menu_active ; nb_getval(menuactivestate, true) ; nb_getval(viewactivestate, false) ; OGS \== level ; nb_getval(sizechanged, true) )
        ->  nb_setval(bordercount, 3) ; true ),
        nb_getval(bordercount, BCn),
        ( BCn > 0 -> draw_view_border, BC1 is BCn - 1, nb_setval(bordercount, BC1) ; true )
    ;   true ),
    ( menu_active -> nb_setval(menuactivestate, true) ; nb_setval(menuactivestate, false) ),
    ( gv(viewactive, true) -> nb_setval(viewactivestate, true) ; nb_setval(viewactivestate, false) ),
    nb_getval(inhelpscreens, IH), nb_setval(inhelpscreensstate, IH),
    nb_setval(oldgamestate, GS), nb_setval(wipegamestate, GS),
    (   gv(paused, true)
    ->  ( gv(automapactive, true) -> PY = 4 ; nb_getval(viewwindowy, WY), PY is WY + 4 ),
        nb_getval(viewwindowx, WX), PX is WX + (SVW - 68) // 2, draw_patch_name(PX, PY, 'M_PAUSE')
    ;   true ),
    ui_m_drawer,
    (   Wipe == true -> do_melt(OldScreen)
    ;   present_frame ).

% the menu on top; remembers whether a help page was drawn (10 §1.2)
ui_m_drawer :-
    m_drawer,
    (   nb_getval(m_msg, Msg), Msg \= msg(_, _, _), menu_active, nb_getval(cur_menu, CM), memberchk(CM, [help1, help2])
    ->  nb_setval(inhelpscreens, true) ; nb_setval(inhelpscreens, false) ).

% hand the picture to the outputs
present_frame :-
    (   nb_current(framedump, Dir), Dir \== none
    ->  nb_getval(framecount, FC0), FC is FC0 + 1, nb_setval(framecount, FC),
        format(atom(F), "~w/f~|~`0t~d~6+.ppm", [Dir, FC]), write_ppm(F)
    ;   true ),
    ( nb_current(term_output, true) -> term_present ; true ).

% ---------------------------------------------------------------- melt (09 §14.2)

do_melt(Old) :-
    nb_getval(screen, New), duplicate_term(New, NewCopy),
    m_random(R0), Y0 is -(R0 mod 16),
    melt_offsets(319, Y0, [Y0], Offs0), reverse(Offs0, Offs1),
    length(First, 160), append(First, _, Offs1),
    compound_name_arguments(YT, my, First),
    melt_loop(YT, Old, NewCopy).

melt_offsets(0, _, Acc, Acc) :- !.
melt_offsets(N, Prev, Acc, Out) :-
    m_random(R), V0 is Prev + (R mod 3) - 1,
    ( V0 > 0 -> V1 = 0 ; V0 =:= -16 -> V1 = -15 ; V1 = V0 ),
    N1 is N - 1, melt_offsets(N1, V1, [V1|Acc], Out).

melt_loop(YT, Old, New) :-
    melt_step(YT, Changed),
    melt_compose(YT, Old, New),
    ui_m_drawer,
    present_frame,
    ( gv(timingdemo, true) -> true ; gv(nodrawers, true) -> true ; sleep(0.0285) ),
    ( Changed == true -> melt_loop(YT, Old, New) ; true ).

melt_step(YT, Changed) :-
    nb_setval(melt_changed, false),
    forall(between(1, 160, I),
           ( arg(I, YT, Y),
             (   Y < 0 -> Y1 is Y + 1, nb_setarg(I, YT, Y1), nb_setval(melt_changed, true)
             ;   Y < 16 -> Y1 is min(200, Y + Y + 1), nb_setarg(I, YT, Y1), nb_setval(melt_changed, true)
             ;   Y < 200 -> Y1 is min(200, Y + 8), nb_setarg(I, YT, Y1), nb_setval(melt_changed, true)
             ;   true ) )),
    nb_getval(melt_changed, Changed).

melt_compose(YT, Old, New) :-
    nb_getval(screen, S),
    forall(between(1, 160, I),
           ( arg(I, YT, F), X0 is (I - 1) * 2,
             forall(between(0, 199, Y),
                    ( forall(between(0, 1, DX),
                             ( X is X0 + DX, D is Y * 320 + X + 1,
                               (   F =< 0 -> arg(D, Old, C)
                               ;   Y < F -> arg(D, New, C)
                               ;   SY is Y - F, SI is SY * 320 + X + 1, arg(SI, Old, C) ),
                               nb_setarg(D, S, C) )) )) )).
