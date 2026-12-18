% Record layouts and compile-time accessors.
%
% Every mutable record (object, mover, sector, line, side, player ...) is a
% compound term whose arguments are integers.  get/3, set/3 and friends are
% expanded at compile time to arg/3 and nb_setarg/3.

:- dynamic fld/2.

layout(mo, [k_next, k_prev, k_removed, k_id,
            m_x, m_y, m_z, m_snext, m_sprev, m_angle, m_sprite, m_frame,
            m_bnext, m_bprev, m_subsector, m_floorz, m_ceilingz, m_radius,
            m_height, m_momx, m_momy, m_momz, m_validcount, m_type, m_tics,
            m_state, m_flags, m_health, m_movedir, m_movecount, m_target,
            m_reactiontime, m_threshold, m_player, m_lastlook, m_spx, m_spy,
            m_spangle, m_sptype, m_spoptions, m_tracer, m_sector, m_cell,
            m_sndorg, m_info]).
% movers share k_next .. k_id
layout(ce, [k_next, k_prev, k_removed, k_id, ce_type, ce_sector, ce_bottom,
            ce_top, ce_speed, ce_crush, ce_direction, ce_tag, ce_olddirection,
            ce_active, ce_listed]).
layout(dr, [k_next, k_prev, k_removed, k_id, dr_type, dr_sector, dr_top,
            dr_speed, dr_direction, dr_topwait, dr_topcountdown]).
layout(fl, [k_next, k_prev, k_removed, k_id, fl_type, fl_crush, fl_sector,
            fl_direction, fl_newspecial, fl_texture, fl_dest, fl_speed]).
layout(pl, [k_next, k_prev, k_removed, k_id, pl_sector, pl_speed, pl_low,
            pl_high, pl_wait, pl_count, pl_status, pl_oldstatus, pl_crush,
            pl_tag, pl_type, pl_active]).
layout(lf, [k_next, k_prev, k_removed, k_id, lf_sector, lf_count, lf_max, lf_min]).
layout(lb, [k_next, k_prev, k_removed, k_id, lb_sector, lb_count, lb_max,
            lb_min, lb_maxtime, lb_mintime]).
layout(ls, [k_next, k_prev, k_removed, k_id, ls_sector, ls_count, ls_min,
            ls_max, ls_darktime, ls_brighttime]).
layout(lg, [k_next, k_prev, k_removed, k_id, lg_sector, lg_min, lg_max, lg_direction]).

layout(sec, [s_floorh, s_ceilh, s_floorpic, s_ceilpic, s_light, s_special,
             s_tag, s_soundtraversed, s_soundtarget, s_bbtop, s_bbbottom,
             s_bbleft, s_bbright, s_sox, s_soy, s_validcount, s_thinglist,
             s_specialdata, s_linecount, s_linestart, s_index, s_sndorg]).
layout(ln, [l_v1x, l_v1y, l_v2x, l_v2y, l_dx, l_dy, l_flags, l_special,
            l_tag, l_side0, l_side1, l_bbtop, l_bbbottom, l_bbleft, l_bbright,
            l_slope, l_front, l_back, l_validcount, l_index]).
layout(sd, [d_texoff, d_rowoff, d_top, d_bottom, d_mid, d_sector]).
layout(sg, [g_v1x, g_v1y, g_v2x, g_v2y, g_offset, g_angle, g_side, g_line,
            g_front, g_back, g_sidenum]).
layout(ss, [u_numlines, u_firstline, u_sector]).
layout(nd, [n_x, n_y, n_dx, n_dy, n_rbt, n_rbb, n_rbl, n_rbr,
            n_lbt, n_lbb, n_lbl, n_lbr, n_right, n_left]).

% player record: arrays are given as Name-Count
layout(pp, [p_mo, p_state, p_fwd, p_side, p_turn, p_consist, p_chat,
            p_buttons, p_viewz, p_viewheight, p_deltaview, p_bob, p_health,
            p_armorpoints, p_armortype, p_powers-6, p_cards-6, p_backpack,
            p_frags-4, p_ready, p_pending, p_owned-9, p_ammo-4, p_maxammo-4,
            p_attackdown, p_usedown, p_cheats, p_refire, p_kills, p_items,
            p_secrets, p_damagecount, p_bonuscount, p_attacker, p_extralight,
            p_fixedcolormap, p_colormap, p_ps0state, p_ps0tics, p_ps0sx,
            p_ps0sy, p_ps1state, p_ps1tics, p_ps1sx, p_ps1sy, p_didsecret,
            p_ingame, p_turbomark, p_message, p_nomomentum]).

expand_layout(_, [], _).
expand_layout(K, [N-C|T], I) :- !,
    assertz(fld(N, I)), I1 is I + C, expand_layout(K, T, I1).
expand_layout(K, [N|T], I) :-
    assertz(fld(N, I)), I1 is I + 1, expand_layout(K, T, I1).

layout_arity(K, A) :-
    layout(K, L), foldl([X,A0,A1]>>(X = _-C -> A1 is A0+C ; A1 is A0+1), L, 0, A).

:- forall(layout(K, L), expand_layout(K, L, 1)).

% new_record(+Kind, -Term): all fields 0
new_record(K, T) :-
    layout_arity(K, A), functor(T, K, A),
    forall(between(1, A, I), nb_setarg(I, T, 0)).

user:goal_expansion(get(O, F, V), arg(I, O, V)) :- atom(F), fld(F, I).
user:goal_expansion(set(O, F, V), nb_setarg(I, O, V)) :- atom(F), fld(F, I).
user:goal_expansion(setx(O, F, E), (V is E, nb_setarg(I, O, V))) :- atom(F), fld(F, I).
user:goal_expansion(geta(O, F, J, V), (N is J + I, arg(N, O, V))) :- atom(F), fld(F, I).
user:goal_expansion(seta(O, F, J, V), (N is J + I, nb_setarg(N, O, V))) :- atom(F), fld(F, I).
% flags
user:goal_expansion(hasflag(O, F), (arg(I, O, Fl), Fl /\ V =\= 0)) :- atom(F), fld(m_flags, I), flagbit(F, V).
user:goal_expansion(noflag(O, F), (arg(I, O, Fl), Fl /\ V =:= 0)) :- atom(F), fld(m_flags, I), flagbit(F, V).
user:goal_expansion(addflag(O, F), (arg(I, O, Fl), Fl1 is Fl \/ V, nb_setarg(I, O, Fl1))) :- atom(F), fld(m_flags, I), flagbit(F, V).
user:goal_expansion(clrflag(O, F), (arg(I, O, Fl), Fl1 is Fl /\ \ V, nb_setarg(I, O, Fl1))) :- atom(F), fld(m_flags, I), flagbit(F, V).
user:goal_expansion(flag(F, V), true) :- atom(F), flagbit(F, V).
% global tables, 0-based
user:goal_expansion(sector(I, S), (nb_getval(sectors, T__), I1__ is I + 1, arg(I1__, T__, S))).
user:goal_expansion(line(I, S), (nb_getval(lines, T__), I1__ is I + 1, arg(I1__, T__, S))).
user:goal_expansion(side(I, S), (nb_getval(sides, T__), I1__ is I + 1, arg(I1__, T__, S))).
user:goal_expansion(seg(I, S), (nb_getval(segs, T__), I1__ is I + 1, arg(I1__, T__, S))).
user:goal_expansion(subsector(I, S), (nb_getval(subsectors, T__), I1__ is I + 1, arg(I1__, T__, S))).
user:goal_expansion(node(I, S), (nb_getval(nodes, T__), I1__ is I + 1, arg(I1__, T__, S))).
user:goal_expansion(player(I, S), (nb_getval(players, T__), I1__ is I + 1, arg(I1__, T__, S))).
user:goal_expansion(thinker(I, S), (nb_getval(thinkers, T__), arg(I, T__, S))).
user:goal_expansion(gv(K, V), nb_getval(K, V)).
user:goal_expansion(sv(K, V), nb_setval(K, V)).

flagbit(pickup, 1).
flagbit(solid, 2).
flagbit(shootable, 4).
flagbit(nosector, 8).
flagbit(noblockmap, 16).
flagbit(ambush, 32).
flagbit(justhit, 64).
flagbit(justattacked, 128).
flagbit(spawnceiling, 256).
flagbit(nogravity, 512).
flagbit(dropoff, 1024).
flagbit(pickupper, 2048).
flagbit(noclip, 4096).
flagbit(slide, 8192).
flagbit(float, 16384).
flagbit(teleport, 32768).
flagbit(missile, 65536).
flagbit(dropped, 131072).
flagbit(shadow, 262144).
flagbit(noblood, 524288).
flagbit(corpse, 1048576).
flagbit(infloat, 2097152).
flagbit(countkill, 4194304).
flagbit(countitem, 8388608).
flagbit(skullfly, 16777216).
flagbit(notdmatch, 33554432).
flagbit(translation, 201326592).

% runtime versions, for calls the compiler can't expand (lambdas, meta calls)
get(O, F, V) :- fld(F, I), arg(I, O, V).
set(O, F, V) :- fld(F, I), nb_setarg(I, O, V).
geta(O, F, J, V) :- fld(F, I), N is J + I, arg(N, O, V).
seta(O, F, J, V) :- fld(F, I), N is J + I, nb_setarg(N, O, V).
hasflag(O, F) :- fld(m_flags, I), flagbit(F, V), arg(I, O, Fl), Fl /\ V =\= 0.
noflag(O, F) :- fld(m_flags, I), flagbit(F, V), arg(I, O, Fl), Fl /\ V =:= 0.
sector(I, S) :- nb_getval(sectors, T), I1 is I + 1, arg(I1, T, S).
line(I, S) :- nb_getval(lines, T), I1 is I + 1, arg(I1, T, S).
side(I, S) :- nb_getval(sides, T), I1 is I + 1, arg(I1, T, S).
seg(I, S) :- nb_getval(segs, T), I1 is I + 1, arg(I1, T, S).
subsector(I, S) :- nb_getval(subsectors, T), I1 is I + 1, arg(I1, T, S).
node(I, S) :- nb_getval(nodes, T), I1 is I + 1, arg(I1, T, S).
player(I, S) :- nb_getval(players, T), I1 is I + 1, arg(I1, T, S).
thinker(I, S) :- nb_getval(thinkers, T), arg(I, T, S).
gv(K, V) :- nb_getval(K, V).
sv(K, V) :- nb_setval(K, V).
