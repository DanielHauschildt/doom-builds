% WAD files (chapter 03 §1).

:- dynamic lumpinfo/5.      % lumpinfo(Num, Name, FileIdx, Offset, Size)
:- dynamic lumpbyname/2.    % lumpbyname(Name, Num): last one wins
:- dynamic wadfile/3.       % wadfile(Idx, Path, Stream)
:- dynamic lumpcache/2.

fatal(Msg) :- throw(doom_fatal(Msg)).
fatalf(Fmt, Args) :- format(atom(M), Fmt, Args), throw(doom_fatal(M)).

init_wads :-
    retractall(lumpinfo(_,_,_,_,_)), retractall(lumpbyname(_,_)),
    retractall(wadfile(_,_,_)), retractall(lumpcache(_,_)),
    nb_setval(numlumps, 0), nb_setval(numwadfiles, 0).

add_file(Path) :-
    (   catch(open(Path, read, S, [type(binary)]), _, fail)
    ->  nb_getval(numwadfiles, FI), FI1 is FI + 1, nb_setval(numwadfiles, FI1),
        assertz(wadfile(FI, Path, S)),
        file_name_extension(_, Ext, Path), downcase_atom(Ext, LExt),
        (   sub_atom(Path, _, 3, 0, Last3), downcase_atom(Last3, wad), LExt \== ''
        ->  read_bytes_at(S, 0, 12, H),
            H = [H1,H2,H3,H4|_], atom_codes(Id, [H1,H2,H3,H4]),
            ( memberchk(Id, ['IWAD','PWAD']) -> true ; fatalf("Wad file ~w doesn't have IWAD or PWAD id", [Path]) ),
            bytes_s32(H, 4, NL), bytes_s32(H, 8, DirOff),
            ( Id == 'PWAD', NL > 4046 -> fatal('too many lumps in PWAD') ; true ),
            Len is NL * 16, read_bytes_at(S, DirOff, Len, Dir),
            add_dir_entries(Dir, FI, NL)
        ;   % single lump file
            file_base_name(Path, Base), atomic_list_concat([B0|_], '.', Base),
            upcase_atom(B0, U0), sub_atom_max(U0, 8, Name),
            size_file(Path, Sz),
            add_lump(Name, FI, 0, Sz)
        )
    ;   format(user_error, " couldn't open ~w~n", [Path])
    ).

sub_atom_max(A, N, S) :- atom_length(A, L), ( L =< N -> S = A ; sub_atom(A, 0, N, _, S) ).

add_dir_entries(_, _, 0) :- !.
add_dir_entries(Dir, FI, N) :-
    length(E, 16), append(E, Rest, Dir),
    bytes_s32(E, 0, Off), bytes_s32(E, 4, Size),
    E = [_,_,_,_,_,_,_,_|NameBytes],
    lump_name_from_bytes(NameBytes, Name),
    add_lump(Name, FI, Off, Size),
    N1 is N - 1, add_dir_entries(Rest, FI, N1).

lump_name_from_bytes(Bs, Name) :-
    take_name(Bs, Cs), atom_codes(A, Cs), upcase_atom(A, Name).
take_name([], []).
take_name([0|_], []) :- !.
take_name([C|T], [C|R]) :- take_name(T, R).

add_lump(Name, FI, Off, Size) :-
    nb_getval(numlumps, N), N1 is N + 1, nb_setval(numlumps, N1),
    assertz(lumpinfo(N, Name, FI, Off, Size)),
    retractall(lumpbyname(Name, _)), assertz(lumpbyname(Name, N)).

bytes_s32(L, Off, V) :-
    length(P, Off), append(P, [A,B,C,D|_], L),
    V0 is A + B*256 + C*65536 + D*16777216, w32(V0, V).

read_bytes_at(S, Off, Len, Bytes) :-
    seek(S, Off, bof, _), read_string(S, Len, Str), string_codes(Str, Bytes).

% check_num_for_name(+Name, -Num): case-insensitive, at most 8 letters
check_num_for_name(Name0, Num) :-
    upcase_atom(Name0, N1), sub_atom_max(N1, 8, Name),
    lumpbyname(Name, Num).
get_num_for_name(Name, Num) :-
    ( check_num_for_name(Name, Num) -> true ; fatalf("W_GetNumForName: ~w not found!", [Name]) ).

lump_length(Num, L) :- lumpinfo(Num, _, _, _, L).
lump_name(Num, N) :- lumpinfo(Num, N, _, _, _).

% lump_bytes(+Num, -List)
lump_bytes(Num, Bytes) :-
    lumpinfo(Num, _, FI, Off, Size), wadfile(FI, _, S),
    ( Size =:= 0 -> Bytes = []
    ; read_bytes_at(S, Off, Size, Bytes),
      length(Bytes, L), ( L < Size -> fatalf("W_ReadLump: only read ~w of ~w on lump ~w", [L, Size, Num]) ; true ) ).

% lump_term(+Num, -Term): bytes as b(...) for O(1) access, uncached
lump_term(Num, T) :- lump_bytes(Num, Bs), compound_name_arguments(T, b, Bs).

% cached version (for graphics)
cache_lump(Num, T) :-
    ( lumpcache(Num, T) -> true ; lump_term(Num, T), assertz(lumpcache(Num, T)) ).

% byte access on b(...) terms, 0-based offsets
u8(B, O, V) :- I is O + 1, arg(I, B, V).
u16(B, O, V) :- I is O + 1, J is O + 2, arg(I, B, L), arg(J, B, H), V is L + H * 256.
s16(B, O, V) :- I is O + 1, J is O + 2, arg(I, B, L), arg(J, B, H), V0 is L + H * 256,
    ( V0 >= 32768 -> V is V0 - 65536 ; V = V0 ).
s32(B, O, V) :- I is O + 1, arg(I, B, A), I2 is I+1, arg(I2, B, Bb), I3 is I+2, arg(I3, B, C),
    I4 is I+3, arg(I4, B, D), V0 is A + Bb*256 + C*65536 + D*16777216, w32(V0, V).
name8(B, O, Name) :- name8_codes(B, O, 0, Cs), atom_codes(A, Cs), upcase_atom(A, Name).
name8_codes(_, _, 8, []) :- !.
name8_codes(B, O, K, Cs) :- I is O + K + 1, arg(I, B, C),
    ( C =:= 0 -> Cs = [] ; Cs = [C|R], K1 is K + 1, name8_codes(B, O, K1, R) ).
