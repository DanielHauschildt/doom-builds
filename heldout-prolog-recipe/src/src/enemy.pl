% Monster behaviour and actions (chapter 06).

target_of(M, T) :- get(M, m_target, Id), Id =\= 0, mobj(Id, T).

xspeed(0, 65536). xspeed(1, 47000). xspeed(2, 0). xspeed(3, -47000).
xspeed(4, -65536). xspeed(5, -47000). xspeed(6, 0). xspeed(7, 47000).
yspeed(0, 0). yspeed(1, 47000). yspeed(2, 65536). yspeed(3, 47000).
yspeed(4, 0). yspeed(5, -47000). yspeed(6, -65536). yspeed(7, -47000).
opposite(0,4). opposite(1,5). opposite(2,6). opposite(3,7). opposite(4,0).
opposite(5,1). opposite(6,2). opposite(7,3). opposite(8,8).

fast_or_nightmare :- ( gv(gameskill, 4) -> true ; gv(fastparm, true) ).

check_melee_range(A) :-
    target_of(A, T),
    get(T, m_x, TX), get(T, m_y, TY), get(A, m_x, X), get(A, m_y, Y),
    DX is TX - X, DY is TY - Y, w32(DX, DX1), w32(DY, DY1), approx_distance(DX1, DY1, D),
    get(T, m_type, TT), minfo(TT, radius, R),
    D < 2883584 + R,
    check_sight(A, T).

check_missile_range(A) :-
    target_of(A, T),
    check_sight(A, T),
    (   hasflag(A, justhit) -> clrflag(A, justhit)
    ;   get(A, m_reactiontime, 0),
        get(T, m_x, TX), get(T, m_y, TY), get(A, m_x, X), get(A, m_y, Y),
        DX is X - TX, DY is Y - TY, w32(DX, DX1), w32(DY, DY1), approx_distance(DX1, DY1, D0),
        D1 is D0 - 4194304,
        get(A, m_type, Ty), minfo(Ty, meleestate, MS),
        ( MS =:= 0 -> D2 is D1 - 8388608 ; D2 = D1 ),
        w32(D2, D3), D4 is D3 >> 16,
        (   Ty =:= 3 -> D4 =< 896, D5 = D4
        ;   Ty =:= 5 -> D4 >= 196, D5 is D4 >> 1
        ;   ( Ty =:= 21 ; Ty =:= 19 ; Ty =:= 18 ) -> D5 is D4 >> 1
        ;   D5 = D4 ),
        D6 is min(200, D5),
        ( Ty =:= 21, D6 > 160 -> D7 = 160 ; D7 = D6 ),
        p_random(R), R >= D7
    ).

% P_Move
p_move(A) :-
    get(A, m_movedir, Dir),
    (   Dir =:= 8 -> fail
    ;   Dir > 8 -> fatal('Weird actor->movedir!')
    ;   get(A, m_type, Ty), minfo(Ty, speed, Sp), xspeed(Dir, XS), yspeed(Dir, YS),
        get(A, m_x, X), get(A, m_y, Y),
        TX0 is X + Sp * XS, TY0 is Y + Sp * YS, w32(TX0, TX), w32(TY0, TY),
        (   try_move(A, TX, TY)
        ->  clrflag(A, infloat),
            ( noflag(A, float) -> get(A, m_floorz, FZ), set(A, m_z, FZ) ; true )
        ;   hasflag(A, float), gv(floatok, true)
        ->  get(A, m_z, Z), nb_getval(tmfloorz, TF),
            ( Z < TF -> Z1 is Z + 262144 ; Z1 is Z - 262144 ), set(A, m_z, Z1),
            addflag(A, infloat)
        ;   nb_getval(numspechit, N), N > 0,
            set(A, m_movedir, 8),
            use_spechits(A, false, Good),
            Good == true
        )
    ).

use_spechits(A, G0, G) :-
    nb_getval(numspechit, N), N1 is N - 1, nb_setval(numspechit, N1),
    (   N =< 0 -> G = G0
    ;   nb_getval(spechit, SH), arg(N, SH, LI),
        ( use_special_line(A, LI, 0, true) -> G1 = true ; G1 = G0 ),
        use_spechits(A, G1, G)
    ).

try_walk(A) :- p_move(A), p_random(R), MC is R /\ 15, set(A, m_movecount, MC).

new_chase_dir(A) :-
    ( target_of(A, T) -> true ; fatal('P_NewChaseDir: called with no target') ),
    get(A, m_movedir, Old), opposite(Old, Turn),
    get(T, m_x, TX), get(T, m_y, TY), get(A, m_x, X), get(A, m_y, Y),
    DX0 is TX - X, DY0 is TY - Y, w32(DX0, DX), w32(DY0, DY),
    ( DX > 655360 -> D1 = 0 ; DX < -655360 -> D1 = 4 ; D1 = 8 ),
    ( DY < -655360 -> D2 = 6 ; DY > 655360 -> D2 = 2 ; D2 = 8 ),
    (   D1 =\= 8, D2 =\= 8,
        ( DY < 0 -> I1 = 2 ; I1 = 0 ), ( DX > 0 -> I2 = 1 ; I2 = 0 ), I is I1 + I2,
        nth0(I, [3, 1, 5, 7], Diag), set(A, m_movedir, Diag),
        Diag =\= Turn, try_walk(A)
    ->  true
    ;   p_random(R), abs32(DX, ADX), abs32(DY, ADY),
        ( ( R > 200 ; ADY > ADX ) -> E1 = D2, E2 = D1 ; E1 = D1, E2 = D2 ),
        ( E1 =:= Turn -> F1 = 8 ; F1 = E1 ),
        ( E2 =:= Turn -> F2 = 8 ; F2 = E2 ),
        (   F1 =\= 8, set(A, m_movedir, F1), try_walk(A) -> true
        ;   F2 =\= 8, set(A, m_movedir, F2), try_walk(A) -> true
        ;   Old =\= 8, set(A, m_movedir, Old), try_walk(A) -> true
        ;   p_random(R2),
            ( R2 /\ 1 =\= 0 -> Dirs = [0,1,2,3,4,5,6,7] ; Dirs = [7,6,5,4,3,2,1,0] ),
            try_dirs(A, Dirs, Turn) -> true
        ;   Turn =\= 8, set(A, m_movedir, Turn), try_walk(A) -> true
        ;   set(A, m_movedir, 8) )
    ).

try_dirs(A, [D|Ds], Turn) :-
    (   D =\= Turn, set(A, m_movedir, D), try_walk(A) -> true
    ;   try_dirs(A, Ds, Turn) ).

% P_LookForPlayers
look_for_players(A, AllAround) :-
    get(A, m_lastlook, LL), Stop is (LL - 1) /\ 3,
    lfp(A, AllAround, Stop, 0).
lfp(A, AllAround, Stop, C) :-
    get(A, m_lastlook, LL), player(LL, P),
    (   get(P, p_ingame, 0)
    ->  LL1 is (LL + 1) /\ 3, set(A, m_lastlook, LL1), lfp(A, AllAround, Stop, C)
    ;   ( C =:= 2 ; LL =:= Stop ) -> fail
    ;   C1 is C + 1,
        (   get(P, p_health, H), H > 0,
            get(P, p_mo, MId), mobj(MId, PM),
            check_sight(A, PM),
            (   AllAround == true -> true
            ;   get(A, m_x, X), get(A, m_y, Y), get(PM, m_x, PX), get(PM, m_y, PY),
                point_to_angle2(X, Y, PX, PY, An0), get(A, m_angle, AA), An is (An0 - AA) /\ 0xFFFFFFFF,
                (   An > 0x40000000, An < 0xC0000000
                ->  DX is PX - X, DY is PY - Y, w32(DX, DX1), w32(DY, DY1), approx_distance(DX1, DY1, D),
                    D =< 4194304
                ;   true )
            )
        ->  set(A, m_target, MId)
        ;   LL1 is (LL + 1) /\ 3, set(A, m_lastlook, LL1), lfp(A, AllAround, Stop, C1)
        )
    ).

% ---------------------------------------------------------------- actions

action('look for a target', A) :- !, a_look(A).
action('chase', A) :- !, a_chase(A).
action('face target', A) :- !, a_face_target(A).
action('chase with hoof step', A) :- !, sfx_id(hoof, S), start_sound_mo(A, S), a_chase(A).
action('chase with metal step', A) :- !, sfx_id(metal, S), start_sound_mo(A, S), a_chase(A).
action('chase with arachnotron step', A) :- !, sfx_id(bspwlk, S), start_sound_mo(A, S), a_chase(A).
action('zombieman shot', A) :- !, a_pos_attack(A).
action('shotgun guy shot', A) :- !, a_spos_attack(A, 3).
action('chaingunner shot', A) :- !, a_spos_attack(A, 1).
action('chaingunner keeps firing', A) :- !, a_refire(A, 40).
action('mastermind keeps firing', A) :- !, a_refire(A, 10).
action('imp attack', A) :- !, ( target_of(A, T) -> a_face_target(A),
    ( check_melee_range(A) -> sfx_id(claw, S), start_sound_mo(A, S), p_random(R), D is (R mod 8 + 1) * 3, damage_mobj(T, A, A, D)
    ; spawn_missile(A, T, 31, _) ) ; true ).
action('demon bite', A) :- !, ( target_of(A, T) -> a_face_target(A),
    ( check_melee_range(A) -> p_random(R), D is (R mod 10 + 1) * 4, damage_mobj(T, A, A, D) ; true ) ; true ).
action('cacodemon attack', A) :- !, ( target_of(A, T) -> a_face_target(A),
    ( check_melee_range(A) -> p_random(R), D is (R mod 6 + 1) * 10, damage_mobj(T, A, A, D)
    ; spawn_missile(A, T, 32, _) ) ; true ).
action('baron attack', A) :- !, ( target_of(A, T) ->
    ( check_melee_range(A) -> sfx_id(claw, S), start_sound_mo(A, S), p_random(R), D is (R mod 8 + 1) * 10, damage_mobj(T, A, A, D)
    ; spawn_missile(A, T, 16, _) ) ; true ).
action('cyberdemon rocket', A) :- !, ( target_of(A, T) -> a_face_target(A), spawn_missile(A, T, 33, _) ; true ).
action('arachnotron shot', A) :- !, ( target_of(A, T) -> a_face_target(A), spawn_missile(A, T, 36, _) ; true ).
action('revenant swing', A) :- !, ( target_of(A, _) -> a_face_target(A), sfx_id(skeswg, S), start_sound_mo(A, S) ; true ).
action('revenant punch', A) :- !, ( target_of(A, T) -> a_face_target(A),
    ( check_melee_range(A) -> p_random(R), D is (R mod 10 + 1) * 6, sfx_id(skepch, S), start_sound_mo(A, S), damage_mobj(T, A, A, D) ; true ) ; true ).
action('revenant launch', A) :- !, a_skel_missile(A).
action('homing', A) :- !, a_tracer(A).
action('mancubus ready', A) :- !, a_face_target(A), sfx_id(manatk, S), start_sound_mo(A, S).
action('mancubus volley 1', A) :- !, a_fat_attack(A, 0x08000000, 0, 0x08000000).
action('mancubus volley 2', A) :- !, a_fat_attack(A, -0x08000000, 0, -0x10000000).
action('mancubus volley 3', A) :- !, a_fat_attack3(A).
action('arch-vile chase', A) :- !, a_vile_chase(A).
action('arch-vile start', A) :- !, sfx_id(vilatk, S), start_sound_mo(A, S).
action('arch-vile mark', A) :- !, a_vile_target(A).
action('arch-vile blast', A) :- !, a_vile_attack(A).
action('fire follows', A) :- !, a_fire(A).
action('fire follows with crackle', A) :- !, sfx_id(flame, S), start_sound_mo(A, S), a_fire(A).
action('fire starts', A) :- !, sfx_id(flamst, S), start_sound_mo(A, S), a_fire(A).
action('lost soul charge', A) :- !, a_skull_attack(A).
action('pain elemental attack', A) :- !, ( target_of(A, _) -> a_face_target(A), get(A, m_angle, An), pain_shoot_skull(A, An) ; true ).
action('pain elemental death', A) :- !, clrflag(A, solid), get(A, m_angle, An),
    A1 is (An + 0x40000000) /\ 0xFFFFFFFF, pain_shoot_skull(A, A1),
    A2 is (An + 0x80000000) /\ 0xFFFFFFFF, pain_shoot_skull(A, A2),
    A3 is (An + 0xC0000000) /\ 0xFFFFFFFF, pain_shoot_skull(A, A3).
action('pain sound', A) :- !, get(A, m_type, Ty), minfo(Ty, painsound, S), ( S =\= 0 -> start_sound_mo(A, S) ; true ).
action('become passable', A) :- !, clrflag(A, solid).
action('death cry', A) :- !, a_scream(A).
action('gib sound', A) :- !, sfx_id(slop, S), start_sound_mo(A, S).
action('player death cry', A) :- !,
    ( gv(gamemode, commercial), get(A, m_health, H), H < -50 -> sfx_id(pdiehi, S) ; sfx_id(pldeth, S) ),
    start_sound_mo(A, S).
action('explode', A) :- !, ( target_of(A, T) -> true ; T = 0 ), radius_attack(A, T, 128).
action('last boss', A) :- !, a_boss_death(A).
action('last Keen', A) :- !, a_keen_die(A).
action('Icon wakes', _) :- !, a_brain_awake.
action('Icon pain', _) :- !, sfx_id(bospn, S), start_sound_mo(0, S).
action('Icon death explosions', A) :- !, a_brain_scream(A).
action('Icon ends level', _) :- !, exit_level.
action('Icon explosion again', A) :- !, a_brain_explode(A).
action('spit cube', A) :- !, a_brain_spit(A).
action('cube flies', A) :- !, a_spawn_fly(A).
action('cube flies with sound', A) :- !, sfx_id(boscub, S), start_sound_mo(A, S), a_spawn_fly(A).
action('BFG rays', A) :- !, a_bfg_spray(A).
action(Name, _) :- fatalf("unknown object action ~w", [Name]).

a_look(A) :-
    set(A, m_threshold, 0),
    get(A, m_sector, SI), sector(SI, Sec), get(Sec, s_soundtarget, ST),
    (   ST =\= 0, mobj(ST, Tg), hasflag(Tg, shootable),
        set(A, m_target, ST),
        ( noflag(A, ambush) -> true ; check_sight(A, Tg) )
    ->  see_you(A)
    ;   look_for_players(A, false)
    ->  see_you(A)
    ;   true ).

see_you(A) :-
    get(A, m_type, Ty), minfo(Ty, seesound, SS),
    (   SS =\= 0
    ->  (   SS >= 36, SS =< 38 -> p_random(R), S is 36 + R mod 3
        ;   SS >= 39, SS =< 40 -> p_random(R), S is 39 + R mod 2
        ;   S = SS ),
        ( ( Ty =:= 19 ; Ty =:= 21 ) -> start_sound_mo(0, S) ; start_sound_mo(A, S) )
    ;   true ),
    minfo(Ty, seestate, See), set_mobj_state(A, See).

a_chase(A) :-
    get(A, m_reactiontime, RT), ( RT =\= 0 -> RT1 is RT - 1, set(A, m_reactiontime, RT1) ; true ),
    get(A, m_threshold, Th),
    (   Th =\= 0
    ->  ( target_of(A, T0), get(T0, m_health, H0), H0 > 0 -> Th1 is Th - 1, set(A, m_threshold, Th1)
        ; set(A, m_threshold, 0) )
    ;   true ),
    get(A, m_movedir, MD),
    (   MD < 8
    ->  get(A, m_angle, Ang0), Ang1 is Ang0 /\ 0xE0000000, set(A, m_angle, Ang1),
        Delta0 is (Ang1 - (MD << 29)) /\ 0xFFFFFFFF, ( Delta0 >= 0x80000000 -> Delta is Delta0 - 0x100000000 ; Delta = Delta0 ),
        (   Delta > 0 -> Ang2 is (Ang1 - 0x20000000) /\ 0xFFFFFFFF, set(A, m_angle, Ang2)
        ;   Delta < 0 -> Ang2 is (Ang1 + 0x20000000) /\ 0xFFFFFFFF, set(A, m_angle, Ang2)
        ;   true )
    ;   true ),
    get(A, m_type, Ty),
    (   \+ ( target_of(A, T), hasflag(T, shootable) )
    ->  ( look_for_players(A, true) -> true ; minfo(Ty, spawnstate, SS), set_mobj_state(A, SS) )
    ;   hasflag(A, justattacked)
    ->  clrflag(A, justattacked),
        ( fast_or_nightmare -> true ; new_chase_dir(A) )
    ;   minfo(Ty, meleestate, MS), MS =\= 0, check_melee_range(A)
    ->  minfo(Ty, attacksound, AS), ( AS =\= 0 -> start_sound_mo(A, AS) ; true ),
        set_mobj_state(A, MS)
    ;   minfo(Ty, missilestate, MiS), MiS =\= 0,
        ( fast_or_nightmare -> true ; get(A, m_movecount, 0) ),
        check_missile_range(A)
    ->  set_mobj_state(A, MiS), addflag(A, justattacked)
    ;   (   gv(netgame, true), get(A, m_threshold, 0), target_of(A, T2), \+ check_sight(A, T2),
            look_for_players(A, true)
        ->  true
        ;   get(A, m_movecount, MC), MC1 is MC - 1, set(A, m_movecount, MC1),
            ( ( MC1 < 0 ; \+ p_move(A) ) -> new_chase_dir(A) ; true ),
            minfo(Ty, activesound, AcS),
            ( AcS =\= 0, p_random(R), R < 3 -> start_sound_mo(A, AcS) ; true )
        )
    ).

a_face_target(A) :-
    (   target_of(A, T)
    ->  clrflag(A, ambush),
        get(A, m_x, X), get(A, m_y, Y), get(T, m_x, TX), get(T, m_y, TY),
        point_to_angle2(X, Y, TX, TY, An),
        ( hasflag(T, shadow) -> p_spread(21, S), An1 is (An + S) /\ 0xFFFFFFFF ; An1 = An ),
        set(A, m_angle, An1)
    ;   true ).

a_pos_attack(A) :-
    (   target_of(A, _)
    ->  a_face_target(A), get(A, m_angle, An),
        aim_line_attack(A, An, 134217728, Slope),
        sfx_id(pistol, S), start_sound_mo(A, S),
        p_spread(20, Sp), An1 is (An + Sp) /\ 0xFFFFFFFF,
        p_random(R), D is (R mod 5 + 1) * 3,
        line_attack(A, An1, 134217728, Slope, D)
    ;   true ).

a_spos_attack(A, N) :-
    (   target_of(A, _)
    ->  sfx_id(shotgn, S), start_sound_mo(A, S),
        a_face_target(A), get(A, m_angle, BA),
        aim_line_attack(A, BA, 134217728, Slope),
        forall(between(1, N, _),
               ( p_spread(20, Sp), An1 is (BA + Sp) /\ 0xFFFFFFFF,
                 p_random(R), D is (R mod 5 + 1) * 3,
                 line_attack(A, An1, 134217728, Slope, D) ))
    ;   true ).

a_refire(A, Ch) :-
    a_face_target(A),
    p_random(R),
    (   R < Ch -> true
    ;   ( target_of(A, T), get(T, m_health, H), H > 0, check_sight(A, T) ) -> true
    ;   get(A, m_type, Ty), minfo(Ty, seestate, See), set_mobj_state(A, See) ).

a_skel_missile(A) :-
    (   target_of(A, T)
    ->  a_face_target(A),
        get(A, m_z, Z), Z1 is Z + 1048576, set(A, m_z, Z1),
        spawn_missile(A, T, 6, Mo),
        get(A, m_z, Z2), Z3 is Z2 - 1048576, set(A, m_z, Z3),
        get(Mo, m_x, X), get(Mo, m_momx, MX), X1 is X + MX, w32(X1, X2), set(Mo, m_x, X2),
        get(Mo, m_y, Y), get(Mo, m_momy, MY), Y1 is Y + MY, w32(Y1, Y2), set(Mo, m_y, Y2),
        get(A, m_target, TId), set(Mo, m_tracer, TId)
    ;   true ).

a_tracer(A) :-
    (   gv(gametic, GT), GT /\ 3 =\= 0 -> true
    ;   get(A, m_x, X), get(A, m_y, Y), get(A, m_z, Z),
        spawn_puff(X, Y, Z),
        get(A, m_momx, MX), get(A, m_momy, MY), SX is X - MX, SY is Y - MY, w32(SX, SX1), w32(SY, SY1),
        spawn_mobj(SX1, SY1, Z, 7, Th),
        set(Th, m_momz, 65536),
        p_random(R), get(Th, m_tics, Ti), Ti1 is max(1, Ti - (R /\ 3)), set(Th, m_tics, Ti1),
        (   get(A, m_tracer, DId), DId =\= 0, mobj(DId, Dest), get(Dest, m_health, DH), DH > 0
        ->  get(A, m_x, AX), get(A, m_y, AY), get(Dest, m_x, DX), get(Dest, m_y, DY),
            point_to_angle2(AX, AY, DX, DY, Exact),
            get(A, m_angle, Ang),
            (   Exact =\= Ang
            ->  (   (Exact - Ang) /\ 0xFFFFFFFF > 0x80000000
                ->  Ang1 is (Ang - 0x0C000000) /\ 0xFFFFFFFF,
                    ( (Exact - Ang1) /\ 0xFFFFFFFF < 0x80000000 -> Ang2 = Exact ; Ang2 = Ang1 )
                ;   Ang1 is (Ang + 0x0C000000) /\ 0xFFFFFFFF,
                    ( (Exact - Ang1) /\ 0xFFFFFFFF > 0x80000000 -> Ang2 = Exact ; Ang2 = Ang1 ) ),
                set(A, m_angle, Ang2)
            ;   true ),
            get(A, m_angle, Ang3), angle_fine(Ang3, FA), get(A, m_type, Ty), minfo(Ty, speed, Spd),
            fcos(FA, C), fsin(FA, S), fixmul(Spd, C, NMX), fixmul(Spd, S, NMY),
            set(A, m_momx, NMX), set(A, m_momy, NMY),
            DDX is DX - AX, DDY is DY - AY, w32(DDX, DDX1), w32(DDY, DDY1),
            approx_distance(DDX1, DDY1, Dist0), Dist is max(1, Dist0 // Spd),
            get(Dest, m_z, DZ), get(A, m_z, AZ), Slope is (DZ + 2621440 - AZ) // Dist,
            get(A, m_momz, MZ), ( Slope < MZ -> MZ1 is MZ - 8192 ; MZ1 is MZ + 8192 ), set(A, m_momz, MZ1)
        ;   true )
    ).

fat_target(A, T) :- ( target_of(A, T) -> true ; T = 0 ).

a_fat_attack(A, Self, _, Turn) :-
    a_face_target(A),
    get(A, m_angle, An), An1 is (An + Self) /\ 0xFFFFFFFF, set(A, m_angle, An1),
    fat_target(A, T),
    spawn_missile(A, T, 9, _),
    spawn_missile(A, T, 9, Mo),
    turn_missile(Mo, Turn).
a_fat_attack3(A) :-
    a_face_target(A),
    fat_target(A, T),
    spawn_missile(A, T, 9, Mo1), turn_missile(Mo1, -0x04000000),
    spawn_missile(A, T, 9, Mo2), turn_missile(Mo2, 0x04000000).
turn_missile(Mo, Turn) :-
    get(Mo, m_angle, A), A1 is (A + Turn) /\ 0xFFFFFFFF, set(Mo, m_angle, A1),
    angle_fine(A1, FA), get(Mo, m_type, Ty), minfo(Ty, speed, Spd),
    fcos(FA, C), fsin(FA, S), fixmul(Spd, C, MX), fixmul(Spd, S, MY),
    set(Mo, m_momx, MX), set(Mo, m_momy, MY).

a_vile_chase(A) :-
    get(A, m_movedir, MD),
    (   MD =\= 8,
        get(A, m_type, Ty), minfo(Ty, speed, Sp), xspeed(MD, XS), yspeed(MD, YS),
        get(A, m_x, X), get(A, m_y, Y), VX0 is X + Sp * XS, VY0 is Y + Sp * YS, w32(VX0, VX), w32(VY0, VY),
        nb_setval(viletryx, VX), nb_setval(viletryy, VY),
        nb_getval(bmaporgx, OX), nb_getval(bmaporgy, OY),
        cell_coord(VX - 4194304, OX, XL), cell_coord(VX + 4194304, OX, XH),
        cell_coord(VY - 4194304, OY, YL), cell_coord(VY + 4194304, OY, YH),
        \+ cells_things(XL, XH, YL, YH, pit_vile_check)
    ->  nb_getval(corpsehit, CId), mobj(CId, C),
        get(A, m_target, Old), set(A, m_target, CId), a_face_target(A), set(A, m_target, Old),
        set_mobj_state(A, 266),
        sfx_id(slop, S), start_sound_mo(C, S),
        get(C, m_type, CT), minfo(CT, raisestate, RS), set_mobj_state(C, RS),
        get(C, m_height, H), H4 is H << 2, set(C, m_height, H4),
        minfo(CT, flags, F), set(C, m_flags, F), minfo(CT, spawnhealth, HP), set(C, m_health, HP),
        set(C, m_target, 0)
    ;   a_chase(A) ).

pit_vile_check(Th) :-
    get(Th, m_type, Ty),
    (   noflag(Th, corpse) -> true
    ;   get(Th, m_tics, Ti), Ti =\= -1 -> true
    ;   minfo(Ty, raisestate, 0) -> true
    ;   minfo(Ty, radius, R1), minfo(3, radius, R2), MaxD is R1 + R2,
        get(Th, m_x, X), get(Th, m_y, Y), nb_getval(viletryx, VX), nb_getval(viletryy, VY),
        DX0 is X - VX, DY0 is Y - VY, w32(DX0, DX1), w32(DY0, DY1), abs32(DX1, DX), abs32(DY1, DY),
        (   ( DX > MaxD ; DY > MaxD ) -> true
        ;   get(Th, k_id, Id), nb_setval(corpsehit, Id),
            set(Th, m_momx, 0), set(Th, m_momy, 0),
            get(Th, m_height, H), H4 is H << 2, w32(H4, H4w), set(Th, m_height, H4w),
            ( check_position(Th, X, Y) -> Check = true ; Check = false ),
            get(Th, m_height, H5), H6 is H5 >> 2, set(Th, m_height, H6),
            Check == false
        )
    ).

a_fire(A) :-
    (   get(A, m_tracer, DId), DId =\= 0, mobj(DId, Dest),
        get(A, m_target, VId), mobj(VId, Vile),
        check_sight(Vile, Dest)
    ->  get(Dest, m_angle, DA), angle_fine(DA, FA),
        unset_thing_position(A),
        get(Dest, m_x, DX), get(Dest, m_y, DY), get(Dest, m_z, DZ),
        fcos(FA, C), fsin(FA, S), fixmul(1572864, C, OX), fixmul(1572864, S, OY),
        X is DX + OX, Y is DY + OY, w32(X, X1), w32(Y, Y1),
        set(A, m_x, X1), set(A, m_y, Y1), set(A, m_z, DZ),
        set_thing_position(A)
    ;   true ).

a_vile_target(A) :-
    (   target_of(A, T)
    ->  a_face_target(A),
        get(T, m_x, TX), get(T, m_z, TZ),
        spawn_mobj(TX, TX, TZ, 4, Fog),
        get(Fog, k_id, FId), set(A, m_tracer, FId),
        get(A, k_id, AId), set(Fog, m_target, AId),
        get(A, m_target, TId), set(Fog, m_tracer, TId),
        a_fire(Fog)
    ;   true ).

a_vile_attack(A) :-
    (   target_of(A, T)
    ->  a_face_target(A),
        (   check_sight(A, T)
        ->  sfx_id(barexp, S), start_sound_mo(A, S),
            damage_mobj(T, A, A, 20),
            get(T, m_type, TT), minfo(TT, mass, Mass), MZ is 65536000 // Mass, set(T, m_momz, MZ),
            get(A, m_angle, An), angle_fine(An, FA),
            (   get(A, m_tracer, FId), FId =\= 0, mobj(FId, Fire)
            ->  get(T, m_x, TX), get(T, m_y, TY), fcos(FA, C), fsin(FA, Sn),
                fixmul(1572864, C, OX), fixmul(1572864, Sn, OY),
                FX is TX - OX, FY is TY - OY, w32(FX, FX1), w32(FY, FY1),
                set(Fire, m_x, FX1), set(Fire, m_y, FY1),
                radius_attack(Fire, A, 70)
            ;   true )
        ;   true )
    ;   true ).

a_skull_attack(A) :-
    (   target_of(A, Dest)
    ->  addflag(A, skullfly),
        get(A, m_type, Ty), minfo(Ty, attacksound, AS), start_sound_mo(A, AS),
        a_face_target(A),
        get(A, m_angle, An), angle_fine(An, FA), fcos(FA, C), fsin(FA, S),
        fixmul(1310720, C, MX), fixmul(1310720, S, MY), set(A, m_momx, MX), set(A, m_momy, MY),
        get(Dest, m_x, DX), get(Dest, m_y, DY), get(A, m_x, X), get(A, m_y, Y),
        DDX is DX - X, DDY is DY - Y, w32(DDX, DDX1), w32(DDY, DDY1), approx_distance(DDX1, DDY1, D0),
        Dist is max(1, D0 // 1310720),
        get(Dest, m_z, DZ), get(Dest, m_height, DH), get(A, m_z, Z),
        MZ is (DZ + (DH >> 1) - Z) // Dist, set(A, m_momz, MZ)
    ;   true ).

pain_shoot_skull(A, Angle) :-
    nb_setval(skullcount, 0),
    for_each_mobj(count_skull),
    nb_getval(skullcount, Cnt),
    (   Cnt > 20 -> true
    ;   angle_fine(Angle, FA),
        get(A, m_type, Ty), minfo(Ty, radius, R1), minfo(18, radius, R2),
        Pre is 262144 + 3 * (R1 + R2) // 2,
        fcos(FA, C), fsin(FA, S), fixmul(Pre, C, OX), fixmul(Pre, S, OY),
        get(A, m_x, X0), get(A, m_y, Y0), get(A, m_z, Z0),
        X1 is X0 + OX, Y1 is Y0 + OY, Z1 is Z0 + 524288, w32(X1, X), w32(Y1, Y), w32(Z1, Z),
        spawn_mobj(X, Y, Z, 18, New),
        get(New, m_x, NX), get(New, m_y, NY),
        (   try_move(New, NX, NY)
        ->  get(A, m_target, T), set(New, m_target, T), a_skull_attack(New)
        ;   damage_mobj(New, A, A, 10000) )
    ).
count_skull(M) :- ( get(M, m_type, 18) -> nb_getval(skullcount, C), C1 is C + 1, nb_setval(skullcount, C1) ; true ).

a_scream(A) :-
    get(A, m_type, Ty), minfo(Ty, deathsound, DS),
    (   DS =:= 0 -> true
    ;   (   DS >= 59, DS =< 61 -> p_random(R), S is 59 + R mod 3
        ;   DS >= 62, DS =< 63 -> p_random(R), S is 62 + R mod 2
        ;   S = DS ),
        ( ( Ty =:= 19 ; Ty =:= 21 ) -> start_sound_mo(0, S) ; start_sound_mo(A, S) )
    ).

a_boss_death(A) :-
    get(A, m_type, Ty), gv(gamemap, Map), gv(gameepisode, Ep),
    (   gv(gamemode, commercial)
    ->  Map =:= 7, ( Ty =:= 8 ; Ty =:= 20 )
    ;   gv(gameversion, ultimate)
    ->  (   Ep =:= 1 -> Map =:= 8, Ty =:= 15
        ;   Ep =:= 2 -> Map =:= 8, Ty =:= 21
        ;   Ep =:= 3 -> Map =:= 8, Ty =:= 19
        ;   Ep =:= 4 -> ( Map =:= 6 -> Ty =:= 21 ; Map =:= 8 -> Ty =:= 19 ; fail )
        ;   Map =:= 8 )
    ;   Map =:= 8, ( Ty =:= 15 -> Ep =:= 1 ; true )
    ),
    !,
    (   \+ ( between(0, 3, I), player(I, P), get(P, p_ingame, 1), get(P, p_health, H), H > 0 ) -> true
    ;   a_boss_death2(A, Ty, Map, Ep) ).
a_boss_death(_).

a_boss_death2(A, Ty, Map, Ep) :-
    get(A, k_id, AId),
    nb_setval(bossalive, false),
    for_each_mobj(boss_alive_check(AId, Ty)),
    (   nb_getval(bossalive, true) -> true
    ;   gv(gamemode, commercial)
    ->  ( Map =:= 7, Ty =:= 8 -> ev_do_floor_tag(666, 1)
        ; Map =:= 7, Ty =:= 20 -> ev_do_floor_tag(667, 5)
        ; exit_level )
    ;   Ep =:= 1 -> ev_do_floor_tag(666, 1)
    ;   Ep =:= 4, Map =:= 6 -> ev_do_door_tag(666, 6)
    ;   Ep =:= 4, Map =:= 8 -> ev_do_floor_tag(666, 1)
    ;   exit_level ).

boss_alive_check(AId, Ty, M) :-
    ( get(M, k_id, Id), Id =\= AId, get(M, m_type, Ty), get(M, m_health, H), H > 0 -> nb_setval(bossalive, true) ; true ).

a_keen_die(A) :-
    clrflag(A, solid),
    get(A, k_id, AId), get(A, m_type, Ty),
    nb_setval(bossalive, false),
    for_each_mobj(boss_alive_check(AId, Ty)),
    ( nb_getval(bossalive, true) -> true ; ev_do_door_tag(666, 3) ).

a_brain_awake :-
    nb_setval(braintargets, []), nb_setval(braintargeton, 0),
    for_each_mobj(collect_brain_target),
    sfx_id(bossit, S), start_sound_mo(0, S).
collect_brain_target(M) :-
    ( get(M, m_type, 27) -> get(M, k_id, Id), nb_getval(braintargets, L), append(L, [Id], L1), nb_setval(braintargets, L1) ; true ).

a_brain_scream(A) :-
    get(A, m_x, X0), get(A, m_y, Y0),
    XS is X0 - 12845056, XE is X0 + 20971520,
    brain_scream_loop(XS, XE, Y0),
    sfx_id(bosdth, S), start_sound_mo(0, S).
brain_scream_loop(X, XE, Y0) :-
    (   X >= XE -> true
    ;   Y is Y0 - 20971520,
        p_random(R), Z is 128 + R * 2 * 65536,
        spawn_mobj(X, Y, Z, 33, Th),
        p_random(R2), MZ is R2 * 512, set(Th, m_momz, MZ),
        set_mobj_state(Th, 799),
        p_random(R3), get(Th, m_tics, Ti), Ti1 is max(1, Ti - (R3 /\ 7)), set(Th, m_tics, Ti1),
        X1 is X + 524288, brain_scream_loop(X1, XE, Y0)
    ).

a_brain_explode(A) :-
    get(A, m_x, X0), get(A, m_y, Y),
    p_spread(11, D), X is X0 + D,
    p_random(R), Z is 128 + R * 2 * 65536,
    spawn_mobj(X, Y, Z, 33, Th),
    p_random(R2), MZ is R2 * 512, set(Th, m_momz, MZ),
    set_mobj_state(Th, 799),
    p_random(R3), get(Th, m_tics, Ti), Ti1 is max(1, Ti - (R3 /\ 7)), set(Th, m_tics, Ti1).

a_brain_spit(A) :-
    % the switch lives for the whole program run (06 section 8): never reset by a level or new game
    ( nb_current(brain_easy_switch, E0) -> true ; E0 = 0 ), E is E0 xor 1, nb_setval(brain_easy_switch, E),
    (   gv(gameskill, Sk), Sk =< 1, E =:= 0 -> true
    ;   nb_getval(braintargets, L), L == [] -> true
    ;   nb_getval(braintargets, L), length(L, N), nb_getval(braintargeton, On),
        nth0(On, L, TId), On1 is (On + 1) mod N, nb_setval(braintargeton, On1),
        mobj(TId, Targ),
        spawn_missile(A, Targ, 28, New),
        set(New, m_target, TId),
        get(Targ, m_y, TY), get(A, m_y, AY), get(New, m_momy, MY), get(New, m_state, St), stinfo(St, tics, Ti),
        RT is ((TY - AY) // MY) // Ti, set(New, m_reactiontime, RT),
        sfx_id(bospit, S), start_sound_mo(0, S)
    ).

a_spawn_fly(A) :-
    get(A, m_reactiontime, RT), RT1 is RT - 1, w32(RT1, RT2), set(A, m_reactiontime, RT2),
    (   RT2 =\= 0 -> true
    ;   ( target_of(A, T) -> get(T, m_x, TX), get(T, m_y, TY), get(T, m_z, TZ) ; TX = 0, TY = 0, TZ = 0 ),
        spawn_mobj(TX, TY, TZ, 29, Fog), sfx_id(telept, S), start_sound_mo(Fog, S),
        p_random(R),
        (   R < 50 -> Ty = 11 ; R < 90 -> Ty = 12 ; R < 120 -> Ty = 13 ; R < 130 -> Ty = 22
        ;   R < 160 -> Ty = 14 ; R < 162 -> Ty = 3 ; R < 172 -> Ty = 5 ; R < 192 -> Ty = 20
        ;   R < 222 -> Ty = 8 ; R < 246 -> Ty = 17 ; Ty = 15 ),
        spawn_mobj(TX, TY, TZ, Ty, New),
        ( look_for_players(New, true) -> minfo(Ty, seestate, See), set_mobj_state(New, See) ; true ),
        get(New, m_x, NX), get(New, m_y, NY),
        ( teleport_move(New, NX, NY) -> true ; true ),
        remove_mobj(A)
    ).

a_bfg_spray(Mo) :-
    get(Mo, m_angle, An0),
    ( target_of(Mo, Src) -> true ; Src = 0 ),
    forall(between(0, 39, I),
           ( An is (An0 - 0x20000000 + I * 0x01999999) /\ 0xFFFFFFFF,
             aim_line_attack(Src, An, 67108864, _),
             (   nb_getval(linetarget, LT), LT =\= 0
             ->  mobj(LT, T), get(T, m_x, X), get(T, m_y, Y), get(T, m_z, Z), get(T, m_height, H),
                 Z1 is Z + (H >> 2), spawn_mobj(X, Y, Z1, 42, _),
                 bfg_damage(15, 0, D),
                 damage_mobj(T, Src, Src, D)
             ;   true ) )).
bfg_damage(0, D, D) :- !.
bfg_damage(N, D0, D) :- p_random(R), D1 is D0 + (R /\ 7) + 1, N1 is N - 1, bfg_damage(N1, D1, D).
