% Resources: texture/flat numbering, tables, DEHACKED, version detection (spec 03, 15, 16)
:- dynamic texnum/2, texdef/6, firstflat/1, par/3, animlist/1.

load_tables(G) :-
    forall(member(F-N,[finesine-finesine,finetangent-finetangent,tantoangle-tantoangle,rndtable-rndtable]),
        ( table(N,L), T=..[a|L], glink(G,F,T) )),
    findall(state(A,B,C,D,E,F1,F2),state_def(_,A,B,C,D,E,F1,F2),Ss), ST=..[a|Ss], glink(G,states,ST),
    findall(I,( mobjinfo_def(_,L2), I=..[info|L2] ),Is), IT=..[a|Is], glink(G,mobjinfo,IT),
    findall(weapon(A,B,C,D,E,F3),weapon_def(_,A,B,C,D,E,F3),Ws), WT=..[a|Ws], glink(G,weaponinfo,WT),
    findall(Pr,sfx_def(_,_,_,Pr),Sf), SfT=..[a|Sf], glink(G,sfxdefs,SfT).

% textures: texdef(Num,Name,Width,Height,[p(X,Y,PatchLump)],PatchCount)
load_textures(G) :-
    get_lump('PNAMES',PI), lump_codes(PI,PC), le32(PC,_,PC1), pnames(PC1,PNs), PNT=..[a|PNs],
    get_lump('TEXTURE1',T1), load_texlump(T1,PNT,0,N1),
    ( check_lump('TEXTURE2',T2) -> load_texlump(T2,PNT,N1,N) ; N=N1 ),
    G^numtextures := N,
    findall(H1,( texdef(_,_,_,H,_,_), H1 is H<<16 ),Hs), HT=..[a|Hs], glink(G,textureheight,HT),
    get_lump('F_START',FS), FF is FS+1, retractall(firstflat(_)), assertz(firstflat(FF)), G^firstflat := FF,
    get_lump('F_END',FE), NF is FE-FF, G^numflats := NF,
    N2 is N-1, numlist(0,N2,TL), TT=..[a|TL], glink(G,textrans,TT),
    numlist(0,NF,FL), FT=..[a|FL], glink(G,flattrans,FT),
    flat_num('F_SKY1',G,Sky), G^skyflat := Sky,
    init_switches(G), init_anims(G).
pnames([A,B,C,D,E,F,H,I|R],[N|T]) :- !, name8([A,B,C,D,E,F,H,I],N0,_), upcase_atom(N0,N1), ( check_lump(N1,L) -> N=L ; N= -1 ), pnames(R,T).
pnames(_,[]).
load_texlump(L,PNT,N0,N) :- lump_string(L,Str), lump_len(L,Len), sle32(Str,0,Cnt),
    forall(( C1 is Cnt-1, between(0,C1,I) ),( O is 4+4*I, sle32(Str,O,Off), ( Off > Len -> fatal("R_InitTextures: bad texture directory",[]) ; true ),
        Num is N0+I, load_tex(Str,Off,Num,PNT) )), N is N0+Cnt.
sbyte(Str,O,B) :- O1 is O+1, get_string_code(O1,Str,B).
sle32(S,O,V) :- sbyte(S,O,A), sbyte(S,O+1,B), sbyte(S,O+2,C), sbyte(S,O+3,D), V0 is A\/(B<<8)\/(C<<16)\/(D<<24), ( V0 >= 0x80000000 -> V is V0-0x100000000 ; V=V0 ).
sle16(S,O,V) :- sbyte(S,O,A), sbyte(S,O+1,B), V0 is A\/(B<<8), ( V0 >= 32768 -> V is V0-65536 ; V=V0 ).
load_tex(S,O,Num,PNT) :- sub_string(S,O,8,_,Nm), string_codes(Nm,Cs), name8(Cs,N0,_), upcase_atom(N0,Name),
    sle16(S,O+12,W), sle16(S,O+14,H), sle16(S,O+20,PC),
    findall(p(X,Y,PL),( P1 is PC-1, between(0,P1,K), Q is O+22+10*K, sle16(S,Q,X), sle16(S,Q+2,Y), sle16(S,Q+4,PN), arg(PN+1,PNT,PL) ),Ps),
    assertz(texdef(Num,Name,W,H,Ps,PC)), ( texnum(Name,_) -> true ; assertz(texnum(Name,Num)) ).

tex_num(Nm,N) :- ( tex_check(Nm,N0) -> N=N0 ; fatal("R_TextureNumForName: ~w not found",[Nm]) ).
tex_check(Nm,N) :- ( sub_atom(Nm,0,1,_,'-') -> N=0 ; upcase_atom(Nm,U), texnum(U,N) ).
flat_num(Nm,_,N) :- ( check_lump(Nm,L) -> firstflat(F), N is L-F ; fatal("R_FlatNumForName: ~w not found",[Nm]) ).

init_switches(G) :- M is G^gamemode, ( M =:= 2 -> Cut=3 ; M =:= 0 -> Cut=1 ; Cut=2 ),
    findall(E,( switch_def(_,A,B,Ep), Ep > 0, Ep =< Cut, tex_num(A,TA), tex_num(B,TB), ( E=TA-TB ; E=TB-TA ) ),L),
    G^numswitches := 0, glink(G,switchlist,L).
init_anims(G) :-
    findall(an(Tex,Base,Num,Sp),( anim_def(_,Tex,End,Start,Sp),
        ( Tex == true -> tex_check(Start,Base), tex_num(End,Pic) ; check_lump(Start,_), flat_num(Start,G,Base), flat_num(End,G,Pic) ),
        Num is Pic-Base+1, ( Num < 2 -> fatal("P_InitPicAnims: bad cycle from ~w to ~w",[Start,End]) ; true ) ),L),
    glink(G,anims,L).

% ---- version ----
identify(File,G) :-
    file_base_name(File,B), downcase_atom(B,Nm),
    ( memberchk(Nm-Mi0,['doom2.wad'-doom2,'plutonia.wad'-plut,'tnt.wad'-tnt,'doom.wad'-doom,'doom1.wad'-doom,'doom2f.wad'-doom2,'freedoom2.wad'-doom2,'freedoom1.wad'-doom,'freedm.wad'-doom2]) -> Mi=Mi0
    ; lump(_,LN,_,_), ( LN == 'MAP01' -> Mi=doom2 ; LN == 'E1M1' -> Mi=doom ) -> true
    ; fatal("Unknown or invalid IWAD file.",[]) ),
    ( Mi == doom -> ( check_lump('E4M1',A), A > 0 -> Mode=3 ; check_lump('E3M1',C), C > 0 -> Mode=1 ; Mode=0 ) ; Mode=2 ),
    G^gamemode := Mode,
    ( opt(gameversion,GV) -> ( gv(GV,V) -> true ; fatal("Unknown game version '~w'",[GV]) )
    ; Mode =:= 3 -> V=7 ; Mode =:= 2, Mi \== doom2 -> V=8
    ; member(D,['DEMO1','DEMO2','DEMO3']), check_lump(D,DI), DI > 0, lump_codes(DI,[Vb|_]), vb(Vb,V) -> true ; V=5 ),
    G^gameversion := V, ( V < 7, Mode =:= 3 -> G^gamemode := 1 ; true ).
vb(V,0) :- V =< 4. vb(106,2). vb(107,3). vb(108,4). vb(109,5).
gv('1.2',0). gv('1.5',1). gv('1.666',2). gv('1.7',3). gv('1.8',4). gv('1.9',5). gv(hacx,6). gv(ultimate,7). gv(final,8). gv(final2,9). gv(chex,10).

% ---- DEHACKED (spec 15) ----
load_deh(G) :- ( opt(nodeh,_) -> true ; check_lump('DEHACKED',I) -> lump_string(I,S), split_string(S,"\n","",Ls0), maplist([A,B]>>(normalize_sp(A,B)),Ls0,Ls), deh(Ls,none,G) ; true ).
normalize_sp(A,B) :- split_string(A,""," \t\r",[B]).
deh([],_,_).
deh([L|R],St,G) :-
    ( St \== strings, L == "" -> deh(R,St,G)
    ; sub_string(L,0,1,_,"#") -> deh(R,St,G)
    ; L == "" -> deh(R,St,G)
    ; deh_header(L,St2) -> deh(R,St2,G)
    ; St = frame(N), keyval(L,K,V0) -> ( number_string(V,V0) -> deh_frame(K,V,N,G) ; true ), deh(R,St,G)
    ; St == pars -> deh_par(L), deh(R,St,G)
    ; St == strings, keyval(L,K,V) -> contin(V,R,V1,R1), deh_str(K,V1), deh(R1,St,G)
    ; deh(R,St,G) ).
deh_header("[PARS]",pars) :- !.
deh_header("[STRINGS]",strings) :- !.
deh_header(L,_) :- sub_string(L,_,1,_,"="), !, fail.
deh_header(L,St) :- split_string(L," "," ",[W,N|_]), memberchk(W,["Thing","Frame","Pointer","Sound","Ammo","Weapon","Cheat","Misc","Text","Sprite"]), !, 
    ( W == "Frame", number_string(I,N) -> St=frame(I) ; St=skip ).
keyval(L,K,V) :- sub_string(L,B,1,A,"="), !, sub_string(L,0,B,_,K0), normalize_sp(K0,K), sub_string(L,_,A,0,V0), normalize_sp(V0,V).
contin(V,R,V1,R1) :- ( sub_string(V,_,1,0,"\\"), R=[N|R2] -> sub_string(V,0,_,1,Va), string_concat(Va,N,Vb), contin(Vb,R2,V1,R1) ; V1=V, R1=R ).
deh_frame(K,V,N,G) :- ( dehf(K,F), N >= 0, N < 967 -> St is at(G^states,N), field(F,I), nb_setarg(I,St,V) ; true ).
dehf("Sprite number",st_sprite). dehf("Sprite subnumber",st_frame). dehf("Duration",st_tics). dehf("Next frame",st_next). dehf("Unknown 1",st_misc1). dehf("Unknown 2",st_misc2).
deh_par(L0) :- split_string(L0,"#","",[L|_]), split_string(L," \t"," \t",Ws0), exclude(==(""),Ws0,Ws),
    ( Ws=[_,A,B,C], maplist([X,Y]>>number_string(Y,X),[A,B,C],[E,M,S]) -> retractall(par(E,M,_)), assertz(par(E,M,S))
    ; Ws=[_,A,B], maplist([X,Y]>>number_string(Y,X),[A,B],[M,S]) -> retractall(par(0,M,_)), assertz(par(0,M,S)) ; true ).
deh_str(K,V) :- atom_string(KA,K), ( str(KA,_) -> unesc(V,V1), retractall(str(KA,_)), assertz(str(KA,V1)) ; true ).
unesc(V,V1) :- atomic_list_concat(Ps,'\\n',V), atomic_list_concat(Ps,'\n',A), atom_string(A,V1).
pars([1-[30,75,120,90,165,180,180,30,165],2-[90,90,90,120,90,360,240,30,170],3-[90,45,90,150,90,90,165,30,135],
  0-[30,90,120,120,90,150,120,120,270,90,210,150,150,150,210,150,420,150,210,150,240,150,180,150,150,300,330,420,300,180,120,30]]).
partime(G,T) :- ( G^gamemode =:= 2 -> E=0 ; E is G^gameepisode ), M is G^gamemap,
    ( par(E,M,S) -> true ; pars(Ps), memberchk(E-L,Ps), nth1(M,L,S) -> true ; S=0 ), T is S*35.
