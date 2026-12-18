% Thinkers, objects, states, movement (chapter 04).

% ---------------------------------------------------------------- thinkers

init_thinkers :-
    functor(T, thinkers, 262144), nb_setval(thinkers, T),
    nb_setval(thinkers_size, 262144),
    nb_setval(th_first, 0), nb_setval(th_last, 0), nb_setval(th_nextid, 1).

% add_thinker(+Term, -Stored): Stored is the record kept in the table
add_thinker(T0, T) :-
    nb_getval(th_nextid, Id), Id1 is Id + 1, nb_setval(th_nextid, Id1),
    nb_getval(thinkers_size, Sz),
    ( Id > Sz -> grow_thinkers(Sz) ; true ),
    nb_setarg(4, T0, Id),
    nb_getval(th_last, Last),
    nb_setarg(2, T0, Last), nb_setarg(1, T0, 0),
    nb_getval(thinkers, Tab), nb_setarg(Id, Tab, T0), arg(Id, Tab, T),
    ( Last =:= 0 -> nb_setval(th_first, Id) ; arg(Last, Tab, LT), nb_setarg(1, LT, Id) ),
    nb_setval(th_last, Id).

grow_thinkers(Sz) :-
    Sz2 is Sz * 2, nb_getval(thinkers, Old), functor(New, thinkers, Sz2),
    forall(between(1, Sz, I), ( arg(I, Old, X), nb_linkarg(I, New, X) )),
    forall(( between(1, Sz2, I), arg(I, New, V), var(V) ), nb_setarg(I, New, 0)),
    nb_linkval(thinkers, New), nb_setval(thinkers_size, Sz2).

remove_thinker(T) :- nb_setarg(3, T, 1).

removed(T) :- arg(3, T, 1).

% run all thinkers in order of creation
run_thinkers :-
    nb_getval(th_first, F), run_thinkers(F).
run_thinkers(0) :- !.
run_thinkers(Id) :-
    thinker(Id, T),
    (   arg(3, T, 1)
    ->  unlink_thinker(T), arg(1, T, Next)
    ;   think(T), arg(1, T, Next)
    ),
    run_thinkers(Next).

unlink_thinker(T) :-
    arg(1, T, N), arg(2, T, P),
    ( N =:= 0 -> nb_setval(th_last, P) ; thinker(N, NT), nb_setarg(2, NT, P) ),
    ( P =:= 0 -> nb_setval(th_first, N) ; thinker(P, PT), nb_setarg(1, PT, N) ).

think(T) :- functor(T, K, _), think(K, T).
think(mo, T) :- !, mobj_thinker(T).
think(dr, T) :- !, t_vertical_door(T).
think(fl, T) :- !, t_move_floor(T).
think(ce, T) :- !, ( arg(14, T, 1) -> t_move_ceiling(T) ; true ).
think(pl, T) :- !, ( arg(16, T, 1) -> t_plat_raise(T) ; true ).
think(lf, T) :- !, t_fire_flicker(T).
think(lb, T) :- !, t_light_flash(T).
think(ls, T) :- !, t_strobe_flash(T).
think(lg, T) :- !, t_glow(T).

% iterate over live objects in order of creation: for_each_mobj(Goal) calls Goal(MobjTerm)
for_each_mobj(G) :- nb_getval(th_first, F), fem(F, G).
fem(0, _) :- !.
fem(Id, G) :- thinker(Id, T),
    ( functor(T, mo, _), arg(3, T, 0) -> call(G, T) ; true ),
    arg(1, T, N), fem(N, G).

% mobj by id; 0 = none
mobj(Id, T) :- Id > 0, thinker(Id, T).

% ---------------------------------------------------------------- linking

point_in_subsector(X, Y, SS) :-
    nb_getval(numnodes, NN),
    ( NN =:= 0 -> SS = 0 ; Root is NN - 1, pis_walk(Root, X, Y, SS) ).
pis_walk(N, X, Y, SS) :-
    ( N /\ 0x8000 =\= 0 -> SS is N /\ 0x7FFF
    ; node(N, Nd), r_point_on_side(X, Y, Nd, Side),
      ( Side =:= 0 -> get(Nd, n_right, C) ; get(Nd, n_left, C) ),
      pis_walk(C, X, Y, SS) ).

% R_PointOnSide (05 §1.3)
r_point_on_side(X, Y, Nd, S) :-
    get(Nd, n_x, NX), get(Nd, n_y, NY), get(Nd, n_dx, DX), get(Nd, n_dy, DY),
    (   DX =:= 0 -> ( X =< NX -> (DY > 0 -> S = 1 ; S = 0) ; (DY < 0 -> S = 1 ; S = 0) )
    ;   DY =:= 0 -> ( Y =< NY -> (DX < 0 -> S = 1 ; S = 0) ; (DX > 0 -> S = 1 ; S = 0) )
    ;   PX is ((X - NX + 0x80000000) /\ 0xFFFFFFFF) - 0x80000000,
        PY is ((Y - NY + 0x80000000) /\ 0xFFFFFFFF) - 0x80000000,
        (   (DY xor DX xor PX xor PY) < 0
        ->  ( (DY xor PX) < 0 -> S = 1 ; S = 0 )
        ;   DY16 is DY >> 16, DX16 is DX >> 16,
            fixmul(DY16, PX, L), fixmul(PY, DX16, R),
            ( R < L -> S = 0 ; S = 1 )
        )
    ).

sector_at(X, Y, Sec) :- point_in_subsector(X, Y, SS), subsector(SS, S), get(S, u_sector, Sec).

set_thing_position(M) :-
    get(M, m_x, X), get(M, m_y, Y),
    point_in_subsector(X, Y, SS), set(M, m_subsector, SS),
    subsector(SS, SSt), get(SSt, u_sector, SecI), set(M, m_sector, SecI),
    get(M, k_id, Id), get(M, m_flags, F),
    (   F /\ 8 =:= 0
    ->  sector(SecI, Sec), get(Sec, s_thinglist, H),
        set(M, m_sprev, 0), set(M, m_snext, H),
        ( H =\= 0 -> thinker(H, HT), set(HT, m_sprev, Id) ; true ),
        set(Sec, s_thinglist, Id)
    ;   true ),
    (   F /\ 16 =:= 0
    ->  cell_of(X, Y, Cell),
        (   Cell >= 0
        ->  nb_getval(blocklinks, BL), C1 is Cell + 1, arg(C1, BL, H2),
            set(M, m_bprev, 0), set(M, m_bnext, H2),
            ( H2 =\= 0 -> thinker(H2, HT2), set(HT2, m_bprev, Id) ; true ),
            nb_setarg(C1, BL, Id)
        ;   set(M, m_bprev, 0), set(M, m_bnext, 0) )
    ;   true ).

% cell index of a position, -1 if outside the grid
cell_of(X, Y, Cell) :-
    nb_getval(bmaporgx, OX), nb_getval(bmaporgy, OY),
    BX is ((((X - OX) + 0x80000000) /\ 0xFFFFFFFF) - 0x80000000) >> 23,
    BY is ((((Y - OY) + 0x80000000) /\ 0xFFFFFFFF) - 0x80000000) >> 23,
    nb_getval(bmapwidth, W), nb_getval(bmapheight, H),
    ( BX >= 0, BX < W, BY >= 0, BY < H -> Cell is BY * W + BX ; Cell = -1 ).

unset_thing_position(M) :-
    get(M, m_flags, F),
    (   F /\ 8 =:= 0
    ->  get(M, m_snext, SN), get(M, m_sprev, SP),
        ( SN =\= 0 -> thinker(SN, SNT), set(SNT, m_sprev, SP) ; true ),
        (   SP =\= 0 -> thinker(SP, SPT), set(SPT, m_snext, SN)
        ;   get(M, m_sector, SecI), sector(SecI, Sec), set(Sec, s_thinglist, SN) )
    ;   true ),
    (   F /\ 16 =:= 0
    ->  get(M, m_bnext, BN), get(M, m_bprev, BP),
        ( BN =\= 0 -> thinker(BN, BNT), set(BNT, m_bprev, BP) ; true ),
        (   BP =\= 0 -> thinker(BP, BPT), set(BPT, m_bnext, BN)
        ;   get(M, m_x, X), get(M, m_y, Y), cell_of(X, Y, Cell),
            ( Cell >= 0 -> nb_getval(blocklinks, BL), C1 is Cell + 1, nb_setarg(C1, BL, BN) ; true ) )
    ;   true ).

% ---------------------------------------------------------------- spawning

% spawn_mobj(+X, +Y, +Z (int | onfloor | onceiling), +Type, -M)
spawn_mobj(X, Y, Z, Type, M) :-
    new_record(mo, M0),
    minfo(Type, radius, R), minfo(Type, height, H), minfo(Type, flags, F),
    minfo(Type, spawnhealth, HP), minfo(Type, reactiontime, RT),
    set(M0, m_type, Type), set(M0, m_x, X), set(M0, m_y, Y),
    set(M0, m_radius, R), set(M0, m_height, H), set(M0, m_flags, F), set(M0, m_health, HP),
    ( gv(gameskill, 4) -> true ; set(M0, m_reactiontime, RT) ),
    p_random(Rn), LL is Rn mod 4, set(M0, m_lastlook, LL),
    minfo(Type, spawnstate, S), set(M0, m_state, S),
    stinfo(S, tics, Ti), stinfo(S, sprite, Sp), stinfo(S, frame, Fr),
    set(M0, m_tics, Ti), set(M0, m_sprite, Sp), set(M0, m_frame, Fr),
    set(M0, m_movedir, 0),
    add_thinker(M0, M),
    set_thing_position(M),
    get(M, m_sector, SecI), sector(SecI, Sec), get(Sec, s_floorh, FZ), get(Sec, s_ceilh, CZ),
    set(M, m_floorz, FZ), set(M, m_ceilingz, CZ),
    (   Z == onfloor -> set(M, m_z, FZ)
    ;   Z == onceiling -> Z1 is CZ - H, set(M, m_z, Z1)
    ;   set(M, m_z, Z) ).

remove_mobj(M) :-
    get(M, m_flags, F),
    (   F /\ 1 =\= 0, F /\ 131072 =:= 0, get(M, m_type, T), T =\= 56, T =\= 58
    ->  item_respawn_queue_add(M)
    ;   true ),
    unset_thing_position(M),
    get(M, k_id, Id), stop_sound(Id),
    remove_thinker(M).

item_respawn_queue_add(M) :-
    nb_getval(iquehead, H), nb_getval(iquetail, Tl), nb_getval(iquearr, Q),
    get(M, m_spx, X), get(M, m_spy, Y), get(M, m_spangle, A), get(M, m_sptype, T), get(M, m_spoptions, O),
    nb_getval(leveltime, LT),
    H1 is H + 1, nb_setarg(H1, Q, iq(X, Y, A, T, O, LT)),
    H2 is (H + 1) /\ 127, nb_setval(iquehead, H2),
    ( H2 =:= Tl -> T2 is (Tl + 1) /\ 127, nb_setval(iquetail, T2) ; true ).

init_item_queue :-
    functor(Q, iq, 128), forall(between(1,128,I), nb_setarg(I, Q, 0)),
    nb_setval(iquearr, Q), nb_setval(iquehead, 0), nb_setval(iquetail, 0).

respawn_specials :-
    (   gv(deathmatch, 2), nb_getval(iquehead, H), nb_getval(iquetail, Tl), H =\= Tl,
        nb_getval(iquearr, Q), Tl1 is Tl + 1, arg(Tl1, Q, iq(X0, Y0, A, T, O, Time)),
        nb_getval(leveltime, LT), LT - Time >= 1050
    ->  X is X0 << 16, Y is Y0 << 16,
        sector_at(X, Y, SecI), sector(SecI, Sec), get(Sec, s_floorh, FH),
        spawn_mobj(X, Y, FH, 40, Fog), sfx_id(itmbk, S1), start_sound_mo(Fog, S1),
        ( doomednum_type(T, Type) -> true ; fatalf("P_RespawnSpecials: Failed to find mobj type with doomednum ~w", [T]) ),
        minfo(Type, flags, IF),
        ( IF /\ 256 =\= 0 -> Z = onceiling ; Z = onfloor ),
        spawn_mobj(X, Y, Z, Type, Mo),
        set_spawnpoint(Mo, X0, Y0, A, T, O),
        angle_from_mapthing(A, Ang), set(Mo, m_angle, Ang),
        T2 is (Tl + 1) /\ 127, nb_setval(iquetail, T2)
    ;   true ).

set_spawnpoint(M, X, Y, A, T, O) :-
    set(M, m_spx, X), set(M, m_spy, Y), set(M, m_spangle, A), set(M, m_sptype, T), set(M, m_spoptions, O).

angle_from_mapthing(A, Ang) :- Ang is (0x20000000 * (A // 45)) /\ 0xFFFFFFFF.

% ---------------------------------------------------------------- states

% set_mobj_state(+M, +State, -Alive): Alive = true/false
set_mobj_state(M, S, Alive) :- sms(M, S, Alive, 0).
sms(M, S, Alive, N) :-
    (   S =:= 0
    ->  set(M, m_state, 0), remove_mobj(M), Alive = false
    ;   N > 100000 -> fatal('endless chain of zero-duration states')
    ;   nb_getval(stinfos, A), S1 is S + 1, arg(S1, A, st(Spr, Fr, Ti, Ac, Nx, _, _)),
        set(M, m_state, S), set(M, m_tics, Ti), set(M, m_sprite, Spr), set(M, m_frame, Fr),
        ( Ac == none -> true ; action(Ac, M) ),
        get(M, m_tics, T2),
        (   T2 =:= 0 -> N1 is N + 1, sms(M, Nx, Alive, N1)
        ;   Alive = true )
    ).
set_mobj_state(M, S) :- set_mobj_state(M, S, _).

% ---------------------------------------------------------------- mobj thinker

mobj_thinker(M) :-
    get(M, m_momx, MX), get(M, m_momy, MY), get(M, m_flags, F),
    (   ( MX =\= 0 ; MY =\= 0 ; F /\ 16777216 =\= 0 )
    ->  xy_movement(M)
    ;   true ),
    (   removed(M) -> true
    ;   get(M, m_z, Z), get(M, m_floorz, FZ), get(M, m_momz, MZ),
        ( ( Z =\= FZ ; MZ =\= 0 ) -> z_movement(M) ; true ),
        (   removed(M) -> true
        ;   get(M, m_tics, T),
            (   T =\= -1
            ->  T1 is T - 1, set(M, m_tics, T1),
                ( T1 =:= 0 -> get(M, m_state, S), stinfo(S, next, NS), set_mobj_state(M, NS) ; true )
            ;   get(M, m_flags, F2),
                (   F2 /\ 4194304 =\= 0, gv(respawnmonsters, true)
                ->  get(M, m_movecount, MC), MC1 is MC + 1, set(M, m_movecount, MC1),
                    (   MC1 >= 420, gv(leveltime, LT), LT /\ 31 =:= 0
                    ->  p_random(R), ( R =< 4 -> nightmare_respawn(M) ; true )
                    ;   true )
                ;   true )
            )
        )
    ).

nightmare_respawn(M) :-
    get(M, m_spx, SX), get(M, m_spy, SY), X is SX << 16, Y is SY << 16,
    (   check_position(M, X, Y)
    ->  get(M, m_x, MX), get(M, m_y, MY), get(M, m_sector, MS), sector(MS, MSec), get(MSec, s_floorh, MF),
        spawn_mobj(MX, MY, MF, 39, F1), sfx_id(telept, Snd), start_sound_mo(F1, Snd),
        sector_at(X, Y, S2), sector(S2, Sec2), get(Sec2, s_floorh, F2H),
        spawn_mobj(X, Y, F2H, 39, F2), start_sound_mo(F2, Snd),
        get(M, m_type, Type), minfo(Type, flags, IF),
        ( IF /\ 256 =\= 0 -> Z = onceiling ; Z = onfloor ),
        spawn_mobj(X, Y, Z, Type, Mo),
        get(M, m_spangle, A), get(M, m_sptype, T), get(M, m_spoptions, O),
        set_spawnpoint(Mo, SX, SY, A, T, O),
        angle_from_mapthing(A, Ang), set(Mo, m_angle, Ang),
        ( O /\ 8 =\= 0 -> addflag(Mo, ambush) ; true ),
        set(Mo, m_reactiontime, 18),
        remove_mobj(M)
    ;   true ).

xy_movement(M) :-
    get(M, m_momx, MX0), get(M, m_momy, MY0),
    (   MX0 =:= 0, MY0 =:= 0
    ->  ( hasflag(M, skullfly)
        -> clrflag(M, skullfly), set(M, m_momx, 0), set(M, m_momy, 0), set(M, m_momz, 0),
           get(M, m_type, T), minfo(T, spawnstate, SS), set_mobj_state(M, SS)
        ; true )
    ;   get(M, m_player, PN),
        MX is max(-1966080, min(1966080, MX0)), MY is max(-1966080, min(1966080, MY0)),
        set(M, m_momx, MX), set(M, m_momy, MY),
        xy_steps(M, MX, MY, PN, Result),
        (   Result == removed -> true
        ;   xy_friction(M, PN) )
    ).

xy_steps(M, XM, YM, PN, Result) :-
    get(M, m_x, X), get(M, m_y, Y),
    (   ( XM > 983040 ; YM > 983040 )
    ->  TX0 is X + XM // 2, TY0 is Y + YM // 2, XM1 is XM >> 1, YM1 is YM >> 1
    ;   TX0 is X + XM, TY0 is Y + YM, XM1 = 0, YM1 = 0 ),
    w32(TX0, TX), w32(TY0, TY),
    (   try_move(M, TX, TY) -> R1 = ok
    ;   PN =\= 0 -> slide_move(M), R1 = ok
    ;   hasflag(M, missile)
    ->  (   gv(ceilingline, CL), CL >= 0, line(CL, Ln), get(Ln, l_back, BS), BS >= 0,
            sector(BS, BSec), get(BSec, s_ceilpic, CP), gv(skyflatnum, CP)
        ->  remove_mobj(M), R1 = removed
        ;   explode_missile(M), R1 = ok )
    ;   set(M, m_momx, 0), set(M, m_momy, 0), R1 = ok
    ),
    (   R1 == removed -> Result = removed
    ;   ( XM1 =\= 0 ; YM1 =\= 0 ) -> xy_steps(M, XM1, YM1, PN, Result)
    ;   Result = ok ).

xy_friction(M, PN) :-
    (   PN =\= 0, player_of(PN, P), get(P, p_cheats, Ch), Ch /\ 4 =\= 0
    ->  set(M, m_momx, 0), set(M, m_momy, 0)
    ;   get(M, m_flags, F), F /\ (65536 \/ 16777216) =\= 0 -> true
    ;   get(M, m_z, Z), get(M, m_floorz, FZ), Z > FZ -> true
    ;   get(M, m_flags, F2), F2 /\ 1048576 =\= 0,
        get(M, m_momx, MX), get(M, m_momy, MY),
        ( MX > 16384 ; MX < -16384 ; MY > 16384 ; MY < -16384 ),
        get(M, m_sector, SI), sector(SI, Sec), get(Sec, s_floorh, SF), get(M, m_floorz, FZ2), FZ2 =\= SF
    ->  true
    ;   get(M, m_momx, MX), get(M, m_momy, MY),
        (   MX > -4096, MX < 4096, MY > -4096, MY < 4096,
            ( PN =:= 0 -> true ; player_of(PN, P2), get(P2, p_fwd, Fw), get(P2, p_side, Sd), Fw =:= 0, Sd =:= 0 )
        ->  (   PN =\= 0, player_of(PN, P3), get(P3, p_mo, BodyId), mobj(BodyId, Body),
                get(Body, m_state, BS), BS >= 150, BS =< 153
            ->  set_mobj_state(Body, 149)
            ;   true ),
            set(M, m_momx, 0), set(M, m_momy, 0)
        ;   fixmul(MX, 0xE800, NX), fixmul(MY, 0xE800, NY),
            set(M, m_momx, NX), set(M, m_momy, NY) )
    ).

% player record from m_player value (playernum + 1)
player_of(PN, P) :- I is PN - 1, player(I, P).

z_movement(M) :-
    get(M, m_player, PN), get(M, m_z, Z0), get(M, m_floorz, FZ0),
    (   PN =\= 0, Z0 < FZ0
    ->  player_of(PN, P), get(P, p_viewheight, VH), VH1 is VH - (FZ0 - Z0), set(P, p_viewheight, VH1),
        DV is (2686976 - VH1) >> 3, set(P, p_deltaview, DV)
    ;   true ),
    get(M, m_momz, MZ), Z1a is Z0 + MZ, w32(Z1a, Z1), set(M, m_z, Z1),
    get(M, m_flags, F),
    (   F /\ 16384 =\= 0, get(M, m_target, TId), TId =\= 0, F /\ (16777216 \/ 2097152) =:= 0
    ->  mobj(TId, Tg), get(Tg, m_x, TX), get(Tg, m_y, TY), get(Tg, m_z, TZ),
        get(M, m_x, X), get(M, m_y, Y), get(M, m_height, H),
        DX is X - TX, DY is Y - TY, w32(DX, DX1), w32(DY, DY1), approx_distance(DX1, DY1, Dist),
        Delta is TZ + (H >> 1) - Z1,
        (   Delta < 0, Dist < -(Delta * 3) -> Z2 is Z1 - 262144, set(M, m_z, Z2)
        ;   Delta > 0, Dist < Delta * 3 -> Z2 is Z1 + 262144, set(M, m_z, Z2)
        ;   true )
    ;   true ),
    get(M, m_z, Z3), get(M, m_floorz, FZ),
    (   Z3 =< FZ
    ->  ( gv(gameversion, ultimate), hasflag(M, skullfly) -> get(M, m_momz, MZa), MZb is -MZa, set(M, m_momz, MZb) ; true ),
        get(M, m_momz, MZ2),
        (   MZ2 < 0
        ->  (   PN =\= 0, MZ2 < -524288
            ->  player_of(PN, P4), DV4 is MZ2 >> 3, set(P4, p_deltaview, DV4),
                sfx_id(oof, Oof), start_sound_mo(M, Oof)
            ;   true ),
            set(M, m_momz, 0)
        ;   true ),
        set(M, m_z, FZ),
        ( \+ gv(gameversion, ultimate), hasflag(M, skullfly) -> get(M, m_momz, MZc), MZd is -MZc, set(M, m_momz, MZd) ; true ),
        (   hasflag(M, missile), noflag(M, noclip)
        ->  explode_missile(M), Done = true
        ;   Done = false )
    ;   (   noflag(M, nogravity)
        ->  get(M, m_momz, MZ3), ( MZ3 =:= 0 -> MZ4 = -131072 ; MZ4 is MZ3 - 65536 ), set(M, m_momz, MZ4)
        ;   true ),
        Done = false
    ),
    (   Done == true -> true
    ;   get(M, m_z, Z5), get(M, m_height, H5), get(M, m_ceilingz, CZ),
        (   Z5 + H5 > CZ
        ->  get(M, m_momz, MZ5), ( MZ5 > 0 -> set(M, m_momz, 0) ; true ),
            Z6 is CZ - H5, set(M, m_z, Z6),
            ( hasflag(M, skullfly) -> get(M, m_momz, MZ6), MZ7 is -MZ6, set(M, m_momz, MZ7) ; true ),
            ( hasflag(M, missile), noflag(M, noclip) -> explode_missile(M) ; true )
        ;   true )
    ).

% ---------------------------------------------------------------- map things

spawn_map_things :-
    nb_getval(mapthings, Ts),
    ( gv(gamemode, commercial) -> Doom2 = true ; Doom2 = false ),
    smt(Ts, Doom2).
smt([], _).
smt([mt(X,Y,A,T,O)|Ts], Doom2) :-
    (   Doom2 == false, memberchk(T, [68,64,88,89,69,67,71,65,66,84])
    ->  true
    ;   spawn_map_thing(X, Y, A, T, O), smt(Ts, Doom2) ).

spawn_map_thing(X, Y, A, T, O) :-
    (   T =:= 11
    ->  nb_getval(dmstarts, DS), length(DS, NDS),
        ( NDS < 10 -> append(DS, [mt(X,Y,A,T,O)], DS1), nb_setval(dmstarts, DS1) ; true )
    ;   T =< 0 -> true
    ;   T =< 4
    ->  PI is T - 1, nb_getval(playerstarts, PS), PI1 is PI + 1, nb_setarg(PI1, PS, mt(X,Y,A,T,O)),
        ( gv(deathmatch, 0) -> spawn_player(mt(X,Y,A,T,O)) ; true )
    ;   O /\ 16 =\= 0, gv(netgame, false) -> true
    ;   gv(gameskill, Sk),
        ( Sk =:= 0 -> Bit = 1 ; Sk =:= 4 -> Bit = 4 ; Sk < 0 -> Bit is 1 << 30 ; Bit is 1 << (Sk - 1) ),
        O /\ Bit =:= 0 -> true
    ;   ( doomednum_type(T, Type) -> true ; fatalf("P_SpawnMapThing: Unknown type ~w at (~w, ~w)", [T, X, Y]) ),
        minfo(Type, flags, IF),
        (   \+ gv(deathmatch, 0), IF /\ 33554432 =\= 0 -> true
        ;   gv(nomonsters, true), ( Type =:= 18 ; IF /\ 4194304 =\= 0 ) -> true
        ;   ( IF /\ 256 =\= 0 -> Z = onceiling ; Z = onfloor ),
            FX is X << 16, FY is Y << 16,
            spawn_mobj(FX, FY, Z, Type, M),
            set_spawnpoint(M, X, Y, A, T, O),
            get(M, m_tics, Ti), ( Ti > 0 -> p_random(R), Ti1 is 1 + R mod Ti, set(M, m_tics, Ti1) ; true ),
            get(M, m_flags, F),
            ( F /\ 4194304 =\= 0 -> gv(totalkills, TK), TK1 is TK + 1, sv(totalkills, TK1) ; true ),
            ( F /\ 8388608 =\= 0 -> gv(totalitems, TI), TI1 is TI + 1, sv(totalitems, TI1) ; true ),
            angle_from_mapthing(A, Ang), set(M, m_angle, Ang),
            ( O /\ 8 =\= 0 -> addflag(M, ambush) ; true )
        )
    ).

spawn_player(mt(X, Y, A, T, _O)) :-
    PI is T - 1,
    (   player(PI, P), get(P, p_ingame, 1)
    ->  ( get(P, p_state, 2) -> player_reborn(PI) ; true ),
        FX is X << 16, FY is Y << 16,
        spawn_mobj(FX, FY, onfloor, 0, M),
        ( T > 1 -> get(M, m_flags, F), F1 is F \/ (PI << 26), set(M, m_flags, F1) ; true ),
        angle_from_mapthing(A, Ang), set(M, m_angle, Ang),
        PN is PI + 1, set(M, m_player, PN),
        get(P, p_health, H), set(M, m_health, H),
        get(M, k_id, Id), set(P, p_mo, Id),
        set(P, p_state, 0), set(P, p_refire, 0), set(P, p_message, 0),
        set(P, p_damagecount, 0), set(P, p_bonuscount, 0), set(P, p_extralight, 0),
        set(P, p_fixedcolormap, 0), set(P, p_viewheight, 2686976),
        setup_psprites(P),
        ( gv(deathmatch, 0) -> true ; forall(between(0,5,K), seta(P, p_cards, K, 1)) ),
        ( gv(consoleplayer, PI) -> st_start, hu_start ; true )
    ;   true ).

player_reborn(PI) :-
    player(PI, P),
    findall(V, (between(0,3,K), geta(P, p_frags, K, V)), Frags),
    get(P, p_kills, K1), get(P, p_items, I1), get(P, p_secrets, S1),
    get(P, p_ingame, IG),
    functor(P, _, A), forall(between(1, A, J), nb_setarg(J, P, 0)),
    forall(nth0(K, Frags, V), seta(P, p_frags, K, V)),
    set(P, p_kills, K1), set(P, p_items, I1), set(P, p_secrets, S1), set(P, p_ingame, IG),
    set(P, p_usedown, 1), set(P, p_attackdown, 1), set(P, p_state, 0),
    gv(initial_health, IH), set(P, p_health, IH),
    set(P, p_ready, 1), set(P, p_pending, 1),
    seta(P, p_owned, 0, 1), seta(P, p_owned, 1, 1),
    gv(initial_bullets, IB), seta(P, p_ammo, 0, IB),
    seta(P, p_maxammo, 0, 200), seta(P, p_maxammo, 1, 50), seta(P, p_maxammo, 2, 300), seta(P, p_maxammo, 3, 50),
    set(P, p_ps0state, 0), set(P, p_ps1state, 0).

% ---------------------------------------------------------------- puffs, blood, missiles

spawn_puff(X, Y, Z0) :-
    p_spread(10, D), Z1 is Z0 + D, w32(Z1, Z),
    spawn_mobj(X, Y, Z, 37, Th),
    set(Th, m_momz, 65536),
    p_random(R), get(Th, m_tics, T), T1 is max(1, T - (R /\ 3)), set(Th, m_tics, T1),
    ( gv(attackrange, 4194304) -> set_mobj_state(Th, 95) ; true ).

spawn_blood(X, Y, Z0, Damage) :-
    p_spread(10, D), Z1 is Z0 + D, w32(Z1, Z),
    spawn_mobj(X, Y, Z, 38, Th),
    set(Th, m_momz, 131072),
    p_random(R), get(Th, m_tics, T), T1 is max(1, T - (R /\ 3)), set(Th, m_tics, T1),
    (   Damage =< 12, Damage >= 9 -> set_mobj_state(Th, 91)
    ;   Damage < 9 -> set_mobj_state(Th, 92)
    ;   true ).

check_missile_spawn(Th) :-
    p_random(R), get(Th, m_tics, T), T1 is max(1, T - (R /\ 3)), set(Th, m_tics, T1),
    get(Th, m_x, X), get(Th, m_y, Y), get(Th, m_z, Z), get(Th, m_momx, MX), get(Th, m_momy, MY), get(Th, m_momz, MZ),
    X1 is X + (MX >> 1), Y1 is Y + (MY >> 1), Z1 is Z + (MZ >> 1),
    w32(X1, X2), w32(Y1, Y2), w32(Z1, Z2),
    set(Th, m_x, X2), set(Th, m_y, Y2), set(Th, m_z, Z2),
    ( try_move(Th, X2, Y2) -> true ; explode_missile(Th) ).

% spawn_missile(+Source, +Dest(term or 0), +Type, -Th)
spawn_missile(Src, Dest, Type, Th) :-
    get(Src, m_x, SX), get(Src, m_y, SY), get(Src, m_z, SZ), Z is SZ + 2097152,
    spawn_mobj(SX, SY, Z, Type, Th),
    minfo(Type, seesound, SS), ( SS =\= 0 -> start_sound_mo(Th, SS) ; true ),
    get(Src, k_id, SId), set(Th, m_target, SId),
    dest_xyz(Dest, DX, DY, DZ, DF),
    point_to_angle2(SX, SY, DX, DY, An0),
    ( DF /\ 262144 =\= 0 -> p_spread(20, Sp), An is (An0 + Sp) /\ 0xFFFFFFFF ; An = An0 ),
    set(Th, m_angle, An),
    minfo(Type, speed, Spd), angle_fine(An, FA),
    fcos(FA, C), fsin(FA, S), fixmul(Spd, C, MX), fixmul(Spd, S, MY),
    set(Th, m_momx, MX), set(Th, m_momy, MY),
    DDX is DX - SX, DDY is DY - SY, w32(DDX, DDX1), w32(DDY, DDY1),
    approx_distance(DDX1, DDY1, Dist0), Dist1 is Dist0 // Spd, Dist is max(1, Dist1),
    MZ is (DZ - SZ) // Dist, set(Th, m_momz, MZ),
    check_missile_spawn(Th).

dest_xyz(0, 0, 0, 0, 0) :- !.
dest_xyz(D, X, Y, Z, F) :- get(D, m_x, X), get(D, m_y, Y), get(D, m_z, Z), get(D, m_flags, F).

spawn_player_missile(Src, Type) :-
    get(Src, m_angle, A0),
    aim_line_attack(Src, A0, 67108864, Sl0),
    (   gv(linetarget, 0)
    ->  A1 is (A0 + 0x4000000) /\ 0xFFFFFFFF, aim_line_attack(Src, A1, 67108864, Sl1),
        (   gv(linetarget, 0)
        ->  A2 is (A1 - 0x8000000) /\ 0xFFFFFFFF, aim_line_attack(Src, A2, 67108864, Sl2),
            ( gv(linetarget, 0) -> An = A0, Slope = 0 ; An = A2, Slope = Sl2 )
        ;   An = A1, Slope = Sl1 )
    ;   An = A0, Slope = Sl0 ),
    get(Src, m_x, X), get(Src, m_y, Y), get(Src, m_z, SZ), Z is SZ + 2097152,
    spawn_mobj(X, Y, Z, Type, Th),
    minfo(Type, seesound, SS), ( SS =\= 0 -> start_sound_mo(Th, SS) ; true ),
    get(Src, k_id, SId), set(Th, m_target, SId), set(Th, m_angle, An),
    minfo(Type, speed, Spd), angle_fine(An, FA), fcos(FA, C), fsin(FA, S),
    fixmul(Spd, C, MX), fixmul(Spd, S, MY), fixmul(Spd, Slope, MZ),
    set(Th, m_momx, MX), set(Th, m_momy, MY), set(Th, m_momz, MZ),
    check_missile_spawn(Th).

explode_missile(M) :-
    set(M, m_momx, 0), set(M, m_momy, 0), set(M, m_momz, 0),
    get(M, m_type, T), minfo(T, deathstate, DS),
    set_mobj_state(M, DS),
    p_random(R), get(M, m_tics, Ti), Ti1 is max(1, Ti - (R /\ 3)), set(M, m_tics, Ti1),
    clrflag(M, missile),
    minfo(T, deathsound, Snd), ( Snd =\= 0 -> start_sound_mo(M, Snd) ; true ).
