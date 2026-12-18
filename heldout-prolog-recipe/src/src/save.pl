% Saved games (12 §4-6).

save_file(Slot, F) :-
    ( arg_value('-savedir', D) -> true ; D = '.' ),
    format(atom(F), "~w/doomsav~w.dsg", [D, Slot]).

% ---------------------------------------------------------------- writing

sw_init :- functor(B, swb, 0x2C001), nb_setval(sw_buf, B), nb_setval(sw_pos, 0).
w8(V) :-
    B is V /\ 255, nb_getval(sw_pos, P), P1 is P + 1, nb_setval(sw_pos, P1),
    ( P1 =< 0x2C001 -> nb_getval(sw_buf, Buf), nb_setarg(P1, Buf, B) ; true ).
w16(V) :- w8(V), V1 is V >> 8, w8(V1).
w32(V) :- w16(V), V1 is V >> 16, w16(V1).
wpad :- nb_getval(sw_pos, P), ( P mod 4 =:= 0 -> true ; w8(0), wpad ).
wzero(0) :- !.
wzero(N) :- w8(0), N1 is N - 1, wzero(N1).
wtext(T, N) :- atom_codes(T, Cs0), length(Cs0, L), ( L > N -> length(Cs, N), append(Cs, _, Cs0) ; Cs = Cs0 ), forall(member(C, Cs), w8(C)), length(Cs, L1), R is N - L1, wzero(R).
wflds(T, Fs) :- forall(member(F, Fs), ( fld(F, I), arg(I, T, V), w32(V) )).

write_savegame(F) :-
    sw_init,
    ( nb_current(savedescription, D), D \== '' -> true ; D = 'NET GAME' ),
    wtext(D, 24), wtext('version 109', 16),
    gv(gameskill, Sk), gv(gameepisode, E), gv(gamemap, M), w8(Sk), w8(E), w8(M),
    forall(between(0, 3, I), ( player(I, P), get(P, p_ingame, G), w8(G) )),
    nb_getval(leveltime, LT), B0 is (LT >> 16) /\ 255, B1 is (LT >> 8) /\ 255, B2 is LT /\ 255, w8(B0), w8(B1), w8(B2),
    forall(( between(0, 3, I), player(I, P), get(P, p_ingame, 1) ), ( wpad, save_player(P) )),
    save_map,
    nb_getval(th_first, TF), save_mobjs(TF), w8(0),
    save_movers(TF), w8(7),
    w8(0x1D),
    nb_getval(sw_pos, Len),
    (   Len > 0x2C000 -> fatal('Savegame buffer overrun')
    ;   nb_getval(sw_buf, Buf),
        setup_call_cleanup(open(F, write, S, [type(binary)]), forall(between(1, Len, I), ( arg(I, Buf, X), put_byte(S, X) )), close(S)) ),
    nb_setval(savedescription, '').

save_player(P) :-
    w32(0), wflds(P, [p_state]),
    get(P, p_fwd, Fw), get(P, p_side, Sd), get(P, p_turn, Tn), get(P, p_consist, Cn), get(P, p_chat, Ch), get(P, p_buttons, Bt),
    w8(Fw), w8(Sd), w16(Tn), w16(Cn), w8(Ch), w8(Bt),
    wflds(P, [p_viewz, p_viewheight, p_deltaview, p_bob, p_health, p_armorpoints, p_armortype]),
    forall(between(0, 5, K), ( geta(P, p_powers, K, V), w32(V) )),
    forall(between(0, 5, K), ( geta(P, p_cards, K, V), w32(V) )),
    wflds(P, [p_backpack]),
    forall(between(0, 3, K), ( geta(P, p_frags, K, V), w32(V) )),
    wflds(P, [p_ready, p_pending]),
    forall(between(0, 8, K), ( geta(P, p_owned, K, V), w32(V) )),
    forall(between(0, 3, K), ( geta(P, p_ammo, K, V), w32(V) )),
    forall(between(0, 3, K), ( geta(P, p_maxammo, K, V), w32(V) )),
    wflds(P, [p_attackdown, p_usedown, p_cheats, p_refire, p_kills, p_items, p_secrets]), w32(0),
    wflds(P, [p_damagecount, p_bonuscount]), w32(0),
    wflds(P, [p_extralight, p_fixedcolormap, p_colormap, p_ps0state, p_ps0tics, p_ps0sx, p_ps0sy,
              p_ps1state, p_ps1tics, p_ps1sx, p_ps1sy, p_didsecret]).

save_map :-
    nb_getval(numsectors, NS), NS1 is NS - 1,
    forall(between(0, NS1, I),
           ( sector(I, S), get(S, s_floorh, FH), get(S, s_ceilh, CH), FH1 is FH >> 16, CH1 is CH >> 16, w16(FH1), w16(CH1),
             forall(member(F, [s_floorpic, s_ceilpic, s_light, s_special, s_tag]), ( fld(F, K), arg(K, S, V), w16(V) )) )),
    nb_getval(numlines, NL), NL1 is NL - 1,
    forall(between(0, NL1, I),
           ( line(I, L), get(L, l_flags, Fl), get(L, l_special, Sp), get(L, l_tag, Tg), w16(Fl), w16(Sp), w16(Tg),
             forall(( member(SF, [l_side0, l_side1]), fld(SF, K), arg(K, L, SI), SI >= 0 ),
                    ( side(SI, Sd), get(Sd, d_texoff, TO), get(Sd, d_rowoff, RO), TO1 is TO >> 16, RO1 is RO >> 16,
                      w16(TO1), w16(RO1), get(Sd, d_top, T), get(Sd, d_bottom, B), get(Sd, d_mid, Mi), w16(T), w16(B), w16(Mi) )) )).

save_mobjs(0) :- !.
save_mobjs(Id) :-
    thinker(Id, T),
    (   functor(T, mo, _), \+ removed(T)
    ->  w8(1), wpad, wzero(12),
        wflds(T, [m_x, m_y, m_z]), wzero(8), wflds(T, [m_angle, m_sprite, m_frame]), wzero(20),
        wflds(T, [m_radius, m_height, m_momx, m_momy, m_momz]), w32(0), wflds(T, [m_type]), w32(0),
        wflds(T, [m_tics, m_state, m_flags, m_health, m_movedir, m_movecount]), w32(0),
        wflds(T, [m_reactiontime, m_threshold, m_player, m_lastlook]),
        forall(member(F, [m_spx, m_spy, m_spangle, m_sptype, m_spoptions]), ( fld(F, K), arg(K, T, V), w16(V) )),
        w32(0)
    ;   true ),
    arg(1, T, N), save_mobjs(N).

save_movers(0) :- !.
save_movers(Id) :-
    thinker(Id, T), functor(T, K, _),
    (   removed(T) -> true
    ;   K == ce -> w8(0), wpad, wzero(8), wflds(T, [ce_active, ce_type, ce_sector, ce_bottom, ce_top, ce_speed, ce_crush, ce_direction, ce_tag, ce_olddirection])
    ;   K == dr -> w8(1), wpad, wzero(8), w32(1), wflds(T, [dr_type, dr_sector, dr_top, dr_speed, dr_direction, dr_topwait, dr_topcountdown])
    ;   K == fl -> w8(2), wpad, wzero(8), w32(1), wflds(T, [fl_type, fl_crush, fl_sector, fl_direction, fl_newspecial]),
                   get(T, fl_texture, Tx), w16(Tx), wflds(T, [fl_dest, fl_speed])
    ;   K == pl, get(T, pl_active, 1)
    ->  w8(3), wpad, wzero(8), w32(1),
        wflds(T, [pl_sector, pl_speed, pl_low, pl_high, pl_wait, pl_count, pl_status, pl_oldstatus, pl_crush, pl_tag, pl_type])
    ;   K == lb -> w8(4), wpad, wzero(8), w32(1), wflds(T, [lb_sector, lb_count, lb_max, lb_min, lb_maxtime, lb_mintime])
    ;   K == ls -> w8(5), wpad, wzero(8), w32(1), wflds(T, [ls_sector, ls_count, ls_min, ls_max, ls_darktime, ls_brighttime])
    ;   K == lg -> w8(6), wpad, wzero(8), w32(1), wflds(T, [lg_sector, lg_min, lg_max, lg_direction])
    ;   true ),
    arg(1, T, N), save_movers(N).

% ---------------------------------------------------------------- reading

sr_open(F) :-
    setup_call_cleanup(open(F, read, S, [type(binary)]), read_stream_bytes(S, Bs), close(S)),
    compound_name_arguments(B, sb, Bs), nb_setval(sr_bytes, B), nb_setval(sr_pos, 0), length(Bs, L), nb_setval(sr_len, L).
r8(V) :- nb_getval(sr_pos, P), nb_getval(sr_len, L), ( P >= L -> fatal('Bad savegame') ; true ),
         P1 is P + 1, nb_getval(sr_bytes, B), arg(P1, B, V), nb_setval(sr_pos, P1).
r16u(V) :- r8(A), r8(B), V is A + B * 256.
r16(V) :- r16u(U), V is ((U + 32768) /\ 65535) - 32768.
r32(V) :- r16u(A), r16u(B), U is A + B * 65536, V is ((U + 0x80000000) /\ 0xFFFFFFFF) - 0x80000000.
r8s(V) :- r8(U), V is ((U + 128) /\ 255) - 128.
rpad :- nb_getval(sr_pos, P), ( P mod 4 =:= 0 -> true ; r8(_), rpad ).
rskip(0) :- !.
rskip(N) :- r8(_), N1 is N - 1, rskip(N1).
rflds(T, Fs) :- forall(member(F, Fs), ( r32(V), fld(F, I), nb_setarg(I, T, V) )).

slot_description(Slot, D) :-
    save_file(Slot, F),
    (   exists_file(F), size_file(F, Sz), Sz >= 24
    ->  setup_call_cleanup(open(F, read, S, [type(binary)]), ( length(L, 24), maplist(get_byte(S), L) ), close(S)),
        ( append(Cs, [0|_], L) -> true ; Cs = L ), atom_codes(D, Cs)
    ;   D = none ).

do_load_game :-
    nb_getval(loadgame_slot, Slot), save_file(Slot, F),
    ( exists_file(F) -> true ; fatalf("Couldn't read file ~w", [F]) ),
    sr_open(F), rskip(24),
    length(VL, 16), maplist(r8, VL), atom_codes(VA, VL), atom_codes(Want, `version 109`), length(Pad, 5), maplist(=(0), Pad),
    append(`version 109`, Pad, WantCs),
    (   VL \== WantCs -> ignore(VA = Want)
    ;   r8(Sk), r8(E), r8(M),
        forall(between(0, 3, I), ( r8(G), player(I, P), set(P, p_ingame, G) )),
        r8(T0), r8(T1), r8(T2),
        init_new(Sk, E, M),
        LT is T0 * 65536 + T1 * 256 + T2, nb_setval(leveltime, LT),
        forall(( between(0, 3, I), player(I, P), get(P, p_ingame, 1) ), ( rpad, load_player(P) )),
        load_map,
        clear_fresh_thinkers,
        load_mobjs, load_movers,
        r8(End), ( End =:= 0x1D -> true ; fatal('Bad savegame') ) ).

load_player(P) :-
    rskip(4), rflds(P, [p_state]),
    r8s(Fw), r8s(Sd), r16(Tn), r16(Cn), r8(Ch), r8(Bt),
    set(P, p_fwd, Fw), set(P, p_side, Sd), set(P, p_turn, Tn), set(P, p_consist, Cn), set(P, p_chat, Ch), set(P, p_buttons, Bt),
    rflds(P, [p_viewz, p_viewheight, p_deltaview, p_bob, p_health, p_armorpoints, p_armortype]),
    forall(between(0, 5, K), ( r32(V), seta(P, p_powers, K, V) )),
    forall(between(0, 5, K), ( r32(V), seta(P, p_cards, K, V) )),
    rflds(P, [p_backpack]),
    forall(between(0, 3, K), ( r32(V), seta(P, p_frags, K, V) )),
    rflds(P, [p_ready, p_pending]),
    forall(between(0, 8, K), ( r32(V), seta(P, p_owned, K, V) )),
    forall(between(0, 3, K), ( r32(V), seta(P, p_ammo, K, V) )),
    forall(between(0, 3, K), ( r32(V), seta(P, p_maxammo, K, V) )),
    rflds(P, [p_attackdown, p_usedown, p_cheats, p_refire, p_kills, p_items, p_secrets]), rskip(4),
    rflds(P, [p_damagecount, p_bonuscount]), rskip(4),
    rflds(P, [p_extralight, p_fixedcolormap, p_colormap, p_ps0state, p_ps0tics, p_ps0sx, p_ps0sy,
              p_ps1state, p_ps1tics, p_ps1sx, p_ps1sy, p_didsecret]),
    set(P, p_mo, 0), set(P, p_attacker, 0), set(P, p_message, 0).

load_map :-
    nb_getval(numsectors, NS), NS1 is NS - 1,
    forall(between(0, NS1, I),
           ( sector(I, S), r16(FH), r16(CH), FH1 is FH << 16, CH1 is CH << 16, set(S, s_floorh, FH1), set(S, s_ceilh, CH1),
             forall(member(F, [s_floorpic, s_ceilpic, s_light, s_special, s_tag]), ( r16(V), fld(F, K), nb_setarg(K, S, V) )),
             set(S, s_specialdata, 0), set(S, s_soundtarget, 0), set(S, s_soundtraversed, 0) )),
    nb_getval(numlines, NL), NL1 is NL - 1,
    forall(between(0, NL1, I),
           ( line(I, L), r16(Fl), r16(Sp), r16(Tg), set(L, l_flags, Fl), set(L, l_special, Sp), set(L, l_tag, Tg),
             forall(( member(SF, [l_side0, l_side1]), fld(SF, K), arg(K, L, SI), SI >= 0 ),
                    ( side(SI, Sd), r16(TO), r16(RO), TO1 is TO << 16, RO1 is RO << 16, set(Sd, d_texoff, TO1), set(Sd, d_rowoff, RO1),
                      r16(T), r16(B), r16(Mi), set(Sd, d_top, T), set(Sd, d_bottom, B), set(Sd, d_mid, Mi) )) )).

clear_fresh_thinkers :-
    nb_getval(th_first, F), cft(F),
    nb_setval(th_first, 0), nb_setval(th_last, 0),
    nb_getval(activeceilings, AC), forall(between(1, 30, I), nb_setarg(I, AC, 0)),
    nb_getval(activeplats, AP), forall(between(1, 30, I), nb_setarg(I, AP, 0)).
cft(0) :- !.
cft(Id) :-
    thinker(Id, T),
    ( removed(T) -> true ; functor(T, mo, _) -> remove_mobj(T) ; remove_thinker(T) ),
    arg(1, T, N), cft(N).

load_mobjs :-
    r8(K),
    (   K =:= 0 -> true
    ;   K =:= 1
    ->  rpad, rskip(12), new_record(mo, M0),
        rflds(M0, [m_x, m_y, m_z]), rskip(8), rflds(M0, [m_angle, m_sprite, m_frame]), rskip(20),
        rflds(M0, [m_radius, m_height, m_momx, m_momy, m_momz]), rskip(4), rflds(M0, [m_type]), rskip(4),
        rflds(M0, [m_tics, m_state, m_flags, m_health, m_movedir, m_movecount]), rskip(4),
        rflds(M0, [m_reactiontime, m_threshold, m_player, m_lastlook]),
        forall(member(F, [m_spx, m_spy, m_spangle, m_sptype, m_spoptions]), ( r16(V), fld(F, I), nb_setarg(I, M0, V) )),
        rskip(4),
        get(M0, m_angle, A), A1 is A /\ 0xFFFFFFFF, set(M0, m_angle, A1),
        add_thinker(M0, M), set_thing_position(M),
        get(M, m_sector, SecI), sector(SecI, Sec), get(Sec, s_floorh, FZ), get(Sec, s_ceilh, CZ),
        set(M, m_floorz, FZ), set(M, m_ceilingz, CZ),
        (   get(M, m_player, PN), PN > 0
        ->  PI is PN - 1, player(PI, P), get(M, k_id, Id), set(P, p_mo, Id)
        ;   true ),
        load_mobjs
    ;   fatalf("Unknown tclass ~w in savegame", [K]) ).

load_movers :-
    r8(K),
    (   K =:= 7 -> true
    ;   rpad, rskip(8), r32(Run),
        (   K =:= 0 -> new_record(ce, T), rflds(T, [ce_type, ce_sector, ce_bottom, ce_top, ce_speed, ce_crush, ce_direction, ce_tag, ce_olddirection]),
            ( Run =\= 0 -> set(T, ce_active, 1) ; set(T, ce_active, 0) )
        ;   K =:= 1 -> new_record(dr, T), rflds(T, [dr_type, dr_sector, dr_top, dr_speed, dr_direction, dr_topwait, dr_topcountdown])
        ;   K =:= 2 -> new_record(fl, T), rflds(T, [fl_type, fl_crush, fl_sector, fl_direction, fl_newspecial]),
                       r16(Tx), set(T, fl_texture, Tx), rflds(T, [fl_dest, fl_speed])
        ;   K =:= 3 -> new_record(pl, T), rflds(T, [pl_sector, pl_speed, pl_low, pl_high, pl_wait, pl_count, pl_status, pl_oldstatus, pl_crush, pl_tag, pl_type]),
            ( Run =\= 0 -> set(T, pl_active, 1) ; set(T, pl_active, 0) )
        ;   K =:= 4 -> new_record(lb, T), rflds(T, [lb_sector, lb_count, lb_max, lb_min, lb_maxtime, lb_mintime])
        ;   K =:= 5 -> new_record(ls, T), rflds(T, [ls_sector, ls_count, ls_min, ls_max, ls_darktime, ls_brighttime])
        ;   K =:= 6 -> new_record(lg, T), rflds(T, [lg_sector, lg_min, lg_max, lg_direction])
        ;   fatalf("P_UnarchiveSpecials:Unknown tclass ~w in savegame", [K]) ),
        add_thinker(T, T1), get(T1, k_id, Id),
        (   K =:= 0 -> get(T1, ce_sector, S), sector(S, Sec), set(Sec, s_specialdata, Id), add_active_ceiling(Id, T1)
        ;   K =:= 1 -> get(T1, dr_sector, S), sector(S, Sec), set(Sec, s_specialdata, Id)
        ;   K =:= 2 -> get(T1, fl_sector, S), sector(S, Sec), set(Sec, s_specialdata, Id)
        ;   K =:= 3 -> get(T1, pl_sector, S), sector(S, Sec), set(Sec, s_specialdata, Id), add_active_plat(Id)
        ;   true ),
        load_movers ).
