% Texture columns and sprite definitions for drawing (03 §4.2, §4.5; 09 §7).

% texcols(Tex, t(Mask, Lumps, Offs, Comp, Size)) kept in global '$tex<N>'
%   Lumps/Offs: compounds of width W; lump -1 = put together (offset into Comp)
%   Size: bytes of all put-together columns (where they end in Comp)
tex_columns(Tex, T) :-
    atom_concat('$tex', Tex, K),
    ( nb_current(K, T) -> true ; build_tex(Tex, T0), nb_setval(K, T0), nb_getval(K, T) ).

build_tex(Tex, t(Mask, Lumps, Offs, Comp, Size)) :-
    texdef(Tex, _, W, H, Patches),
    pow2_le(W, 1, P2), Mask is P2 - 1,
    functor(Cnt, c, W), functor(Lumps, l, W), functor(Offs, o, W),
    forall(between(1, W, I), ( nb_setarg(I, Cnt, 0), nb_setarg(I, Lumps, 0), nb_setarg(I, Offs, 0) )),
    forall(member(p(OX, _OY, PL), Patches),
           (   PL < 0 -> true
           ;   glump(PL, PB), s16(PB, 0, PW),
               X1 = OX, X2 is X1 + PW, XS is max(X1, 0), XE is min(X2, W) - 1,
               forall(between(XS, XE, X),
                      ( XI is X + 1, arg(XI, Cnt, C0), C1 is (C0 + 1) /\ 255, nb_setarg(XI, Cnt, C1),
                        nb_setarg(XI, Lumps, PL), CO is 8 + (X - X1) * 4, s32(PB, CO, PO),
                        PO3 is (PO + 3) /\ 0xFFFF, nb_setarg(XI, Offs, PO3) ))
           )),
    W1 is W - 1,
    comp_layout(0, W1, Cnt, Lumps, Offs, H, 0, Size),
    Size8 is (Size + 7) // 8 * 8, Total is Size8 + 24,
    functor(Comp, comp, Total), forall(between(1, Total, I2), nb_setarg(I2, Comp, 0)),
    put32(Comp, Size8, Size8 + 40), put32(Comp, Size8 + 16, 1), put32(Comp, Size8 + 20, 0x1D4A11),
    forall(member(p(OX, OY, PL), Patches),
           (   PL < 0 -> true
           ;   glump(PL, PB), s16(PB, 0, PW),
               XS is max(OX, 0), XE is min(OX + PW, W) - 1,
               forall(( between(XS, XE, X), XI is X + 1, arg(XI, Lumps, -1) ),
                      ( arg(XI, Offs, CO0), CO is 8 + (X - OX) * 4, s32(PB, CO, PO),
                        cache_posts(PB, PO, Comp, CO0, OY, H) ))
           )).

pow2_le(W, P, R) :- P2 is P * 2, ( P2 =< W -> pow2_le(W, P2, R) ; R = P ).

put32(T, O0, V0) :- O is O0, V is V0,
    forall(between(0, 3, K), ( I is O + K + 1, B is (V >> (8 * K)) /\ 255, nb_setarg(I, T, B) )).

comp_layout(X, W1, _, _, _, _, S, S) :- X > W1, !.
comp_layout(X, W1, Cnt, Lumps, Offs, H, S0, S) :-
    XI is X + 1, arg(XI, Cnt, C),
    (   C =:= 0
    ->  S = S0      % no patch: the rest is left as it is
    ;   C > 1
    ->  nb_setarg(XI, Lumps, -1), nb_setarg(XI, Offs, S0),
        ( S0 > 65536 - H -> fatal('R_GenerateLookup: texture is >64k') ; true ),
        S1 is S0 + H, X1 is X + 1, comp_layout(X1, W1, Cnt, Lumps, Offs, H, S1, S)
    ;   X1 is X + 1, comp_layout(X1, W1, Cnt, Lumps, Offs, H, S0, S) ).

cache_posts(PB, Off, Comp, Base, OY, H) :-
    I is Off + 1, arg(I, PB, Top),
    (   Top =:= 255 -> true
    ;   I2 is Off + 2, arg(I2, PB, Len),
        Pos0 is OY + Top, Count0 = Len,
        ( Pos0 < 0 -> Count1 is Count0 + Pos0, Pos = 0 ; Count1 = Count0, Pos = Pos0 ),
        ( Pos + Count1 > H -> Count is H - Pos ; Count = Count1 ),
        (   Count > 0
        ->  Src is Off + 4, Dst is Base + Pos + 1, copy_bytes(Count, PB, Src, Comp, Dst)
        ;   true ),
        Off1 is Off + Len + 4, cache_posts(PB, Off1, Comp, Base, OY, H) ).

copy_bytes(0, _, _, _, _) :- !.
copy_bytes(N, S, I, D, J) :- arg(I, S, V), nb_setarg(J, D, V), N1 is N - 1, I1 is I + 1, J1 is J + 1, copy_bytes(N1, S, I1, D, J1).

% column source: Term and 1-based index of pixel 0
tex_column(Tex, Col, Term, Base) :-
    tex_columns(Tex, t(Mask, Lumps, Offs, Comp, _)),
    C is (Col /\ Mask) + 1,
    arg(C, Lumps, L), arg(C, Offs, O),
    (   L > 0 -> glump(L, Term), Base is O + 1
    ;   Term = Comp, Base is O + 1 ).

% end of the put-together columns of a texture, as a byte offset into its Comp term
tex_comp_end(Tex, Size) :- tex_columns(Tex, t(_, _, _, _, Size)).

% ---------------------------------------------------------------- sprites

init_sprites :-
    get_num_for_name('S_START', SS), get_num_for_name('S_END', SE),
    First is SS + 1, Last is SE - 1,
    findall(L-N, ( between(First, Last, L), lump_name(L, N) ), Ls),
    nb_getval(numwadfiles, NWF),
    numsprites(NS), NS1 is NS - 1,
    functor(Defs, sprdefs, NS),
    forall(between(0, NS1, S),
           ( sprname(S, SN0), upcase_atom(SN0, SN),
             init_sprite(SN, Ls, NWF, Def), S1 is S + 1, nb_setarg(S1, Defs, Def) )),
    nb_setval(sprdefs, Defs).

init_sprite(SN, Ls, NWF, Def) :-
    functor(Fr, frames, 29),
    forall(between(1, 29, I), ( functor(LT, lu, 8), functor(FT, fl, 8),
                                forall(between(1, 8, J), ( nb_setarg(J, LT, -1), nb_setarg(J, FT, 0) )),
                                nb_setarg(I, Fr, f(-1, LT, FT)) )),
    nb_setval(maxframe, -1),
    forall(( member(L-N, Ls), sub_atom(N, 0, 4, _, SN) ),
           ( atom_codes(N, Cs), Cs = [_, _, _, _, FC, RC|Rest],
             Frame is FC - 0'A, Rot is RC - 0'0,
             ( NWF > 1 -> get_num_for_name(N, PL) ; PL = L ),
             install_sprite_lump(SN, Fr, PL, Frame, Rot, 0),
             ( Rest = [FC2, RC2|_] -> F2 is FC2 - 0'A, R2 is RC2 - 0'0, install_sprite_lump(SN, Fr, L, F2, R2, 1) ; true ) )),
    nb_getval(maxframe, MF),
    (   MF < 0 -> Def = none
    ;   forall(between(0, MF, F),
               ( F1 is F + 1, arg(F1, Fr, f(R, LT, _)),
                 (   R =:= -1 -> fatalf("R_InitSprites: No patches found for ~w frame ~c", [SN, 0'A + F])
                 ;   R =:= 1, ( between(1, 8, J), arg(J, LT, -1) ) -> fatalf("R_InitSprites: Sprite ~w frame ~c is missing rotations", [SN, 0'A + F])
                 ;   true ) )),
        NF is MF + 1, Def = sd(NF, Fr) ).

install_sprite_lump(SN, Fr, L, Frame, Rot, Flip) :-
    ( ( Frame < 0 ; Frame >= 29 ; Rot < 0 ; Rot > 8 ) -> fatalf("R_InstallSpriteLump: Bad frame characters in lump ~w", [L]) ; true ),
    nb_getval(maxframe, MF), ( Frame > MF -> nb_setval(maxframe, Frame) ; true ),
    F1 is Frame + 1, arg(F1, Fr, FT), FT = f(R0, LT, FlT),
    (   Rot =:= 0
    ->  ( R0 =:= 0 -> fatalf("R_InitSprites: Sprite ~w frame ~c has multip rot=0 lump", [SN, 0'A + Frame]) ; true ),
        ( R0 =:= 1 -> fatalf("R_InitSprites: Sprite ~w frame ~c has rotations and a rot=0 lump", [SN, 0'A + Frame]) ; true ),
        nb_setarg(1, FT, 0),
        forall(between(1, 8, J), ( nb_setarg(J, LT, L), nb_setarg(J, FlT, Flip) ))
    ;   ( R0 =:= 0 -> fatalf("R_InitSprites: Sprite ~w frame ~c has rotations and a rot=0 lump", [SN, 0'A + Frame]) ; true ),
        nb_setarg(1, FT, 1),
        ( arg(Rot, LT, Old), Old =\= -1 -> fatalf("R_InitSprites: Sprite ~w : ~c : ~c has two lumps mapped to it", [SN, 0'A + Frame, 0'0 + Rot]) ; true ),
        nb_setarg(Rot, LT, L), nb_setarg(Rot, FlT, Flip) ).

% sprite_frame(+Sprite, +Frame, -f(Rotate, Lumps, Flips))
sprite_frame(S, F, FT) :-
    nb_getval(sprdefs, D), S1 is S + 1, arg(S1, D, Def),
    (   Def = sd(NF, Fr), F < NF -> F1 is F + 1, arg(F1, Fr, FT)
    ;   fatalf("R_ProjectSprite: invalid sprite frame ~w : ~w", [S, F]) ).
