% Collision, movement, traces, shots, sight (chapter 05).

init_pmap_globals :-
    forall(member(K-V, [tmthing-0, tmflags-0, tmx-0, tmy-0, tmbt-0, tmbb-0, tmbl-0, tmbr-0,
                        tmfloorz-0, tmceilingz-0, tmdropoffz-0, ceilingline-(-1), numspechit-0,
                        floatok-false, opentop-0, openbottom-0, openrange-0, lowfloor-0,
                        validcount-0, crushchange-false, nofit-false, attackrange-0, linetarget-0,
                        aimslope-0, shootthing-0, shootz-0, la_damage-0, topslope-0, bottomslope-0,
                        bombspot-0, bombsource-0, bombdamage-0, slidemo-0, bestslidefrac-0,
                        bestslideline-(-1), usething-0, trx-0, try-0, trdx-0, trdy-0,
                        numintercepts-0, bulletslope-0, playeronground-false, in_change_sector-false]),
           nb_setval(K, V)),
    functor(SH, spechit, 65536), forall(between(1,65536,I), nb_setarg(I, SH, 0)), nb_setval(spechit, SH),
    functor(IF, icfrac, 65536), forall(between(1,65536,I), nb_setarg(I, IF, 0)), nb_setval(icfrac, IF),
    functor(IR, icref, 65536), forall(between(1,65536,I), nb_setarg(I, IR, 0)), nb_setval(icref, IR).

inc_validcount(V) :- nb_getval(validcount, V0), V is V0 + 1, nb_setval(validcount, V).

% ---------------------------------------------------------------- sides

% P_PointOnLineSide: 0 front, 1 back
point_on_line_side(X, Y, Ln, S) :-
    get(Ln, l_dx, DX), get(Ln, l_dy, DY), get(Ln, l_v1x, LX), get(Ln, l_v1y, LY),
    (   DX =:= 0 -> ( X =< LX -> (DY > 0 -> S = 1 ; S = 0) ; (DY < 0 -> S = 1 ; S = 0) )
    ;   DY =:= 0 -> ( Y =< LY -> (DX < 0 -> S = 1 ; S = 0) ; (DX > 0 -> S = 1 ; S = 0) )
    ;   PX is ((X - LX + 0x80000000) /\ 0xFFFFFFFF) - 0x80000000,
        PY is ((Y - LY + 0x80000000) /\ 0xFFFFFFFF) - 0x80000000,
        DY16 is DY >> 16, DX16 is DX >> 16,
        fixmul(DY16, PX, L), fixmul(PY, DX16, R),
        ( R < L -> S = 0 ; S = 1 )
    ).

% P_PointOnDivlineSide (05 §1.2)
point_on_divline_side(X, Y, LX, LY, DX, DY, S) :-
    (   DX =:= 0 -> ( X =< LX -> (DY > 0 -> S = 1 ; S = 0) ; (DY < 0 -> S = 1 ; S = 0) )
    ;   DY =:= 0 -> ( Y =< LY -> (DX < 0 -> S = 1 ; S = 0) ; (DX > 0 -> S = 1 ; S = 0) )
    ;   PX is ((X - LX + 0x80000000) /\ 0xFFFFFFFF) - 0x80000000,
        PY is ((Y - LY + 0x80000000) /\ 0xFFFFFFFF) - 0x80000000,
        (   (DY xor DX xor PX xor PY) < 0
        ->  ( (DY xor PX) < 0 -> S = 1 ; S = 0 )
        ;   A is DY >> 8, B is PX >> 8, C is PY >> 8, D is DX >> 8,
            fixmul(A, B, L), fixmul(C, D, R),
            ( R < L -> S = 0 ; S = 1 )
        )
    ).

% P_BoxOnLineSide with the current tm box: 0, 1 or -1
box_on_line_side(T, B, L, R, Ln, S) :-
    get(Ln, l_slope, Sl), get(Ln, l_v1x, LX), get(Ln, l_v1y, LY),
    (   Sl =:= 0
    ->  ( T > LY -> P1a = 1 ; P1a = 0 ), ( B > LY -> P2a = 1 ; P2a = 0 ),
        get(Ln, l_dx, DX), ( DX < 0 -> P1 is P1a xor 1, P2 is P2a xor 1 ; P1 = P1a, P2 = P2a )
    ;   Sl =:= 1
    ->  ( R < LX -> P1a = 1 ; P1a = 0 ), ( L < LX -> P2a = 1 ; P2a = 0 ),
        get(Ln, l_dy, DY), ( DY < 0 -> P1 is P1a xor 1, P2 is P2a xor 1 ; P1 = P1a, P2 = P2a )
    ;   Sl =:= 2
    ->  point_on_line_side(L, T, Ln, P1), point_on_line_side(R, B, Ln, P2)
    ;   point_on_line_side(R, T, Ln, P1), point_on_line_side(L, B, Ln, P2)
    ),
    ( P1 =:= P2 -> S = P1 ; S = -1 ).

% P_LineOpening
line_opening(Ln) :-
    get(Ln, l_side1, S1),
    (   S1 =:= -1
    ->  nb_setval(openrange, 0)
    ;   get(Ln, l_front, FI), get(Ln, l_back, BI), sector(FI, F), sector(BI, B),
        get(F, s_ceilh, FC), get(B, s_ceilh, BC), get(F, s_floorh, FF), get(B, s_floorh, BF),
        OT is min(FC, BC), OB is max(FF, BF), LF is min(FF, BF),
        nb_setval(opentop, OT), nb_setval(openbottom, OB), nb_setval(lowfloor, LF),
        OR0 is OT - OB, w32(OR0, OR), nb_setval(openrange, OR)
    ).

% ---------------------------------------------------------------- block iterators

% lines of a cell; Goal(LineIndex) must succeed, binding nothing; it fails to stop.
% block_lines(+BX, +BY, +Goal): fails if Goal stopped
block_lines(BX, BY, G) :-
    nb_getval(bmapwidth, W), nb_getval(bmapheight, H),
    (   ( BX < 0 ; BY < 0 ; BX >= W ; BY >= H )
    ->  true
    ;   Cell is BY * W + BX, P is 4 + Cell, bmap(P, Off),
        nb_getval(validcount, VC),
        block_lines_list(Off, VC, G)
    ).
block_lines_list(Off, VC, G) :-
    bmap(Off, LI),
    (   LI =:= -1 -> true
    ;   line(LI, Ln), Off1 is Off + 1,
        (   get(Ln, l_validcount, VC) -> block_lines_list(Off1, VC, G)
        ;   set(Ln, l_validcount, VC),
            call(G, LI, Ln),
            block_lines_list(Off1, VC, G)
        )
    ).

% things of a cell: Goal(Mobj) fails to stop iteration
block_things(BX, BY, G) :-
    nb_getval(bmapwidth, W), nb_getval(bmapheight, H),
    (   ( BX < 0 ; BY < 0 ; BX >= W ; BY >= H )
    ->  true
    ;   Cell is BY * W + BX, nb_getval(blocklinks, BL), C1 is Cell + 1, arg(C1, BL, Id),
        block_things_list(Id, G)
    ).
block_things_list(0, _) :- !.
block_things_list(Id, G) :-
    thinker(Id, M),
    call(G, M),
    get(M, m_bnext, N),
    block_things_list(N, G).

cell_coord(V, Org, C) :- C is ((((V - Org) + 0x80000000) /\ 0xFFFFFFFF) - 0x80000000) >> 23.

% ---------------------------------------------------------------- position check

check_position(M, X, Y) :-
    get(M, k_id, Id), get(M, m_flags, Fl), get(M, m_radius, R),
    nb_setval(tmthing, Id), nb_setval(tmflags, Fl), nb_setval(tmx, X), nb_setval(tmy, Y),
    T0 is Y + R, B0 is Y - R, R0 is X + R, L0 is X - R,
    w32(T0, T), w32(B0, B), w32(R0, Rt), w32(L0, L),
    nb_setval(tmbt, T), nb_setval(tmbb, B), nb_setval(tmbr, Rt), nb_setval(tmbl, L),
    sector_at(X, Y, SI), sector(SI, Sec), get(Sec, s_floorh, FH), get(Sec, s_ceilh, CH),
    nb_setval(ceilingline, -1),
    nb_setval(tmfloorz, FH), nb_setval(tmdropoffz, FH), nb_setval(tmceilingz, CH),
    inc_validcount(_), nb_setval(numspechit, 0),
    (   Fl /\ 4096 =\= 0
    ->  true
    ;   nb_getval(bmaporgx, OX), nb_getval(bmaporgy, OY),
        cell_coord(L - 2097152, OX, XL), cell_coord(Rt + 2097152, OX, XH),
        cell_coord(B - 2097152, OY, YL), cell_coord(T + 2097152, OY, YH),
        cells_things(XL, XH, YL, YH, pit_check_thing),
        cell_coord(L, OX, XL2), cell_coord(Rt, OX, XH2),
        cell_coord(B, OY, YL2), cell_coord(T, OY, YH2),
        cells_lines(XL2, XH2, YL2, YH2, pit_check_line)
    ).

% columns outer, rows inner; fails if an iteration stopped
cells_things(X, XH, _, _, _) :- X > XH, !.
cells_things(X, XH, YL, YH, G) :-
    cells_things_col(X, YL, YH, G), X1 is X + 1, cells_things(X1, XH, YL, YH, G).
cells_things_col(_, Y, YH, _) :- Y > YH, !.
cells_things_col(X, Y, YH, G) :- block_things(X, Y, G), Y1 is Y + 1, cells_things_col(X, Y1, YH, G).

cells_lines(X, XH, _, _, _) :- X > XH, !.
cells_lines(X, XH, YL, YH, G) :-
    cells_lines_col(X, YL, YH, G), X1 is X + 1, cells_lines(X1, XH, YL, YH, G).
cells_lines_col(_, Y, YH, _) :- Y > YH, !.
cells_lines_col(X, Y, YH, G) :- block_lines(X, Y, G), Y1 is Y + 1, cells_lines_col(X, Y1, YH, G).

% succeeds = continue
pit_check_thing(Th) :-
    get(Th, m_flags, TF), get(Th, k_id, ThId),
    (   TF /\ 7 =:= 0 -> true
    ;   nb_getval(tmthing, TmId), thinker(TmId, Tm),
        get(Th, m_radius, R1), get(Tm, m_radius, R2), BD is R1 + R2,
        get(Th, m_x, X), get(Th, m_y, Y), nb_getval(tmx, TX), nb_getval(tmy, TY),
        DX0 is X - TX, DY0 is Y - TY, w32(DX0, DX1), w32(DY0, DY1), abs32(DX1, DX), abs32(DY1, DY),
        (   ( DX >= BD ; DY >= BD ) -> true
        ;   ThId =:= TmId -> true
        ;   get(Tm, m_flags, TmF),
            (   TmF /\ 16777216 =\= 0
            ->  p_random(Rn), get(Tm, m_type, TmT), minfo(TmT, damage, Dm), Damage is (Rn mod 8 + 1) * Dm,
                damage_mobj(Th, Tm, Tm, Damage),
                nb_getval(tmthing, TmId2), thinker(TmId2, Tm2),
                clrflag(Tm2, skullfly), set(Tm2, m_momx, 0), set(Tm2, m_momy, 0), set(Tm2, m_momz, 0),
                get(Tm2, m_type, Tm2T), minfo(Tm2T, spawnstate, SS), set_mobj_state(Tm2, SS),
                fail
            ;   TmF /\ 65536 =\= 0
            ->  get(Tm, m_z, TmZ), get(Th, m_z, ThZ), get(Th, m_height, ThH), get(Tm, m_height, TmH),
                (   TmZ > ThZ + ThH -> true
                ;   TmZ + TmH < ThZ -> true
                ;   get(Tm, m_target, TgId), get(Th, m_type, ThT),
                    (   TgId =\= 0, mobj(TgId, Tg), get(Tg, m_type, TgT),
                        ( TgT =:= ThT ; TgT =:= 17, ThT =:= 15 ; TgT =:= 15, ThT =:= 17 )
                    ->  ( ThId =:= TgId -> true
                        ; ThT =\= 0 -> fail
                        ; missile_hit(Th, Tm, TF) )
                    ;   missile_hit(Th, Tm, TF)
                    )
                )
            ;   TF /\ 1 =\= 0
            ->  Solid is TF /\ 2,
                nb_getval(tmflags, TmFl),
                ( TmFl /\ 2048 =\= 0 -> touch_special_thing(Th, Tm) ; true ),
                Solid =:= 0
            ;   TF /\ 2 =:= 0
            )
        )
    ).

missile_hit(Th, Tm, TF) :-
    (   TF /\ 4 =:= 0
    ->  TF /\ 2 =:= 0
    ;   p_random(Rn), get(Tm, m_type, TmT), minfo(TmT, damage, Dm), Damage is (Rn mod 8 + 1) * Dm,
        get(Tm, m_target, TgId), ( TgId =\= 0 -> mobj(TgId, Src) ; Src = 0 ),
        damage_mobj(Th, Tm, Src, Damage),
        fail
    ).

pit_check_line(LI, Ln) :-
    nb_getval(tmbt, T), nb_getval(tmbb, B), nb_getval(tmbl, L), nb_getval(tmbr, R),
    get(Ln, l_bbleft, BL), get(Ln, l_bbright, BR), get(Ln, l_bbtop, BT), get(Ln, l_bbbottom, BB),
    (   ( R =< BL ; L >= BR ; T =< BB ; B >= BT ) -> true
    ;   box_on_line_side(T, B, L, R, Ln, S), S =\= -1 -> true
    ;   get(Ln, l_back, Bk), Bk =:= -1 -> fail
    ;   nb_getval(tmthing, TmId), thinker(TmId, Tm), get(Tm, m_flags, TmF), get(Ln, l_flags, LF),
        (   TmF /\ 65536 =:= 0, ( LF /\ 1 =\= 0 ; get(Tm, m_player, 0), LF /\ 2 =\= 0 )
        ->  fail
        ;   line_opening(Ln),
            nb_getval(opentop, OT), nb_getval(openbottom, OB), nb_getval(lowfloor, LoF),
            ( nb_getval(tmceilingz, TC), OT < TC -> nb_setval(tmceilingz, OT), nb_setval(ceilingline, LI) ; true ),
            ( nb_getval(tmfloorz, TFl), OB > TFl -> nb_setval(tmfloorz, OB) ; true ),
            ( nb_getval(tmdropoffz, TD), LoF < TD -> nb_setval(tmdropoffz, LoF) ; true ),
            get(Ln, l_special, Sp),
            (   Sp =\= 0
            ->  nb_getval(numspechit, N), nb_getval(spechit, SH), N1 is N + 1, nb_setarg(N1, SH, LI),
                nb_setval(numspechit, N1),
                ( N1 > 8 -> spechit_overrun(N1, LI) ; true )
            ;   true )
        )
    ).

spechit_overrun(N, LI) :-
    V is 0x01C09C98 + 62 * LI,
    (   N =:= 9 -> nb_setval(tmbt, V)
    ;   N =:= 10 -> nb_setval(tmbb, V)
    ;   N =:= 11 -> nb_setval(tmbl, V)
    ;   N =:= 12 -> nb_setval(tmbr, V)
    ;   N =:= 13 -> ( nb_getval(in_change_sector, true) -> nb_setval(crushchange, true) ; true )
    ;   N =:= 14 -> ( nb_getval(in_change_sector, true) -> nb_setval(nofit, false) ; true )
    ;   true ).

% P_TryMove: succeeds if moved
try_move(M, X, Y) :-
    nb_setval(floatok, false),
    check_position(M, X, Y),
    get(M, m_flags, F),
    (   F /\ 4096 =:= 0
    ->  nb_getval(tmceilingz, TC), nb_getval(tmfloorz, TF), get(M, m_height, H),
        TC - TF >= H,
        nb_setval(floatok, true),
        get(M, m_z, Z),
        ( F /\ 32768 =\= 0 -> true ; TC - Z >= H ),
        ( F /\ 32768 =\= 0 -> true ; TF - Z =< 1572864 ),
        ( F /\ (1024 \/ 16384) =\= 0 -> true ; nb_getval(tmdropoffz, TD), TF - TD =< 1572864 )
    ;   true ),
    unset_thing_position(M),
    get(M, m_x, OldX), get(M, m_y, OldY),
    nb_getval(tmfloorz, NF), nb_getval(tmceilingz, NC),
    set(M, m_floorz, NF), set(M, m_ceilingz, NC), set(M, m_x, X), set(M, m_y, Y),
    set_thing_position(M),
    (   F /\ (32768 \/ 4096) =:= 0
    ->  cross_spechits(M, OldX, OldY)
    ;   true ).

cross_spechits(M, OldX, OldY) :-
    nb_getval(numspechit, N), N1 is N - 1, nb_setval(numspechit, N1),
    (   N =< 0 -> true
    ;   nb_getval(spechit, SH), arg(N, SH, LI), line(LI, Ln),
        get(M, m_x, X), get(M, m_y, Y),
        point_on_line_side(X, Y, Ln, S), point_on_line_side(OldX, OldY, Ln, OS),
        ( S =\= OS, get(Ln, l_special, Sp), Sp =\= 0 -> cross_special_line(LI, OS, M) ; true ),
        cross_spechits(M, OldX, OldY)
    ).

% P_TeleportMove
teleport_move(M, X, Y) :-
    get(M, k_id, Id), get(M, m_flags, Fl), get(M, m_radius, R),
    nb_setval(tmthing, Id), nb_setval(tmflags, Fl), nb_setval(tmx, X), nb_setval(tmy, Y),
    T0 is Y + R, B0 is Y - R, R0 is X + R, L0 is X - R,
    w32(T0, T), w32(B0, B), w32(R0, Rt), w32(L0, L),
    nb_setval(tmbt, T), nb_setval(tmbb, B), nb_setval(tmbr, Rt), nb_setval(tmbl, L),
    sector_at(X, Y, SI), sector(SI, Sec), get(Sec, s_floorh, FH), get(Sec, s_ceilh, CH),
    nb_setval(ceilingline, -1),
    nb_setval(tmfloorz, FH), nb_setval(tmdropoffz, FH), nb_setval(tmceilingz, CH),
    inc_validcount(_), nb_setval(numspechit, 0),
    nb_getval(bmaporgx, OX), nb_getval(bmaporgy, OY),
    cell_coord(L - 2097152, OX, XL), cell_coord(Rt + 2097152, OX, XH),
    cell_coord(B - 2097152, OY, YL), cell_coord(T + 2097152, OY, YH),
    cells_things(XL, XH, YL, YH, pit_stomp_thing),
    unset_thing_position(M),
    nb_getval(tmfloorz, NF), nb_getval(tmceilingz, NC),
    set(M, m_floorz, NF), set(M, m_ceilingz, NC), set(M, m_x, X), set(M, m_y, Y),
    set_thing_position(M).

pit_stomp_thing(Th) :-
    (   noflag(Th, shootable) -> true
    ;   nb_getval(tmthing, TmId), thinker(TmId, Tm),
        get(Th, m_radius, R1), get(Tm, m_radius, R2), BD is R1 + R2,
        get(Th, m_x, X), get(Th, m_y, Y), nb_getval(tmx, TX), nb_getval(tmy, TY),
        DX0 is X - TX, DY0 is Y - TY, w32(DX0, DX1), w32(DY0, DY1), abs32(DX1, DX), abs32(DY1, DY),
        (   ( DX >= BD ; DY >= BD ) -> true
        ;   get(Th, k_id, TmId) -> true
        ;   get(Tm, m_player, 0), \+ gv(gamemap, 30) -> fail
        ;   damage_mobj(Th, Tm, Tm, 10000) )
    ).

% ---------------------------------------------------------------- sliding

slide_move(M) :-
    get(M, k_id, Id), nb_setval(slidemo, Id),
    slide_try(M, 1).

slide_try(M, HC) :-
    (   HC =:= 3 -> stairstep(M)
    ;   get(M, m_momx, MX), get(M, m_momy, MY), get(M, m_x, X), get(M, m_y, Y), get(M, m_radius, R),
        ( MX > 0 -> LX is X + R, TX is X - R ; LX is X - R, TX is X + R ),
        ( MY > 0 -> LY is Y + R, TY is Y - R ; LY is Y - R, TY is Y + R ),
        nb_setval(bestslidefrac, 65537),
        path_traverse(LX, LY, LX + MX, LY + MY, lines, ptr_slide_traverse, _),
        path_traverse(TX, LY, TX + MX, LY + MY, lines, ptr_slide_traverse, _),
        path_traverse(LX, TY, LX + MX, TY + MY, lines, ptr_slide_traverse, _),
        nb_getval(bestslidefrac, BSF),
        (   BSF =:= 65537 -> stairstep(M)
        ;   BSF1 is BSF - 0x800,
            (   BSF1 > 0
            ->  fixmul(MX, BSF1, NX), fixmul(MY, BSF1, NY),
                get(M, m_x, X2), get(M, m_y, Y2), TX2 is X2 + NX, TY2 is Y2 + NY,
                w32(TX2, TX3), w32(TY2, TY3),
                ( try_move(M, TX3, TY3) -> Ok = true ; Ok = false )
            ;   Ok = true ),
            (   Ok == false -> stairstep(M)
            ;   BSF2 is 65536 - (BSF1 + 0x800), BSF3 is min(65536, BSF2),
                (   BSF3 =< 0 -> true
                ;   get(M, m_momx, MX3), get(M, m_momy, MY3),
                    fixmul(MX3, BSF3, XM), fixmul(MY3, BSF3, YM),
                    nb_getval(bestslideline, BL), line(BL, BLn),
                    hit_slide_line(M, BLn, XM, YM, XM2, YM2),
                    set(M, m_momx, XM2), set(M, m_momy, YM2),
                    get(M, m_x, X4), get(M, m_y, Y4), TX4 is X4 + XM2, TY4 is Y4 + YM2,
                    w32(TX4, TX5), w32(TY4, TY5),
                    (   try_move(M, TX5, TY5) -> true
                    ;   HC1 is HC + 1, slide_try(M, HC1) )
                )
            )
        )
    ).

stairstep(M) :-
    get(M, m_x, X), get(M, m_y, Y), get(M, m_momx, MX), get(M, m_momy, MY),
    Y1 is Y + MY, w32(Y1, Y2),
    (   try_move(M, X, Y2) -> true
    ;   X1 is X + MX, w32(X1, X2), ( try_move(M, X2, Y) -> true ; true ) ).

ptr_slide_traverse(Frac, Ref) :-
    LI is Ref >> 1, line(LI, Ln),
    nb_getval(slidemo, SId), thinker(SId, S),
    get(Ln, l_flags, LF),
    (   LF /\ 4 =:= 0
    ->  get(S, m_x, X), get(S, m_y, Y), point_on_line_side(X, Y, Ln, Side),
        ( Side =:= 1 -> true ; slide_blocking(Frac, LI) )
    ;   line_opening(Ln),
        nb_getval(openrange, OR), nb_getval(opentop, OT), nb_getval(openbottom, OB),
        get(S, m_height, H), get(S, m_z, Z),
        (   ( OR < H ; OT - Z < H ; OB - Z > 1572864 ) -> slide_blocking(Frac, LI)
        ;   true )
    ).
slide_blocking(Frac, LI) :-
    ( nb_getval(bestslidefrac, B), Frac < B -> nb_setval(bestslidefrac, Frac), nb_setval(bestslideline, LI) ; true ),
    fail.

hit_slide_line(M, Ln, XM, YM, XM2, YM2) :-
    get(Ln, l_slope, Sl),
    (   Sl =:= 0 -> XM2 = XM, YM2 = 0
    ;   Sl =:= 1 -> XM2 = 0, YM2 = YM
    ;   get(M, m_x, X), get(M, m_y, Y), point_on_line_side(X, Y, Ln, Side),
        get(Ln, l_dx, DX), get(Ln, l_dy, DY), point_to_angle2(0, 0, DX, DY, LA0),
        ( Side =:= 1 -> LA is (LA0 + 0x80000000) /\ 0xFFFFFFFF ; LA = LA0 ),
        point_to_angle2(0, 0, XM, YM, MA),
        DA0 is (MA - LA) /\ 0xFFFFFFFF,
        ( DA0 > 0x80000000 -> DA is (DA0 + 0x80000000) /\ 0xFFFFFFFF ; DA = DA0 ),
        angle_fine(LA, LF), angle_fine(DA, DF),
        approx_distance(XM, YM, ML), fcos(DF, CD), fixmul(ML, CD, NL),
        fcos(LF, CL), fsin(LF, SL), fixmul(NL, CL, XM2), fixmul(NL, SL, YM2)
    ).

% ---------------------------------------------------------------- traces

% path_traverse(X1, Y1, X2, Y2, What (lines|both), Trav, Result): Result true if completed
path_traverse(X1e, Y1e, X2e, Y2e, What, Trav, Result) :-
    X10 is X1e, Y10 is Y1e, X2a is X2e, Y2a is Y2e,
    w32(X10, X1a), w32(Y10, Y1a), w32(X2a, X2b), w32(Y2a, Y2b),
    inc_validcount(_), nb_setval(numintercepts, 0),
    nb_getval(bmaporgx, OX), nb_getval(bmaporgy, OY),
    ( (X1a - OX) /\ 0x7FFFFF =:= 0 -> X1 is X1a + 65536 ; X1 = X1a ),
    ( (Y1a - OY) /\ 0x7FFFFF =:= 0 -> Y1 is Y1a + 65536 ; Y1 = Y1a ),
    nb_setval(trx, X1), nb_setval(try, Y1),
    TDX0 is X2b - X1, TDY0 is Y2b - Y1, w32(TDX0, TDX), w32(TDY0, TDY),
    nb_setval(trdx, TDX), nb_setval(trdy, TDY),
    XA0 is X1 - OX, YA0 is Y1 - OY, w32(XA0, XA), w32(YA0, YA),
    XB0 is X2b - OX, YB0 is Y2b - OY, w32(XB0, XB), w32(YB0, YB),
    XT1 is XA >> 23, YT1 is YA >> 23, XT2 is XB >> 23, YT2 is YB >> 23,
    DXB0 is XB - XA, w32(DXB0, DXB), DYB0 is YB - YA, w32(DYB0, DYB),
    abs32(DXB, ADX), abs32(DYB, ADY),
    (   XT2 > XT1 -> MXS = 1, PartX is 65536 - ((XA >> 7) /\ 65535), fixdiv(DYB, ADX, YStep)
    ;   XT2 < XT1 -> MXS = -1, PartX is (XA >> 7) /\ 65535, fixdiv(DYB, ADX, YStep)
    ;   MXS = 0, PartX = 65536, YStep = 16777216 ),
    fixmul(PartX, YStep, YI0), YInt0 is (YA >> 7) + YI0, w32(YInt0, YInt),
    (   YT2 > YT1 -> MYS = 1, PartY is 65536 - ((YA >> 7) /\ 65535), fixdiv(DXB, ADY, XStep)
    ;   YT2 < YT1 -> MYS = -1, PartY is (YA >> 7) /\ 65535, fixdiv(DXB, ADY, XStep)
    ;   MYS = 0, PartY = 65536, XStep = 16777216 ),
    fixmul(PartY, XStep, XI0), XInt0 is (XA >> 7) + XI0, w32(XInt0, XInt),
    (   pt_walk(0, XT1, YT1, XT2, YT2, MXS, MYS, XInt, YInt, XStep, YStep, What)
    ->  traverse_intercepts(Trav, 65536, Result)
    ;   Result = false
    ).

pt_walk(64, _, _, _, _, _, _, _, _, _, _, _) :- !.
pt_walk(C, MapX, MapY, XT2, YT2, MXS, MYS, XInt, YInt, XStep, YStep, What) :-
    block_lines(MapX, MapY, pit_add_line_intercepts),
    ( What == both -> block_things(MapX, MapY, pit_add_thing_intercepts) ; true ),
    (   MapX =:= XT2, MapY =:= YT2 -> true
    ;   C1 is C + 1,
        (   YInt >> 16 =:= MapY
        ->  YI1 is YInt + YStep, w32(YI1, YI2), MX1 is MapX + MXS,
            pt_walk(C1, MX1, MapY, XT2, YT2, MXS, MYS, XInt, YI2, XStep, YStep, What)
        ;   XInt >> 16 =:= MapX
        ->  XI1 is XInt + XStep, w32(XI1, XI2), MY1 is MapY + MYS,
            pt_walk(C1, MapX, MY1, XT2, YT2, MXS, MYS, XI2, YInt, XStep, YStep, What)
        ;   pt_walk(C1, MapX, MapY, XT2, YT2, MXS, MYS, XInt, YInt, XStep, YStep, What)
        )
    ).

pit_add_line_intercepts(LI, Ln) :-
    nb_getval(trx, TX), nb_getval(try, TY), nb_getval(trdx, TDX), nb_getval(trdy, TDY),
    (   ( TDX > 1048576 ; TDY > 1048576 ; TDX < -1048576 ; TDY < -1048576 )
    ->  get(Ln, l_v1x, V1X), get(Ln, l_v1y, V1Y), get(Ln, l_v2x, V2X), get(Ln, l_v2y, V2Y),
        point_on_divline_side(V1X, V1Y, TX, TY, TDX, TDY, S1),
        point_on_divline_side(V2X, V2Y, TX, TY, TDX, TDY, S2)
    ;   point_on_line_side(TX, TY, Ln, S1),
        EX is TX + TDX, EY is TY + TDY, w32(EX, EX1), w32(EY, EY1),
        point_on_line_side(EX1, EY1, Ln, S2)
    ),
    (   S1 =:= S2 -> true
    ;   get(Ln, l_v1x, LX), get(Ln, l_v1y, LY), get(Ln, l_dx, LDX), get(Ln, l_dy, LDY),
        intercept_vector(TX, TY, TDX, TDY, LX, LY, LDX, LDY, Frac),
        ( Frac < 0 -> true ; Ref is LI * 2 + 1, add_intercept(Frac, Ref) )
    ).

pit_add_thing_intercepts(Th) :-
    nb_getval(trx, TX), nb_getval(try, TY), nb_getval(trdx, TDX), nb_getval(trdy, TDY),
    get(Th, m_x, X), get(Th, m_y, Y), get(Th, m_radius, R),
    (   (TDX xor TDY) > 0
    ->  X1 is X - R, Y1 is Y + R, X2 is X + R, Y2 is Y - R
    ;   X1 is X - R, Y1 is Y - R, X2 is X + R, Y2 is Y + R ),
    point_on_divline_side(X1, Y1, TX, TY, TDX, TDY, S1),
    point_on_divline_side(X2, Y2, TX, TY, TDX, TDY, S2),
    (   S1 =:= S2 -> true
    ;   DX is X2 - X1, DY is Y2 - Y1,
        intercept_vector(TX, TY, TDX, TDY, X1, Y1, DX, DY, Frac),
        ( Frac < 0 -> true ; get(Th, k_id, Id), Ref is Id * 2, add_intercept(Frac, Ref) )
    ).

% P_InterceptVector(trace, line)
intercept_vector(X, Y, P, Q, U, V, R, S, Frac) :-
    S8 is S >> 8, R8 is R >> 8,
    fixmul(S8, P, D1), fixmul(R8, Q, D2), Den0 is D1 - D2, w32(Den0, Den),
    (   Den =:= 0 -> Frac = 0
    ;   A0 is U - X, w32(A0, A1), A is A1 >> 8, B0 is Y - V, w32(B0, B1), B is B1 >> 8,
        fixmul(A, S, N1), fixmul(B, R, N2), Num0 is N1 + N2, w32(Num0, Num),
        fixdiv(Num, Den, Frac)
    ).

add_intercept(Frac, Ref) :-
    nb_getval(numintercepts, N), N1 is N + 1, nb_setval(numintercepts, N1),
    nb_getval(icfrac, F), nb_getval(icref, R),
    nb_setarg(N1, F, Frac), nb_setarg(N1, R, Ref),
    ( N1 > 130 -> intercepts_overrun(N1, Frac, Ref) ; true ).

intercepts_overrun(N, Frac, Ref) :-
    Kind is Ref /\ 1,
    Low0 is Frac /\ 0xFFFF, ( Low0 >= 32768 -> Low is Low0 - 65536 ; Low = Low0 ),
    High0 is (Frac >> 16) /\ 0xFFFF, ( High0 >= 32768 -> High is High0 - 65536 ; High = High0 ),
    (   N =:= 131 -> nb_setval(openbottom, Kind)
    ;   N =:= 143 -> nb_setval(bulletslope, Kind)
    ;   N =:= 145 -> pstart_set(0, 3, Low), pstart_set(0, 4, High), pstart_set(0, 5, Kind), pstart_set(1, 1, 0)
    ;   N =:= 146 -> pstart_set(1, 4, Low), pstart_set(1, 5, High), pstart_set(2, 1, Kind), pstart_set(2, 2, 0)
    ;   N =:= 147 -> pstart_set(2, 5, Low), pstart_set(3, 1, High), pstart_set(3, 2, Kind), pstart_set(3, 3, 0)
    ;   N =:= 148 -> nb_setval(bmapwidth, Kind)
    ;   N =:= 149 -> nb_setval(bmaporgx, Frac), nb_setval(bmaporgy, Kind)
    ;   N =:= 150 -> nb_setval(bmapheight, Frac)
    ;   true ).

pstart_set(P, F, V) :-
    nb_getval(playerstarts, PS), P1 is P + 1, arg(P1, PS, MT),
    ( MT == none -> MT1 = mt(0,0,0,0,0) ; MT1 = MT ),
    MT1 =.. [mt|Args], nth1(F, Args, _, Rest), nth1(F, Args2, V, Rest), MT2 =.. [mt|Args2],
    nb_setarg(P1, PS, MT2).

% call Trav(Frac, Ref) by rising fraction; Trav fails to stop
traverse_intercepts(Trav, MaxFrac, Result) :-
    nb_getval(numintercepts, N),
    ti_loop(N, N, Trav, MaxFrac, Result).
ti_loop(0, _, _, _, true) :- !.
ti_loop(C, N, Trav, MaxFrac, Result) :-
    nb_getval(icfrac, F),
    ti_min(1, N, F, 2147483647, 0, Dist, In),
    (   Dist > MaxFrac -> Result = true
    ;   nb_getval(icref, R), arg(In, R, Ref),
        (   call(Trav, Dist, Ref)
        ->  nb_setarg(In, F, 2147483647), C1 is C - 1, ti_loop(C1, N, Trav, MaxFrac, Result)
        ;   Result = false )
    ).
ti_min(I, N, _, D, In, D, In) :- I > N, !.
ti_min(I, N, F, D0, In0, D, In) :-
    arg(I, F, Fr), I1 is I + 1,
    ( Fr < D0 -> ti_min(I1, N, F, Fr, I, D, In) ; ti_min(I1, N, F, D0, In0, D, In) ).

% ---------------------------------------------------------------- aiming and shooting

% aim_line_attack(+Src (term or 0), +Angle, +Distance, -Slope)
aim_line_attack(Src, Angle, Dist, Slope) :-
    angle_fine(Angle, FA),
    shooter_xyz(Src, SX, SY, SZ, SH, SId),
    nb_setval(shootthing, SId),
    D16 is Dist >> 16, fcos(FA, C), fsin(FA, S),
    X2 is SX + D16 * C, Y2 is SY + D16 * S,
    ShZ is SZ + (SH >> 1) + 524288, w32(ShZ, ShZ1), nb_setval(shootz, ShZ1),
    nb_setval(topslope, 40960), nb_setval(bottomslope, -40960),
    nb_setval(attackrange, Dist), nb_setval(linetarget, 0),
    path_traverse(SX, SY, X2, Y2, both, ptr_aim_traverse, _),
    ( nb_getval(linetarget, 0) -> Slope = 0 ; nb_getval(aimslope, Slope) ).

shooter_xyz(0, 0, 0, 0, 0, 0) :- !.
shooter_xyz(M, X, Y, Z, H, Id) :- get(M, m_x, X), get(M, m_y, Y), get(M, m_z, Z), get(M, m_height, H), get(M, k_id, Id).

ptr_aim_traverse(Frac, Ref) :-
    (   Ref /\ 1 =:= 1
    ->  LI is Ref >> 1, line(LI, Ln), get(Ln, l_flags, LF),
        LF /\ 4 =\= 0,
        line_opening(Ln),
        nb_getval(openbottom, OB), nb_getval(opentop, OT),
        OB < OT,
        nb_getval(attackrange, AR), fixmul(AR, Frac, Dist), nb_getval(shootz, SZ),
        get(Ln, l_back, BkI), get(Ln, l_front, FrI), sector(FrI, Fr),
        ( BkI >= 0 -> sector(BkI, Bk) ; Bk = 0 ),
        (   ( Bk == 0 ; get(Fr, s_floorh, FF), get(Bk, s_floorh, BF), FF =\= BF )
        ->  D1 is OB - SZ, w32(D1, D1a), fixdiv(D1a, Dist, Sl1),
            ( nb_getval(bottomslope, BS), Sl1 > BS -> nb_setval(bottomslope, Sl1) ; true )
        ;   true ),
        (   ( Bk == 0 ; get(Fr, s_ceilh, FC), get(Bk, s_ceilh, BC), FC =\= BC )
        ->  D2 is OT - SZ, w32(D2, D2a), fixdiv(D2a, Dist, Sl2),
            ( nb_getval(topslope, TS), Sl2 < TS -> nb_setval(topslope, Sl2) ; true )
        ;   true ),
        nb_getval(topslope, TS2), nb_getval(bottomslope, BS2),
        TS2 > BS2
    ;   Id is Ref >> 1, thinker(Id, Th),
        (   nb_getval(shootthing, Id) -> true
        ;   noflag(Th, shootable) -> true
        ;   nb_getval(attackrange, AR), fixmul(AR, Frac, Dist), nb_getval(shootz, SZ),
            get(Th, m_z, Z), get(Th, m_height, H),
            T0 is Z + H - SZ, w32(T0, T1), fixdiv(T1, Dist, TTS),
            nb_getval(bottomslope, BS), nb_getval(topslope, TS),
            (   TTS < BS -> true
            ;   B0 is Z - SZ, w32(B0, B1), fixdiv(B1, Dist, TBS),
                (   TBS > TS -> true
                ;   TTS1 is min(TTS, TS), TBS1 is max(TBS, BS),
                    AS is (TTS1 + TBS1) // 2, nb_setval(aimslope, AS),
                    nb_setval(linetarget, Id),
                    fail )
            )
        )
    ).

% line_attack(+Src, +Angle, +Dist, +Slope, +Damage)
line_attack(Src, Angle, Dist, Slope, Damage) :-
    angle_fine(Angle, FA),
    shooter_xyz(Src, SX, SY, SZ, SH, SId),
    nb_setval(shootthing, SId), nb_setval(la_damage, Damage),
    D16 is Dist >> 16, fcos(FA, C), fsin(FA, S),
    X2 is SX + D16 * C, Y2 is SY + D16 * S,
    ShZ is SZ + (SH >> 1) + 524288, w32(ShZ, ShZ1), nb_setval(shootz, ShZ1),
    nb_setval(attackrange, Dist), nb_setval(aimslope, Slope),
    path_traverse(SX, SY, X2, Y2, both, ptr_shoot_traverse, _).

ptr_shoot_traverse(Frac, Ref) :-
    (   Ref /\ 1 =:= 1
    ->  LI is Ref >> 1, line(LI, Ln),
        get(Ln, l_special, Sp),
        ( Sp =\= 0 -> nb_getval(shootthing, SId), ( SId =:= 0 -> Sh = 0 ; thinker(SId, Sh) ), shoot_special_line(Sh, LI) ; true ),
        get(Ln, l_flags, LF),
        (   LF /\ 4 =:= 0 -> shoot_hitline(Frac, Ln)
        ;   line_opening(Ln),
            nb_getval(attackrange, AR), fixmul(AR, Frac, Dist), nb_getval(shootz, SZ), nb_getval(aimslope, AS),
            nb_getval(openbottom, OB), nb_getval(opentop, OT),
            get(Ln, l_back, BkI), get(Ln, l_front, FrI), sector(FrI, Fr),
            (   BkI < 0
            ->  D1 is OB - SZ, w32(D1, D1a), fixdiv(D1a, Dist, Sl1),
                (   Sl1 > AS -> shoot_hitline(Frac, Ln)
                ;   D2 is OT - SZ, w32(D2, D2a), fixdiv(D2a, Dist, Sl2),
                    ( Sl2 < AS -> shoot_hitline(Frac, Ln) ; true ) )
            ;   sector(BkI, Bk),
                (   get(Fr, s_floorh, FF), get(Bk, s_floorh, BF), FF =\= BF,
                    D1 is OB - SZ, w32(D1, D1a), fixdiv(D1a, Dist, Sl1), Sl1 > AS
                ->  shoot_hitline(Frac, Ln)
                ;   get(Fr, s_ceilh, FC), get(Bk, s_ceilh, BC), FC =\= BC,
                    D2 is OT - SZ, w32(D2, D2a), fixdiv(D2a, Dist, Sl2), Sl2 < AS
                ->  shoot_hitline(Frac, Ln)
                ;   true )
            )
        )
    ;   Id is Ref >> 1, thinker(Id, Th),
        (   nb_getval(shootthing, Id) -> true
        ;   noflag(Th, shootable) -> true
        ;   nb_getval(attackrange, AR), fixmul(AR, Frac, Dist), nb_getval(shootz, SZ), nb_getval(aimslope, AS),
            get(Th, m_z, Z), get(Th, m_height, H),
            T0 is Z + H - SZ, w32(T0, T1), fixdiv(T1, Dist, TTS),
            (   TTS < AS -> true
            ;   B0 is Z - SZ, w32(B0, B1), fixdiv(B1, Dist, TBS),
                (   TBS > AS -> true
                ;   fixdiv(655360, AR, Sub), F2 is Frac - Sub, w32(F2, Fr2),
                    hit_point(Fr2, X, Y, HZ),
                    nb_getval(la_damage, Dm),
                    ( hasflag(Th, noblood) -> spawn_puff(X, Y, HZ) ; spawn_blood(X, Y, HZ, Dm) ),
                    ( Dm =\= 0 -> nb_getval(shootthing, SId), ( SId =:= 0 -> Sh = 0 ; thinker(SId, Sh) ),
                                  damage_mobj(Th, Sh, Sh, Dm) ; true ),
                    fail )
            )
        )
    ).

hit_point(Frac, X, Y, Z) :-
    nb_getval(trx, TX), nb_getval(try, TY), nb_getval(trdx, TDX), nb_getval(trdy, TDY),
    fixmul(TDX, Frac, A), fixmul(TDY, Frac, B), X0 is TX + A, Y0 is TY + B, w32(X0, X), w32(Y0, Y),
    nb_getval(attackrange, AR), nb_getval(aimslope, AS), nb_getval(shootz, SZ),
    fixmul(Frac, AR, C), fixmul(AS, C, D), Z0 is SZ + D, w32(Z0, Z).

shoot_hitline(Frac, Ln) :-
    nb_getval(attackrange, AR), fixdiv(262144, AR, Sub), F2 is Frac - Sub, w32(F2, Fr2),
    hit_point(Fr2, X, Y, Z),
    get(Ln, l_front, FrI), sector(FrI, Fr), get(Fr, s_ceilpic, CP), nb_getval(skyflatnum, Sky),
    (   CP =:= Sky,
        (   get(Fr, s_ceilh, CH), Z > CH -> true
        ;   get(Ln, l_back, BkI), BkI >= 0, sector(BkI, Bk), get(Bk, s_ceilpic, Sky) )
    ->  true
    ;   spawn_puff(X, Y, Z) ),
    fail.

% ---------------------------------------------------------------- using

use_lines(P) :-
    get(P, p_mo, Id), thinker(Id, M), nb_setval(usething, Id),
    get(M, m_angle, A), angle_fine(A, FA), get(M, m_x, X1), get(M, m_y, Y1),
    fcos(FA, C), fsin(FA, S), X2 is X1 + 64 * C, Y2 is Y1 + 64 * S,
    path_traverse(X1, Y1, X2, Y2, lines, ptr_use_traverse, _).

ptr_use_traverse(_Frac, Ref) :-
    LI is Ref >> 1, line(LI, Ln), get(Ln, l_special, Sp),
    nb_getval(usething, UId), thinker(UId, U),
    (   Sp =:= 0
    ->  line_opening(Ln), nb_getval(openrange, OR),
        ( OR =< 0 -> sfx_id(noway, Snd), start_sound_mo(U, Snd), fail ; true )
    ;   get(U, m_x, X), get(U, m_y, Y), point_on_line_side(X, Y, Ln, Side),
        use_special_line(U, LI, Side, _),
        fail
    ).

% ---------------------------------------------------------------- blasts

radius_attack(Spot, Source, Damage) :-
    Dist is Damage << 16,
    get(Spot, m_x, X), get(Spot, m_y, Y), nb_getval(bmaporgx, OX), nb_getval(bmaporgy, OY),
    cell_coord(Y + Dist, OY, YH), cell_coord(Y - Dist, OY, YL),
    cell_coord(X + Dist, OX, XH), cell_coord(X - Dist, OX, XL),
    get(Spot, k_id, SpId), ( Source == 0 -> SrcId = 0 ; get(Source, k_id, SrcId) ),
    nb_setval(bombspot, SpId), nb_setval(bombsource, SrcId), nb_setval(bombdamage, Damage),
    ra_rows(YL, YH, XL, XH).
ra_rows(Y, YH, _, _) :- Y > YH, !.
ra_rows(Y, YH, XL, XH) :- ra_cols(XL, XH, Y), Y1 is Y + 1, ra_rows(Y1, YH, XL, XH).
ra_cols(X, XH, _) :- X > XH, !.
ra_cols(X, XH, Y) :- block_things(X, Y, pit_radius_attack), X1 is X + 1, ra_cols(X1, XH, Y).

pit_radius_attack(Th) :-
    get(Th, m_flags, F), get(Th, m_type, T),
    (   F /\ 4 =:= 0 -> true
    ;   ( T =:= 21 ; T =:= 19 ) -> true
    ;   nb_getval(bombspot, SpId), thinker(SpId, Sp),
        get(Th, m_x, X), get(Th, m_y, Y), get(Sp, m_x, SX), get(Sp, m_y, SY),
        DX0 is X - SX, DY0 is Y - SY, w32(DX0, DX1), w32(DY0, DY1), abs32(DX1, DX), abs32(DY1, DY),
        D0 is max(DX, DY), get(Th, m_radius, R), D1 is (D0 - R), w32(D1, D2), D3 is D2 >> 16,
        D is max(0, D3),
        nb_getval(bombdamage, BD),
        (   D >= BD -> true
        ;   check_sight(Th, Sp)
        ->  nb_getval(bombsource, SrcId), ( SrcId =:= 0 -> Src = 0 ; thinker(SrcId, Src) ),
            Dm is BD - D, damage_mobj(Th, Sp, Src, Dm)
        ;   true )
    ).

% ---------------------------------------------------------------- sector height changes

% change_sector(+SectorIndex, +Crunch, -NoFit)
change_sector(SI, Crunch, NoFit) :-
    nb_setval(nofit, false), nb_setval(crushchange, Crunch),
    nb_getval(in_change_sector, Old), nb_setval(in_change_sector, true),
    sector(SI, Sec),
    get(Sec, s_bbleft, XL), get(Sec, s_bbright, XH), get(Sec, s_bbbottom, YL), get(Sec, s_bbtop, YH),
    cells_things(XL, XH, YL, YH, pit_change_sector),
    nb_setval(in_change_sector, Old),
    nb_getval(nofit, NoFit).

pit_change_sector(Th) :-
    (   thing_height_clip(Th) -> true
    ;   get(Th, m_health, H), H =< 0
    ->  set_mobj_state(Th, 895), clrflag(Th, solid), set(Th, m_height, 0), set(Th, m_radius, 0)
    ;   hasflag(Th, dropped) -> remove_mobj(Th)
    ;   noflag(Th, shootable) -> true
    ;   nb_setval(nofit, true),
        (   nb_getval(crushchange, true), nb_getval(leveltime, LT), LT /\ 3 =:= 0
        ->  damage_mobj(Th, 0, 0, 10),
            get(Th, m_x, X), get(Th, m_y, Y), get(Th, m_z, Z), get(Th, m_height, Ht),
            Z1 is Z + Ht // 2,
            spawn_mobj(X, Y, Z1, 38, Mo),
            p_spread(12, SX), set(Mo, m_momx, SX), p_spread(12, SY), set(Mo, m_momy, SY)
        ;   true )
    ).

thing_height_clip(Th) :-
    get(Th, m_z, Z), get(Th, m_floorz, FZ), ( Z =:= FZ -> OnFloor = true ; OnFloor = false ),
    get(Th, m_x, X), get(Th, m_y, Y),
    ( check_position(Th, X, Y) -> true ; true ),
    nb_getval(tmfloorz, TF), nb_getval(tmceilingz, TC),
    set(Th, m_floorz, TF), set(Th, m_ceilingz, TC),
    (   OnFloor == true -> set(Th, m_z, TF)
    ;   get(Th, m_z, Z1), get(Th, m_height, H), ( Z1 + H > TC -> Z2 is TC - H, set(Th, m_z, Z2) ; true ) ),
    get(Th, m_height, H2),
    TC - TF >= H2.

% ---------------------------------------------------------------- sight

check_sight(T1, T2) :-
    get(T1, m_sector, S1), get(T2, m_sector, S2),
    nb_getval(numsectors, NS), PN is S1 * NS + S2, ByteN is PN >> 3, Bit is 1 << (PN /\ 7),
    nb_getval(rejectmatrix, RM), BI is ByteN + 1,
    ( arg(BI, RM, Byte) -> true ; Byte = 0 ),
    Byte /\ Bit =:= 0,
    inc_validcount(_),
    get(T1, m_z, Z1), get(T1, m_height, H1), SZS is Z1 + H1 - (H1 >> 2),
    get(T2, m_z, Z2), get(T2, m_height, H2),
    TS is Z2 + H2 - SZS, BS is Z2 - SZS,
    nb_setval(s_zstart, SZS), nb_setval(s_top, TS), nb_setval(s_bottom, BS),
    get(T1, m_x, X1), get(T1, m_y, Y1), get(T2, m_x, X2), get(T2, m_y, Y2),
    DX0 is X2 - X1, DY0 is Y2 - Y1, w32(DX0, DX), w32(DY0, DY),
    nb_setval(s_tr, tr(X1, Y1, DX, DY, X2, Y2)),
    nb_getval(numnodes, NN), Root is NN - 1,
    cross_bsp_node(Root).

cross_bsp_node(N) :-
    (   N < 0 -> cross_subsector(0)
    ;   N /\ 0x8000 =\= 0 -> SS is N /\ 0x7FFF, cross_subsector(SS)
    ;   node(N, Nd), nb_getval(s_tr, tr(X1, Y1, _, _, X2, Y2)),
        get(Nd, n_x, NX), get(Nd, n_y, NY), get(Nd, n_dx, NDX), get(Nd, n_dy, NDY),
        divline_side(X1, Y1, NX, NY, NDX, NDY, S0), ( S0 =:= 2 -> Side = 0 ; Side = S0 ),
        ( Side =:= 0 -> get(Nd, n_right, C1), get(Nd, n_left, C2) ; get(Nd, n_left, C1), get(Nd, n_right, C2) ),
        cross_bsp_node(C1),
        (   divline_side(X2, Y2, NX, NY, NDX, NDY, Side) -> true
        ;   cross_bsp_node(C2) )
    ).

% P_DivlineSide: 0 front, 1 back, 2 on
divline_side(X, Y, LX, LY, DX, DY, S) :-
    (   DX =:= 0
    ->  ( X =:= LX -> S = 2 ; X =< LX -> (DY > 0 -> S = 1 ; S = 0) ; (DY < 0 -> S = 1 ; S = 0) )
    ;   DY =:= 0
    ->  ( X =:= LY -> S = 2 ; Y =< LY -> (DX < 0 -> S = 1 ; S = 0) ; (DX > 0 -> S = 1 ; S = 0) )
    ;   PX0 is X - LX, PY0 is Y - LY, w32(PX0, PX), w32(PY0, PY),
        L0 is (DY >> 16) * (PX >> 16), R0 is (PY >> 16) * (DX >> 16),
        w32(L0, L), w32(R0, R),
        ( R < L -> S = 0 ; L =:= R -> S = 2 ; S = 1 )
    ).

cross_subsector(SSI) :-
    subsector(SSI, SS), get(SS, u_numlines, NL), get(SS, u_firstline, FL),
    nb_getval(validcount, VC),
    cross_segs(NL, FL, VC).

cross_segs(0, _, _) :- !.
cross_segs(C, SI, VC) :-
    seg(SI, Sg), get(Sg, g_line, LI), line(LI, Ln),
    SI1 is SI + 1, C1 is C - 1,
    (   get(Ln, l_validcount, VC) -> cross_segs(C1, SI1, VC)
    ;   set(Ln, l_validcount, VC),
        nb_getval(s_tr, tr(TX, TY, TDX, TDY, X2, Y2)),
        get(Ln, l_v1x, V1X), get(Ln, l_v1y, V1Y), get(Ln, l_v2x, V2X), get(Ln, l_v2y, V2Y),
        divline_side(V1X, V1Y, TX, TY, TDX, TDY, S1), divline_side(V2X, V2Y, TX, TY, TDX, TDY, S2),
        (   S1 =:= S2 -> cross_segs(C1, SI1, VC)
        ;   LDX0 is V2X - V1X, LDY0 is V2Y - V1Y, w32(LDX0, LDX), w32(LDY0, LDY),
            divline_side(TX, TY, V1X, V1Y, LDX, LDY, S3), divline_side(X2, Y2, V1X, V1Y, LDX, LDY, S4),
            (   S3 =:= S4 -> cross_segs(C1, SI1, VC)
            ;   get(Ln, l_flags, LF), LF /\ 4 =\= 0,
                get(Ln, l_back, LBk), LBk >= 0, get(Sg, g_back, BkI),
                get(Sg, g_front, FrI), sector(FrI, Fr), sector(BkI, Bk),
                get(Fr, s_floorh, FF), get(Bk, s_floorh, BF), get(Fr, s_ceilh, FC), get(Bk, s_ceilh, BC),
                (   FF =:= BF, FC =:= BC -> cross_segs(C1, SI1, VC)
                ;   OT is min(FC, BC), OB is max(FF, BF),
                    OB < OT,
                    intercept_vector(TX, TY, TDX, TDY, V1X, V1Y, LDX, LDY, Frac),
                    nb_getval(s_zstart, SZ),
                    (   FF =\= BF -> D1 is OB - SZ, w32(D1, D1a), fixdiv(D1a, Frac, Sl1),
                        ( nb_getval(s_bottom, SB), Sl1 > SB -> nb_setval(s_bottom, Sl1) ; true )
                    ;   true ),
                    (   FC =\= BC -> D2 is OT - SZ, w32(D2, D2a), fixdiv(D2a, Frac, Sl2),
                        ( nb_getval(s_top, ST), Sl2 < ST -> nb_setval(s_top, Sl2) ; true )
                    ;   true ),
                    nb_getval(s_top, ST2), nb_getval(s_bottom, SB2),
                    ST2 > SB2,
                    cross_segs(C1, SI1, VC)
                )
            )
        )
    ).
