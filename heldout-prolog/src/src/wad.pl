% WAD access (spec 03 section 1)
:- dynamic wadfile/1, lump/4, lumpnum/2, numlumps/1.

wad_open(File) :-
    catch(open(File,read,S,[type(binary)]),_,fatal("cannot open ~w",[File])),
    read_string(S,12,H), string_codes(H,[A,B,C,D|R]), atom_codes(Id,[A,B,C,D]),
    ( memberchk(Id,['IWAD','PWAD']) -> true ; fatal("Wad file ~w doesn't have IWAD or PWAD id",[File]) ),
    le32(R,N,R1), le32(R1,Off,_),
    assertz(wadfile(S)), assertz(numlumps(N)),
    seek(S,Off,bof,_), Len is N*16, read_string(S,Len,Ds), string_codes(Ds,Cs),
    wad_dir(0,N,Cs).
wad_dir(N,N,_) :- !.
wad_dir(I,N,Cs) :-
    le32(Cs,Pos,C1), le32(C1,Size,C2), name8(C2,Name,C3),
    assertz(lump(I,Name,Pos,Size)), retractall(lumpnum(Name,_)), assertz(lumpnum(Name,I)),
    I1 is I+1, wad_dir(I1,N,C3).

name8(Cs,Name,Rest) :- length(P,8), append(P,Rest,Cs), !, cutnul(P,Q), atom_codes(Name,Q).
cutnul([],[]). cutnul([0|_],[]) :- !. cutnul([C|T],[C|R]) :- cutnul(T,R).

u16([A,B|R],V,R) :- V is A \/ (B<<8).
le16([A,B|R],V,R) :- V0 is A \/ (B<<8), ( V0 >= 32768 -> V is V0-65536 ; V=V0 ).
le32([A,B,C,D|R],V,R) :- V0 is A \/ (B<<8) \/ (C<<16) \/ (D<<24),
    ( V0 >= 0x80000000 -> V is V0-0x100000000 ; V=V0 ).

check_lump(Name0,I) :- upcase_atom(Name0,N1), atom_length(N1,L), ( L > 8 -> sub_atom(N1,0,8,_,Name) ; Name=N1 ), lumpnum(Name,I), !.
get_lump(Name,I) :- ( check_lump(Name,I) -> true ; fatal("W_GetNumForName: ~w not found!",[Name]) ).
lump_string(I,Str) :- lump(I,_,Pos,Size), wadfile(S), seek(S,Pos,bof,_), read_string(S,Size,Str).
lump_codes(I,Cs) :- lump_string(I,Str), string_codes(Str,Cs).
lump_len(I,Size) :- lump(I,_,_,Size).
% whole lump as list of signed 16-bit words
words16(Cs,Ws) :- ( Cs=[_,_|_] -> le16(Cs,V,R), Ws=[V|T], words16(R,T) ; Ws=[] ).
lump_words(I,Ws) :- lump_codes(I,Cs), words16(Cs,Ws).
