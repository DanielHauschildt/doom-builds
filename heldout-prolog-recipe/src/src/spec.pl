% Sectors and specials (chapter 08).

% ---------------------------------------------------------------- neighbors

% next_sector(+LineIndex, +SecIndex, -Other): fails if none
next_sector(LI, SI, O) :-
    line(LI, Ln), get(Ln, l_flags, F), F /\ 4 =\= 0,
    get(Ln, l_front, Fr), get(Ln, l_back, Bk),
    ( Fr =:= SI -> O = Bk ; O = Fr ), O >= 0.

sector_lines(Sec, Ls) :-
    get(Sec, s_linecount, C), C1 is C - 1,
    findall(LI, ( between(0, C1, K), sector_line(Sec, K, LI) ), Ls).

lowest_floor_surrounding(SI, H) :-
    sector(SI, Sec), get(Sec, s_floorh, H0), sector_lines(Sec, Ls),
    foldl([LI, A0, A]>>( next_sector(LI, SI, O) -> sector(O, OS), get(OS, s_floorh, OH), A is min(A0, OH) ; A = A0 ), Ls, H0, H).
highest_floor_surrounding(SI, H) :-
    sector(SI, Sec), sector_lines(Sec, Ls),
    foldl([LI, A0, A]>>( next_sector(LI, SI, O) -> sector(O, OS), get(OS, s_floorh, OH), A is max(A0, OH) ; A = A0 ), Ls, -32768000, H).
lowest_ceiling_surrounding(SI, H) :-
    sector(SI, Sec), sector_lines(Sec, Ls),
    foldl([LI, A0, A]>>( next_sector(LI, SI, O) -> sector(O, OS), get(OS, s_ceilh, OH), A is min(A0, OH) ; A = A0 ), Ls, 2147483647, H).
highest_ceiling_surrounding(SI, H) :-
    sector(SI, Sec), sector_lines(Sec, Ls),
    foldl([LI, A0, A]>>( next_sector(LI, SI, O) -> sector(O, OS), get(OS, s_ceilh, OH), A is max(A0, OH) ; A = A0 ), Ls, 0, H).
min_surrounding_light(SI, Max, L) :-
    sector(SI, Sec), sector_lines(Sec, Ls),
    foldl([LI, A0, A]>>( next_sector(LI, SI, O) -> sector(O, OS), get(OS, s_light, OL), A is min(A0, OL) ; A = A0 ), Ls, Max, L).

next_highest_floor(SI, Cur, H) :-
    sector(SI, Sec), sector_lines(Sec, Ls),
    nhf(Ls, SI, Cur, [], 0, List),
    ( List == [] -> H = Cur ; min_list(List, H) ).
nhf([], _, _, L, _, L).
nhf([LI|Ls], SI, Height, Acc, Hn, L) :-
    (   next_sector(LI, SI, O), sector(O, OS), get(OS, s_floorh, OF), OF > Height
    ->  (   Hn =:= 21 -> Height1 = OF
        ;   Hn =:= 22 -> fatal('Sector with more than 22 adjoining sectors. Vanilla will crash here')
        ;   Height1 = Height ),
        Hn1 is Hn + 1, nhf(Ls, SI, Height1, [OF|Acc], Hn1, L)
    ;   nhf(Ls, SI, Height, Acc, Hn, L) ).

% tagged sectors after Start
find_sector_from_tag(Tag, Start, S) :-
    nb_getval(numsectors, NS), S0 is Start + 1, fsft(S0, NS, Tag, S).
fsft(I, NS, _, -1) :- I >= NS, !.
fsft(I, NS, Tag, S) :- sector(I, Sec), ( get(Sec, s_tag, Tag) -> S = I ; I1 is I + 1, fsft(I1, NS, Tag, S) ).

line_tag(LI, Tag) :- line(LI, Ln), get(Ln, l_tag, Tag).

% iterate tagged sectors without attached mover; Goal(SI) called for each. Started = true if any
for_tagged_free(Tag, G, Started) :- ftf(Tag, -1, G, false, Started).
ftf(Tag, Start, G, S0, S) :-
    find_sector_from_tag(Tag, Start, SI),
    (   SI < 0 -> S = S0
    ;   sector(SI, Sec),
        (   get(Sec, s_specialdata, D), D =\= 0 -> ftf(Tag, SI, G, S0, S)
        ;   call(G, SI), ftf(Tag, SI, G, true, S) )
    ).

% ---------------------------------------------------------------- moving planes

% move_plane(+SI, +Speed, +Dest, +Crush, +Where (0 floor, 1 ceiling), +Dir, -Res (ok|crushed|pastdest))
move_plane(SI, Speed, Dest, Crush, Where, Dir, Res) :-
    sector(SI, Sec), ( Where =:= 0 -> fld(s_floorh, I) ; fld(s_ceilh, I) ),
    arg(I, Sec, Last),
    ( Crush =\= 0 -> CrushB = true ; CrushB = false ),
    (   Dir =:= -1
    ->  N0 is Last - Speed, w32(N0, N),
        (   N < Dest
        ->  nb_setarg(I, Sec, Dest), change_sector(SI, CrushB, Flag),
            ( Flag == true -> nb_setarg(I, Sec, Last), change_sector(SI, CrushB, _) ; true ),
            Res = pastdest
        ;   nb_setarg(I, Sec, N), change_sector(SI, CrushB, Flag),
            (   Flag == true
            ->  (   Where =:= 1, Crush =:= 1 -> Res = crushed
                ;   nb_setarg(I, Sec, Last), change_sector(SI, CrushB, _), Res = crushed )
            ;   Res = ok )
        )
    ;   N0 is Last + Speed, w32(N0, N),
        (   N > Dest
        ->  nb_setarg(I, Sec, Dest), change_sector(SI, CrushB, Flag),
            ( Flag == true -> nb_setarg(I, Sec, Last), change_sector(SI, CrushB, _) ; true ),
            Res = pastdest
        ;   nb_setarg(I, Sec, N), change_sector(SI, CrushB, Flag),
            (   Where =:= 1 -> Res = ok
            ;   Flag == true
            ->  (   Crush =:= 1 -> Res = crushed
                ;   nb_setarg(I, Sec, Last), change_sector(SI, CrushB, _), Res = crushed )
            ;   Res = ok )
        )
    ).

sector_sound(SI, Sfx) :- sfx_id(Sfx, N), start_sound_sector(SI, N).

end_mover(T, SIField) :-
    get(T, SIField, SI), sector(SI, Sec), set(Sec, s_specialdata, 0), remove_thinker(T).

% ---------------------------------------------------------------- doors

new_door(SI, Type, D) :-
    new_record(dr, D0), set(D0, dr_sector, SI), set(D0, dr_type, Type),
    set(D0, dr_topwait, 150), set(D0, dr_speed, 131072),
    add_thinker(D0, D), get(D, k_id, Id), sector(SI, Sec), set(Sec, s_specialdata, Id).

ev_do_door(LI, Type, Started) :- line_tag(LI, Tag), ev_do_door_tag(Tag, Type, Started).
ev_do_door_tag(Tag, Type) :- ev_do_door_tag(Tag, Type, _).
ev_do_door_tag(Tag, Type, Started) :- for_tagged_free(Tag, start_door(Type), Started).

start_door(Type, SI) :-
    new_door(SI, Type, D), sector(SI, Sec), get(Sec, s_ceilh, CH),
    (   Type =:= 7 -> lowest_ceiling_surrounding(SI, L), T is L - 262144, w32(T, T1), set(D, dr_top, T1),
        set(D, dr_direction, -1), set(D, dr_speed, 524288), sector_sound(SI, bdcls)
    ;   Type =:= 2 -> lowest_ceiling_surrounding(SI, L), T is L - 262144, w32(T, T1), set(D, dr_top, T1),
        set(D, dr_direction, -1), sector_sound(SI, dorcls)
    ;   Type =:= 1 -> set(D, dr_top, CH), set(D, dr_direction, -1), sector_sound(SI, dorcls)
    ;   ( Type =:= 5 ; Type =:= 6 )
    ->  set(D, dr_direction, 1), lowest_ceiling_surrounding(SI, L), T is L - 262144, w32(T, T1), set(D, dr_top, T1),
        set(D, dr_speed, 524288), ( T1 =\= CH -> sector_sound(SI, bdopn) ; true )
    ;   ( Type =:= 0 ; Type =:= 3 )
    ->  set(D, dr_direction, 1), lowest_ceiling_surrounding(SI, L), T is L - 262144, w32(T, T1), set(D, dr_top, T1),
        ( T1 =\= CH -> sector_sound(SI, doropn) ; true )
    ;   true ).

t_vertical_door(D) :-
    get(D, dr_direction, Dir), get(D, dr_type, Ty), get(D, dr_sector, SI),
    (   Dir =:= 0
    ->  get(D, dr_topcountdown, C), C1 is C - 1, set(D, dr_topcountdown, C1),
        (   C1 =:= 0
        ->  (   Ty =:= 5 -> set(D, dr_direction, -1), sector_sound(SI, bdcls)
            ;   Ty =:= 0 -> set(D, dr_direction, -1), sector_sound(SI, dorcls)
            ;   Ty =:= 1 -> set(D, dr_direction, 1), sector_sound(SI, doropn)
            ;   true )
        ;   true )
    ;   Dir =:= 2
    ->  get(D, dr_topcountdown, C), C1 is C - 1, set(D, dr_topcountdown, C1),
        (   C1 =:= 0, Ty =:= 4 -> set(D, dr_direction, 1), set(D, dr_type, 0), sector_sound(SI, doropn)
        ;   true )
    ;   Dir =:= -1
    ->  get(D, dr_speed, Sp), sector(SI, Sec), get(Sec, s_floorh, FH),
        move_plane(SI, Sp, FH, 0, 1, -1, Res),
        (   Res == pastdest
        ->  (   ( Ty =:= 5 ; Ty =:= 7 ) -> end_mover(D, dr_sector), sector_sound(SI, bdcls)
            ;   ( Ty =:= 0 ; Ty =:= 2 ) -> end_mover(D, dr_sector)
            ;   Ty =:= 1 -> set(D, dr_direction, 0), set(D, dr_topcountdown, 1050)
            ;   true )
        ;   Res == crushed
        ->  (   ( Ty =:= 7 ; Ty =:= 2 ) -> true
            ;   set(D, dr_direction, 1), sector_sound(SI, doropn) )
        ;   true )
    ;   Dir =:= 1
    ->  get(D, dr_speed, Sp), get(D, dr_top, Top),
        move_plane(SI, Sp, Top, 0, 1, 1, Res),
        (   Res == pastdest
        ->  (   ( Ty =:= 5 ; Ty =:= 0 ) -> set(D, dr_direction, 0), get(D, dr_topwait, TW), set(D, dr_topcountdown, TW)
            ;   ( Ty =:= 1 ; Ty =:= 6 ; Ty =:= 3 ) -> end_mover(D, dr_sector)
            ;   true )
        ;   true )
    ;   true ).

% direct doors (08 §5.4)
ev_vertical_door(LI, Th) :-
    line(LI, Ln), get(Ln, l_special, Sp), get(Th, m_player, PN),
    (   memberchk(Sp-Key, [26-0, 32-0, 27-1, 34-1, 28-2, 33-2])
    ->  (   PN =:= 0 -> Allowed = false
        ;   player_of(PN, P), Skull is Key + 3,
            (   ( geta(P, p_cards, Key, 1) ; geta(P, p_cards, Skull, 1) ) -> Allowed = true
            ;   nth0(Key, ['need blue key for door', 'need yellow key for door', 'need red key for door'], Msg),
                set_message(P, Msg), sfx_id(oof, O), start_sound_mo(0, O), Allowed = false )
        )
    ;   Allowed = true ),
    (   Allowed == false -> true
    ;   get(Ln, l_side1, S1), ( S1 =:= -1 -> fatal('EV_VerticalDoor: DR special type on 1-sided linedef') ; true ),
        side(S1, SD), get(SD, d_sector, SI), sector(SI, Sec),
        get(Sec, s_specialdata, DId),
        (   DId =\= 0, memberchk(Sp, [1, 26, 27, 28, 117])
        ->  thinker(DId, D), mover_dir_reverse(D, PN)
        ;   ( ( Sp =:= 117 ; Sp =:= 118 ) -> sector_sound(SI, bdopn) ; sector_sound(SI, doropn) ),
            new_door(SI, 0, D), set(D, dr_direction, 1),
            (   memberchk(Sp, [1, 26, 27, 28]) -> set(D, dr_type, 0)
            ;   memberchk(Sp, [31, 32, 33, 34]) -> set(D, dr_type, 3), set(Ln, l_special, 0)
            ;   Sp =:= 117 -> set(D, dr_type, 5), set(D, dr_speed, 524288)
            ;   Sp =:= 118 -> set(D, dr_type, 6), set(Ln, l_special, 0), set(D, dr_speed, 524288)
            ;   true ),
            lowest_ceiling_surrounding(SI, L), T is L - 262144, w32(T, T1), set(D, dr_top, T1)
        )
    ).

% the "direction" slot of whatever mover is attached
mover_dir_reverse(D, PN) :-
    functor(D, K, _),
    ( K == dr -> F = dr_direction ; K == pl -> F = pl_wait ; K == ce -> F = ce_speed ; K == fl -> F = fl_newspecial ; F = none ),
    (   F == none -> true
    ;   fld(F, I), arg(I, D, V),
        (   V =:= -1 -> nb_setarg(I, D, 1)
        ;   PN =\= 0 -> nb_setarg(I, D, -1)
        ;   true )
    ).

ev_do_locked_door(LI, Type, Th, Started) :-
    get(Th, m_player, PN),
    (   PN =:= 0 -> Started = false
    ;   player_of(PN, P), line(LI, Ln), get(Ln, l_special, Sp),
        (   memberchk(Sp-Key-Msg, [99-0-'need blue key for switch', 133-0-'need blue key for switch',
                                   134-2-'need red key for switch', 135-2-'need red key for switch',
                                   136-1-'need yellow key for switch', 137-1-'need yellow key for switch'])
        ->  Skull is Key + 3,
            (   ( geta(P, p_cards, Key, 1) ; geta(P, p_cards, Skull, 1) ) -> ev_do_door(LI, Type, Started)
            ;   set_message(P, Msg), sfx_id(oof, O), start_sound_mo(0, O), Started = false )
        ;   ev_do_door(LI, Type, Started) )
    ).

spawn_door_close_in_30(SI) :-
    new_door(SI, 0, D), sector(SI, Sec), set(Sec, s_special, 0),
    set(D, dr_direction, 0), set(D, dr_topcountdown, 1050), set(D, dr_topwait, 0).
spawn_door_raise_in_5mins(SI) :-
    new_door(SI, 4, D), sector(SI, Sec), set(Sec, s_special, 0),
    set(D, dr_direction, 2),
    lowest_ceiling_surrounding(SI, L), T is L - 262144, w32(T, T1), set(D, dr_top, T1),
    set(D, dr_topcountdown, 10500).

% ---------------------------------------------------------------- floors

new_floor(SI, Type, F) :-
    new_record(fl, F0), set(F0, fl_sector, SI), set(F0, fl_type, Type),
    add_thinker(F0, F), get(F, k_id, Id), sector(SI, Sec), set(Sec, s_specialdata, Id).

ev_do_floor(LI, Type, Started) :- line_tag(LI, Tag), for_tagged_free(Tag, start_floor(Type, LI), Started).
ev_do_floor_tag(Tag, Type) :- for_tagged_free(Tag, start_floor(Type, -1), _).

start_floor(Type, LI, SI) :-
    new_floor(SI, Type, F), sector(SI, Sec), get(Sec, s_floorh, FH), get(Sec, s_ceilh, CH),
    (   Type =:= 0 -> set(F, fl_direction, -1), set(F, fl_speed, 65536), highest_floor_surrounding(SI, D), set(F, fl_dest, D)
    ;   Type =:= 1 -> set(F, fl_direction, -1), set(F, fl_speed, 65536), lowest_floor_surrounding(SI, D), set(F, fl_dest, D)
    ;   Type =:= 2 -> set(F, fl_direction, -1), set(F, fl_speed, 262144), highest_floor_surrounding(SI, D0),
        ( D0 =\= FH -> D is D0 + 524288 ; D = D0 ), set(F, fl_dest, D)
    ;   ( Type =:= 3 ; Type =:= 9 )
    ->  ( Type =:= 9 -> set(F, fl_crush, 1) ; true ),
        set(F, fl_direction, 1), set(F, fl_speed, 65536), lowest_ceiling_surrounding(SI, D0),
        ( D0 > CH -> D1 = CH ; D1 = D0 ), ( Type =:= 9 -> D2 is D1 - 524288 ; D2 = D1 ), w32(D2, D), set(F, fl_dest, D)
    ;   Type =:= 10 -> set(F, fl_direction, 1), set(F, fl_speed, 262144), next_highest_floor(SI, FH, D), set(F, fl_dest, D)
    ;   Type =:= 4 -> set(F, fl_direction, 1), set(F, fl_speed, 65536), next_highest_floor(SI, FH, D), set(F, fl_dest, D)
    ;   Type =:= 7 -> set(F, fl_direction, 1), set(F, fl_speed, 65536), D is FH + 1572864, w32(D, D1), set(F, fl_dest, D1)
    ;   Type =:= 12 -> set(F, fl_direction, 1), set(F, fl_speed, 65536), D is FH + 33554432, w32(D, D1), set(F, fl_dest, D1)
    ;   Type =:= 8 -> set(F, fl_direction, 1), set(F, fl_speed, 65536), D is FH + 1572864, w32(D, D1), set(F, fl_dest, D1),
        line(LI, Ln), get(Ln, l_front, FS), sector(FS, FSec), get(FSec, s_floorpic, FP), get(FSec, s_special, FSp),
        set(Sec, s_floorpic, FP), set(Sec, s_special, FSp)
    ;   Type =:= 5 -> set(F, fl_direction, 1), set(F, fl_speed, 65536),
        shortest_lower_texture(SI, Min), D is FH + Min, w32(D, D1), set(F, fl_dest, D1)
    ;   Type =:= 6 -> set(F, fl_direction, -1), set(F, fl_speed, 65536),
        lowest_floor_surrounding(SI, D), set(F, fl_dest, D),
        get(Sec, s_floorpic, FP), set(F, fl_texture, FP),
        get(Sec, s_linestart, St), get(Sec, s_linecount, LC),
        lower_and_change_search(0, LC, St, SI, D, F)
    ;   true ).

shortest_lower_texture(SI, Min) :-
    sector(SI, Sec), sector_lines(Sec, Ls),
    foldl([LI, A0, A]>>( line(LI, Ln), get(Ln, l_flags, Fl), Fl /\ 4 =\= 0
                        -> get(Ln, l_side0, S0), get(Ln, l_side1, S1),
                           side(S0, SD0), get(SD0, d_bottom, B0), texture_height(B0, H0),
                           A1 is min(A0, H0),
                           ( S1 >= 0 -> side(S1, SD1), get(SD1, d_bottom, B1), texture_height(B1, H1), A is min(A1, H1) ; A = A1 )
                        ;  A = A0 ), Ls, 2147483647, Min).

% the search with the original's mistakes (08 §6.2)
lower_and_change_search(I, Count, Start, SI, Dest, F) :-
    nb_getval(linebuflen, Total), K is Start + I,
    (   I >= Count -> true
    ;   K >= Total -> true
    ;   nb_getval(linebuffer, LB), K1 is K + 1, arg(K1, LB, LI), line(LI, Ln), get(Ln, l_flags, Fl),
        (   Fl /\ 4 =\= 0
        ->  get(Ln, l_side0, S0), side(S0, SD0), get(SD0, d_sector, Sec0),
            ( Sec0 =:= SI -> get(Ln, l_side1, S1), side(S1, SD1), get(SD1, d_sector, Other) ; Other = Sec0 ),
            sector(Other, OS), get(OS, s_floorh, OF),
            (   OF =:= Dest
            ->  get(OS, s_floorpic, FP), get(OS, s_special, OSp), set(F, fl_texture, FP), set(F, fl_newspecial, OSp)
            ;   get(OS, s_linecount, OC), I1 is I + 1, lower_and_change_search(I1, OC, Start, SI, Dest, F) )
        ;   I1 is I + 1, lower_and_change_search(I1, Count, Start, SI, Dest, F) )
    ).

t_move_floor(F) :-
    get(F, fl_sector, SI), get(F, fl_speed, Sp), get(F, fl_dest, D), get(F, fl_crush, Cr), get(F, fl_direction, Dir),
    move_plane(SI, Sp, D, Cr, 0, Dir, Res),
    ( gv(leveltime, LT), LT /\ 7 =:= 0 -> sector_sound(SI, stnmov) ; true ),
    (   Res == pastdest
    ->  sector(SI, Sec), set(Sec, s_specialdata, 0),
        get(F, fl_type, Ty),
        (   ( Dir =:= 1, Ty =:= 11 ; Dir =:= -1, Ty =:= 6 )
        ->  get(F, fl_newspecial, NS), get(F, fl_texture, Tx), set(Sec, s_special, NS), set(Sec, s_floorpic, Tx)
        ;   true ),
        remove_thinker(F),
        sector_sound(SI, pstop)
    ;   true ).

ev_build_stairs(LI, Type, Started) :-
    line_tag(LI, Tag),
    ( Type =:= 0 -> Speed = 16384, Size = 524288 ; Speed = 262144, Size = 1048576 ),
    bs_loop(Tag, -1, Speed, Size, false, Started).
bs_loop(Tag, Start, Speed, Size, S0, S) :-
    find_sector_from_tag(Tag, Start, SI),
    (   SI < 0 -> S = S0
    ;   sector(SI, Sec),
        (   get(Sec, s_specialdata, D), D =\= 0 -> bs_loop(Tag, SI, Speed, Size, S0, S)
        ;   get(Sec, s_floorh, FH), H is FH + Size,
            stair_step(SI, Speed, H),
            get(Sec, s_floorpic, Tex),
            bs_chain(SI, Tex, H, Speed, Size, LastSI),
            bs_loop(Tag, LastSI, Speed, Size, true, S)
        )
    ).
stair_step(SI, Speed, H) :-
    new_floor(SI, 0, F), set(F, fl_direction, 1), set(F, fl_speed, Speed), w32(H, H1), set(F, fl_dest, H1),
    set(F, fl_crush, 10).
bs_chain(SI, Tex, H, Speed, Size, Last) :-
    sector(SI, Sec), sector_lines(Sec, Ls),
    (   bs_find(Ls, SI, Tex, H, Size, H2, Next)
    ->  stair_step(Next, Speed, H2), bs_chain(Next, Tex, H2, Speed, Size, Last)
    ;   Last = SI ).
% walks lines; height grows for each matching line, also busy ones
bs_find([LI|Ls], SI, Tex, H, Size, HOut, Next) :-
    line(LI, Ln), get(Ln, l_flags, Fl),
    (   Fl /\ 4 =\= 0, get(Ln, l_front, Fr), Fr =:= SI, get(Ln, l_back, Bk), Bk >= 0,
        sector(Bk, BS), get(BS, s_floorpic, Tex)
    ->  H1 is H + Size,
        (   get(BS, s_specialdata, D), D =\= 0 -> bs_find(Ls, SI, Tex, H1, Size, HOut, Next)
        ;   HOut = H1, Next = Bk )
    ;   bs_find(Ls, SI, Tex, H, Size, HOut, Next) ).

ev_do_donut(LI, Started) :- line_tag(LI, Tag), donut_loop(Tag, -1, false, Started).
donut_loop(Tag, Start, S0, S) :-
    find_sector_from_tag(Tag, Start, SI),
    (   SI < 0 -> S = S0
    ;   sector(SI, S1),
        (   get(S1, s_specialdata, D), D =\= 0 -> donut_loop(Tag, SI, S0, S)
        ;   sector_line(S1, 0, L0),
            (   next_sector(L0, SI, S2I)
            ->  sector(S2I, S2), sector_lines(S2, Ls),
                (   member(LI2, Ls), line(LI2, Ln2), get(Ln2, l_back, B2), B2 =\= SI
                ->  (   B2 < 0 -> Dest = 0, Pic = 22
                    ;   sector(B2, S3), get(S3, s_floorh, Dest), get(S3, s_floorpic, Pic) ),
                    new_floor(S2I, 11, F1), set(F1, fl_direction, 1), set(F1, fl_speed, 32768),
                    set(F1, fl_texture, Pic), set(F1, fl_newspecial, 0), set(F1, fl_dest, Dest),
                    new_floor(SI, 0, F2), set(F2, fl_direction, -1), set(F2, fl_speed, 32768), set(F2, fl_dest, Dest)
                ;   true ),
                donut_loop(Tag, SI, true, S)
            ;   S = true )
        )
    ).

% ---------------------------------------------------------------- ceilings

ev_do_ceiling(LI, Type, Started) :-
    line_tag(LI, Tag),
    ( memberchk(Type, [3, 4, 5]) -> activate_in_stasis_ceiling(Tag) ; true ),
    for_tagged_free(Tag, start_ceiling(Type), Started).

start_ceiling(Type, SI) :-
    new_record(ce, C0), set(C0, ce_sector, SI), set(C0, ce_active, 1),
    add_thinker(C0, C), get(C, k_id, Id), sector(SI, Sec), set(Sec, s_specialdata, Id),
    get(Sec, s_floorh, FH), get(Sec, s_ceilh, CH),
    (   Type =:= 4 -> set(C, ce_crush, 1), set(C, ce_top, CH), B is FH + 524288, set(C, ce_bottom, B),
        set(C, ce_direction, -1), set(C, ce_speed, 131072)
    ;   ( Type =:= 3 ; Type =:= 5 ) -> set(C, ce_crush, 1), set(C, ce_top, CH), B is FH + 524288, set(C, ce_bottom, B),
        set(C, ce_direction, -1), set(C, ce_speed, 65536)
    ;   Type =:= 2 -> B is FH + 524288, set(C, ce_bottom, B), set(C, ce_direction, -1), set(C, ce_speed, 65536)
    ;   Type =:= 0 -> set(C, ce_bottom, FH), set(C, ce_direction, -1), set(C, ce_speed, 65536)
    ;   Type =:= 1 -> highest_ceiling_surrounding(SI, T), set(C, ce_top, T), set(C, ce_direction, 1), set(C, ce_speed, 65536)
    ;   true ),
    get(Sec, s_tag, Tag), set(C, ce_tag, Tag), set(C, ce_type, Type),
    add_active_ceiling(Id, C).

add_active_ceiling(Id, C) :-
    nb_getval(activeceilings, A),
    (   between(1, 30, I), arg(I, A, 0) -> nb_setarg(I, A, Id), set(C, ce_listed, 1)
    ;   true ).

remove_active_ceiling(C) :-
    get(C, k_id, Id), nb_getval(activeceilings, A),
    (   between(1, 30, I), arg(I, A, Id)
    ->  get(C, ce_sector, SI), sector(SI, Sec), set(Sec, s_specialdata, 0),
        remove_thinker(C), nb_setarg(I, A, 0)
    ;   true ).

activate_in_stasis_ceiling(Tag) :-
    nb_getval(activeceilings, A),
    forall(( between(1, 30, I), arg(I, A, Id), Id =\= 0, thinker(Id, C), get(C, ce_tag, Tag), get(C, ce_direction, 0) ),
           ( get(C, ce_olddirection, OD), set(C, ce_direction, OD), set(C, ce_active, 1) )).

ev_ceiling_crush_stop(LI, Started) :-
    line_tag(LI, Tag), nb_getval(activeceilings, A),
    nb_setval(ccs_rtn, false),
    forall(( between(1, 30, I), arg(I, A, Id), Id =\= 0, thinker(Id, C), get(C, ce_tag, Tag), get(C, ce_direction, D), D =\= 0 ),
           ( set(C, ce_olddirection, D), set(C, ce_active, 0), set(C, ce_direction, 0), nb_setval(ccs_rtn, true) )),
    nb_getval(ccs_rtn, Started).

t_move_ceiling(C) :-
    get(C, ce_direction, Dir), get(C, ce_sector, SI), get(C, ce_type, Ty), get(C, ce_speed, Sp),
    (   Dir =:= 0 -> true
    ;   Dir =:= 1
    ->  get(C, ce_top, Top), move_plane(SI, Sp, Top, 0, 1, 1, Res),
        ( gv(leveltime, LT), LT /\ 7 =:= 0, Ty =\= 5 -> sector_sound(SI, stnmov) ; true ),
        (   Res == pastdest
        ->  (   Ty =:= 1 -> remove_active_ceiling(C)
            ;   Ty =:= 5 -> sector_sound(SI, pstop), set(C, ce_direction, -1)
            ;   ( Ty =:= 4 ; Ty =:= 3 ) -> set(C, ce_direction, -1)
            ;   true )
        ;   true )
    ;   get(C, ce_bottom, Bot), get(C, ce_crush, Cr), move_plane(SI, Sp, Bot, Cr, 1, -1, Res),
        ( gv(leveltime, LT), LT /\ 7 =:= 0, Ty =\= 5 -> sector_sound(SI, stnmov) ; true ),
        (   Res == pastdest
        ->  (   Ty =:= 5 -> sector_sound(SI, pstop), set(C, ce_speed, 65536), set(C, ce_direction, 1)
            ;   Ty =:= 3 -> set(C, ce_speed, 65536), set(C, ce_direction, 1)
            ;   Ty =:= 4 -> set(C, ce_direction, 1)
            ;   ( Ty =:= 2 ; Ty =:= 0 ) -> remove_active_ceiling(C)
            ;   true )
        ;   Res == crushed
        ->  ( memberchk(Ty, [5, 3, 2]) -> set(C, ce_speed, 8192) ; true )
        ;   true )
    ).

% ---------------------------------------------------------------- lifts

ev_do_plat(LI, Type, Amount, Started) :-
    line_tag(LI, Tag),
    ( Type =:= 0 -> activate_in_stasis_plat(Tag) ; true ),
    for_tagged_free(Tag, start_plat(Type, Amount, LI, Tag), Started).

start_plat(Type, Amount, LI, Tag, SI) :-
    new_record(pl, P0), set(P0, pl_type, Type), set(P0, pl_sector, SI), set(P0, pl_active, 1),
    add_thinker(P0, P), get(P, k_id, Id), sector(SI, Sec), set(Sec, s_specialdata, Id),
    set(P, pl_crush, 0), set(P, pl_tag, Tag),
    get(Sec, s_floorh, FH),
    (   Type =:= 3
    ->  set(P, pl_speed, 32768), line(LI, Ln), get(Ln, l_side0, S0), side(S0, SD), get(SD, d_sector, FS),
        sector(FS, FSec), get(FSec, s_floorpic, FP), set(Sec, s_floorpic, FP),
        next_highest_floor(SI, FH, Hi), set(P, pl_high, Hi), set(P, pl_wait, 0), set(P, pl_status, 0),
        set(Sec, s_special, 0), sector_sound(SI, stnmov)
    ;   Type =:= 2
    ->  set(P, pl_speed, 32768), line(LI, Ln), get(Ln, l_side0, S0), side(S0, SD), get(SD, d_sector, FS),
        sector(FS, FSec), get(FSec, s_floorpic, FP), set(Sec, s_floorpic, FP),
        Hi is FH + Amount * 65536, w32(Hi, Hi1), set(P, pl_high, Hi1), set(P, pl_wait, 0), set(P, pl_status, 0),
        sector_sound(SI, stnmov)
    ;   ( Type =:= 1 ; Type =:= 4 )
    ->  ( Type =:= 1 -> set(P, pl_speed, 262144) ; set(P, pl_speed, 524288) ),
        lowest_floor_surrounding(SI, Lo0), Lo is min(Lo0, FH), set(P, pl_low, Lo),
        set(P, pl_high, FH), set(P, pl_wait, 105), set(P, pl_status, 1), sector_sound(SI, pstart)
    ;   Type =:= 0
    ->  set(P, pl_speed, 65536),
        lowest_floor_surrounding(SI, Lo0), Lo is min(Lo0, FH), set(P, pl_low, Lo),
        highest_floor_surrounding(SI, Hi0), Hi is max(Hi0, FH), set(P, pl_high, Hi),
        set(P, pl_wait, 105), p_random(R), St is R /\ 1, set(P, pl_status, St),
        sector_sound(SI, pstart)
    ;   true ),
    add_active_plat(Id).

add_active_plat(Id) :-
    nb_getval(activeplats, A),
    ( between(1, 30, I), arg(I, A, 0) -> nb_setarg(I, A, Id) ; fatal('P_AddActivePlat: no more plats!') ).

remove_active_plat(P) :-
    get(P, k_id, Id), nb_getval(activeplats, A),
    (   between(1, 30, I), arg(I, A, Id)
    ->  get(P, pl_sector, SI), sector(SI, Sec), set(Sec, s_specialdata, 0),
        remove_thinker(P), nb_setarg(I, A, 0)
    ;   fatal('P_RemoveActivePlat: can''t find plat!') ).

activate_in_stasis_plat(Tag) :-
    nb_getval(activeplats, A),
    forall(( between(1, 30, I), arg(I, A, Id), Id =\= 0, thinker(Id, P), get(P, pl_tag, Tag), get(P, pl_status, 3) ),
           ( get(P, pl_oldstatus, OS), set(P, pl_status, OS), set(P, pl_active, 1) )).

ev_stop_plat(LI) :-
    line_tag(LI, Tag), nb_getval(activeplats, A),
    forall(( between(1, 30, I), arg(I, A, Id), Id =\= 0, thinker(Id, P), get(P, pl_status, St), St =\= 3, get(P, pl_tag, Tag) ),
           ( set(P, pl_oldstatus, St), set(P, pl_status, 3), set(P, pl_active, 0) )).

t_plat_raise(P) :-
    get(P, pl_status, St), get(P, pl_sector, SI), get(P, pl_type, Ty),
    (   St =:= 0
    ->  get(P, pl_speed, Sp), get(P, pl_high, Hi), get(P, pl_crush, Cr),
        move_plane(SI, Sp, Hi, Cr, 0, 1, Res),
        ( ( Ty =:= 2 ; Ty =:= 3 ), gv(leveltime, LT), LT /\ 7 =:= 0 -> sector_sound(SI, stnmov) ; true ),
        (   Res == crushed, Cr =:= 0
        ->  get(P, pl_wait, W), set(P, pl_count, W), set(P, pl_status, 1), sector_sound(SI, pstart)
        ;   Res == pastdest
        ->  get(P, pl_wait, W), set(P, pl_count, W), set(P, pl_status, 2), sector_sound(SI, pstop),
            ( Ty =\= 0 -> remove_active_plat(P) ; true )
        ;   true )
    ;   St =:= 1
    ->  get(P, pl_speed, Sp), get(P, pl_low, Lo),
        move_plane(SI, Sp, Lo, 0, 0, -1, Res),
        ( Res == pastdest -> get(P, pl_wait, W), set(P, pl_count, W), set(P, pl_status, 2), sector_sound(SI, pstop) ; true )
    ;   St =:= 2
    ->  get(P, pl_count, C), C1 is C - 1, w32(C1, C2), set(P, pl_count, C2),
        (   C2 =:= 0
        ->  sector(SI, Sec), get(Sec, s_floorh, FH), get(P, pl_low, Lo),
            ( FH =:= Lo -> set(P, pl_status, 0) ; set(P, pl_status, 1) ),
            sector_sound(SI, pstart)
        ;   true )
    ;   true ).

% ---------------------------------------------------------------- lights

set_light(SI, L) :- sector(SI, Sec), L1 is ((L + 32768) /\ 0xFFFF) - 32768, set(Sec, s_light, L1).
get_light(SI, L) :- sector(SI, Sec), get(Sec, s_light, L).

spawn_fire_flicker(SI) :-
    sector(SI, Sec), set(Sec, s_special, 0),
    new_record(lf, F0), set(F0, lf_sector, SI), get(Sec, s_light, L), set(F0, lf_max, L),
    min_surrounding_light(SI, L, Min), Min16 is Min + 16, set(F0, lf_min, Min16), set(F0, lf_count, 4),
    add_thinker(F0, _).
t_fire_flicker(F) :-
    get(F, lf_count, C), C1 is C - 1, set(F, lf_count, C1),
    (   C1 =\= 0 -> true
    ;   p_random(R), Amt is (R /\ 3) * 16, get(F, lf_sector, SI), get_light(SI, L),
        get(F, lf_min, Min), get(F, lf_max, Max),
        ( L - Amt < Min -> set_light(SI, Min) ; L2 is Max - Amt, set_light(SI, L2) ),
        set(F, lf_count, 4) ).

spawn_light_flash(SI) :-
    sector(SI, Sec), set(Sec, s_special, 0),
    new_record(lb, F0), set(F0, lb_sector, SI), get(Sec, s_light, L), set(F0, lb_max, L),
    min_surrounding_light(SI, L, Min), set(F0, lb_min, Min), set(F0, lb_maxtime, 64), set(F0, lb_mintime, 7),
    p_random(R), C is (R /\ 64) + 1, set(F0, lb_count, C),
    add_thinker(F0, _).
t_light_flash(F) :-
    get(F, lb_count, C), C1 is C - 1, set(F, lb_count, C1),
    (   C1 =\= 0 -> true
    ;   get(F, lb_sector, SI), get_light(SI, L), get(F, lb_max, Max), get(F, lb_min, Min),
        (   L =:= Max -> set_light(SI, Min), p_random(R), get(F, lb_mintime, MT), C2 is (R /\ MT) + 1, set(F, lb_count, C2)
        ;   set_light(SI, Max), p_random(R), get(F, lb_maxtime, MT), C2 is (R /\ MT) + 1, set(F, lb_count, C2) )
    ).

spawn_strobe_flash(SI, Dark, InSync) :-
    sector(SI, Sec),
    new_record(ls, F0), set(F0, ls_sector, SI), set(F0, ls_darktime, Dark), set(F0, ls_brighttime, 5),
    get(Sec, s_light, L), set(F0, ls_max, L), min_surrounding_light(SI, L, Min0),
    ( Min0 =:= L -> Min = 0 ; Min = Min0 ), set(F0, ls_min, Min),
    set(Sec, s_special, 0),
    ( InSync =:= 0 -> p_random(R), C is (R /\ 7) + 1 ; C = 1 ), set(F0, ls_count, C),
    add_thinker(F0, _).
t_strobe_flash(F) :-
    get(F, ls_count, C), C1 is C - 1, set(F, ls_count, C1),
    (   C1 =\= 0 -> true
    ;   get(F, ls_sector, SI), get_light(SI, L), get(F, ls_min, Min), get(F, ls_max, Max),
        (   L =:= Min -> set_light(SI, Max), get(F, ls_brighttime, B), set(F, ls_count, B)
        ;   set_light(SI, Min), get(F, ls_darktime, D), set(F, ls_count, D) )
    ).

spawn_glowing_light(SI) :-
    sector(SI, Sec),
    new_record(lg, G0), set(G0, lg_sector, SI), get(Sec, s_light, L),
    min_surrounding_light(SI, L, Min), set(G0, lg_min, Min), set(G0, lg_max, L), set(G0, lg_direction, -1),
    set(Sec, s_special, 0),
    add_thinker(G0, _).
t_glow(G) :-
    get(G, lg_sector, SI), get(G, lg_direction, D), get_light(SI, L),
    (   D =:= -1
    ->  L1 is L - 8, set_light(SI, L1), get(G, lg_min, Min),
        ( get_light(SI, L2), L2 =< Min -> L3 is L2 + 8, set_light(SI, L3), set(G, lg_direction, 1) ; true )
    ;   D =:= 1
    ->  L1 is L + 8, set_light(SI, L1), get(G, lg_max, Max),
        ( get_light(SI, L2), L2 >= Max -> L3 is L2 - 8, set_light(SI, L3), set(G, lg_direction, -1) ; true )
    ;   true ).

ev_start_light_strobing(LI) :- line_tag(LI, Tag), for_tagged_free(Tag, [SI]>>spawn_strobe_flash(SI, 35, 0), _).

ev_turn_tag_lights_off(LI) :-
    line_tag(LI, Tag), nb_getval(numsectors, NS), NS1 is NS - 1,
    forall(( between(0, NS1, SI), sector(SI, Sec), get(Sec, s_tag, Tag) ),
           ( get(Sec, s_light, L0), sector_lines(Sec, Ls),
             foldl([LI2, A0, A]>>( next_sector(LI2, SI, O) -> get_light(O, OL), A is min(A0, OL) ; A = A0 ), Ls, L0, Min),
             set(Sec, s_light, Min) )).

ev_light_turn_on(LI, Bright0) :-
    line_tag(LI, Tag), nb_getval(numsectors, NS), NS1 is NS - 1,
    nb_setval(lto_bright, Bright0),
    forall(( between(0, NS1, SI), sector(SI, Sec), get(Sec, s_tag, Tag) ),
           ( nb_getval(lto_bright, B0),
             (   B0 =:= 0
             ->  sector_lines(Sec, Ls),
                 foldl([LI2, A0, A]>>( next_sector(LI2, SI, O) -> get_light(O, OL), ( OL > A0 -> A = OL ; A = A0 ) ; A = A0 ), Ls, B0, B)
             ;   B = B0 ),
             nb_setval(lto_bright, B),
             set_light(SI, B) )).

% ---------------------------------------------------------------- teleport

ev_teleport(LI, Side, Th) :-
    (   hasflag(Th, missile) -> true
    ;   Side =:= 1 -> true
    ;   line_tag(LI, Tag), nb_getval(numsectors, NS),
        (   tele_dest(0, NS, Tag, M)
        ->  get(Th, m_x, OX), get(Th, m_y, OY), get(Th, m_z, OZ),
            get(M, m_x, MX), get(M, m_y, MY),
            (   teleport_move(Th, MX, MY)
            ->  get(Th, m_floorz, FZ), set(Th, m_z, FZ),
                get(Th, m_player, PN),
                ( PN =\= 0 -> player_of(PN, P), get(P, p_viewheight, VH), VZ is FZ + VH, set(P, p_viewz, VZ) ; true ),
                spawn_mobj(OX, OY, OZ, 39, F1), sfx_id(telept, S), start_sound_mo(F1, S),
                get(M, m_angle, MA), angle_fine(MA, FA), fcos(FA, C), fsin(FA, Sn),
                FX is MX + 20 * C, FY is MY + 20 * Sn, w32(FX, FX1), w32(FY, FY1),
                spawn_mobj(FX1, FY1, FZ, 39, F2), start_sound_mo(F2, S),
                ( PN =\= 0 -> set(Th, m_reactiontime, 18) ; true ),
                set(Th, m_angle, MA), set(Th, m_momx, 0), set(Th, m_momy, 0), set(Th, m_momz, 0)
            ;   true )
        ;   true )
    ).

tele_dest(I, NS, Tag, M) :-
    I < NS,
    (   sector(I, Sec), get(Sec, s_tag, Tag), nb_getval(th_first, F), find_teleman(F, I, M) -> true
    ;   I1 is I + 1, tele_dest(I1, NS, Tag, M) ).
find_teleman(0, _, _) :- !, fail.
find_teleman(Id, SI, M) :-
    thinker(Id, T),
    (   functor(T, mo, _), arg(3, T, 0), get(T, m_type, 41), get(T, m_sector, SI) -> M = T
    ;   arg(1, T, N), find_teleman(N, SI, M) ).

% ---------------------------------------------------------------- line specials

exit_level :- nb_setval(secretexit, false), nb_setval(gameaction, completed).
secret_exit_level :-
    (   gv(gamemode, commercial), \+ check_num_for_name('MAP31', _) -> nb_setval(secretexit, false)
    ;   nb_setval(secretexit, true) ),
    nb_setval(gameaction, completed).

cross_special_line(LI, Side, Th) :-
    line(LI, Ln), get(Ln, l_special, Sp), get(Th, m_player, PN),
    (   PN =:= 0, get(Th, m_type, Ty), memberchk(Ty, [33, 34, 35, 31, 32, 16]) -> true
    ;   PN =:= 0, \+ memberchk(Sp, [39, 97, 125, 126, 4, 10, 88]) -> true
    ;   cross_effect(Sp, LI, Ln, Side, Th, PN)
    ).

used_up(Ln) :- set(Ln, l_special, 0).

cross_effect(2, LI, Ln, _, _, _) :- !, ev_do_door(LI, 3, _), used_up(Ln).
cross_effect(3, LI, Ln, _, _, _) :- !, ev_do_door(LI, 2, _), used_up(Ln).
cross_effect(4, LI, Ln, _, _, _) :- !, ev_do_door(LI, 0, _), used_up(Ln).
cross_effect(5, LI, Ln, _, _, _) :- !, ev_do_floor(LI, 3, _), used_up(Ln).
cross_effect(6, LI, Ln, _, _, _) :- !, ev_do_ceiling(LI, 4, _), used_up(Ln).
cross_effect(8, LI, Ln, _, _, _) :- !, ev_build_stairs(LI, 0, _), used_up(Ln).
cross_effect(10, LI, Ln, _, _, _) :- !, ev_do_plat(LI, 1, 0, _), used_up(Ln).
cross_effect(12, LI, Ln, _, _, _) :- !, ev_light_turn_on(LI, 0), used_up(Ln).
cross_effect(13, LI, Ln, _, _, _) :- !, ev_light_turn_on(LI, 255), used_up(Ln).
cross_effect(16, LI, Ln, _, _, _) :- !, ev_do_door(LI, 1, _), used_up(Ln).
cross_effect(17, LI, Ln, _, _, _) :- !, ev_start_light_strobing(LI), used_up(Ln).
cross_effect(19, LI, Ln, _, _, _) :- !, ev_do_floor(LI, 0, _), used_up(Ln).
cross_effect(22, LI, Ln, _, _, _) :- !, ev_do_plat(LI, 3, 0, _), used_up(Ln).
cross_effect(25, LI, Ln, _, _, _) :- !, ev_do_ceiling(LI, 3, _), used_up(Ln).
cross_effect(30, LI, Ln, _, _, _) :- !, ev_do_floor(LI, 5, _), used_up(Ln).
cross_effect(35, LI, Ln, _, _, _) :- !, ev_light_turn_on(LI, 35), used_up(Ln).
cross_effect(36, LI, Ln, _, _, _) :- !, ev_do_floor(LI, 2, _), used_up(Ln).
cross_effect(37, LI, Ln, _, _, _) :- !, ev_do_floor(LI, 6, _), used_up(Ln).
cross_effect(38, LI, Ln, _, _, _) :- !, ev_do_floor(LI, 1, _), used_up(Ln).
cross_effect(39, LI, Ln, Side, Th, _) :- !, ev_teleport(LI, Side, Th), used_up(Ln).
cross_effect(40, LI, Ln, _, _, _) :- !, ev_do_ceiling(LI, 1, _), ev_do_floor(LI, 1, _), used_up(Ln).
cross_effect(44, LI, Ln, _, _, _) :- !, ev_do_ceiling(LI, 2, _), used_up(Ln).
cross_effect(52, _, _, _, _, _) :- !, exit_level.
cross_effect(53, LI, Ln, _, _, _) :- !, ev_do_plat(LI, 0, 0, _), used_up(Ln).
cross_effect(54, LI, Ln, _, _, _) :- !, ev_stop_plat(LI), used_up(Ln).
cross_effect(56, LI, Ln, _, _, _) :- !, ev_do_floor(LI, 9, _), used_up(Ln).
cross_effect(57, LI, Ln, _, _, _) :- !, ev_ceiling_crush_stop(LI, _), used_up(Ln).
cross_effect(58, LI, Ln, _, _, _) :- !, ev_do_floor(LI, 7, _), used_up(Ln).
cross_effect(59, LI, Ln, _, _, _) :- !, ev_do_floor(LI, 8, _), used_up(Ln).
cross_effect(104, LI, Ln, _, _, _) :- !, ev_turn_tag_lights_off(LI), used_up(Ln).
cross_effect(108, LI, Ln, _, _, _) :- !, ev_do_door(LI, 5, _), used_up(Ln).
cross_effect(109, LI, Ln, _, _, _) :- !, ev_do_door(LI, 6, _), used_up(Ln).
cross_effect(100, LI, Ln, _, _, _) :- !, ev_build_stairs(LI, 1, _), used_up(Ln).
cross_effect(110, LI, Ln, _, _, _) :- !, ev_do_door(LI, 7, _), used_up(Ln).
cross_effect(119, LI, Ln, _, _, _) :- !, ev_do_floor(LI, 4, _), used_up(Ln).
cross_effect(121, LI, Ln, _, _, _) :- !, ev_do_plat(LI, 4, 0, _), used_up(Ln).
cross_effect(124, _, _, _, _, _) :- !, secret_exit_level.
cross_effect(125, LI, Ln, Side, Th, PN) :- !, ( PN =:= 0 -> ev_teleport(LI, Side, Th), used_up(Ln) ; true ).
cross_effect(130, LI, Ln, _, _, _) :- !, ev_do_floor(LI, 10, _), used_up(Ln).
cross_effect(141, LI, Ln, _, _, _) :- !, ev_do_ceiling(LI, 5, _), used_up(Ln).
cross_effect(72, LI, _, _, _, _) :- !, ev_do_ceiling(LI, 2, _).
cross_effect(73, LI, _, _, _, _) :- !, ev_do_ceiling(LI, 3, _).
cross_effect(74, LI, _, _, _, _) :- !, ev_ceiling_crush_stop(LI, _).
cross_effect(75, LI, _, _, _, _) :- !, ev_do_door(LI, 2, _).
cross_effect(76, LI, _, _, _, _) :- !, ev_do_door(LI, 1, _).
cross_effect(77, LI, _, _, _, _) :- !, ev_do_ceiling(LI, 4, _).
cross_effect(79, LI, _, _, _, _) :- !, ev_light_turn_on(LI, 35).
cross_effect(80, LI, _, _, _, _) :- !, ev_light_turn_on(LI, 0).
cross_effect(81, LI, _, _, _, _) :- !, ev_light_turn_on(LI, 255).
cross_effect(82, LI, _, _, _, _) :- !, ev_do_floor(LI, 1, _).
cross_effect(83, LI, _, _, _, _) :- !, ev_do_floor(LI, 0, _).
cross_effect(84, LI, _, _, _, _) :- !, ev_do_floor(LI, 6, _).
cross_effect(86, LI, _, _, _, _) :- !, ev_do_door(LI, 3, _).
cross_effect(87, LI, _, _, _, _) :- !, ev_do_plat(LI, 0, 0, _).
cross_effect(88, LI, _, _, _, _) :- !, ev_do_plat(LI, 1, 0, _).
cross_effect(89, LI, _, _, _, _) :- !, ev_stop_plat(LI).
cross_effect(90, LI, _, _, _, _) :- !, ev_do_door(LI, 0, _).
cross_effect(91, LI, _, _, _, _) :- !, ev_do_floor(LI, 3, _).
cross_effect(92, LI, _, _, _, _) :- !, ev_do_floor(LI, 7, _).
cross_effect(93, LI, _, _, _, _) :- !, ev_do_floor(LI, 8, _).
cross_effect(94, LI, _, _, _, _) :- !, ev_do_floor(LI, 9, _).
cross_effect(95, LI, _, _, _, _) :- !, ev_do_plat(LI, 3, 0, _).
cross_effect(96, LI, _, _, _, _) :- !, ev_do_floor(LI, 5, _).
cross_effect(97, LI, _, Side, Th, _) :- !, ev_teleport(LI, Side, Th).
cross_effect(98, LI, _, _, _, _) :- !, ev_do_floor(LI, 2, _).
cross_effect(105, LI, _, _, _, _) :- !, ev_do_door(LI, 5, _).
cross_effect(106, LI, _, _, _, _) :- !, ev_do_door(LI, 6, _).
cross_effect(107, LI, _, _, _, _) :- !, ev_do_door(LI, 7, _).
cross_effect(120, LI, _, _, _, _) :- !, ev_do_plat(LI, 4, 0, _).
cross_effect(126, LI, _, Side, Th, PN) :- !, ( PN =:= 0 -> ev_teleport(LI, Side, Th) ; true ).
cross_effect(128, LI, _, _, _, _) :- !, ev_do_floor(LI, 4, _).
cross_effect(129, LI, _, _, _, _) :- !, ev_do_floor(LI, 10, _).
cross_effect(_, _, _, _, _, _).

% use_special_line(+Thing, +LI, +Side, -Success)
use_special_line(Th, LI, Side, Success) :-
    line(LI, Ln), get(Ln, l_special, Sp), get(Th, m_player, PN),
    (   Side =\= 0 -> ( Sp =:= 124 -> Success = true ; Success = false )
    ;   PN =:= 0, get(Ln, l_flags, F), F /\ 32 =\= 0 -> Success = false
    ;   PN =:= 0, \+ memberchk(Sp, [1, 32, 33, 34]) -> Success = false
    ;   use_effect(Sp, LI, Ln, Th), Success = true
    ).

sw(Started, LI, Again) :- ( Started == true -> change_switch_texture(LI, Again) ; true ).

use_effect(Sp, LI, _, Th) :- memberchk(Sp, [1, 26, 27, 28, 31, 32, 33, 34, 117, 118]), !, ev_vertical_door(LI, Th).
use_effect(7, LI, _, _) :- !, ev_build_stairs(LI, 0, S), sw(S, LI, 0).
use_effect(9, LI, _, _) :- !, ev_do_donut(LI, S), sw(S, LI, 0).
use_effect(11, LI, _, _) :- !, change_switch_texture(LI, 0), exit_level.
use_effect(14, LI, _, _) :- !, ev_do_plat(LI, 2, 32, S), sw(S, LI, 0).
use_effect(15, LI, _, _) :- !, ev_do_plat(LI, 2, 24, S), sw(S, LI, 0).
use_effect(18, LI, _, _) :- !, ev_do_floor(LI, 4, S), sw(S, LI, 0).
use_effect(20, LI, _, _) :- !, ev_do_plat(LI, 3, 0, S), sw(S, LI, 0).
use_effect(21, LI, _, _) :- !, ev_do_plat(LI, 1, 0, S), sw(S, LI, 0).
use_effect(23, LI, _, _) :- !, ev_do_floor(LI, 1, S), sw(S, LI, 0).
use_effect(29, LI, _, _) :- !, ev_do_door(LI, 0, S), sw(S, LI, 0).
use_effect(41, LI, _, _) :- !, ev_do_ceiling(LI, 0, S), sw(S, LI, 0).
use_effect(71, LI, _, _) :- !, ev_do_floor(LI, 2, S), sw(S, LI, 0).
use_effect(49, LI, _, _) :- !, ev_do_ceiling(LI, 3, S), sw(S, LI, 0).
use_effect(50, LI, _, _) :- !, ev_do_door(LI, 2, S), sw(S, LI, 0).
use_effect(51, LI, _, _) :- !, change_switch_texture(LI, 0), secret_exit_level.
use_effect(55, LI, _, _) :- !, ev_do_floor(LI, 9, S), sw(S, LI, 0).
use_effect(101, LI, _, _) :- !, ev_do_floor(LI, 3, S), sw(S, LI, 0).
use_effect(102, LI, _, _) :- !, ev_do_floor(LI, 0, S), sw(S, LI, 0).
use_effect(103, LI, _, _) :- !, ev_do_door(LI, 3, S), sw(S, LI, 0).
use_effect(111, LI, _, _) :- !, ev_do_door(LI, 5, S), sw(S, LI, 0).
use_effect(112, LI, _, _) :- !, ev_do_door(LI, 6, S), sw(S, LI, 0).
use_effect(113, LI, _, _) :- !, ev_do_door(LI, 7, S), sw(S, LI, 0).
use_effect(122, LI, _, _) :- !, ev_do_plat(LI, 4, 0, S), sw(S, LI, 0).
use_effect(127, LI, _, _) :- !, ev_build_stairs(LI, 1, S), sw(S, LI, 0).
use_effect(131, LI, _, _) :- !, ev_do_floor(LI, 10, S), sw(S, LI, 0).
use_effect(Sp, LI, _, Th) :- memberchk(Sp, [133, 135, 137]), !, ev_do_locked_door(LI, 6, Th, S), sw(S, LI, 0).
use_effect(140, LI, _, _) :- !, ev_do_floor(LI, 12, S), sw(S, LI, 0).
use_effect(42, LI, _, _) :- !, ev_do_door(LI, 2, S), sw(S, LI, 1).
use_effect(43, LI, _, _) :- !, ev_do_ceiling(LI, 0, S), sw(S, LI, 1).
use_effect(45, LI, _, _) :- !, ev_do_floor(LI, 0, S), sw(S, LI, 1).
use_effect(60, LI, _, _) :- !, ev_do_floor(LI, 1, S), sw(S, LI, 1).
use_effect(61, LI, _, _) :- !, ev_do_door(LI, 3, S), sw(S, LI, 1).
use_effect(62, LI, _, _) :- !, ev_do_plat(LI, 1, 1, S), sw(S, LI, 1).
use_effect(63, LI, _, _) :- !, ev_do_door(LI, 0, S), sw(S, LI, 1).
use_effect(64, LI, _, _) :- !, ev_do_floor(LI, 3, S), sw(S, LI, 1).
use_effect(66, LI, _, _) :- !, ev_do_plat(LI, 2, 24, S), sw(S, LI, 1).
use_effect(67, LI, _, _) :- !, ev_do_plat(LI, 2, 32, S), sw(S, LI, 1).
use_effect(65, LI, _, _) :- !, ev_do_floor(LI, 9, S), sw(S, LI, 1).
use_effect(68, LI, _, _) :- !, ev_do_plat(LI, 3, 0, S), sw(S, LI, 1).
use_effect(69, LI, _, _) :- !, ev_do_floor(LI, 4, S), sw(S, LI, 1).
use_effect(70, LI, _, _) :- !, ev_do_floor(LI, 2, S), sw(S, LI, 1).
use_effect(114, LI, _, _) :- !, ev_do_door(LI, 5, S), sw(S, LI, 1).
use_effect(115, LI, _, _) :- !, ev_do_door(LI, 6, S), sw(S, LI, 1).
use_effect(116, LI, _, _) :- !, ev_do_door(LI, 7, S), sw(S, LI, 1).
use_effect(123, LI, _, _) :- !, ev_do_plat(LI, 4, 0, S), sw(S, LI, 1).
use_effect(132, LI, _, _) :- !, ev_do_floor(LI, 10, S), sw(S, LI, 1).
use_effect(Sp, LI, _, Th) :- memberchk(Sp, [99, 134, 136]), !, ev_do_locked_door(LI, 6, Th, S), sw(S, LI, 1).
use_effect(138, LI, _, _) :- !, ev_light_turn_on(LI, 255), change_switch_texture(LI, 1).
use_effect(139, LI, _, _) :- !, ev_light_turn_on(LI, 35), change_switch_texture(LI, 1).
use_effect(_, _, _, _).

shoot_special_line(Th, LI) :-
    line(LI, Ln), get(Ln, l_special, Sp),
    ( Th == 0 -> PN = 0 ; get(Th, m_player, PN) ),
    (   PN =:= 0, Sp =\= 46 -> true
    ;   Sp =:= 24 -> ev_do_floor(LI, 3, _), change_switch_texture(LI, 0)
    ;   Sp =:= 46 -> ev_do_door(LI, 3, _), change_switch_texture(LI, 1)
    ;   Sp =:= 47 -> ev_do_plat(LI, 3, 0, _), change_switch_texture(LI, 0)
    ;   true ).

% ---------------------------------------------------------------- switches

init_switch_list :-
    gv(gamemode, GM),
    ( GM == shareware -> Ep = 1 ; GM == commercial -> Ep = 3 ; Ep = 2 ),
    findall(T, ( switchinfo(Off, On, G), G =< Ep, ( T = Off ; T = On ) ), Names),
    maplist([N, Num]>>( texbyname(N, Num) -> true ; fatalf("R_TextureNumForName: ~w not found", [N]) ), Names, Nums),
    compound_name_arguments(SL, sl, Nums), nb_setval(switchlist, SL),
    length(Nums, NN), nb_setval(numswitchtex, NN).

change_switch_texture(LI, Again) :-
    line(LI, Ln), ( Again =:= 0 -> set(Ln, l_special, 0) ; true ),
    get(Ln, l_side0, S0), side(S0, Sd),
    get(Sd, d_top, Top), get(Sd, d_mid, Mid), get(Sd, d_bottom, Bot),
    nb_getval(switchlist, SL), nb_getval(numswitchtex, N),
    cst(0, N, SL, Top, Mid, Bot, LI, Sd, Again).
cst(I, N, _, _, _, _, _, _, _) :- I >= N, !.
cst(I, N, SL, Top, Mid, Bot, LI, Sd, Again) :-
    I1 is I + 1, arg(I1, SL, T), J is (I xor 1) + 1, arg(J, SL, Other),
    (   T =:= Top -> button_sound, set(Sd, d_top, Other), ( Again =:= 1 -> start_button(LI, top, T) ; true )
    ;   T =:= Mid -> button_sound, set(Sd, d_mid, Other), ( Again =:= 1 -> start_button(LI, mid, T) ; true )
    ;   T =:= Bot -> button_sound, set(Sd, d_bottom, Other), ( Again =:= 1 -> start_button(LI, bottom, T) ; true )
    ;   cst(I1, N, SL, Top, Mid, Bot, LI, Sd, Again) ).

button_sound :-
    nb_getval(buttonlist, BL), arg(1, BL, B1), sfx_id(swtchn, S),
    ( B1 = b(_, _, _, Timer, SI), Timer =\= 0 -> start_sound_sector(SI, S) ; start_sound_mo(0, S) ).

init_buttons :- functor(BL, bl, 16), forall(between(1, 16, I), nb_setarg(I, BL, b(0, none, 0, 0, 0))), nb_setval(buttonlist, BL).

start_button(LI, Where, Tex) :-
    nb_getval(buttonlist, BL),
    (   between(1, 16, I), arg(I, BL, b(LI, _, _, T, _)), T =\= 0 -> true
    ;   between(1, 16, I), arg(I, BL, b(_, _, _, 0, _))
    ->  line(LI, Ln), get(Ln, l_front, FS), nb_setarg(I, BL, b(LI, Where, Tex, 35, FS))
    ;   fatal('P_StartButton: no button slots left!') ).

% ---------------------------------------------------------------- level start / end of tic

spawn_specials :-
    (   \+ gv(deathmatch, 0), gv(timelimit, TL), TL > 0
    ->  nb_setval(leveltimer, true), C is TL * 2100, nb_setval(leveltimecount, C)
    ;   nb_setval(leveltimer, false) ),
    nb_getval(numsectors, NS), NS1 is NS - 1,
    forall(between(0, NS1, SI), spawn_sector_special(SI)),
    nb_getval(numlines, NL), NL1 is NL - 1,
    findall(LI, ( between(0, NL1, LI), line(LI, Ln), get(Ln, l_special, 48) ), Scr),
    length(Scr, NScr), ( NScr > 64 -> fatal('Too many scrolling wall linedefs! (Vanilla limit is 64)') ; true ),
    nb_setval(scrollers, Scr),
    functor(AC, ac, 30), forall(between(1,30,I), nb_setarg(I, AC, 0)), nb_setval(activeceilings, AC),
    functor(AP, ap, 30), forall(between(1,30,I), nb_setarg(I, AP, 0)), nb_setval(activeplats, AP),
    init_buttons.

spawn_sector_special(SI) :-
    sector(SI, Sec), get(Sec, s_special, Sp),
    (   Sp =:= 1 -> spawn_light_flash(SI)
    ;   Sp =:= 2 -> spawn_strobe_flash(SI, 15, 0)
    ;   Sp =:= 3 -> spawn_strobe_flash(SI, 35, 0)
    ;   Sp =:= 4 -> spawn_strobe_flash(SI, 15, 0), set(Sec, s_special, 4)
    ;   Sp =:= 8 -> spawn_glowing_light(SI)
    ;   Sp =:= 9 -> gv(totalsecret, TS), TS1 is TS + 1, sv(totalsecret, TS1)
    ;   Sp =:= 10 -> spawn_door_close_in_30(SI)
    ;   Sp =:= 12 -> spawn_strobe_flash(SI, 35, 1)
    ;   Sp =:= 13 -> spawn_strobe_flash(SI, 15, 1)
    ;   Sp =:= 14 -> spawn_door_raise_in_5mins(SI)
    ;   Sp =:= 17 -> spawn_fire_flicker(SI)
    ;   true ).

update_specials :-
    (   nb_getval(leveltimer, true)
    ->  nb_getval(leveltimecount, C), C1 is C - 1, nb_setval(leveltimecount, C1),
        ( C1 =:= 0 -> exit_level ; true )
    ;   true ),
    update_animations,
    nb_getval(scrollers, Scr),
    forall(member(LI, Scr), ( line(LI, Ln), ( get(Ln, l_special, 48) -> get(Ln, l_side0, S0), side(S0, Sd),
                                get(Sd, d_texoff, O), O1 is O + 65536, w32(O1, O2), set(Sd, d_texoff, O2) ; true ) )),
    nb_getval(buttonlist, BL),
    forall(between(1, 16, I), update_button(BL, I)).

update_button(BL, I) :-
    arg(I, BL, b(LI, W, Tex, T, SI)),
    (   T =:= 0 -> true
    ;   T1 is T - 1,
        (   T1 =\= 0 -> nb_setarg(I, BL, b(LI, W, Tex, T1, SI))
        ;   line(LI, Ln), get(Ln, l_side0, S0), side(S0, Sd),
            ( W == top -> set(Sd, d_top, Tex) ; W == mid -> set(Sd, d_mid, Tex) ; set(Sd, d_bottom, Tex) ),
            nb_setarg(I, BL, b(0, none, 0, 0, 0)),
            sfx_id(swtchn, S), start_sound_button(I, S)
        )
    ).

% animations (08 §11.1): anim(IsTexture, Basepic, Numpics, Speed)
init_animations :-
    findall(A, ( animinfo(Kind, First, Last, Speed), anim_entry(Kind, First, Last, Speed, A) ), As),
    nb_setval(anims, As).
anim_entry(wall, First, Last, Speed, anim(true, B, N, Speed)) :-
    texbyname(First, B), !,
    ( texbyname(Last, L) -> true ; fatalf("R_TextureNumForName: ~w not found", [Last]) ),
    N is L - B + 1, ( N < 2 -> fatalf("P_InitPicAnims: bad cycle from ~w to ~w", [First, Last]) ; true ).
anim_entry(flat, First, Last, Speed, anim(false, B, N, Speed)) :-
    check_num_for_name(First, _), !,
    flat_num(Last, L), flat_num(First, B),
    N is L - B + 1, ( N < 2 -> fatalf("P_InitPicAnims: bad cycle from ~w to ~w", [First, Last]) ; true ).

update_animations :-
    gv(leveltime, LT), nb_getval(anims, As),
    forall(member(anim(IsT, B, N, Sp), As),
           ( E is B + N - 1,
             forall(between(B, E, I), ( Pic is B + (LT // Sp + I) mod N, set_translation(IsT, I, Pic) )) )).

set_translation(true, I, Pic) :- nb_getval(texturetranslation, T), I1 is I + 1, nb_setarg(I1, T, Pic).
set_translation(false, I, Pic) :- nb_getval(flattranslation, T), I1 is I + 1, ( I1 >= 1, arg(I1, T, _) -> nb_setarg(I1, T, Pic) ; true ).

init_translations :-
    nb_getval(numtextures, NT), functor(TT, tt, NT), forall(between(1, NT, I), ( I0 is I - 1, nb_setarg(I, TT, I0) )),
    nb_setval(texturetranslation, TT),
    nb_getval(numflats, NF), NF1 is NF + 1, functor(FT, ft, NF1), forall(between(1, NF1, I), ( I0 is I - 1, nb_setarg(I, FT, I0) )),
    nb_setval(flattranslation, FT).

% position of the return sound of button place I (08 §10)
button_origin(I, X, 0) :-
    ( I < 16 -> nb_getval(buttonlist, BL), I1 is I + 1, arg(I1, BL, b(_, _, _, X, _)) ; X = 0 ).
