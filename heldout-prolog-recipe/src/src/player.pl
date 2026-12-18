% Weapon pictures (chapter 07 §1-3) and the player's tic (chapter 04 §9).

player_body(P, M) :- get(P, p_mo, Id), thinker(Id, M).

% set_psprite(+P, +Pos (0 weapon, 1 flash), +State)
set_psprite(P, Pos, S) :- sps(P, Pos, S, 0).
sps(P, Pos, S, N) :-
    ( Pos =:= 0 -> fld(p_ps0state, I) ; fld(p_ps1state, I) ),
    (   S =:= 0
    ->  nb_setarg(I, P, 0)
    ;   N > 100000 -> fatal('endless chain of weapon states')
    ;   nb_getval(stinfos, A), S1 is S + 1, arg(S1, A, st(_, _, Ti, Ac, _, M1, M2)),
        nb_setarg(I, P, S), I2 is I + 1, nb_setarg(I2, P, Ti),
        (   M1 =\= 0 -> I3 is I + 2, I4 is I + 3, X is M1 << 16, Y is M2 << 16, nb_setarg(I3, P, X), nb_setarg(I4, P, Y)
        ;   true ),
        ( Ac == none -> true ; wpn_action(Ac, P, Pos) ),
        arg(I, P, Cur),
        (   Cur =:= 0 -> true
        ;   arg(I2, P, T2),
            (   T2 =:= 0 -> stinfo(Cur, next, Nx), N1 is N + 1, sps(P, Pos, Nx, N1)
            ;   true )
        )
    ).

setup_psprites(P) :-
    set(P, p_ps0state, 0), set(P, p_ps1state, 0),
    get(P, p_ready, R), set(P, p_pending, R),
    bring_up_weapon(P).

bring_up_weapon(P) :-
    ( get(P, p_pending, 10) -> get(P, p_ready, R), set(P, p_pending, R) ; true ),
    get(P, p_pending, W),
    ( W =:= 7 -> player_body(P, M), sfx_id(sawup, S), start_sound_mo(M, S) ; true ),
    winfo(W, upstate, Up),
    set(P, p_pending, 10),
    set(P, p_ps0sy, 8388608),
    set_psprite(P, 0, Up).

ammo_per_shot(6, 40) :- !.
ammo_per_shot(8, 2) :- !.
ammo_per_shot(_, 1).

check_ammo(P) :-
    get(P, p_ready, R), winfo(R, ammo, Ammo), ammo_per_shot(R, Cnt),
    (   ( Ammo =:= 5 ; geta(P, p_ammo, Ammo, Have), Have >= Cnt ) -> true
    ;   choose_new_weapon(P, W), set(P, p_pending, W),
        winfo(R, downstate, Down), set_psprite(P, 0, Down),
        fail
    ).

choose_new_weapon(P, W) :-
    (   geta(P, p_owned, 5, 1), geta(P, p_ammo, 2, C), C > 0, \+ gv(gamemode, shareware) -> W = 5
    ;   geta(P, p_owned, 8, 1), geta(P, p_ammo, 1, S), S > 2, gv(gamemode, commercial) -> W = 8
    ;   geta(P, p_owned, 3, 1), geta(P, p_ammo, 0, B), B > 0 -> W = 3
    ;   geta(P, p_owned, 2, 1), geta(P, p_ammo, 1, S2), S2 > 0 -> W = 2
    ;   geta(P, p_ammo, 0, B2), B2 > 0 -> W = 1
    ;   geta(P, p_owned, 7, 1) -> W = 7
    ;   geta(P, p_owned, 4, 1), geta(P, p_ammo, 3, Ro), Ro > 0 -> W = 4
    ;   geta(P, p_owned, 6, 1), geta(P, p_ammo, 2, C2), C2 > 40, \+ gv(gamemode, shareware) -> W = 6
    ;   W = 0 ).

fire_weapon(P) :-
    (   check_ammo(P)
    ->  player_body(P, M), set_mobj_state(M, 154),
        get(P, p_ready, R), winfo(R, atkstate, At), set_psprite(P, 0, At),
        player_body(P, M2), noise_alert(M2, M2)
    ;   true ).

drop_weapon(P) :- get(P, p_ready, R), winfo(R, downstate, D), set_psprite(P, 0, D).

use_ammo(P, N) :-
    get(P, p_ready, R), winfo(R, ammo, Ammo),
    ( Ammo < 4 -> geta(P, p_ammo, Ammo, A), A1 is A - N, seta(P, p_ammo, Ammo, A1) ; true ).

% weapon actions
wpn_action('weapon ready', P, Pos) :- !, a_weapon_ready(P, Pos).
wpn_action('raise weapon', P, _) :- !,
    get(P, p_ps0sy, Y), Y1 is Y - 393216, set(P, p_ps0sy, Y1),
    (   Y1 > 2097152 -> true
    ;   set(P, p_ps0sy, 2097152), get(P, p_ready, R), winfo(R, readystate, RS), set_psprite(P, 0, RS) ).
wpn_action('lower weapon', P, _) :- !,
    get(P, p_ps0sy, Y), Y1 is Y + 393216, set(P, p_ps0sy, Y1),
    (   Y1 < 8388608 -> true
    ;   get(P, p_state, 1) -> set(P, p_ps0sy, 8388608)
    ;   get(P, p_health, 0) -> set_psprite(P, 0, 0)
    ;   get(P, p_pending, Pe), set(P, p_ready, Pe), bring_up_weapon(P) ).
wpn_action('refire', P, _) :- !, a_refire_w(P).
wpn_action('check reload', P, _) :- !, ( check_ammo(P) -> true ; true ).
wpn_action('gun flash', P, _) :- !,
    player_body(P, M), set_mobj_state(M, 155),
    get(P, p_ready, R), winfo(R, flashstate, F), set_psprite(P, 1, F).
wpn_action('light off', P, _) :- !, set(P, p_extralight, 0).
wpn_action('light 1', P, _) :- !, set(P, p_extralight, 1).
wpn_action('light 2', P, _) :- !, set(P, p_extralight, 2).
wpn_action('punch', P, _) :- !,
    p_random(R), D0 is (R mod 10 + 1) << 1,
    ( geta(P, p_powers, 1, S), S =\= 0 -> D is D0 * 10 ; D = D0 ),
    player_body(P, M), get(M, m_angle, A0), p_spread(18, Sp), A is (A0 + Sp) /\ 0xFFFFFFFF,
    aim_line_attack(M, A, 4194304, Slope),
    line_attack(M, A, 4194304, Slope, D),
    (   nb_getval(linetarget, LT), LT =\= 0
    ->  sfx_id(punch, Snd), start_sound_mo(M, Snd),
        mobj(LT, T), get(M, m_x, X), get(M, m_y, Y), get(T, m_x, TX), get(T, m_y, TY),
        point_to_angle2(X, Y, TX, TY, NA), set(M, m_angle, NA)
    ;   true ).
wpn_action('saw', P, _) :- !,
    p_random(R), D is 2 * (R mod 10 + 1),
    player_body(P, M), get(M, m_angle, A0), p_spread(18, Sp), A is (A0 + Sp) /\ 0xFFFFFFFF,
    aim_line_attack(M, A, 4194305, Slope),
    line_attack(M, A, 4194305, Slope, D),
    (   nb_getval(linetarget, 0)
    ->  sfx_id(sawful, S1), start_sound_mo(M, S1)
    ;   sfx_id(sawhit, S2), start_sound_mo(M, S2),
        nb_getval(linetarget, LT), mobj(LT, T),
        get(M, m_x, X), get(M, m_y, Y), get(T, m_x, TX), get(T, m_y, TY),
        point_to_angle2(X, Y, TX, TY, An), get(M, m_angle, MA),
        Dl is (An - MA) /\ 0xFFFFFFFF,
        (   Dl > 0x80000000
        ->  ( Dl < 0xFCCCCCCD -> NA is (An + 0x030C30C3) /\ 0xFFFFFFFF ; NA is (MA - 0x03333333) /\ 0xFFFFFFFF )
        ;   ( Dl > 0x03333333 -> NA is (An - 0x030C30C3) /\ 0xFFFFFFFF ; NA is (MA + 0x03333333) /\ 0xFFFFFFFF ) ),
        set(M, m_angle, NA),
        addflag(M, justattacked)
    ).
wpn_action('fire pistol', P, _) :- !,
    player_body(P, M), sfx_id(pistol, S), start_sound_mo(M, S),
    set_mobj_state(M, 155), use_ammo(P, 1),
    get(P, p_ready, R), winfo(R, flashstate, F), set_psprite(P, 1, F),
    bullet_slope(M), get(P, p_refire, RF), ( RF =:= 0 -> Acc = true ; Acc = false ),
    gun_shot(M, Acc).
wpn_action('fire shotgun', P, _) :- !,
    player_body(P, M), sfx_id(shotgn, S), start_sound_mo(M, S),
    set_mobj_state(M, 155), use_ammo(P, 1),
    get(P, p_ready, R), winfo(R, flashstate, F), set_psprite(P, 1, F),
    bullet_slope(M),
    forall(between(1, 7, _), gun_shot(M, false)).
wpn_action('fire super shotgun', P, _) :- !,
    player_body(P, M), sfx_id(dshtgn, S), start_sound_mo(M, S),
    set_mobj_state(M, 155), use_ammo(P, 2),
    get(P, p_ready, R), winfo(R, flashstate, F), set_psprite(P, 1, F),
    bullet_slope(M),
    forall(between(1, 20, _),
           ( p_random(Rn), D is 5 * (Rn mod 3 + 1),
             get(M, m_angle, A0), p_spread(19, Sp), A is (A0 + Sp) /\ 0xFFFFFFFF,
             nb_getval(bulletslope, BS), p_spread(5, SS), Sl is BS + SS,
             line_attack(M, A, 134217728, Sl, D) )).
wpn_action('fire chaingun', P, _) :- !,
    player_body(P, M), sfx_id(pistol, S), start_sound_mo(M, S),
    get(P, p_ready, R), winfo(R, ammo, Ammo),
    (   Ammo < 4, geta(P, p_ammo, Ammo, 0) -> true
    ;   set_mobj_state(M, 155), use_ammo(P, 1),
        winfo(R, flashstate, F), get(P, p_ps0state, St), F1 is F + St - 52, set_psprite(P, 1, F1),
        bullet_slope(M), get(P, p_refire, RF), ( RF =:= 0 -> Acc = true ; Acc = false ),
        gun_shot(M, Acc) ).
wpn_action('open super shotgun', P, _) :- !, player_body(P, M), sfx_id(dbopn, S), start_sound_mo(M, S).
wpn_action('load super shotgun', P, _) :- !, player_body(P, M), sfx_id(dbload, S), start_sound_mo(M, S).
wpn_action('close super shotgun', P, _) :- !, player_body(P, M), sfx_id(dbcls, S), start_sound_mo(M, S), a_refire_w(P).
wpn_action('fire rocket', P, _) :- !, use_ammo(P, 1), player_body(P, M), spawn_player_missile(M, 33).
wpn_action('fire plasma', P, _) :- !, use_ammo(P, 1),
    get(P, p_ready, R), winfo(R, flashstate, F), p_random(Rn), F1 is F + (Rn /\ 1), set_psprite(P, 1, F1),
    player_body(P, M), spawn_player_missile(M, 34).
wpn_action('BFG charge sound', P, _) :- !, player_body(P, M), sfx_id(bfg, S), start_sound_mo(M, S).
wpn_action('fire BFG', P, _) :- !, use_ammo(P, 40), player_body(P, M), spawn_player_missile(M, 35).
wpn_action(Name, _, _) :- fatalf("unknown weapon action ~w", [Name]).

a_weapon_ready(P, Pos) :-
    player_body(P, M), get(M, m_state, MS),
    ( ( MS =:= 154 ; MS =:= 155 ) -> set_mobj_state(M, 149) ; true ),
    get(P, p_ready, R),
    ( R =:= 7, ( Pos =:= 0 -> get(P, p_ps0state, 67) ; get(P, p_ps1state, 67) ) -> player_body(P, M2), sfx_id(sawidl, S), start_sound_mo(M2, S) ; true ),
    (   ( \+ get(P, p_pending, 10) ; get(P, p_health, 0) )
    ->  winfo(R, downstate, D), set_psprite(P, 0, D)
    ;   get(P, p_buttons, B), B /\ 1 =\= 0,
        ( get(P, p_attackdown, 0) ; R =\= 4, R =\= 6 )
    ->  set(P, p_attackdown, 1), fire_weapon(P)
    ;   get(P, p_buttons, B2),
        ( B2 /\ 1 =:= 0 -> set(P, p_attackdown, 0) ; true ),
        gv(leveltime, LT), Ang is (128 * LT) /\ 8191,
        get(P, p_bob, Bob),
        fcos(Ang, C), fixmul(Bob, C, BX), SX is 65536 + BX,
        Ang2 is Ang /\ 4095, fsin(Ang2, Sn), fixmul(Bob, Sn, BY), SY is 2097152 + BY,
        ( Pos =:= 0 -> set(P, p_ps0sx, SX), set(P, p_ps0sy, SY) ; set(P, p_ps1sx, SX), set(P, p_ps1sy, SY) )
    ).

a_refire_w(P) :-
    (   get(P, p_buttons, B), B /\ 1 =\= 0, get(P, p_pending, 10), \+ get(P, p_health, 0)
    ->  get(P, p_refire, RF), RF1 is RF + 1, set(P, p_refire, RF1), fire_weapon(P)
    ;   set(P, p_refire, 0), ( check_ammo(P) -> true ; true ) ).

bullet_slope(M) :-
    get(M, m_angle, A0),
    aim_line_attack(M, A0, 67108864, S0), nb_setval(bulletslope, S0),
    (   nb_getval(linetarget, 0)
    ->  A1 is (A0 + 0x4000000) /\ 0xFFFFFFFF, aim_line_attack(M, A1, 67108864, S1), nb_setval(bulletslope, S1),
        (   nb_getval(linetarget, 0)
        ->  A2 is (A1 - 0x8000000) /\ 0xFFFFFFFF, aim_line_attack(M, A2, 67108864, S2), nb_setval(bulletslope, S2)
        ;   true )
    ;   true ).

gun_shot(M, Accurate) :-
    p_random(R), D is 5 * (R mod 3 + 1),
    get(M, m_angle, A0),
    ( Accurate == true -> A = A0 ; p_spread(18, Sp), A is (A0 + Sp) /\ 0xFFFFFFFF ),
    nb_getval(bulletslope, BS),
    line_attack(M, A, 134217728, BS, D).

move_psprites(P) :-
    mp_one(P, 0), mp_one(P, 1),
    get(P, p_ps0sx, X), get(P, p_ps0sy, Y), set(P, p_ps1sx, X), set(P, p_ps1sy, Y).
mp_one(P, Pos) :-
    ( Pos =:= 0 -> fld(p_ps0state, I) ; fld(p_ps1state, I) ), I2 is I + 1,
    arg(I, P, S),
    (   S =:= 0 -> true
    ;   arg(I2, P, T),
        (   T =:= -1 -> true
        ;   T1 is T - 1, nb_setarg(I2, P, T1),
            ( T1 =:= 0 -> stinfo(S, next, Nx), set_psprite(P, Pos, Nx) ; true ) )
    ).

% ---------------------------------------------------------------- noise

noise_alert(Target, Emitter) :-
    get(Target, k_id, TId), nb_setval(soundtarget, TId),
    inc_validcount(_),
    get(Emitter, m_sector, SI),
    recursive_sound(SI, 0).

recursive_sound(SI, Blocks) :-
    sector(SI, Sec), nb_getval(validcount, VC), B1 is Blocks + 1,
    (   get(Sec, s_validcount, VC), get(Sec, s_soundtraversed, ST), ST =< B1 -> true
    ;   set(Sec, s_validcount, VC), set(Sec, s_soundtraversed, B1),
        nb_getval(soundtarget, T), set(Sec, s_soundtarget, T),
        get(Sec, s_linecount, LC), LC1 is LC - 1,
        rs_lines(0, LC1, Sec, SI, Blocks)
    ).
rs_lines(K, N, _, _, _) :- K > N, !.
rs_lines(K, N, Sec, SI, Blocks) :-
    sector_line(Sec, K, LI), line(LI, Ln), get(Ln, l_flags, F),
    (   F /\ 4 =:= 0 -> true
    ;   line_opening(Ln), nb_getval(openrange, OR), OR =< 0 -> true
    ;   get(Ln, l_side0, S0), get(Ln, l_side1, S1), side(S0, SD0), get(SD0, d_sector, FS),
        ( FS =:= SI -> side(S1, SD1), get(SD1, d_sector, Other) ; Other = FS ),
        (   F /\ 64 =\= 0 -> ( Blocks =:= 0 -> recursive_sound(Other, 1) ; true )
        ;   recursive_sound(Other, Blocks) )
    ),
    K1 is K + 1, rs_lines(K1, N, Sec, SI, Blocks).

% ---------------------------------------------------------------- player think

player_think(P) :-
    player_body(P, M),
    get(P, p_cheats, Ch),
    ( Ch /\ 1 =\= 0 -> addflag(M, noclip) ; clrflag(M, noclip) ),
    (   hasflag(M, justattacked)
    ->  set(P, p_turn, 0), set(P, p_fwd, 100), set(P, p_side, 0), clrflag(M, justattacked)
    ;   true ),
    (   get(P, p_state, 1)
    ->  death_think(P)
    ;   get(M, m_reactiontime, RT),
        ( RT =\= 0 -> RT1 is RT - 1, set(M, m_reactiontime, RT1) ; move_player(P, M) ),
        calc_height(P),
        get(M, m_sector, SI), sector(SI, Sec), get(Sec, s_special, Sp),
        ( Sp =\= 0 -> player_in_special_sector(P) ; true ),
        ( get(P, p_buttons, B0), B0 /\ 128 =\= 0 -> set(P, p_buttons, 0) ; true ),
        get(P, p_buttons, B),
        (   B /\ 4 =\= 0
        ->  NW0 is (B /\ 56) >> 3, get(P, p_ready, R),
            (   NW0 =:= 0, geta(P, p_owned, 7, 1), \+ ( R =:= 7, geta(P, p_powers, 1, Str), Str =\= 0 )
            ->  NW1 = 7 ; NW1 = NW0 ),
            (   gv(gamemode, commercial), NW1 =:= 2, geta(P, p_owned, 8, 1), R =\= 8
            ->  NW = 8 ; NW = NW1 ),
            (   geta(P, p_owned, NW, 1), NW =\= R,
                ( ( NW =\= 5, NW =\= 6 ) ; \+ gv(gamemode, shareware) )
            ->  set(P, p_pending, NW)
            ;   true )
        ;   true ),
        (   B /\ 2 =\= 0
        ->  ( get(P, p_usedown, 0) -> use_lines(P), set(P, p_usedown, 1) ; true )
        ;   set(P, p_usedown, 0) ),
        move_psprites(P),
        powers_tick(P)
    ).

powers_tick(P) :-
    ( geta(P, p_powers, 1, S), S =\= 0 -> S1 is S + 1, seta(P, p_powers, 1, S1) ; true ),
    ( geta(P, p_powers, 0, I), I =\= 0 -> I1 is I - 1, seta(P, p_powers, 0, I1) ; true ),
    ( geta(P, p_powers, 2, V), V =\= 0 -> V1 is V - 1, seta(P, p_powers, 2, V1),
        ( V1 =:= 0 -> player_body(P, M), clrflag(M, shadow) ; true ) ; true ),
    ( geta(P, p_powers, 5, IR), IR =\= 0 -> IR1 is IR - 1, seta(P, p_powers, 5, IR1) ; true ),
    ( geta(P, p_powers, 3, IF), IF =\= 0 -> IF1 is IF - 1, seta(P, p_powers, 3, IF1) ; true ),
    ( get(P, p_damagecount, D), D =\= 0 -> D1 is D - 1, set(P, p_damagecount, D1) ; true ),
    ( get(P, p_bonuscount, BC), BC =\= 0 -> BC1 is BC - 1, set(P, p_bonuscount, BC1) ; true ),
    geta(P, p_powers, 0, Inv), geta(P, p_powers, 5, Infr),
    (   Inv =\= 0 -> ( ( Inv > 128 ; Inv /\ 8 =\= 0 ) -> FC = 32 ; FC = 0 )
    ;   Infr =\= 0 -> ( ( Infr > 128 ; Infr /\ 8 =\= 0 ) -> FC = 1 ; FC = 0 )
    ;   FC = 0 ),
    set(P, p_fixedcolormap, FC).

move_player(P, M) :-
    get(P, p_turn, T), get(M, m_angle, A0), A is (A0 + (T << 16)) /\ 0xFFFFFFFF, set(M, m_angle, A),
    get(M, m_z, Z), get(M, m_floorz, FZ),
    ( Z =< FZ -> OnG = true ; OnG = false ), nb_setval(playeronground, OnG),
    get(P, p_fwd, Fw), get(P, p_side, Sd),
    ( Fw =\= 0, OnG == true -> Mv is Fw * 2048, thrust_player(M, A, Mv) ; true ),
    ( Sd =\= 0, OnG == true -> Mv2 is Sd * 2048, A2 is (A - 0x40000000) /\ 0xFFFFFFFF, thrust_player(M, A2, Mv2) ; true ),
    ( ( Fw =\= 0 ; Sd =\= 0 ), get(M, m_state, 149) -> set_mobj_state(M, 150) ; true ).

thrust_player(M, A, Move) :-
    angle_fine(A, FA), fcos(FA, C), fsin(FA, S), fixmul(Move, C, DX), fixmul(Move, S, DY),
    get(M, m_momx, MX), get(M, m_momy, MY), MX1 is MX + DX, MY1 is MY + DY,
    w32(MX1, MX2), w32(MY1, MY2), set(M, m_momx, MX2), set(M, m_momy, MY2).

calc_height(P) :-
    player_body(P, M),
    get(M, m_momx, MX), get(M, m_momy, MY), fixmul(MX, MX, A), fixmul(MY, MY, B),
    Bob0 is (A + B), w32(Bob0, Bob1), Bob2 is Bob1 >> 2, Bob is min(1048576, Bob2), set(P, p_bob, Bob),
    get(M, m_z, Z), get(M, m_ceilingz, CZ),
    (   ( get(P, p_cheats, Ch), Ch /\ 4 =\= 0 ; nb_getval(playeronground, false) )
    ->  get(P, p_viewheight, VH), VZ is Z + VH, set(P, p_viewz, VZ)
    ;   gv(leveltime, LT), Ang is (409 * LT) /\ 8191, fsin(Ang, Sn), Half is Bob // 2, fixmul(Half, Sn, BobZ),
        (   get(P, p_state, 0)
        ->  get(P, p_viewheight, VH0), get(P, p_deltaview, DV0), VH1 is VH0 + DV0,
            ( VH1 > 2686976 -> VH2 = 2686976, DV1 = 0 ; VH2 = VH1, DV1 = DV0 ),
            ( VH2 < 1343488 -> VH3 = 1343488, ( DV1 =< 0 -> DV2 = 1 ; DV2 = DV1 ) ; VH3 = VH2, DV2 = DV1 ),
            ( DV2 =\= 0 -> DV3a is DV2 + 16384, ( DV3a =:= 0 -> DV3 = 1 ; DV3 = DV3a ) ; DV3 = DV2 ),
            set(P, p_viewheight, VH3), set(P, p_deltaview, DV3)
        ;   true ),
        get(P, p_viewheight, VH4), VZ0 is Z + VH4 + BobZ,
        CL is CZ - 262144, ( VZ0 > CL -> VZ = CL ; VZ = VZ0 ),
        set(P, p_viewz, VZ)
    ).

death_think(P) :-
    move_psprites(P),
    get(P, p_viewheight, VH), ( VH > 393216 -> VH1 is VH - 65536 ; VH1 = VH ),
    ( VH1 < 393216 -> VH2 = 393216 ; VH2 = VH1 ), set(P, p_viewheight, VH2),
    set(P, p_deltaview, 0),
    player_body(P, M),
    get(M, m_z, Z), get(M, m_floorz, FZ), ( Z =< FZ -> OnG = true ; OnG = false ), nb_setval(playeronground, OnG),
    calc_height(P),
    get(P, p_attacker, AId), get(M, k_id, MId),
    (   AId =\= 0, AId =\= MId
    ->  mobj(AId, At), get(M, m_x, X), get(M, m_y, Y), get(At, m_x, AX), get(At, m_y, AY),
        point_to_angle2(X, Y, AX, AY, An), get(M, m_angle, MA),
        Delta is (An - MA) /\ 0xFFFFFFFF,
        (   ( Delta < 0x038E38E3 ; Delta > 0xFC71C71D )
        ->  set(M, m_angle, An), dec_damagecount(P)
        ;   Delta < 0x80000000 -> NA is (MA + 0x038E38E3) /\ 0xFFFFFFFF, set(M, m_angle, NA)
        ;   NA is (MA - 0x038E38E3) /\ 0xFFFFFFFF, set(M, m_angle, NA) )
    ;   dec_damagecount(P) ),
    ( get(P, p_buttons, B), B /\ 2 =\= 0 -> set(P, p_state, 2) ; true ).

dec_damagecount(P) :- ( get(P, p_damagecount, D), D =\= 0 -> D1 is D - 1, set(P, p_damagecount, D1) ; true ).

player_in_special_sector(P) :-
    player_body(P, M), get(M, m_sector, SI), sector(SI, Sec),
    get(M, m_z, Z), get(Sec, s_floorh, FH),
    (   Z =\= FH -> true
    ;   get(Sec, s_special, Sp), gv(leveltime, LT),
        (   Sp =:= 5 -> ( geta(P, p_powers, 3, 0), LT /\ 31 =:= 0 -> damage_mobj(M, 0, 0, 10) ; true )
        ;   Sp =:= 7 -> ( geta(P, p_powers, 3, 0), LT /\ 31 =:= 0 -> damage_mobj(M, 0, 0, 5) ; true )
        ;   ( Sp =:= 16 ; Sp =:= 4 )
        ->  (   ( geta(P, p_powers, 3, 0) -> true ; p_random(R), R < 5 )
            ->  ( LT /\ 31 =:= 0 -> damage_mobj(M, 0, 0, 20) ; true )
            ;   true )
        ;   Sp =:= 9 -> get(P, p_secrets, S), S1 is S + 1, set(P, p_secrets, S1), set(Sec, s_special, 0)
        ;   Sp =:= 11
        ->  get(P, p_cheats, Ch), Ch1 is Ch /\ \ 2, set(P, p_cheats, Ch1),
            ( LT /\ 31 =:= 0 -> damage_mobj(M, 0, 0, 20) ; true ),
            ( get(P, p_health, H), H =< 10 -> exit_level ; true )
        ;   fatalf("P_PlayerInSpecialSector: unknown special ~w", [Sp])
        )
    ).
