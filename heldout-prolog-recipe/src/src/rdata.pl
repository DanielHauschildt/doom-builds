% Textures, flats, sprite lumps: names and sizes (chapter 03 §4).

:- dynamic texdef/5.        % texdef(Num, Name, Width, Height, Patches[p(X,Y,PatchLump)])
:- dynamic texbyname/2.     % first one wins
:- dynamic patchlump/2.     % patchlump(PNamesIndex, LumpNum or -1)

init_textures :-
    retractall(texdef(_,_,_,_,_)), retractall(texbyname(_,_)), retractall(patchlump(_,_)),
    get_num_for_name('PNAMES', PN), lump_term(PN, PB),
    s32(PB, 0, NP),
    forall(between(0, NP, _), true),
    NP1 is NP - 1,
    forall(between(0, NP1, I),
           ( O is 4 + I*8, name8(PB, O, Nm),
             ( check_num_for_name(Nm, L) -> true ; L = -1 ),
             assertz(patchlump(I, L)) )),
    nb_setval(numtextures, 0),
    load_texture_lump('TEXTURE1', true),
    load_texture_lump('TEXTURE2', false),
    nb_getval(numtextures, NT),
    format(user_error, "~w textures~n", [NT]).

load_texture_lump(Name, Required) :-
    (   check_num_for_name(Name, L)
    ->  lump_term(L, B), lump_length(L, Len),
        s32(B, 0, N), N1 is N - 1,
        forall(between(0, N1, I),
               ( OO is 4 + I*4, s32(B, OO, Off),
                 ( Off > Len -> fatal('R_InitTextures: bad texture directory') ; true ),
                 name8(B, Off, TName),
                 O12 is Off+12, s16(B, O12, W), O14 is Off+14, s16(B, O14, H),
                 O20 is Off+20, s16(B, O20, PC),
                 PC1 is PC - 1,
                 findall(p(X,Y,PL),
                         ( between(0, PC1, J), PO is Off + 22 + J*10,
                           s16(B, PO, X), PO2 is PO+2, s16(B, PO2, Y), PO4 is PO+4, s16(B, PO4, PI),
                           ( patchlump(PI, PL) -> true ; PL = -1 ),
                           ( PL < 0 -> fatalf("R_InitTextures: Missing patch in texture ~w", [TName]) ; true ) ),
                         Ps),
                 nb_getval(numtextures, TN), TN1 is TN + 1, nb_setval(numtextures, TN1),
                 assertz(texdef(TN, TName, W, H, Ps)),
                 ( texbyname(TName, _) -> true ; assertz(texbyname(TName, TN)) ) ))
    ;   Required == true -> fatalf("~w not found", [Name])
    ;   true
    ).

% texture number for a side's name (03 §4.3)
texture_num(Name, Num) :-
    (   sub_atom(Name, 0, 1, _, '-') -> Num = 0
    ;   texbyname(Name, Num) -> true
    ;   fatalf("R_TextureNumForName: ~w not found", [Name])
    ).
check_texture_num(Name, Num) :-
    ( sub_atom(Name, 0, 1, _, '-') -> Num = 0 ; texbyname(Name, Num) -> true ; Num = -1 ).

texture_height(Num, H) :- ( texdef(Num, _, _, H0, _) -> H is H0 << 16 ; H = 0 ).

init_flats :-
    get_num_for_name('F_START', FS), get_num_for_name('F_END', FE),
    First is FS + 1, nb_setval(firstflat, First),
    NF is FE - First, nb_setval(numflats, NF).

flat_num(Name, Num) :-
    ( check_num_for_name(Name, L) -> nb_getval(firstflat, F), Num is L - F
    ; fatalf("R_FlatNumForName: ~w not found", [Name]) ).

sky_flat_num(N) :- nb_getval(skyflatnum, N).
