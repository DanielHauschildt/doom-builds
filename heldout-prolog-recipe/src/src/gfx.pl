% The screen, pictures, palettes and picture output (09 §1, 03 §4).
%
% The screen is a compound term scr/64000 of colour numbers, row by row.

init_screen :-
    functor(S, scr, 64000), forall(between(1, 64000, I), nb_setarg(I, S, 0)),
    nb_setval(screen, S),
    get_num_for_name('COLORMAP', CL), lump_term(CL, CM), nb_setval(colormaps, CM),
    get_num_for_name('PLAYPAL', PL), lump_term(PL, PP), nb_setval(playpal, PP),
    nb_setval(palette, 0),
    ( nb_current(usegamma, _) -> true ; nb_setval(usegamma, 0) ),
    init_translation_tables.

% lump as b(...) term, kept in a global (no copying on access)
glump(Num, T) :-
    atom_concat('$lump', Num, K),
    ( nb_current(K, T) -> true ; lump_term(Num, T0), nb_setval(K, T0), nb_getval(K, T) ).

glump_name(Name, T) :- get_num_for_name(Name, N), glump(N, T).

% picture header
patch_info(B, W, H, LO, TO) :- s16(B, 0, W), s16(B, 2, H), s16(B, 4, LO), s16(B, 6, TO).

% ---------------------------------------------------------------- flat pictures (09 §1.2)

draw_patch_name(X, Y, Name) :- get_num_for_name(Name, N), draw_patch(X, Y, N).

draw_patch(X, Y, Lump) :- draw_patch_ex(X, Y, Lump, false).
draw_patch_flipped(X, Y, Lump) :- draw_patch_ex(X, Y, Lump, true).

draw_patch_ex(X0, Y0, Lump, Flip) :-
    glump(Lump, B), patch_info(B, W, H, LO, TO),
    X is X0 - LO, Y is Y0 - TO,
    (   ( X < 0 ; Y < 0 ; X + W > 320 ; Y + H > 200 )
    ->  lump_name(Lump, LN), fatalf("Bad V_DrawPatch: ~w at (~w,~w)", [LN, X0, Y0])
    ;   true ),
    nb_getval(screen, S), W1 is W - 1,
    forall(between(0, W1, C),
           ( ( Flip == true -> SC is W1 - C ; SC = C ),
             O is 8 + SC * 4, s32(B, O, ColOff),
             SX is X + C,
             draw_patch_posts(B, ColOff, SX, Y, S) )).

draw_patch_posts(B, Off, X, Y, S) :-
    I is Off + 1, arg(I, B, Top),
    (   Top =:= 255 -> true
    ;   I2 is Off + 2, arg(I2, B, Len),
        Row0 is (Y + Top) * 320 + X + 1,
        Src is Off + 4,
        copy_post(Len, B, Src, S, Row0),
        Off1 is Off + Len + 4,
        draw_patch_posts(B, Off1, X, Y, S) ).

copy_post(0, _, _, _, _) :- !.
copy_post(N, B, Src, S, D) :-
    arg(Src, B, C), nb_setarg(D, S, C),
    N1 is N - 1, Src1 is Src + 1, D1 is D + 320,
    copy_post(N1, B, Src1, S, D1).

% fill a rectangle with a 64x64 flat, tiled from the screen's top left
fill_flat(Name, X1, Y1, X2, Y2) :-
    get_num_for_name(Name, L), glump(L, F), nb_getval(screen, S),
    forall(between(Y1, Y2, Y),
           ( Base is Y * 320 + 1, FR is (Y /\ 63) * 64 + 1,
             forall(between(X1, X2, X), ( FI is FR + (X /\ 63), arg(FI, F, C), D is Base + X, nb_setarg(D, S, C) )) )).

% text with the small font (10 §0.3)
text_width(Text, W) :-
    atom_codes(Text, Cs), foldl([C, A0, A]>>( char_width(C, CW), A is A0 + CW ), Cs, 0, W).
char_width(C0, W) :-
    upcase_code(C0, C),
    (   C >= 33, C =< 95 -> font_lump(C, L), glump(L, B), s16(B, 0, W)
    ;   W = 4 ).
upcase_code(C0, C) :- ( C0 >= 0'a, C0 =< 0'z -> C is C0 - 32 ; C = C0 ).
font_lump(C, L) :- format(atom(N), "STCFN~|~`0t~d~3+", [C]), get_num_for_name(N, L).

% ---------------------------------------------------------------- player colour tables (09 §12.2)

init_translation_tables :-
    forall(member(K-Start, [1-0x60, 2-0x40, 3-0x20]),
           ( functor(T, tr, 256),
             forall(between(0, 255, C), ( I is C + 1, ( C >= 0x70, C =< 0x7F -> V is Start + (C - 0x70) ; V = C ), nb_setarg(I, T, V) )),
             atom_concat(trans, K, Key), nb_setval(Key, T) )).

% ---------------------------------------------------------------- output

% colour of palette entry for the display, with gamma (09 §1.3)
palette_rgb(Pal, Gamma, RGB) :-
    nb_getval(playpal, PP), functor(RGB, rgb, 768),
    forall(between(0, 767, I),
           ( J is Pal * 768 + I + 1, arg(J, PP, V), gammatable(Gamma, V, G), G1 is G /\ 0xFC,
             K is I + 1, nb_setarg(K, RGB, G1) )).

cur_rgb(RGB) :-
    nb_getval(palette, Pal), nb_getval(usegamma, G),
    (   nb_current(rgbcache, c(Pal, G, RGB)) -> true
    ;   palette_rgb(Pal, G, RGB0), nb_setval(rgbcache, c(Pal, G, RGB0)), nb_getval(rgbcache, c(_, _, RGB)) ).

write_ppm(File) :-
    cur_rgb(RGB), nb_getval(screen, S),
    setup_call_cleanup(open(File, write, Out, [type(binary)]),
        ( format(Out, "P6~n320 200~n255~n", []),
          forall(between(1, 64000, I),
                 ( arg(I, S, C), R is C * 3 + 1, G is R + 1, B is R + 2,
                   arg(R, RGB, RV), arg(G, RGB, GV), arg(B, RGB, BV),
                   put_byte(Out, RV), put_byte(Out, GV), put_byte(Out, BV) )) ),
        close(Out)).
