% Map loading (chapter 03 §2).

array_from_list(Name, L) :-
    compound_name_arguments(T, Name, L), nb_setval(Name, T).

load_map(MapName) :-
    get_num_for_name(MapName, L0),
    L1 is L0+1, L2 is L0+2, L3 is L0+3, L4 is L0+4, L5 is L0+5,
    L6 is L0+6, L7 is L0+7, L8 is L0+8, L9 is L0+9, L10 is L0+10,
    load_blockmap(L10),
    load_vertexes(L4),
    load_sectors(L8),
    load_sides(L3),
    load_lines(L2),
    load_subsectors(L6),
    load_nodes(L7),
    load_segs(L5),
    group_lines,
    load_reject(L9),
    load_things_lump(L1).

load_vertexes(L) :-
    lump_term(L, B), lump_length(L, Len), N is Len // 4, N1 is N - 1,
    findall(v(X,Y), ( between(0, N1, I), O is I*4, s16(B, O, X0), O2 is O+2, s16(B, O2, Y0),
                       X is X0 << 16, Y is Y0 << 16 ), Vs),
    array_from_list(vertexes, Vs).

vertex(I, X, Y) :- nb_getval(vertexes, T), I1 is I + 1, arg(I1, T, v(X, Y)).

load_sectors(L) :-
    lump_term(L, B), lump_length(L, Len), N is Len // 26, N1 is N - 1,
    nb_setval(numsectors, N),
    findall(S, ( between(0, N1, I), O is I*26, load_sector(B, O, I, S) ), Ss0),
    % made-up sector for two-sided segs without a back side (03 §2.5)
    new_record(sec, F), set(F, s_floorh, 1675863), set(F, s_ceilh, 7341812),
    set(F, s_index, N),
    append(Ss0, [F], Ss),
    array_from_list(sectors, Ss).

load_sector(B, O, I, S) :-
    new_record(sec, S),
    s16(B, O, FH), O2 is O+2, s16(B, O2, CH),
    O4 is O+4, name8(B, O4, FP), O12 is O+12, name8(B, O12, CP),
    O20 is O+20, s16(B, O20, Li), O22 is O+22, s16(B, O22, Sp), O24 is O+24, s16(B, O24, Tg),
    FH1 is FH << 16, CH1 is CH << 16,
    flat_num(FP, FPN), flat_num(CP, CPN),
    set(S, s_floorh, FH1), set(S, s_ceilh, CH1), set(S, s_floorpic, FPN), set(S, s_ceilpic, CPN),
    set(S, s_light, Li), set(S, s_special, Sp), set(S, s_tag, Tg), set(S, s_index, I),
    set(S, s_specialdata, 0), set(S, s_soundtarget, 0), set(S, s_thinglist, 0).

load_sides(L) :-
    lump_term(L, B), lump_length(L, Len), N is Len // 30, N1 is N - 1,
    findall(S, ( between(0, N1, I), O is I*30, load_side(B, O, S) ), Ss),
    array_from_list(sides, Ss).

load_side(B, O, S) :-
    new_record(sd, S),
    s16(B, O, XO), O2 is O+2, s16(B, O2, YO),
    O4 is O+4, name8(B, O4, T), O12 is O+12, name8(B, O12, Bo), O20 is O+20, name8(B, O20, M),
    O28 is O+28, s16(B, O28, Sec),
    X1 is XO << 16, Y1 is YO << 16,
    texture_num(T, TN), texture_num(Bo, BN), texture_num(M, MN),
    set(S, d_texoff, X1), set(S, d_rowoff, Y1), set(S, d_top, TN), set(S, d_bottom, BN),
    set(S, d_mid, MN), set(S, d_sector, Sec).

load_lines(L) :-
    lump_term(L, B), lump_length(L, Len), N is Len // 14, N1 is N - 1,
    nb_setval(numlines, N),
    findall(S, ( between(0, N1, I), O is I*14, load_line(B, O, I, S) ), Ss),
    array_from_list(lines, Ss).

load_line(B, O, I, Ln) :-
    new_record(ln, Ln),
    s16(B, O, V1), O2 is O+2, s16(B, O2, V2), O4 is O+4, s16(B, O4, Fl),
    O6 is O+6, s16(B, O6, Sp), O8 is O+8, s16(B, O8, Tg),
    O10 is O+10, s16(B, O10, S0), O12 is O+12, s16(B, O12, S1),
    vertex(V1, X1, Y1), vertex(V2, X2, Y2),
    DX0 is X2 - X1, DY0 is Y2 - Y1, w32(DX0, DX), w32(DY0, DY),
    set(Ln, l_v1x, X1), set(Ln, l_v1y, Y1), set(Ln, l_v2x, X2), set(Ln, l_v2y, Y2),
    set(Ln, l_dx, DX), set(Ln, l_dy, DY), set(Ln, l_flags, Fl), set(Ln, l_special, Sp),
    set(Ln, l_tag, Tg), set(Ln, l_side0, S0), set(Ln, l_side1, S1), set(Ln, l_index, I),
    (   DX =:= 0 -> Slope = 1            % vertical
    ;   DY =:= 0 -> Slope = 0            % horizontal
    ;   fixdiv(DY, DX, Q), ( Q > 0 -> Slope = 2 ; Slope = 3 )   % 2 rising (positive), 3 falling
    ),
    set(Ln, l_slope, Slope),
    BL is min(X1, X2), BR is max(X1, X2), BB is min(Y1, Y2), BT is max(Y1, Y2),
    set(Ln, l_bbleft, BL), set(Ln, l_bbright, BR), set(Ln, l_bbbottom, BB), set(Ln, l_bbtop, BT),
    (   S0 =\= -1 -> side(S0, SD0), get(SD0, d_sector, FS)
    ;   fatal('line without front side') ),
    set(Ln, l_front, FS),
    (   S1 =\= -1 -> side(S1, SD1), get(SD1, d_sector, BS) ; BS = -1 ),
    set(Ln, l_back, BS).

load_subsectors(L) :-
    lump_term(L, B), lump_length(L, Len), N is Len // 4, N1 is N - 1,
    findall(S, ( between(0, N1, I), O is I*4, new_record(ss, S),
                 s16(B, O, NL), O2 is O+2, s16(B, O2, FL0), FL is FL0 /\ 0xFFFF,
                 NL1 is NL /\ 0xFFFF,
                 set(S, u_numlines, NL1), set(S, u_firstline, FL) ), Ss),
    nb_setval(numsubsectors, N),
    array_from_list(subsectors, Ss).

load_nodes(L) :-
    lump_term(L, B), lump_length(L, Len), N is Len // 28, N1 is N - 1,
    nb_setval(numnodes, N),
    findall(S, ( between(0, N1, I), O is I*28, new_record(nd, S),
                 forall(between(0, 11, K), ( OK is O + K*2, s16(B, OK, V0), V is V0 << 16, K1 is K+1, nb_setarg(K1, S, V) )),
                 O24 is O+24, u16(B, O24, R), O26 is O+26, u16(B, O26, Le),
                 set(S, n_right, R), set(S, n_left, Le) ), Ss),
    array_from_list(nodes, Ss).

load_segs(L) :-
    lump_term(L, B), lump_length(L, Len), N is Len // 12, N1 is N - 1,
    nb_setval(numsegs, N),
    nb_getval(numsectors, FakeSec),
    findall(S, ( between(0, N1, I), O is I*12, new_record(sg, S),
                 s16(B, O, V1), O2 is O+2, s16(B, O2, V2), O4 is O+4, s16(B, O4, An),
                 O6 is O+6, s16(B, O6, LI), O8 is O+8, s16(B, O8, Sd), O10 is O+10, s16(B, O10, Of),
                 vertex(V1, X1, Y1), vertex(V2, X2, Y2),
                 Ang is (An << 16) /\ 0xFFFFFFFF, Off is Of << 16,
                 set(S, g_v1x, X1), set(S, g_v1y, Y1), set(S, g_v2x, X2), set(S, g_v2y, Y2),
                 set(S, g_angle, Ang), set(S, g_offset, Off), set(S, g_line, LI),
                 line(LI, Ln),
                 ( Sd =:= 0 -> get(Ln, l_side0, SN) ; get(Ln, l_side1, SN) ),
                 ( SN =:= -1 -> fatal('seg without side') ; true ),
                 set(S, g_sidenum, SN), set(S, g_side, Sd),
                 side(SN, SDf), get(SDf, d_sector, FS), set(S, g_front, FS),
                 get(Ln, l_flags, Fl),
                 (   Fl /\ 4 =\= 0
                 ->  ( Sd =:= 0 -> get(Ln, l_side1, OS) ; get(Ln, l_side0, OS) ),
                     ( OS =:= -1 -> BS = FakeSec ; side(OS, SDb), get(SDb, d_sector, BS) )
                 ;   BS = -1 ),
                 set(S, g_back, BS) ), Ss),
    array_from_list(segs, Ss),
    % subsector sectors
    nb_getval(numsubsectors, NSS), NSS1 is NSS - 1,
    forall(between(0, NSS1, J), ( subsector(J, SS), get(SS, u_firstline, F), seg(F, Sg),
                                  get(Sg, g_front, Sec), set(SS, u_sector, Sec) )).

load_blockmap(L) :-
    lump_term(L, B), lump_length(L, Len), N is Len // 2, N1 is N - 1,
    findall(V, ( between(0, N1, I), O is I*2, s16(B, O, V) ), Vs),
    array_from_list(blockmap, Vs),
    nb_setval(bmaplen, N),
    Vs = [OX, OY, W, H|_],
    OX1 is OX << 16, OY1 is OY << 16,
    nb_setval(bmaporgx, OX1), nb_setval(bmaporgy, OY1),
    nb_setval(bmapwidth, W), nb_setval(bmapheight, H),
    NC is W * H, functor(BL, blocklinks, NC),
    forall(between(1, NC, I2), nb_setarg(I2, BL, 0)),
    nb_setval(blocklinks, BL), nb_setval(numcells, NC).

% blockmap value at list place P (0-based)
bmap(P, V) :- nb_getval(blockmap, T), I is P + 1, arg(I, T, V).

group_lines :-
    nb_getval(numlines, NL), NL1 is NL - 1,
    nb_getval(numsectors, NS), NS1 is NS - 1,
    % collect lines per sector, in line order
    findall(Sec-LI, ( between(0, NL1, LI), line(LI, Ln), get(Ln, l_front, F), get(Ln, l_back, Bk),
                      ( Sec = F ; Bk =\= -1, Bk =\= F, Sec = Bk ) ), Pairs),
    msort(Pairs, Sorted),
    pairs_values(Sorted, LineBuf),
    array_from_list(linebuffer, LineBuf),
    length(LineBuf, TotalLen), nb_setval(linebuflen, TotalLen),
    count_per_sector(Sorted, 0, NS1, 0),
    nb_getval(bmaporgx, OX), nb_getval(bmaporgy, OY),
    nb_getval(bmapwidth, W), nb_getval(bmapheight, H),
    forall(between(0, NS1, S), sector_bbox(S, OX, OY, W, H)).

count_per_sector(_, S, NS1, _) :- S > NS1, !.
count_per_sector(Pairs, S, NS1, Start) :-
    take_sector(Pairs, S, 0, C, Rest),
    sector(S, Sec), set(Sec, s_linecount, C), set(Sec, s_linestart, Start),
    Start1 is Start + C, S1 is S + 1,
    count_per_sector(Rest, S1, NS1, Start1).
take_sector([S-_|T], S, C0, C, R) :- !, C1 is C0 + 1, take_sector(T, S, C1, C, R).
take_sector(R, _, C, C, R).

sector_line(Sec, K, LI) :- get(Sec, s_linestart, St), I is St + K + 1, nb_getval(linebuffer, B), arg(I, B, LI).

sector_bbox(S, OX, OY, W, H) :-
    sector(S, Sec), get(Sec, s_linecount, C), C1 is C - 1,
    nb_setval(bb, bb(-2147483648, 2147483647, 2147483647, -2147483648)),  % top bottom left right
    forall(between(0, C1, K),
           ( sector_line(Sec, K, LI), line(LI, Ln),
             get(Ln, l_v1x, X1), get(Ln, l_v1y, Y1), get(Ln, l_v2x, X2), get(Ln, l_v2y, Y2),
             add_to_box(X1, Y1), add_to_box(X2, Y2) )),
    nb_getval(bb, bb(T, B, L, R)),
    SX0 is (R + L), w32(SX0, SX1), SX is SX1 // 2,
    SY0 is (T + B), w32(SY0, SY1), SY is SY1 // 2,
    ( C =:= 0 -> set(Sec, s_sox, 0), set(Sec, s_soy, 0) ; set(Sec, s_sox, SX), set(Sec, s_soy, SY) ),
    M = 2097152,
    BT0 is T - OY + M, w32(BT0, BT1), BT2 is BT1 >> 23, ( BT2 >= H -> BT is H - 1 ; BT = BT2 ),
    BB0 is B - OY - M, w32(BB0, BB1), BB2 is BB1 >> 23, ( BB2 < 0 -> BB = 0 ; BB = BB2 ),
    BR0 is R - OX + M, w32(BR0, BR1), BR2 is BR1 >> 23, ( BR2 >= W -> BR is W - 1 ; BR = BR2 ),
    BL0 is L - OX - M, w32(BL0, BL1), BL2 is BL1 >> 23, ( BL2 < 0 -> BL = 0 ; BL = BL2 ),
    set(Sec, s_bbtop, BT), set(Sec, s_bbbottom, BB), set(Sec, s_bbright, BR), set(Sec, s_bbleft, BL).

add_to_box(X, Y) :-
    nb_getval(bb, BB), BB = bb(_, _, L, R),
    ( X < L -> nb_setarg(3, BB, X) ; X > R -> nb_setarg(4, BB, X) ; true ),
    BB = bb(T, B, _, _),
    ( Y < B -> nb_setarg(2, BB, Y) ; Y > T -> nb_setarg(1, BB, Y) ; true ).

load_reject(L) :-
    lump_length(L, Len), lump_bytes(L, Bs0),
    nb_getval(numsectors, NS), Need is (NS*NS + 7) // 8,
    (   Len >= Need -> Bs = Bs0
    ;   nb_getval(linebuflen, TL), V is 4*TL + 24,
        B0 is V /\ 255, B1 is (V >> 8) /\ 255, B2 is (V >> 16) /\ 255, B3 is (V >> 24) /\ 255,
        Pad0 = [B0,B1,B2,B3, 0,0,0,0, 50,0,0,0, 0x11,0x4A,0x1D,0],
        Miss is Need - Len,
        ( Miss =< 16 -> length(Pad, Miss), append(Pad, _, Pad0)
        ; Z is Miss - 16, length(Zs, Z), maplist(=(0), Zs), append(Pad0, Zs, Pad) ),
        append(Bs0, Pad, Bs)
    ),
    ( Bs == [] -> Bs1 = [0] ; Bs1 = Bs ),
    array_from_list(rejectmatrix, Bs1).

load_things_lump(L) :-
    lump_term(L, B), lump_length(L, Len), N is Len // 10, N1 is N - 1,
    findall(mt(X,Y,A,T,O), ( between(0, N1, I), Of is I*10, s16(B, Of, X), O2 is Of+2, s16(B, O2, Y),
                             O4 is Of+4, s16(B, O4, A), O6 is Of+6, s16(B, O6, T), O8 is Of+8, s16(B, O8, O) ), Ts),
    nb_setval(mapthings, Ts).
