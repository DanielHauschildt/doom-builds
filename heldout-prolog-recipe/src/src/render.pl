% The 3D view (chapter 09).

% ---------------------------------------------------------------- view size (09 §2, §3.1)

init_render :-
    ( nb_current(screenblocks, _) -> true ; nb_setval(screenblocks, 9) ),
    ( nb_current(detaillevel, _) -> true ; nb_setval(detaillevel, 0) ),
    zlight_tables,
    nb_setval(fuzzpos, 0),
    fuzz_table,
    execute_set_view_size,
    nb_setval(setsizeneeded, false).

fuzz_table :-
    atom_codes('+-+-++-++-+++-+++----+--++++-+-+--++---++----++++-++-+', _),
    Pat = "+-+-++-++-" ,
    Pat2 = "+++-+++---",
    Pat3 = "-+--++++-+",
    Pat4 = "-++--++---",
    Pat5 = "-++++-++-+",
    string_concat(Pat, Pat2, A), string_concat(A, Pat3, B), string_concat(B, Pat4, C), string_concat(C, Pat5, D),
    string_codes(D, Cs),
    maplist([Ch, V]>>( Ch =:= 0'+ -> V = 320 ; V = -320 ), Cs, Vs),
    compound_name_arguments(T, fz, Vs), nb_setval(fuzzoffset, T).

execute_set_view_size :-
    nb_getval(screenblocks, SB), nb_getval(detaillevel, DL),
    (   SB >= 11 -> SVW = 320, VH = 200
    ;   SVW is SB * 32, VH is (SB * 168 // 10) /\ \ 7 ),
    VW is SVW >> DL,
    CY is VH // 2, CX is VW // 2,
    WX is (320 - SVW) // 2, ( SB >= 11 -> WY = 0 ; WY is (168 - VH) // 2 ),
    maplist(nb_setval, [viewwidth, viewheight, scaledviewwidth, detailshift, centerx, centery, viewwindowx, viewwindowy],
            [VW, VH, SVW, DL, CX, CY, WX, WY]),
    CXF is CX << 16, CYF is CY << 16, nb_setval(centerxfrac, CXF), nb_setval(centeryfrac, CYF),
    % angle -> column
    ftan(3072, T3072), fixdiv(CXF, T3072, Focal),
    functor(VTX, vtx, 4096),
    forall(between(0, 4095, I),
           ( ftan(I, T),
             (   T > 131072 -> X = 0
             ;   T < -131072 -> X = VW
             ;   fixmul(T, Focal, TF), X0 is (CXF - TF + 65535) >> 16, X is max(0, min(VW, X0)) ),
             I1 is I + 1, nb_setarg(I1, VTX, X) )),
    nb_setval(viewangletox, VTX),
    nb_getval(viewwidth, VW2), VW21 is VW2 + 1, functor(XTA2, xta, VW21),
    nb_getval(viewangletox, VTX2),
    forall(between(0, VW2, X),
           ( first_le(VTX2, X, 1, I), A is ((I - 1) << 19) - 0x40000000, A1 is A /\ 0xFFFFFFFF,
             X1 is X + 1, nb_setarg(X1, XTA2, A1) )),
    nb_setval(xtoviewangle, XTA2),
    arg(1, XTA2, Clip), nb_setval(clipangle, Clip),
    % sprite scales
    PS is (65536 * VW2) // 320, PIS is (65536 * 320) // VW2,
    nb_setval(pspritescale, PS), nb_setval(pspriteiscale, PIS),
    % yslope, distscale
    functor(YS, ys, VH), Half is (VW2 << DL) // 2 * 65536,
    VH1 is VH - 1, forall(between(0, VH1, Y),
           ( DY0 is ((Y - VH // 2) << 16) + 32768, DY is abs(DY0), fixdiv(Half, DY, V), Y1 is Y + 1, nb_setarg(Y1, YS, V) )),
    nb_setval(yslope, YS),
    functor(DS, ds, VW2),
    forall(between(1, VW2, X), ( arg(X, XTA2, A), FA is A >> 19, fcos(FA, C), CA is abs(C), fixdiv(65536, CA, V), nb_setarg(X, DS, V) )),
    nb_setval(distscale, DS),
    % scalelight[16][48]
    functor(SL, sl, 768),
    forall(( between(0, 15, I), between(0, 47, J) ),
           ( Start is (15 - I) * 4, L0 is Start - (J * 320 // (VW2 << DL)) // 2, L is max(0, min(31, L0)),
             K is I * 48 + J + 1, L256 is L * 256, nb_setarg(K, SL, L256) )),
    nb_setval(scalelight, SL),
    % screen offsets
    functor(YL, yl, VH), forall(between(1, VH, Y), ( V is (WY + Y - 1) * 320 + 1, nb_setarg(Y, YL, V) )),
    nb_setval(ylookup, YL),
    functor(CO, co, VW2), forall(between(1, VW2, X), ( V is WX + ((X - 1) << DL), nb_setarg(X, CO, V) )),
    nb_setval(columnofs, CO),
    nb_setval(bordercount, 3).

first_le(VTX, X, I, R) :- arg(I, VTX, V), ( V =< X -> R = I ; I1 is I + 1, first_le(VTX, X, I1, R) ).

zlight_tables :-
    functor(ZL, zl, 2048),
    forall(( between(0, 15, I), between(0, 127, J) ),
           ( Start is (15 - I) * 4, B is (J + 1) << 20, fixdiv(160 * 65536, B, S0), S is S0 >> 12,
             L0 is Start - S // 2, L is max(0, min(31, L0)), K is I * 128 + J + 1, L256 is L * 256, nb_setarg(K, ZL, L256) )),
    nb_setval(zlight, ZL).

% ---------------------------------------------------------------- one picture

render_player_view(P) :-
    setup_frame(P),
    clear_clip_segs, clear_planes,
    nb_setval(drawsegs, []), nb_setval(numdrawsegs, 0), nb_setval(openings, 0),
    nb_setval(vissprites, []), nb_setval(numvissprites, 0),
    nb_getval(rframe, RF0), RF is RF0 + 1, nb_setval(rframe, RF),
    nb_getval(numnodes, NN),
    ( NN =:= 0 -> render_subsector(0) ; Root is NN - 1, render_bsp_node(Root) ),
    nb_getval(openings, Op), ( Op > 20480 -> fatal('R_DrawPlanes: opening overflow') ; true ),
    draw_planes,
    draw_masked.

setup_frame(P) :-
    get(P, p_mo, MId), thinker(MId, M),
    get(M, m_x, VX), get(M, m_y, VY), get(M, m_angle, VA0),
    ( nb_current(viewangleoffset, VAO) -> VA is (VA0 + VAO) /\ 0xFFFFFFFF ; VA = VA0 ),
    get(P, p_viewz, VZ), get(P, p_extralight, EL), get(P, p_fixedcolormap, FC),
    maplist(nb_setval, [viewx, viewy, viewz, viewangle, extralight, viewmo], [VX, VY, VZ, VA, EL, MId]),
    ( FC =:= 0 -> FCM = -1 ; FCM is FC * 256 ), nb_setval(fixedcolormap, FCM),
    FA is VA >> 19, fsin(FA, S), fcos(FA, C), nb_setval(viewsin, S), nb_setval(viewcos, C),
    nb_setval(viewplayer, P).

clear_clip_segs :-
    nb_getval(viewwidth, W),
    nb_setval(solidsegs, [r(-2147483647, -1), r(W, 2147483647)]),
    nb_setval(closedcount, 2),
    W2 is W + 2,
    functor(FC, fc, W), functor(CC, cc, W), nb_getval(viewheight, H),
    forall(between(1, W, I), ( nb_setarg(I, FC, H), nb_setarg(I, CC, -1) )),
    nb_setval(floorclip, FC), nb_setval(ceilingclip, CC),
    ignore(W2 = W2).

clear_planes :-
    functor(VP, vp, 128), nb_setval(visplanes, VP), nb_setval(numvisplanes, 0).

% ---------------------------------------------------------------- BSP (09 §5.1)

render_bsp_node(N) :-
    (   N /\ 0x8000 =\= 0
    ->  ( N =:= 0xFFFF -> SS = 0 ; SS is N /\ 0x7FFF ), render_subsector(SS)
    ;   node(N, Nd),
        nb_getval(viewx, VX), nb_getval(viewy, VY),
        node_side(VX, VY, Nd, Side),
        ( Side =:= 0 -> get(Nd, n_right, C1), get(Nd, n_left, C2) ; get(Nd, n_left, C1), get(Nd, n_right, C2) ),
        render_bsp_node(C1),
        ( check_bbox(Nd, Side) -> render_bsp_node(C2) ; true ) ).

node_side(X, Y, Nd, Side) :-
    get(Nd, n_x, NX), get(Nd, n_y, NY), get(Nd, n_dx, DX), get(Nd, n_dy, DY),
    (   DX =:= 0 -> ( X =< NX -> ( DY > 0 -> Side = 1 ; Side = 0 ) ; ( DY < 0 -> Side = 1 ; Side = 0 ) )
    ;   DY =:= 0 -> ( Y =< NY -> ( DX < 0 -> Side = 1 ; Side = 0 ) ; ( DX > 0 -> Side = 1 ; Side = 0 ) )
    ;   DDX0 is X - NX, DDY0 is Y - NY, w32(DDX0, DDX), w32(DDY0, DDY),
        (   (DY xor DX xor DDX xor DDY) /\ 0x80000000 =\= 0
        ->  ( (DY xor DDX) /\ 0x80000000 =\= 0 -> Side = 1 ; Side = 0 )
        ;   fixmul(DY >> 16, DDX, L), fixmul(DDY, DX >> 16, R),
            ( R < L -> Side = 0 ; Side = 1 ) ) ).

% box of the side not visited first: Side 0 -> left box
check_bbox(Nd, Side) :-
    (   Side =:= 0 -> get(Nd, n_lbt, T), get(Nd, n_lbb, B), get(Nd, n_lbl, L), get(Nd, n_lbr, R)
    ;   get(Nd, n_rbt, T), get(Nd, n_rbb, B), get(Nd, n_rbl, L), get(Nd, n_rbr, R) ),
    nb_getval(viewx, VX), nb_getval(viewy, VY),
    ( VX =< L -> BX = 0 ; VX < R -> BX = 1 ; BX = 2 ),
    ( VY >= T -> BY = 0 ; VY > B -> BY = 1 ; BY = 2 ),
    BP is BY * 4 + BX,
    (   BP =:= 5 -> true
    ;   nth0(BP, [c(3,0,2,1), c(3,0,2,0), c(3,1,2,0), c(0,0,0,0), c(2,0,2,1), c(0,0,0,0),
                  c(3,1,3,0), c(0,0,0,0), c(2,0,3,1), c(2,1,3,1), c(2,1,3,0)], c(A, Bb, C, D)),
        Box = bx(T, B, L, R),
        I1 is A + 1, I2 is Bb + 1, I3 is C + 1, I4 is D + 1,
        arg(I1, Box, X1), arg(I2, Box, Y1), arg(I3, Box, X2), arg(I4, Box, Y2),
        nb_getval(viewangle, VA), nb_getval(clipangle, CA),
        point_to_angle2(VX, VY, X1, Y1, A1a), point_to_angle2(VX, VY, X2, Y2, A2a),
        An1 is (A1a - VA) /\ 0xFFFFFFFF, An2 is (A2a - VA) /\ 0xFFFFFFFF,
        Span is (An1 - An2) /\ 0xFFFFFFFF,
        (   Span >= 0x80000000 -> true
        ;   clip_angles(An1, An2, Span, CA, B1, B2)
        ->  nb_getval(viewangletox, VTX),
            I5 is (((B1 + 0x40000000) /\ 0xFFFFFFFF) >> 19) + 1, I6 is (((B2 + 0x40000000) /\ 0xFFFFFFFF) >> 19) + 1,
            arg(I5, VTX, SX1), arg(I6, VTX, SX20),
            SX1 =\= SX20, SX2 is SX20 - 1,
            nb_getval(solidsegs, Segs),
            \+ ( member(r(F, La), Segs), La >= SX2, !, SX1 >= F, SX2 =< La )
        ) ).

% fails if invisible
clip_angles(A1, A2, Span, CA, B1, B2) :-
    TS1 is (A1 + CA) /\ 0xFFFFFFFF, CA2 is (2 * CA) /\ 0xFFFFFFFF,
    (   TS1 > CA2 -> TS1b is (TS1 - CA2) /\ 0xFFFFFFFF, TS1b < Span, B1 = CA
    ;   B1 = A1 ),
    TS2 is (CA - A2) /\ 0xFFFFFFFF,
    (   TS2 > CA2 -> TS2b is (TS2 - CA2) /\ 0xFFFFFFFF, TS2b < Span, B2 is (-CA) /\ 0xFFFFFFFF
    ;   B2 = A2 ).

render_subsector(SS) :-
    subsector(SS, Sub), get(Sub, u_sector, SI), get(Sub, u_numlines, NL), get(Sub, u_firstline, FL),
    sector(SI, Sec), nb_setval(frontsector, SI),
    get(Sec, s_floorh, FH), get(Sec, s_ceilh, CH), get(Sec, s_floorpic, FP), get(Sec, s_ceilpic, CP), get(Sec, s_light, L),
    nb_getval(viewz, VZ), nb_getval(skyflatnum, Sky),
    ( FH < VZ -> find_plane(FH, FP, L, FPl) ; FPl = 0 ),
    ( ( CH > VZ ; CP =:= Sky ) -> find_plane(CH, CP, L, CPl) ; CPl = 0 ),
    nb_setval(floorplane, FPl), nb_setval(ceilingplane, CPl),
    add_sprites(SI, Sec),
    Last is FL + NL - 1,
    forall(between(FL, Last, G), add_line(G)),
    nb_getval(closedcount, CC), ( CC > 32 -> fatal('R_Subsector: solidsegs overflow') ; true ).

add_line(G) :-
    seg(G, Sg),
    get(Sg, g_v1x, X1), get(Sg, g_v1y, Y1), get(Sg, g_v2x, X2), get(Sg, g_v2y, Y2),
    nb_getval(viewx, VX), nb_getval(viewy, VY), nb_getval(viewangle, VA), nb_getval(clipangle, CA),
    point_to_angle2(VX, VY, X1, Y1, Ang1), point_to_angle2(VX, VY, X2, Y2, Ang2),
    Span is (Ang1 - Ang2) /\ 0xFFFFFFFF,
    (   Span >= 0x80000000 -> true
    ;   A1 is (Ang1 - VA) /\ 0xFFFFFFFF, A2 is (Ang2 - VA) /\ 0xFFFFFFFF,
        (   clip_angles(A1, A2, Span, CA, B1, B2)
        ->  nb_getval(viewangletox, VTX),
            I1 is (((B1 + 0x40000000) /\ 0xFFFFFFFF) >> 19) + 1, I2 is (((B2 + 0x40000000) /\ 0xFFFFFFFF) >> 19) + 1,
            arg(I1, VTX, SX1), arg(I2, VTX, SX2),
            (   SX1 =:= SX2 -> true
            ;   nb_setval(rw_angle1, Ang1), nb_setval(curseg, G),
                get(Sg, g_back, BI), nb_getval(frontsector, FI), sector(FI, Fr),
                SXL is SX2 - 1,
                (   BI < 0 -> clip_solid(SX1, SXL)
                ;   sector(BI, Bk),
                    get(Bk, s_ceilh, BC), get(Bk, s_floorh, BF), get(Fr, s_ceilh, FC), get(Fr, s_floorh, FF),
                    (   ( BC =< FF ; BF >= FC ) -> clip_solid(SX1, SXL)
                    ;   ( BC =\= FC ; BF =\= FF ) -> clip_pass(SX1, SXL)
                    ;   get(Bk, s_ceilpic, BCP), get(Fr, s_ceilpic, BCP), get(Bk, s_floorpic, BFP), get(Fr, s_floorpic, BFP),
                        get(Bk, s_light, BL), get(Fr, s_light, BL),
                        get(Sg, g_sidenum, SDI), side(SDI, SD), get(SD, d_mid, 0)
                    ->  true
                    ;   clip_pass(SX1, SXL) ) ) )
        ;   true ) ).

% ---------------------------------------------------------------- clipping (solid segs)

clip_solid(First, Last) :-
    nb_getval(solidsegs, Segs),
    findall(x, ( member(r(F, L), Segs), L >= First - 1, F =< Last + 1 ), Ov), length(Ov, N),
    nb_getval(closedcount, CC0), ( N =:= 0 -> CC is CC0 + 1 ; N =:= 1 -> CC = CC0 ; CC is CC0 + 2 - N ), nb_setval(closedcount, CC),
    visible_parts(Segs, First, Last, Parts),
    forall(member(A-B, Parts), store_wall_range(A, B)),
    merge_solid(Segs, First, Last, NewSegs),
    nb_setval(solidsegs, NewSegs).

clip_pass(First, Last) :-
    nb_getval(solidsegs, Segs),
    visible_parts(Segs, First, Last, Parts),
    forall(member(A-B, Parts), store_wall_range(A, B)).

% parts of First..Last not covered, left to right
visible_parts(Segs, First, Last, Parts) :- vp_(Segs, First, Last, Parts).
vp_([], F, L, P) :- ( F =< L -> P = [F-L] ; P = [] ).
vp_([r(A, B)|T], F, L, P) :-
    (   F > L -> P = []
    ;   B < F -> vp_(T, F, L, P)
    ;   A > L -> P = [F-L]
    ;   A > F -> E is A - 1, P = [F-E|P1], F1 is B + 1, vp_(T, F1, L, P1)
    ;   F1 is B + 1, vp_(T, F1, L, P) ).

merge_solid(Segs, F, L, New) :-
    partition([r(A, B)]>>( B < F - 1 ), Segs, Before, Rest),
    partition([r(A, B)]>>( A > L + 1 ), Rest, After, Over),
    foldl([r(A, B), r(F0, L0), r(F1, L1)]>>( F1 is min(A, F0), L1 is max(B, L0) ), Over, r(F, L), M),
    append(Before, [M|After], New).

% ---------------------------------------------------------------- planes (09 §6.1)

find_plane(H0, Pic, L0, Idx) :-
    nb_getval(skyflatnum, Sky),
    ( Pic =:= Sky -> H = 0, L = 0 ; H = H0, L = L0 ),
    nb_getval(visplanes, VP), nb_getval(numvisplanes, N),
    (   between(1, N, I), arg(I, VP, p(H, Pic, L, _, _, _, _)) -> Idx = I
    ;   nb_getval(viewwidth, W), new_plane(H, Pic, L, W, -1, Idx) ).

new_plane(H, Pic, L, MinX, MaxX, Idx) :-
    nb_getval(numvisplanes, N),
    ( N >= 128 -> fatal('R_FindPlane: no more visplanes') ; true ),
    Idx is N + 1, nb_setval(numvisplanes, Idx),
    nb_getval(viewwidth, W), W2 is W + 2,
    functor(Top, tp, W2), functor(Bot, bt, W2),
    forall(between(1, W2, I), ( nb_setarg(I, Top, 255), nb_setarg(I, Bot, 0) )),
    nb_getval(visplanes, VP), nb_setarg(Idx, VP, p(H, Pic, L, MinX, MaxX, Top, Bot)).

check_plane(Idx, Start, Stop, NewIdx) :-
    nb_getval(visplanes, VP), arg(Idx, VP, Pl), Pl = p(H, Pic, L, MinX, MaxX, Top, _),
    ( Start < MinX -> IntL = MinX, UnL = Start ; UnL = MinX, IntL = Start ),
    ( Stop > MaxX -> IntH = MaxX, UnH = Stop ; UnH = MaxX, IntH = Stop ),
    (   \+ ( between(IntL, IntH, X), I is X + 2, arg(I, Top, T), T =\= 255 )
    ->  nb_setarg(4, Pl, UnL), nb_setarg(5, Pl, UnH), NewIdx = Idx
    ;   new_plane(H, Pic, L, Start, Stop, NewIdx) ).

% ---------------------------------------------------------------- walls (09 §5.2 - §5.5)

store_wall_range(Start, Stop) :-
    nb_getval(numdrawsegs, ND),
    (   ND >= 256 -> true
    ;   ND1 is ND + 1, nb_setval(numdrawsegs, ND1),
        swr(Start, Stop) ).

swr(Start, Stop) :-
    nb_getval(curseg, G), seg(G, Sg),
    get(Sg, g_line, LI), line(LI, Ln), get(Ln, l_flags, LF), LF1 is LF \/ 256, set(Ln, l_flags, LF1),
    get(Sg, g_sidenum, SDI), side(SDI, SD),
    get(Sg, g_angle, SegAng), NormA is (SegAng + 0x40000000) /\ 0xFFFFFFFF,
    nb_getval(rw_angle1, RA1),
    D0 is (NormA - RA1) /\ 0xFFFFFFFF, ( D0 > 0x80000000 -> OA0 is (-D0) /\ 0xFFFFFFFF ; OA0 = D0 ),
    OA is min(OA0, 0x40000000),
    DistA is (0x40000000 - OA) >> 19,
    get(Sg, g_v1x, V1X), get(Sg, g_v1y, V1Y), get(Sg, g_v2x, V2X), get(Sg, g_v2y, V2Y),
    point_to_dist(V1X, V1Y, Hyp), fsin(DistA, SinV), fixmul(Hyp, SinV, RwDist),
    nb_getval(viewangle, VA), nb_getval(xtoviewangle, XTA),
    S1I is Start + 1, arg(S1I, XTA, XA1), VisA1 is (VA + XA1) /\ 0xFFFFFFFF,
    scale_from_angle(VisA1, VA, NormA, RwDist, Scale1),
    (   Stop > Start
    ->  S2I is Stop + 1, arg(S2I, XTA, XA2), VisA2 is (VA + XA2) /\ 0xFFFFFFFF,
        scale_from_angle(VisA2, VA, NormA, RwDist, Scale2),
        Step is (Scale2 - Scale1) // (Stop - Start)
    ;   Scale2 = Scale1, Step = 0 ),
    nb_getval(frontsector, FI), sector(FI, Fr), get(Sg, g_back, BI),
    get(Fr, s_ceilh, FC), get(Fr, s_floorh, FF), get(Fr, s_ceilpic, FCP), get(Fr, s_floorpic, FFP), get(Fr, s_light, FL),
    nb_getval(viewz, VZ), nb_getval(skyflatnum, Sky),
    WT0 is FC - VZ, WB is FF - VZ,
    nb_getval(texturetranslation, TT),
    get(SD, d_mid, MidT0), get(SD, d_top, TopT0), get(SD, d_bottom, BotT0), get(SD, d_rowoff, RowOff), get(SD, d_texoff, TexOff),
    nb_getval(viewheight, VH), nb_getval(viewwidth, VW),
    (   BI < 0
    ->  MT1 is MidT0 + 1, arg(MT1, TT, Mid),
        (   LF /\ 16 =\= 0 -> texture_height(MidT0, MTH), MTM0 is FF + MTH - VZ ; MTM0 = WT0 ),
        MidMid is MTM0 + RowOff,
        MarkF0 = 1, MarkC0 = 1, Top = 0, Bot = 0, Masked = 0, WT = WT0,
        Sil = 3, TopClip = screenheight, BotClip = negone, BSil = 2147483647, TSil = -2147483648,
        WH = 0, WL = 0, TopMid = 0, BotMid = 0
    ;   sector(BI, Bk),
        get(Bk, s_ceilh, BC), get(Bk, s_floorh, BF), get(Bk, s_ceilpic, BCP), get(Bk, s_floorpic, BFP), get(Bk, s_light, BL),
        Mid = 0, MidMid = 0,
        ( FF > BF -> SilB = 1, BSil1 = FF ; BF > VZ -> SilB = 1, BSil1 = 2147483647 ; SilB = 0, BSil1 = 0 ),
        ( FC < BC -> SilT = 2, TSil1 = FC ; BC < VZ -> SilT = 2, TSil1 = -2147483648 ; SilT = 0, TSil1 = 0 ),
        Sil1 is SilB \/ SilT,
        ( BC =< FF -> BotClip1 = negone, BSil2 = 2147483647, Sil2 is Sil1 \/ 1 ; BotClip1 = none, BSil2 = BSil1, Sil2 = Sil1 ),
        ( BF >= FC -> TopClip1 = screenheight, TSil2 = -2147483648, Sil3 is Sil2 \/ 2 ; TopClip1 = none, TSil2 = TSil1, Sil3 = Sil2 ),
        WH is BC - VZ, WL is BF - VZ,
        ( FCP =:= Sky, BCP =:= Sky -> WT = WH ; WT = WT0 ),
        ( ( WL =\= WB ; BFP =\= FFP ; BL =\= FL ) -> MarkF1 = 1 ; MarkF1 = 0 ),
        ( ( WH =\= WT ; BCP =\= FCP ; BL =\= FL ) -> MarkC1 = 1 ; MarkC1 = 0 ),
        ( ( BC =< FF ; BF >= FC ) -> MarkF0 = 1, MarkC0 = 1 ; MarkF0 = MarkF1, MarkC0 = MarkC1 ),
        (   WH < WT
        ->  TT1 is TopT0 + 1, arg(TT1, TT, Top),
            ( LF /\ 8 =\= 0 -> TopMid0 = WT ; texture_height(TopT0, TTH), TopMid0 is BC + TTH - VZ )
        ;   Top = 0, TopMid0 = 0 ),
        (   WL > WB
        ->  BT1 is BotT0 + 1, arg(BT1, TT, Bot),
            ( LF /\ 16 =\= 0 -> BotMid0 = WT ; BotMid0 = WL )
        ;   Bot = 0, BotMid0 = 0 ),
        TopMid is TopMid0 + RowOff, BotMid is BotMid0 + RowOff,
        ( MidT0 =\= 0 -> Masked = 1 ; Masked = 0 ),
        Sil = Sil3, TopClip = TopClip1, BotClip = BotClip1, BSil = BSil2, TSil = TSil2
    ),
    % texture offset and light
    (   ( Mid =\= 0 ; Top =\= 0 ; Bot =\= 0 ; Masked =\= 0 )
    ->  Textured = 1,
        OAI is OA >> 19, fsin(OAI, SinO), fixmul(Hyp, SinO, RwOff0),
        ( (NormA - RA1) /\ 0xFFFFFFFF < 0x80000000 -> RwOff1 is -RwOff0 ; RwOff1 = RwOff0 ),
        get(Sg, g_offset, SegOff), RwOff is RwOff1 + TexOff + SegOff,
        CenterA is (0x40000000 + VA - NormA) /\ 0xFFFFFFFF
    ;   Textured = 0, RwOff = 0, CenterA = 0 ),
    wall_lights(FL, V1X, V1Y, V2X, V2Y, WLights),
    ( FF >= VZ -> MarkF = 0 ; MarkF = MarkF0 ),
    ( FC =< VZ, FCP =\= Sky -> MarkC = 0 ; MarkC = MarkC0 ),
    WT4 is WT >> 4, WB4 is WB >> 4,
    nb_getval(centeryfrac, CYF), CY4 is CYF >> 4,
    fixmul(Step, WT4, TS0), TopStep is -TS0, fixmul(WT4, Scale1, TF0), TopFrac is CY4 - TF0,
    fixmul(Step, WB4, BS0), BotStep is -BS0, fixmul(WB4, Scale1, BF0), BotFrac is CY4 - BF0,
    (   BI >= 0
    ->  WH4 is WH >> 4, WL4 is WL >> 4,
        % 09 §5.4 steps 6/7: rows of the back ceiling/floor always follow §5.3
        % (also when the heights differ by less than 16 raw units)
        fixmul(WH4, Scale1, PH0), PixHigh is CY4 - PH0, fixmul(Step, WH4, PHS0), PixHighStep is -PHS0,
        fixmul(WL4, Scale1, PL0), PixLow is CY4 - PL0, fixmul(Step, WL4, PLS0), PixLowStep is -PLS0
    ;   PixHigh = 0, PixHighStep = 0, PixLow = 0, PixLowStep = 0 ),
    StopX is Stop + 1,
    (   MarkC =:= 1 -> nb_getval(ceilingplane, CPl0), check_plane(CPl0, Start, Stop, CPl), nb_setval(ceilingplane, CPl) ; nb_getval(ceilingplane, CPl) ),
    (   MarkF =:= 1 -> nb_getval(floorplane, FPl0), check_plane(FPl0, Start, Stop, FPl), nb_setval(floorplane, FPl) ; nb_getval(floorplane, FPl) ),
    (   Masked =:= 1 -> N is StopX - Start, functor(MCols, mc, N), forall(between(1, N, I), nb_setarg(I, MCols, 32767)),
        nb_getval(openings, Op0), Op1 is Op0 + N, nb_setval(openings, Op1)
    ;   MCols = none ),
    nb_getval(visplanes, VP),
    ( CPl > 0 -> arg(CPl, VP, p(_, _, _, _, _, CTop, CBot)) ; CTop = none, CBot = none ),
    ( FPl > 0 -> arg(FPl, VP, p(_, _, _, _, _, FTop, FBot)) ; FTop = none, FBot = none ),
    nb_getval(floorclip, FClip), nb_getval(ceilingclip, CClip),
    get_texture_ctx(Mid, Top, Bot, TexCtx),
    Ctx = ctx(MarkC, MarkF, CTop, CBot, FTop, FBot, FClip, CClip, Textured, CenterA, RwOff, RwDist, WLights,
              Mid, Top, Bot, MidMid, TopMid, BotMid, MCols, Start, VH, TexCtx),
    seg_loop(Start, StopX, Scale1, Step, TopFrac, TopStep, BotFrac, BotStep, PixHigh, PixHighStep, PixLow, PixLowStep, Ctx),
    % sprite clipping info
    (   ( Sil /\ 2 =\= 0 ; Masked =:= 1 ), TopClip == none
    ->  slice_clip(CClip, Start, Stop, TopClipF)
    ;   TopClipF = TopClip ),
    (   ( Sil /\ 1 =\= 0 ; Masked =:= 1 ), BotClip == none
    ->  slice_clip(FClip, Start, Stop, BotClipF)
    ;   BotClipF = BotClip ),
    ( Masked =:= 1, Sil /\ 2 =:= 0 -> SilA is Sil \/ 2, TSilF = -2147483648 ; SilA = Sil, TSilF = TSil ),
    ( Masked =:= 1, SilA /\ 1 =:= 0 -> SilF is SilA \/ 1, BSilF = 2147483647 ; SilF = SilA, BSilF = BSil ),
    ScaleEnd is Scale1 + (Stop - Start) * Step,
    ignore(ScaleEnd = ScaleEnd),
    nb_getval(drawsegs, DSs),
    nb_setval(drawsegs, [ds(Start, Stop, Scale1, Scale2, Step, SilF, BSilF, TSilF, TopClipF, BotClipF, MCols, G)|DSs]).

slice_clip(Clip, Start, Stop, sl(Start, T)) :-
    N is Stop - Start + 1, functor(T, cl, N),
    forall(between(1, N, I), ( J is Start + I, arg(J, Clip, V), nb_setarg(I, T, V) )),
    nb_getval(openings, Op0), Op1 is Op0 + N, nb_setval(openings, Op1).

wall_lights(FL, V1X, V1Y, V2X, V2Y, Base) :-
    nb_getval(extralight, EL),
    L0 is (FL >> 4) + EL,
    ( V1Y =:= V2Y -> L1 is L0 - 1 ; V1X =:= V2X -> L1 is L0 + 1 ; L1 = L0 ),
    L is max(0, min(15, L1)), Base is L * 48.

scale_from_angle(VisA, VA, NormA, RwDist, Scale) :-
    AA is ((0x40000000 + VisA - VA) /\ 0xFFFFFFFF) >> 19,
    AB is ((0x40000000 + VisA - NormA) /\ 0xFFFFFFFF) >> 19,
    fsin(AA, SA), fsin(AB, SB),
    nb_getval(centerxfrac, Proj), nb_getval(detailshift, DS),
    fixmul(Proj, SB, Num0), Num1 is Num0 << DS, w32(Num1, Num),
    fixmul(RwDist, SA, Den),
    (   Den > Num >> 16
    ->  fixdiv(Num, Den, S0), ( S0 > 4194304 -> Scale = 4194304 ; S0 < 256 -> Scale = 256 ; Scale = S0 )
    ;   Scale = 4194304 ).

% R_PointToDist (02 §7)
point_to_dist(X, Y, D) :-
    nb_getval(viewx, VX), nb_getval(viewy, VY),
    DX0 is X - VX, DY0 is Y - VY, w32(DX0, DX1), w32(DY0, DY1),
    abs32(DX1, DX), abs32(DY1, DY),
    ( DY > DX -> Big = DY, Small = DX ; Big = DX, Small = DY ),
    (   Big =:= 0 -> D = 0
    ;   fixdiv(Small, Big, F), I is F >> 5, tantoangle(I, A),
        FA is ((A + 0x40000000) /\ 0xFFFFFFFF) >> 19, fsin(FA, S), fixdiv(Big, S, D) ).

get_texture_ctx(Mid, Top, Bot, tc(Mid, Top, Bot)).

s16w(V, W) :- W is ((V + 32768) /\ 65535) - 32768.

seg_loop(X, StopX, _, _, _, _, _, _, _, _, _, _, _) :- X >= StopX, !.
seg_loop(X, StopX, Scale, Step, TopFrac, TopStep, BotFrac, BotStep, PH, PHS, PL, PLS, Ctx) :-
    Ctx = ctx(MarkC, MarkF, CTop, CBot, FTop, FBot, FClip, CClip, Textured, CenterA, RwOff, RwDist, WLights,
              Mid, Top, Bot, MidMid, TopMid, BotMid, MCols, Start, VH, _),
    XI is X + 1, arg(XI, CClip, CC), arg(XI, FClip, FC),
    YL0 is (TopFrac + 4095) >> 12, ( YL0 < CC + 1 -> YL is CC + 1 ; YL = YL0 ),
    (   MarkC =:= 1
    ->  T1 is CC + 1, B10 is YL - 1, ( B10 >= FC -> B1 is FC - 1 ; B1 = B10 ),
        ( T1 =< B1 -> XP is X + 2, nb_setarg(XP, CTop, T1), nb_setarg(XP, CBot, B1) ; true )
    ;   true ),
    YH0 is BotFrac >> 12, ( YH0 >= FC -> YH is FC - 1 ; YH = YH0 ),
    (   MarkF =:= 1
    ->  T20 is YH + 1, B2 is FC - 1, ( T20 =< CC -> T2 is CC + 1 ; T2 = T20 ),
        ( T2 =< B2 -> XP2 is X + 2, nb_setarg(XP2, FTop, T2), nb_setarg(XP2, FBot, B2) ; true )
    ;   true ),
    (   Textured =:= 1
    ->  nb_getval(xtoviewangle, XTA), arg(XI, XTA, XA), FA is ((CenterA + XA) /\ 0xFFFFFFFF) >> 19,
        ftan(FA, Tn), fixmul(Tn, RwDist, TD), TexCol is (RwOff - TD) >> 16,
        LI0 is (Scale /\ 0xFFFFFFFF) >> 12, LIdx is min(47, LI0), nb_getval(fixedcolormap, FCM),
        ( FCM >= 0 -> CMap = FCM ; nb_getval(scalelight, SL), SLI is WLights + LIdx + 1, arg(SLI, SL, CMap) ),
        IScale is 0xFFFFFFFF // (Scale /\ 0xFFFFFFFF)
    ;   TexCol = 0, CMap = 0, IScale = 0 ),
    (   Mid =\= 0
    ->  draw_wall_col(X, YL, YH, Mid, TexCol, MidMid, IScale, CMap),
        nb_setarg(XI, CClip, VH), nb_setarg(XI, FClip, -1),
        PH1 = PH, PL1 = PL
    ;   (   Top =\= 0
        ->  Mid1 is PH >> 12, PH1 is PH + PHS, ( Mid1 >= FC -> Mid2 is FC - 1 ; Mid2 = Mid1 ),
            (   Mid2 >= YL -> draw_wall_col(X, YL, Mid2, Top, TexCol, TopMid, IScale, CMap), s16w(Mid2, NC), nb_setarg(XI, CClip, NC)
            ;   NC0 is YL - 1, s16w(NC0, NC), nb_setarg(XI, CClip, NC) )
        ;   PH1 = PH, ( MarkC =:= 1 -> NC0 is YL - 1, s16w(NC0, NC), nb_setarg(XI, CClip, NC) ; true ) ),
        (   Bot =\= 0
        ->  arg(XI, CClip, CC2),
            Mid3 is (PL + 4095) >> 12, PL1 is PL + PLS, ( Mid3 =< CC2 -> Mid4 is CC2 + 1 ; Mid4 = Mid3 ),
            (   Mid4 =< YH -> draw_wall_col(X, Mid4, YH, Bot, TexCol, BotMid, IScale, CMap), s16w(Mid4, NF), nb_setarg(XI, FClip, NF)
            ;   NF0 is YH + 1, s16w(NF0, NF), nb_setarg(XI, FClip, NF) )
        ;   PL1 = PL, ( MarkF =:= 1 -> NF0 is YH + 1, s16w(NF0, NF), nb_setarg(XI, FClip, NF) ; true ) ),
        ( MCols \== none -> MI is X - Start + 1, s16w(TexCol, TC16), nb_setarg(MI, MCols, TC16) ; true )
    ),
    X1 is X + 1, Scale1 is Scale + Step, TopFrac1 is TopFrac + TopStep, BotFrac1 is BotFrac + BotStep,
    seg_loop(X1, StopX, Scale1, Step, TopFrac1, TopStep, BotFrac1, BotStep, PH1, PHS, PL1, PLS, Ctx).

% draw rows YL..YH of view column X from a wall texture column
draw_wall_col(X, YL, YH, Tex, Col, TexMid, IScale, CMap) :-
    (   YH < YL -> true
    ;   tex_column(Tex, Col, Term, Base),
        nb_getval(centery, CY),
        Frac is TexMid + (YL - CY) * IScale,
        draw_column(X, YL, YH, Term, Base, Frac, IScale, CMap, 127) ).

% generic column drawer: Mask 127 or -1 (no mask)
draw_column(X, YL, YH, Term, Base, Frac, Step, CMap, Mask) :-
    col_range(X, YL, YH, 0, D, N),
    nb_getval(screen, S), nb_getval(colormaps, CM),
    functor(Term, _, TA), nb_getval(detailshift, DS),
    ( DS =:= 0 -> dc_loop(N, D, Frac, Step, Term, Base, TA, CM, CMap, S, Mask)
    ; dc_loop2(N, D, Frac, Step, Term, Base, TA, CM, CMap, S, Mask) ).

% 09 §15: a first row below 0 or a last row of 200 or more is fatal. Rows between
% the view's height and 199 are drawn; rows past the screen's end (unrelated memory
% in the original) are dropped. Spare: rows kept free at the screen's bottom.
col_range(X, YL, YH, Spare, D, N) :-
    ( ( YL < 0 ; YH >= 200 ) -> fatalf("R_DrawColumn: ~w to ~w at ~w", [YL, YH, X]) ; true ),
    nb_getval(viewwindowy, WY), nb_getval(columnofs, CO), XI is X + 1, arg(XI, CO, XO),
    YHs is min(YH, 199 - Spare - WY),
    D is (WY + YL) * 320 + 1 + XO, N is max(0, YHs - YL + 1).

dc_loop(0, _, _, _, _, _, _, _, _, _, _) :- !.
dc_loop(N, D, Frac, Step, Term, Base, TA, CM, CMap, S, Mask) :-
    ( Mask < 0 -> K is Frac >> 16 ; K is (Frac >> 16) /\ Mask ),
    I is Base + K,
    ( I >= 1, I =< TA -> arg(I, Term, C) ; C = 0 ),
    CI is CMap + C + 1, arg(CI, CM, P), nb_setarg(D, S, P),
    N1 is N - 1, D1 is D + 320, F1 is Frac + Step,
    dc_loop(N1, D1, F1, Step, Term, Base, TA, CM, CMap, S, Mask).

dc_loop2(0, _, _, _, _, _, _, _, _, _, _) :- !.
dc_loop2(N, D, Frac, Step, Term, Base, TA, CM, CMap, S, Mask) :-
    ( Mask < 0 -> K is Frac >> 16 ; K is (Frac >> 16) /\ Mask ),
    I is Base + K,
    ( I >= 1, I =< TA -> arg(I, Term, C) ; C = 0 ),
    CI is CMap + C + 1, arg(CI, CM, P), nb_setarg(D, S, P), D2 is D + 1, nb_setarg(D2, S, P),
    N1 is N - 1, D1 is D + 320, F1 is Frac + Step,
    dc_loop2(N1, D1, F1, Step, Term, Base, TA, CM, CMap, S, Mask).

% ---------------------------------------------------------------- drawing planes (09 §6)

draw_planes :-
    nb_getval(numvisplanes, N), nb_getval(visplanes, VP),
    forall(between(1, N, I), ( arg(I, VP, Pl), draw_plane(Pl) )).

draw_plane(p(H, Pic, L, MinX, MaxX, Top, Bot)) :-
    nb_getval(skyflatnum, Sky),
    (   MinX > MaxX -> true
    ;   Pic =:= Sky
    ->  nb_getval(pspriteiscale, PIS), nb_getval(detailshift, DS), IS is PIS >> DS,
        nb_getval(skytexture, SkyT), nb_getval(texturetranslation, TT), STI is SkyT + 1, arg(STI, TT, SkyTex),
        nb_getval(viewangle, VA), nb_getval(xtoviewangle, XTA), nb_getval(centery, CY),
        forall(between(MinX, MaxX, X),
               ( XP is X + 2, arg(XP, Top, YL), arg(XP, Bot, YH),
                 (   YL =< YH
                 ->  XI is X + 1, arg(XI, XTA, XA), Col is ((VA + XA) /\ 0xFFFFFFFF) >> 22,
                     tex_column(SkyTex, Col, Term, Base),
                     Frac is 100 * 65536 + (YL - CY) * IS,
                     draw_column(X, YL, YH, Term, Base, Frac, IS, 0, 127)
                 ;   true ) ))
    ;   nb_getval(flattranslation, FT), PI is Pic + 1,
        ( PI >= 1, arg(PI, FT, TPic) -> true ; TPic = Pic ),
        nb_getval(firstflat, FF), FL is FF + TPic, glump(FL, Flat),
        nb_getval(viewz, VZ), PH0 is abs(H - VZ), w32(PH0, PH1), PH is abs(PH1),
        nb_getval(extralight, EL), Li is max(0, min(15, (L >> 4) + EL)), ZBase is Li * 128,
        I3 is MaxX + 3, nb_setarg(I3, Top, 255), I4 is MinX + 1, nb_setarg(I4, Top, 255),
        nb_getval(viewheight, VH), functor(SpanStart, ss, VH),
        Stop is MaxX + 1,
        make_spans_loop(MinX, Stop, Top, Bot, pc(Flat, PH, ZBase, SpanStart)) ).

make_spans_loop(X, Stop, _, _, _) :- X > Stop, !.
make_spans_loop(X, Stop, Top, Bot, PCtx) :-
    I0 is X + 1, I1 is X + 2,
    arg(I0, Top, T1), arg(I0, Bot, B1), arg(I1, Top, T2), arg(I1, Bot, B2),
    make_spans(X, T1, B1, T2, B2, PCtx),
    X1 is X + 1, make_spans_loop(X1, Stop, Top, Bot, PCtx).

make_spans(X, T1, B1, T2, B2, PCtx) :-
    PCtx = pc(_, _, _, SS),
    ms1(T1, B1, T2, X, SS, PCtx, T1a),
    ms2(B1, T1a, B2, X, SS, PCtx, B1a),
    ms3(T2, T1a, B2, X, SS, T2a),
    ms4(B2, B1a, T2a, X, SS).

ms1(T1, B1, T2, X, SS, PCtx, R) :-
    (   T1 < T2, T1 =< B1 -> I is T1 + 1, arg(I, SS, X1), X2 is X - 1, map_plane(T1, X1, X2, PCtx), T1n is T1 + 1, ms1(T1n, B1, T2, X, SS, PCtx, R)
    ;   R = T1 ).
ms2(B1, T1, B2, X, SS, PCtx, R) :-
    (   B1 > B2, B1 >= T1 -> I is B1 + 1, arg(I, SS, X1), X2 is X - 1, map_plane(B1, X1, X2, PCtx), B1n is B1 - 1, ms2(B1n, T1, B2, X, SS, PCtx, R)
    ;   R = B1 ).
ms3(T2, T1, B2, X, SS, R) :-
    (   T2 < T1, T2 =< B2 -> I is T2 + 1, nb_setarg(I, SS, X), T2n is T2 + 1, ms3(T2n, T1, B2, X, SS, R)
    ;   R = T2 ).
ms4(B2, B1, T2, X, SS) :-
    (   B2 > B1, B2 >= T2 -> I is B2 + 1, nb_setarg(I, SS, X), B2n is B2 - 1, ms4(B2n, B1, T2, X, SS)
    ;   true ).

map_plane(Y, X1, X2, pc(Flat, PH, ZBase, _)) :-
    nb_getval(yslope, YS), YI is Y + 1, arg(YI, YS, Slope),
    fixmul(PH, Slope, Dist),
    nb_getval(distscale, DSc), X1I is X1 + 1, arg(X1I, DSc, DScale), fixmul(Dist, DScale, Len),
    nb_getval(viewangle, VA), nb_getval(xtoviewangle, XTA), arg(X1I, XTA, XA),
    FA is ((VA + XA) /\ 0xFFFFFFFF) >> 19, fcos(FA, C), fsin(FA, S),
    nb_getval(viewx, VX), nb_getval(viewy, VY),
    fixmul(C, Len, CL), fixmul(S, Len, SL), PX is VX + CL, PY is -VY - SL,
    FA2 is ((VA - 0x40000000) /\ 0xFFFFFFFF) >> 19, fcos(FA2, C2), fsin(FA2, S2),
    nb_getval(centerxfrac, CXF), fixdiv(C2, CXF, BXS), fixdiv(S2, CXF, BYS0), BYS is -BYS0,
    fixmul(Dist, BXS, DX), fixmul(Dist, BYS, DY),
    nb_getval(fixedcolormap, FCM),
    (   FCM >= 0 -> CMap = FCM
    ;   LI0 is (Dist /\ 0xFFFFFFFF) >> 20, LI is min(127, LI0), nb_getval(zlight, ZL), ZI is ZBase + LI + 1, arg(ZI, ZL, CMap) ),
    pack(PX, PY, Pos), pack(DX, DY, Stp),
    N is X2 - X1 + 1,
    (   N > 0
    ->  nb_getval(screen, Scr), nb_getval(colormaps, CM), nb_getval(ylookup, YLk), nb_getval(columnofs, CO),
        arg(YI, YLk, Row), nb_getval(detailshift, DS),
        span_loop(N, X1I, Pos, Stp, Flat, CM, CMap, Scr, Row, CO, DS)
    ;   true ).

pack(A, B, P) :- P is (((A >> 6) /\ 0xFFFF) << 16) \/ ((B >> 6) /\ 0xFFFF).

span_loop(0, _, _, _, _, _, _, _, _, _, _) :- !.
span_loop(N, XI, Pos, Stp, Flat, CM, CMap, Scr, Row, CO, DS) :-
    Col is Pos >> 26, Rw is (Pos >> 10) /\ 63,
    FI is Rw * 64 + Col + 1, arg(FI, Flat, C), CI is CMap + C + 1, arg(CI, CM, P),
    arg(XI, CO, XO), D is Row + XO, nb_setarg(D, Scr, P),
    ( DS =:= 1 -> D2 is D + 1, nb_setarg(D2, Scr, P) ; true ),
    N1 is N - 1, XI1 is XI + 1, Pos1 is (Pos + Stp) /\ 0xFFFFFFFF,
    span_loop(N1, XI1, Pos1, Stp, Flat, CM, CMap, Scr, Row, CO, DS).

% ---------------------------------------------------------------- objects (09 §8)

add_sprites(SI, Sec) :-
    nb_getval(rframe, RF), nb_getval(rsecvalid, SV), SI1 is SI + 1,
    (   arg(SI1, SV, RF) -> true
    ;   nb_setarg(SI1, SV, RF),
        get(Sec, s_light, L), nb_getval(extralight, EL), Li is max(0, min(15, (L >> 4) + EL)), SLB is Li * 48,
        get(Sec, s_thinglist, First),
        project_list(First, SLB) ).

project_list(0, _) :- !.
project_list(Id, SLB) :- thinker(Id, M), project_sprite(M, SLB), get(M, m_snext, N), project_list(N, SLB).

project_sprite(M, SLB) :-
    get(M, m_x, X), get(M, m_y, Y),
    nb_getval(viewx, VX), nb_getval(viewy, VY), nb_getval(viewcos, VC), nb_getval(viewsin, VS),
    TRX0 is X - VX, TRY0 is Y - VY, w32(TRX0, TRX), w32(TRY0, TRY),
    fixmul(TRX, VC, GXT), fixmul(TRY, VS, GYT0), GYT is -GYT0, TZ0 is GXT - GYT, w32(TZ0, TZ),
    (   TZ < 262144 -> true
    ;   nb_getval(centerxfrac, Proj), fixdiv(Proj, TZ, XScale),
        fixmul(TRX, VS, GXT2a), GXT2 is -GXT2a, fixmul(TRY, VC, GYT2), TX0 is -(GYT2 + GXT2), w32(TX0, TX),
        TZ4 is (TZ << 2), w32(TZ4, TZ4w),
        (   abs32(TX, ATX), ATX > TZ4w -> true
        ;   get(M, m_sprite, Spr), get(M, m_frame, Fr), FrN is Fr /\ 0x7FFF,
            sprite_frame(Spr, FrN, f(Rot, Lumps, Flips)),
            (   Rot =:= 1
            ->  point_to_angle2(VX, VY, X, Y, Ang), get(M, m_angle, MA),
                R is (((Ang - MA + 0x90000000) /\ 0xFFFFFFFF) >> 29) + 1,
                arg(R, Lumps, Lump), arg(R, Flips, Flip)
            ;   arg(1, Lumps, Lump), arg(1, Flips, Flip) ),
            glump(Lump, PB), patch_info(PB, PW, _, PLO, PTO),
            TXa is TX - (PLO << 16), nb_getval(centerxfrac, CXF),
            fixmul(TXa, XScale, A1), X1 is (CXF + A1) >> 16,
            nb_getval(viewwidth, VW),
            (   X1 > VW -> true
            ;   TXb is TXa + (PW << 16), fixmul(TXb, XScale, A2), X2 is ((CXF + A2) >> 16) - 1,
                (   X2 < 0 -> true
                ;   nb_getval(numvissprites, NV),
                    (   NV >= 128 -> true
                    ;   NV1 is NV + 1, nb_setval(numvissprites, NV1),
                        nb_getval(detailshift, DS), Scale is XScale << DS,
                        get(M, m_z, Z), GZT is Z + (PTO << 16), nb_getval(viewz, VZ), TexMid is GZT - VZ,
                        VX1 is max(0, X1), VX2 is min(VW - 1, X2),
                        fixdiv(65536, XScale, IScale),
                        ( Flip =:= 1 -> SF0 is (PW << 16) - 1, XIS is -IScale ; SF0 = 0, XIS = IScale ),
                        ( VX1 > X1 -> SF is SF0 + XIS * (VX1 - X1) ; SF = SF0 ),
                        get(M, m_flags, MF), nb_getval(fixedcolormap, FCM),
                        (   MF /\ 262144 =\= 0 -> CMap = shadow
                        ;   FCM >= 0 -> CMap = FCM
                        ;   Fr /\ 32768 =\= 0 -> CMap = 0
                        ;   LI0 is XScale >> (12 - DS), LI is min(47, LI0), nb_getval(scalelight, SL), SLI is SLB + LI + 1, arg(SLI, SL, CMap) ),
                        nb_getval(vissprites, VSs),
                        nb_setval(vissprites, [vs(Scale, VX1, VX2, X, Y, Z, GZT, TexMid, SF, XIS, Lump, CMap, MF, NV1)|VSs])
                    ) ) ) ) ).

draw_masked :-
    nb_getval(vissprites, VSs),
    findall(K-V, ( member(V, VSs), V = vs(S, _, _, _, _, _, _, _, _, _, _, _, _, N), K = S-N ), Ps),
    keysort(Ps, Sorted),
    forall(member(_-V, Sorted), draw_sprite(V)),
    nb_getval(drawsegs, DSs),
    forall(( member(D, DSs), D = ds(X1, X2, _, _, _, _, _, _, _, _, MC, _), MC \== none ), render_masked_range(D, X1, X2)),
    nb_getval(viewplayer, P),
    ( nb_current(viewangleoffset, VAO), VAO =\= 0 -> true ; draw_player_sprites(P) ).

draw_sprite(V) :-
    V = vs(Scale, X1, X2, GX, GY, GZ, GZT, _, _, _, _, _, _, _),
    N is X2 - X1 + 1,
    (   N =< 0 -> true
    ;   functor(CB, cb, N), functor(CT, ct, N),
        forall(between(1, N, I), ( nb_setarg(I, CB, -2), nb_setarg(I, CT, -2) )),
        nb_getval(drawsegs, DSs),
        forall(member(D, DSs), clip_by_seg(D, X1, X2, Scale, GX, GY, GZ, GZT, CB, CT)),
        nb_getval(viewheight, VH),
        forall(between(1, N, I), ( ( arg(I, CB, -2) -> nb_setarg(I, CB, VH) ; true ),
                                   ( arg(I, CT, -2) -> nb_setarg(I, CT, -1) ; true ) )),
        draw_vis_sprite(V, CT, CB, X1) ).

clip_by_seg(D, SX1, SX2, SScale, GX, GY, GZ, GZT, CB, CT) :-
    D = ds(DX1, DX2, S1, S2, _, Sil, BSil, TSil, TopClip, BotClip, MC, G),
    (   ( DX1 > SX2 ; DX2 < SX1 ; Sil =:= 0, MC == none ) -> true
    ;   R1 is max(DX1, SX1), R2 is min(DX2, SX2),
        ( S1 > S2 -> Low = S2, High = S1 ; Low = S1, High = S2 ),
        (   ( High < SScale ; Low < SScale, seg_point_front(G, GX, GY) )
        ->  ( MC \== none -> render_masked_range(D, R1, R2) ; true )
        ;   ( GZ >= BSil -> Sil1 is Sil /\ 2 ; Sil1 = Sil ),
            ( GZT =< TSil -> Sil2 is Sil1 /\ 1 ; Sil2 = Sil1 ),
            ( Sil2 /\ 1 =\= 0 -> forall(between(R1, R2, X), ( I is X - SX1 + 1, ( arg(I, CB, -2) -> clip_val(BotClip, X, V), nb_setarg(I, CB, V) ; true ) )) ; true ),
            ( Sil2 /\ 2 =\= 0 -> forall(between(R1, R2, X), ( I is X - SX1 + 1, ( arg(I, CT, -2) -> clip_val(TopClip, X, V), nb_setarg(I, CT, V) ; true ) )) ; true )
        ) ).

clip_val(negone, _, -1) :- !.
clip_val(screenheight, _, V) :- !, nb_getval(viewheight, V).
clip_val(sl(Start, T), X, V) :- I is X - Start + 1, arg(I, T, V).

% front side of a wall piece = R_PointOnSegSide == 0
seg_point_front(G, X, Y) :-
    seg(G, Sg), get(Sg, g_v1x, LX), get(Sg, g_v1y, LY), get(Sg, g_v2x, X2), get(Sg, g_v2y, Y2),
    LDX is X2 - LX, LDY is Y2 - LY,
    (   LDX =:= 0 -> ( X =< LX -> ( LDY > 0 -> S = 1 ; S = 0 ) ; ( LDY < 0 -> S = 1 ; S = 0 ) )
    ;   LDY =:= 0 -> ( Y =< LY -> ( LDX < 0 -> S = 1 ; S = 0 ) ; ( LDX > 0 -> S = 1 ; S = 0 ) )
    ;   DX0 is X - LX, DY0 is Y - LY, w32(DX0, DX), w32(DY0, DY), w32(LDX, LDXw), w32(LDY, LDYw),
        (   (LDYw xor LDXw xor DX xor DY) /\ 0x80000000 =\= 0
        ->  ( (LDYw xor DX) /\ 0x80000000 =\= 0 -> S = 1 ; S = 0 )
        ;   fixmul(LDYw >> 16, DX, L), fixmul(DY, LDXw >> 16, R), ( R < L -> S = 0 ; S = 1 ) ) ),
    S =:= 0.

draw_vis_sprite(V, CT, CB, CX1) :-
    V = vs(Scale, X1, X2, _, _, _, _, TexMid, SF, XIS, Lump, CMap, MF, _),
    glump(Lump, PB), patch_info(PB, PW, _, _, _),
    nb_getval(detailshift, DS), IScale is abs(XIS) >> DS,
    nb_getval(centeryfrac, CYF), fixmul(TexMid, Scale, TS), SprTop is CYF - TS,
    (   CMap == shadow -> Mode = fuzz
    ;   MF /\ 0x0C000000 =\= 0 -> K is (MF >> 26) /\ 3, atom_concat(trans, K, TK), nb_getval(TK, TrT), Mode = trans(TrT)
    ;   Mode = normal ),
    dvs_loop(X1, X2, SF, XIS, PB, PW, SprTop, Scale, TexMid, IScale, CMap, Mode, CT, CB, CX1).

dvs_loop(X, X2, _, _, _, _, _, _, _, _, _, _, _, _, _) :- X > X2, !.
dvs_loop(X, X2, Frac, XIS, PB, PW, SprTop, Scale, TexMid, IScale, CMap, Mode, CT, CB, CX1) :-
    TC is Frac >> 16,
    ( ( TC < 0 ; TC >= PW ) -> fatal('R_DrawSpriteRange: bad texturecolumn') ; true ),
    CO is 8 + TC * 4, s32(PB, CO, ColOff),
    I is X - CX1 + 1, arg(I, CT, CTop), arg(I, CB, CBot),
    draw_masked_column(X, PB, ColOff, 0x7FFFFFFF, SprTop, Scale, TexMid, IScale, CMap, Mode, CTop, CBot),
    X1 is X + 1, Frac1 is Frac + XIS,
    dvs_loop(X1, X2, Frac1, XIS, PB, PW, SprTop, Scale, TexMid, IScale, CMap, Mode, CT, CB, CX1).

% strips of a column at byte offset Off (0-based) in Term (09 §8.3);
% no strip head is read at or after byte offset Lim (09 §10, put-together columns)
draw_masked_column(X, Term, Off, Lim, SprTop, Scale, TexMid, IScale, CMap, Mode, CTop, CBot) :-
    functor(Term, _, TA),
    I is Off + 1,
    (   ( I < 1 ; I > TA ; Off >= Lim ) -> true
    ;   arg(I, Term, TopD),
        (   TopD =:= 255 -> true
        ;   I2 is I + 1, ( I2 =< TA -> arg(I2, Term, Len) ; Len = 0 ),
            TopS0 is SprTop + Scale * TopD, w32(TopS0, TopS), BotS0 is TopS + Scale * Len, w32(BotS0, BotS),
            YL0 is (TopS + 65535) >> 16, YH0 is (BotS - 1) >> 16,
            ( YH0 >= CBot -> YH is CBot - 1 ; YH = YH0 ),
            ( YL0 =< CTop -> YL is CTop + 1 ; YL = YL0 ),
            (   YL =< YH
            ->  TM is TexMid - (TopD << 16), nb_getval(centery, CY), Frac is TM + (YL - CY) * IScale,
                Base is I + 3,
                (   Mode == fuzz -> draw_fuzz_column(X, YL, YH)
                ;   Mode = trans(TrT) -> draw_trans_column(X, YL, YH, Term, Base, Frac, IScale, CMap, TrT)
                ;   draw_column(X, YL, YH, Term, Base, Frac, IScale, CMap, 127) )
            ;   true ),
            Off1 is Off + Len + 4,
            draw_masked_column(X, Term, Off1, Lim, SprTop, Scale, TexMid, IScale, CMap, Mode, CTop, CBot) ) ).

draw_trans_column(X, YL, YH, Term, Base, Frac, Step, CMap, TrT) :-
    col_range(X, YL, YH, 0, D, N),
    nb_getval(screen, S), nb_getval(colormaps, CM), functor(Term, _, TA), nb_getval(detailshift, DS),
    tc_loop(N, D, Frac, Step, Term, Base, TA, CM, CMap, S, TrT, DS).
tc_loop(0, _, _, _, _, _, _, _, _, _, _, _) :- !.
tc_loop(N, D, Frac, Step, Term, Base, TA, CM, CMap, S, TrT, DS) :-
    I is Base + (Frac >> 16),
    ( I >= 1, I =< TA -> arg(I, Term, C0) ; C0 = 0 ),
    C1 is C0 + 1, arg(C1, TrT, C), CI is CMap + C + 1, arg(CI, CM, P), nb_setarg(D, S, P),
    ( DS =:= 1 -> D2 is D + 1, nb_setarg(D2, S, P) ; true ),
    N1 is N - 1, D1 is D + 320, F1 is Frac + Step,
    tc_loop(N1, D1, F1, Step, Term, Base, TA, CM, CMap, S, TrT, DS).

draw_fuzz_column(X, YL0, YH0) :-
    nb_getval(viewheight, VH),
    ( YL0 =:= 0 -> YL = 1 ; YL = YL0 ),
    ( YH0 =:= VH - 1 -> YH is VH - 2 ; YH = YH0 ),
    (   YH < YL -> true
    ;   col_range(X, YL, YH, 1, D, N),
        nb_getval(screen, S), nb_getval(colormaps, CM),
        nb_getval(fuzzoffset, FO), nb_getval(fuzzpos, FP0), nb_getval(detailshift, DS),
        fz_loop(N, D, S, CM, FO, FP0, FP, DS),
        nb_setval(fuzzpos, FP) ).
fz_loop(0, _, _, _, _, FP, FP, _) :- !.
fz_loop(N, D, S, CM, FO, FP, FPOut, DS) :-
    FI is FP + 1, arg(FI, FO, Off),
    Src is D + Off, arg(Src, S, C), CI is 6 * 256 + C + 1, arg(CI, CM, P), nb_setarg(D, S, P),
    ( DS =:= 1 -> D2 is D + 1, Src2 is D2 + Off, arg(Src2, S, C2), CI2 is 6 * 256 + C2 + 1, arg(CI2, CM, P2), nb_setarg(D2, S, P2) ; true ),
    FP1 is (FP + 1) mod 50, N1 is N - 1, D1 is D + 320,
    fz_loop(N1, D1, S, CM, FO, FP1, FPOut, DS).

% walls with holes (09 §10)
render_masked_range(D, X1, X2) :-
    D = ds(DX1, _, S1, _, Step, _, _, _, TopClip, BotClip, MC, G),
    seg(G, Sg), get(Sg, g_front, FI), get(Sg, g_back, BI), sector(FI, Fr), sector(BI, Bk),
    get(Sg, g_sidenum, SDI), side(SDI, SD), get(SD, d_mid, MidT0), get(SD, d_rowoff, RowOff),
    nb_getval(texturetranslation, TT), MI is MidT0 + 1, arg(MI, TT, Tex),
    get(Fr, s_light, FL),
    get(Sg, g_v1x, V1X), get(Sg, g_v1y, V1Y), get(Sg, g_v2x, V2X), get(Sg, g_v2y, V2Y),
    wall_lights(FL, V1X, V1Y, V2X, V2Y, WLights),
    get(Sg, g_line, LI), line(LI, Ln), get(Ln, l_flags, LF),
    nb_getval(viewz, VZ),
    (   LF /\ 16 =\= 0
    ->  get(Fr, s_floorh, FF), get(Bk, s_floorh, BF), H is max(FF, BF), texture_height(Tex, TH), TM0 is H + TH - VZ
    ;   get(Fr, s_ceilh, FC), get(Bk, s_ceilh, BC), H is min(FC, BC), TM0 is H - VZ ),
    TexMid is TM0 + RowOff,
    nb_getval(fixedcolormap, FCM), nb_getval(centeryfrac, CYF),
    forall(between(X1, X2, X),
           ( MCI is X - DX1 + 1, arg(MCI, MC, Col),
             (   Col =:= 32767 -> true
             ;   Scale is S1 + (X - DX1) * Step,
                 ( FCM >= 0 -> CMap = FCM ; LI0 is Scale >> 12, LIdx is min(47, LI0), nb_getval(scalelight, SL), SLI is WLights + LIdx + 1, arg(SLI, SL, CMap) ),
                 fixmul(TexMid, Scale, TS), SprTop is CYF - TS,
                 IScale is 0xFFFFFFFF // (Scale /\ 0xFFFFFFFF),
                 clip_val(TopClip, X, CTop), clip_val(BotClip, X, CBot),
                 tex_column(Tex, Col, Term, Base),
                 Off is Base - 1 - 3,
                 (   functor(Term, comp, _)
                 ->  tex_comp_end(Tex, Lim)
                 ;   Lim = 0x7FFFFFFF ),
                 (   Off < 0 -> true    % first put-together column: nothing drawn
                 ;   draw_masked_column(X, Term, Off, Lim, SprTop, Scale, TexMid, IScale, CMap, normal, CTop, CBot) ),
                 nb_setarg(MCI, MC, 32767) ) )).

% ---------------------------------------------------------------- the weapon (09 §11)

draw_player_sprites(P) :-
    get(P, p_mo, MId), thinker(MId, M), get(M, m_sector, SI), sector(SI, Sec), get(Sec, s_light, L),
    nb_getval(extralight, EL), Li is max(0, min(15, (L >> 4) + EL)), SLB is Li * 48,
    get(P, p_ps0state, S0), get(P, p_ps0sx, X0), get(P, p_ps0sy, Y0),
    get(P, p_ps1state, S1), get(P, p_ps1sx, X1), get(P, p_ps1sy, Y1),
    ( S0 =\= 0 -> draw_psprite(P, S0, X0, Y0, SLB) ; true ),
    ( S1 =\= 0 -> draw_psprite(P, S1, X1, Y1, SLB) ; true ).

draw_psprite(P, St, SX, SY, SLB) :-
    stinfo(St, sprite, Spr), stinfo(St, frame, Fr), FrN is Fr /\ 0x7FFF,
    sprite_frame(Spr, FrN, f(_, Lumps, Flips)), arg(1, Lumps, Lump), arg(1, Flips, Flip),
    glump(Lump, PB), patch_info(PB, PW, _, PLO, PTO),
    nb_getval(centerxfrac, CXF), nb_getval(pspritescale, PS), nb_getval(pspriteiscale, PIS), nb_getval(viewwidth, VW),
    TX is SX - 160 * 65536 - (PLO << 16), fixmul(TX, PS, A1), X1 is (CXF + A1) >> 16,
    (   X1 > VW -> true
    ;   TX2 is TX + (PW << 16), fixmul(TX2, PS, A2), X2 is ((CXF + A2) >> 16) - 1,
        (   X2 < 0 -> true
        ;   TexMid is (100 << 16) + 32768 - (SY - (PTO << 16)),
            VX1 is max(0, X1), VX2 is min(VW - 1, X2),
            nb_getval(detailshift, DS), Scale is PS << DS,
            ( Flip =:= 1 -> XIS is -PIS, SF0 is (PW << 16) - 1 ; XIS = PIS, SF0 = 0 ),
            ( VX1 > X1 -> SF is SF0 + XIS * (VX1 - X1) ; SF = SF0 ),
            geta(P, p_powers, 2, Inv), nb_getval(fixedcolormap, FCM),
            (   ( Inv > 128 ; Inv /\ 8 =\= 0 ) -> CMap = shadow
            ;   FCM >= 0 -> CMap = FCM
            ;   Fr /\ 32768 =\= 0 -> CMap = 0
            ;   nb_getval(scalelight, SL), SLI is SLB + 47 + 1, arg(SLI, SL, CMap) ),
            N is VX2 - VX1 + 1,
            (   N > 0
            ->  nb_getval(viewheight, VH), functor(CT, ct, N), functor(CB, cb, N),
                forall(between(1, N, I), ( nb_setarg(I, CT, -1), nb_setarg(I, CB, VH) )),
                draw_vis_sprite(vs(Scale, VX1, VX2, 0, 0, 0, 0, TexMid, SF, XIS, Lump, CMap, 0, 0), CT, CB, VX1)
            ;   true ) ) ).
