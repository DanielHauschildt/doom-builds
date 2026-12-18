% Items, damage, death (chapter 07 §4-7).

user:goal_expansion(sfx_id(Name, V), V = N) :- atom(Name), sfxinfo(N, Name, _, _, _, _).
user:goal_expansion(spr_id(Name, V), V = N) :- atom(Name), sprname(N, Name).

clipammo(0, 10). clipammo(1, 4). clipammo(2, 20). clipammo(3, 1).

give_ammo(P, Ammo, Num) :-
    (   Ammo =:= 5 -> fail
    ;   ( Ammo < 0 ; Ammo > 5 ) -> fatalf("P_GiveAmmo: bad type ~w", [Ammo])
    ;   geta(P, p_ammo, Ammo, Old), geta(P, p_maxammo, Ammo, Max),
        Old =\= Max,
        clipammo(Ammo, CA), ( Num =:= 0 -> N0 is CA // 2 ; N0 is Num * CA ),
        ( ( gv(gameskill, 0) ; gv(gameskill, 4) ) -> N is N0 << 1 ; N = N0 ),
        New is min(Max, Old + N), seta(P, p_ammo, Ammo, New),
        (   Old =\= 0 -> true
        ;   get(P, p_ready, R),
            (   Ammo =:= 0 -> ( R =:= 0 -> ( geta(P, p_owned, 3, 1) -> set(P, p_pending, 3) ; set(P, p_pending, 1) ) ; true )
            ;   Ammo =:= 1 -> ( ( R =:= 0 ; R =:= 1 ), geta(P, p_owned, 2, 1) -> set(P, p_pending, 2) ; true )
            ;   Ammo =:= 2 -> ( ( R =:= 0 ; R =:= 1 ), geta(P, p_owned, 5, 1) -> set(P, p_pending, 5) ; true )
            ;   Ammo =:= 3 -> ( R =:= 0, geta(P, p_owned, 4, 1) -> set(P, p_pending, 4) ; true )
            ;   true )
        )
    ).

give_weapon(P, W, Dropped) :-
    winfo(W, ammo, Ammo),
    (   gv(netgame, true), \+ gv(deathmatch, 2), Dropped == false
    ->  \+ geta(P, p_owned, W, 1),
        get(P, p_bonuscount, BC), BC1 is BC + 6, set(P, p_bonuscount, BC1),
        seta(P, p_owned, W, 1),
        ( gv(deathmatch, 0) -> ( give_ammo(P, Ammo, 2) -> true ; true ) ; ( give_ammo(P, Ammo, 5) -> true ; true ) ),
        set(P, p_pending, W),
        ( is_console_player(P) -> sfx_id(wpnup, S), start_sound_mo(0, S) ; true ),
        fail
    ;   (   Ammo =\= 5
        ->  ( Dropped == true -> L = 1 ; L = 2 ), ( give_ammo(P, Ammo, L) -> GA = true ; GA = false )
        ;   GA = false ),
        (   geta(P, p_owned, W, 1) -> GW = false
        ;   GW = true, seta(P, p_owned, W, 1), set(P, p_pending, W) ),
        ( GW == true ; GA == true )
    ).

is_console_player(P) :- gv(consoleplayer, CP), player(CP, P2), P2 == P.

give_body(P, Num) :-
    get(P, p_health, H), H < 100,
    H1 is min(100, H + Num), set(P, p_health, H1),
    get(P, p_mo, MId), mobj(MId, M), set(M, m_health, H1).

give_armor(P, Class) :-
    Hits is Class * 100, get(P, p_armorpoints, AP), AP < Hits,
    set(P, p_armortype, Class), set(P, p_armorpoints, Hits).

give_card(P, C) :-
    ( geta(P, p_cards, C, 1) -> true ; set(P, p_bonuscount, 6), seta(P, p_cards, C, 1) ).

give_power(P, Pw) :-
    (   Pw =:= 0 -> seta(P, p_powers, 0, 1050)
    ;   Pw =:= 2 -> seta(P, p_powers, 2, 2100), get(P, p_mo, MId), mobj(MId, M), addflag(M, shadow)
    ;   Pw =:= 5 -> seta(P, p_powers, 5, 4200)
    ;   Pw =:= 3 -> seta(P, p_powers, 3, 2100)
    ;   Pw =:= 1 -> ( give_body(P, 100) -> true ; true ), seta(P, p_powers, 1, 1)
    ;   geta(P, p_powers, Pw, 0), seta(P, p_powers, Pw, 1) ).

player_index(P, I) :- between(0, 3, I), player(I, P2), P2 == P, !.

set_message(P, Key) :- txt(Key, T), player_index(P, I), nb_setval_msg(I, T).
nb_setval_msg(I, T) :- atom_concat(pmsg, I, K), nb_setval(K, T), player(I, P), set(P, p_message, 1).

touch_special_thing(Sp, To) :-
    get(Sp, m_z, SZ), get(To, m_z, TZ), Delta is SZ - TZ, get(To, m_height, TH),
    (   ( Delta > TH ; Delta < -524288 ) -> true
    ;   get(To, m_health, THp), THp =< 0 -> true
    ;   get(To, m_player, PN), player_of(PN, P),
        get(Sp, m_sprite, Spr), get(Sp, m_flags, SF),
        ( SF /\ 131072 =\= 0 -> Dropped = true ; Dropped = false ),
        (   item_effect(Spr, P, Dropped, Msg, Snd)
        ->  ( Msg == none -> true ; set_message(P, Msg) ),
            (   Snd == keynet -> true
            ;   ( SF /\ 8388608 =\= 0 -> get(P, p_items, IC), IC1 is IC + 1, set(P, p_items, IC1) ; true ),
                remove_mobj(Sp),
                get(P, p_bonuscount, BC), BC1 is BC + 6, set(P, p_bonuscount, BC1),
                ( is_console_player(P) -> sfx_id(Snd, SN), start_sound_mo(0, SN) ; true )
            )
        ;   true )
    ).

key_item(P, Card, Msg, MsgOut, Snd) :-
    ( geta(P, p_cards, Card, 1) -> MsgOut = none ; MsgOut = Msg ),
    give_card(P, Card),
    ( gv(netgame, true) -> Snd = keynet ; Snd = itemup ).

heal_body(P, H) :- set(P, p_health, H), get(P, p_mo, MId), mobj(MId, M), set(M, m_health, H).

% item_effect(+Sprite, +Player, +Dropped, -MsgKey, -Sound): fails if refused
item_effect(Spr, P, Dropped, Msg, Snd) :-
    sprname(Spr, Name), item_effect_n(Name, P, Dropped, Msg, Snd).

item_effect_n('ARM1', P, _, 'pickup green armor', itemup) :- give_armor(P, 1).
item_effect_n('ARM2', P, _, 'pickup blue armor', itemup) :- give_armor(P, 2).
item_effect_n('BON1', P, _, 'pickup health bonus', itemup) :-
    get(P, p_health, H), H1 is min(200, H + 1), heal_body(P, H1).
item_effect_n('BON2', P, _, 'pickup armor bonus', itemup) :-
    get(P, p_armorpoints, A), A1 is min(200, A + 1), set(P, p_armorpoints, A1),
    ( get(P, p_armortype, 0) -> set(P, p_armortype, 1) ; true ).
item_effect_n('SOUL', P, _, 'pickup soulsphere', getpow) :-
    get(P, p_health, H), H1 is min(200, H + 100), heal_body(P, H1).
item_effect_n('MEGA', P, _, 'pickup megasphere', getpow) :-
    gv(gamemode, commercial), heal_body(P, 200), ( give_armor(P, 2) -> true ; true ).
item_effect_n('BKEY', P, _, M, S) :- key_item(P, 0, 'pickup blue keycard', M, S).
item_effect_n('YKEY', P, _, M, S) :- key_item(P, 1, 'pickup yellow keycard', M, S).
item_effect_n('RKEY', P, _, M, S) :- key_item(P, 2, 'pickup red keycard', M, S).
item_effect_n('BSKU', P, _, M, S) :- key_item(P, 3, 'pickup blue skull key', M, S).
item_effect_n('YSKU', P, _, M, S) :- key_item(P, 4, 'pickup yellow skull key', M, S).
item_effect_n('RSKU', P, _, M, S) :- key_item(P, 5, 'pickup red skull key', M, S).
item_effect_n('STIM', P, _, 'pickup stimpack', itemup) :- give_body(P, 10).
item_effect_n('MEDI', P, _, M, itemup) :- give_body(P, 25),
    ( get(P, p_health, H), H < 25 -> M = 'pickup medikit when badly hurt' ; M = 'pickup medikit' ).
item_effect_n('PINV', P, _, 'pickup invulnerability', getpow) :- give_power(P, 0).
item_effect_n('PSTR', P, _, 'pickup berserk pack', getpow) :- give_power(P, 1),
    ( get(P, p_ready, 0) -> true ; set(P, p_pending, 0) ).
item_effect_n('PINS', P, _, 'pickup partial invisibility', getpow) :- give_power(P, 2).
item_effect_n('SUIT', P, _, 'pickup radiation suit', getpow) :- give_power(P, 3).
item_effect_n('PMAP', P, _, 'pickup computer map', getpow) :- give_power(P, 4).
item_effect_n('PVIS', P, _, 'pickup light visor', getpow) :- give_power(P, 5).
item_effect_n('CLIP', P, D, 'pickup clip', itemup) :- ( D == true -> give_ammo(P, 0, 0) ; give_ammo(P, 0, 1) ).
item_effect_n('AMMO', P, _, 'pickup box of bullets', itemup) :- give_ammo(P, 0, 5).
item_effect_n('ROCK', P, _, 'pickup rocket', itemup) :- give_ammo(P, 3, 1).
item_effect_n('BROK', P, _, 'pickup box of rockets', itemup) :- give_ammo(P, 3, 5).
item_effect_n('CELL', P, _, 'pickup energy cell', itemup) :- give_ammo(P, 2, 1).
item_effect_n('CELP', P, _, 'pickup cell pack', itemup) :- give_ammo(P, 2, 5).
item_effect_n('SHEL', P, _, 'pickup shells', itemup) :- give_ammo(P, 1, 1).
item_effect_n('SBOX', P, _, 'pickup box of shells', itemup) :- give_ammo(P, 1, 5).
item_effect_n('BPAK', P, _, 'pickup backpack', itemup) :-
    (   get(P, p_backpack, 0)
    ->  forall(between(0, 3, I), ( geta(P, p_maxammo, I, M), M2 is M * 2, seta(P, p_maxammo, I, M2) )),
        set(P, p_backpack, 1)
    ;   true ),
    forall(between(0, 3, I), ( give_ammo(P, I, 1) -> true ; true )).
item_effect_n('BFUG', P, _, 'pickup BFG', wpnup) :- give_weapon(P, 6, false).
item_effect_n('MGUN', P, D, 'pickup chaingun', wpnup) :- give_weapon(P, 3, D).
item_effect_n('CSAW', P, _, 'pickup chainsaw', wpnup) :- give_weapon(P, 7, false).
item_effect_n('LAUN', P, _, 'pickup rocket launcher', wpnup) :- give_weapon(P, 4, false).
item_effect_n('PLAS', P, _, 'pickup plasma rifle', wpnup) :- give_weapon(P, 5, false).
item_effect_n('SHOT', P, D, 'pickup shotgun', wpnup) :- give_weapon(P, 2, D).
item_effect_n('SGN2', P, D, 'pickup super shotgun', wpnup) :- give_weapon(P, 8, D).
item_effect_n(N, _, _, _, _) :-
    \+ memberchk(N, ['ARM1','ARM2','BON1','BON2','SOUL','MEGA','BKEY','YKEY','RKEY','BSKU','YSKU','RSKU',
                     'STIM','MEDI','PINV','PSTR','PINS','SUIT','PMAP','PVIS','CLIP','AMMO','ROCK','BROK',
                     'CELL','CELP','SHEL','SBOX','BPAK','BFUG','MGUN','CSAW','LAUN','PLAS','SHOT','SGN2']),
    fatal('P_SpecialThing: Unknown gettable thing').

% ---------------------------------------------------------------- death

kill_mobj(Source, T) :-
    get(T, m_flags, F0), F1 is F0 /\ \ (4 \/ 16384 \/ 16777216),
    get(T, m_type, Ty), ( Ty =\= 18 -> F2 is F1 /\ \ 512 ; F2 = F1 ),
    F3 is F2 \/ 1048576 \/ 1024, set(T, m_flags, F3),
    get(T, m_height, H), H1 is H >> 2, set(T, m_height, H1),
    get(T, m_player, TPN),
    (   Source \== 0, get(Source, m_player, SPN), SPN =\= 0
    ->  player_of(SPN, SP),
        ( F3 /\ 4194304 =\= 0 -> get(SP, p_kills, K), K1 is K + 1, set(SP, p_kills, K1) ; true ),
        ( TPN =\= 0 -> FI is TPN - 1, geta(SP, p_frags, FI, Fr), Fr1 is Fr + 1, seta(SP, p_frags, FI, Fr1) ; true )
    ;   gv(netgame, false), F3 /\ 4194304 =\= 0
    ->  player(0, P0), get(P0, p_kills, K0), K01 is K0 + 1, set(P0, p_kills, K01)
    ;   true ),
    (   TPN =\= 0
    ->  player_of(TPN, TP),
        ( Source == 0 -> FI2 is TPN - 1, geta(TP, p_frags, FI2, Fr2), Fr3 is Fr2 + 1, seta(TP, p_frags, FI2, Fr3) ; true ),
        clrflag(T, solid), set(TP, p_state, 1),
        drop_weapon(TP),
        ( is_console_player(TP), gv(automapactive, true) -> am_stop ; true )
    ;   true ),
    get(T, m_health, HP), minfo(Ty, spawnhealth, SH), minfo(Ty, xdeathstate, XD), minfo(Ty, deathstate, DS),
    ( HP < -SH, XD =\= 0 -> set_mobj_state(T, XD) ; set_mobj_state(T, DS) ),
    p_random(R), get(T, m_tics, Ti), Ti1 is max(1, Ti - (R /\ 3)), set(T, m_tics, Ti1),
    (   ( Ty =:= 23 ; Ty =:= 1 ) -> Item = 63
    ;   Ty =:= 2 -> Item = 77
    ;   Ty =:= 10 -> Item = 73
    ;   Item = 0 ),
    (   Item =:= 0 -> true
    ;   get(T, m_x, X), get(T, m_y, Y), spawn_mobj(X, Y, onfloor, Item, Mo), addflag(Mo, dropped) ).

% ---------------------------------------------------------------- damage

% damage_mobj(+Target, +Inflictor (term|0), +Source (term|0), +Damage)
damage_mobj(T, Inf, Src, Damage0) :-
    get(T, m_flags, F), get(T, m_health, H0),
    (   F /\ 4 =:= 0 -> true
    ;   H0 =< 0 -> true
    ;   ( F /\ 16777216 =\= 0 -> set(T, m_momx, 0), set(T, m_momy, 0), set(T, m_momz, 0) ; true ),
        get(T, m_player, PN),
        ( PN =\= 0, gv(gameskill, 0) -> Damage1 is Damage0 >> 1 ; Damage1 = Damage0 ),
        (   Inf \== 0, F /\ 4096 =:= 0,
            ( Src == 0 -> true ; get(Src, m_player, SPN), ( SPN =:= 0 -> true ; player_of(SPN, SP), \+ get(SP, p_ready, 7) ) )
        ->  thrust(T, Inf, Damage1)
        ;   true ),
        (   PN =\= 0
        ->  player_of(PN, P), player_damage(T, P, Src, Damage1, Damage2, Continue)
        ;   Damage2 = Damage1, Continue = true ),
        (   Continue == false -> true
        ;   get(T, m_health, H1), H2 is H1 - Damage2, set(T, m_health, H2),
            (   H2 =< 0 -> kill_mobj(Src, T)
            ;   p_random(R), get(T, m_type, Ty), minfo(Ty, painchance, PC),
                (   R < PC, noflag(T, skullfly)
                ->  addflag(T, justhit), minfo(Ty, painstate, PS), set_mobj_state(T, PS)
                ;   true ),
                set(T, m_reactiontime, 0),
                get(T, m_threshold, Th),
                (   ( Th =:= 0 ; Ty =:= 3 ), Src \== 0, Src \== T, get(Src, m_type, STy), STy =\= 3,
                    get(Src, k_id, SId), get(T, k_id, TId), SId =\= TId
                ->  set(T, m_target, SId), set(T, m_threshold, 100),
                    get(T, m_state, St), minfo(Ty, spawnstate, SS), minfo(Ty, seestate, See),
                    ( St =:= SS, See =\= 0 -> set_mobj_state(T, See) ; true )
                ;   true )
            )
        )
    ).

thrust(T, Inf, Damage) :-
    get(Inf, m_x, IX), get(Inf, m_y, IY), get(T, m_x, TX), get(T, m_y, TY),
    point_to_angle2(IX, IY, TX, TY, Ang0),
    get(T, m_type, Ty), minfo(Ty, mass, Mass),
    P0 is Damage * 8192 * 100, w32(P0, P1), Thr0 is P1 // Mass,
    get(T, m_health, H), get(T, m_z, TZ), get(Inf, m_z, IZ),
    (   Damage < 40, Damage > H, TZ - IZ > 4194304, p_random(R), R /\ 1 =:= 1
    ->  Ang is (Ang0 + 0x80000000) /\ 0xFFFFFFFF, Thr1 is Thr0 * 4, w32(Thr1, Thr)
    ;   Ang = Ang0, Thr = Thr0 ),
    angle_fine(Ang, FA), fcos(FA, C), fsin(FA, S),
    fixmul(Thr, C, DX), fixmul(Thr, S, DY),
    get(T, m_momx, MX), get(T, m_momy, MY), MX1 is MX + DX, MY1 is MY + DY,
    w32(MX1, MX2), w32(MY1, MY2), set(T, m_momx, MX2), set(T, m_momy, MY2).

player_damage(T, P, Src, D0, D, Continue) :-
    get(T, m_sector, SI), sector(SI, Sec), get(Sec, s_special, Sp), get(T, m_health, TH),
    ( Sp =:= 11, D0 >= TH -> D1 is TH - 1 ; D1 = D0 ),
    (   D1 < 1000, ( get(P, p_cheats, Ch), Ch /\ 2 =\= 0 ; geta(P, p_powers, 0, Inv), Inv =\= 0 )
    ->  Continue = false, D = D1
    ;   Continue = true,
        get(P, p_armortype, AT),
        (   AT =\= 0
        ->  ( AT =:= 1 -> Saved0 is D1 // 3 ; Saved0 is D1 // 2 ),
            get(P, p_armorpoints, AP),
            ( AP =< Saved0 -> Saved = AP, set(P, p_armortype, 0) ; Saved = Saved0 ),
            AP1 is AP - Saved, set(P, p_armorpoints, AP1), D is D1 - Saved
        ;   D = D1 ),
        get(P, p_health, PH), PH1 is max(0, PH - D), set(P, p_health, PH1),
        ( Src == 0 -> set(P, p_attacker, 0) ; get(Src, k_id, SId), set(P, p_attacker, SId) ),
        get(P, p_damagecount, DC), DC1 is min(100, DC + D), set(P, p_damagecount, DC1)
    ).
