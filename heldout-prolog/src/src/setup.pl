% Level setup (spec 03 sections 2-4)
setup_level(G) :-
    G^totalkills := 0, G^totalitems := 0, G^totalsecret := 0,
    forall(between(1,4,I),( arg(I,G^players,P), P^killcount := 0, P^secretcount := 0, P^itemcount := 0 )),
    CP is at(G^players,G^consoleplayer), CP^viewz := 1,
    s_start(G),
    G^thead := 0, G^ttail := 0,
    map_label(G,Name), get_lump(Name,L), G^leveltime := 0,
    load_blockmap_hdr(L,G,BOff,BW),
    load_vertexes(L,Vs),
    load_sectors(L,G,Secs), load_sides(L,Secs,Sides), load_lines(L,Vs,Sides,Lines),
    functor(Lines,_,NL0), G^numlines := NL0,
    load_segs(L,Vs,Lines,Sides,Segs),
    load_subsectors(L,Segs,SSs),
    load_nodes(L,SSs,Root),
    functor(Secs,_,NS), functor(Sides,_,NSd),
    G^numsectors := NS, G^numsides := NSd,
    glink(G,sectors,Secs), glink(G,lines,Lines), glink(G,sides,Sides), glink(G,subsectors,SSs),
    glink(G,rootnode,Root),
    load_reject(L,G),
    build_blocklists(BOff,BW,Lines,BM), glink(G,blockmap,BM),
    group_lines(G),
    G^bodyqueslot := 0, G^numdmstarts := 0,
    ensure_alloc(G,20000),
    load_things(L,G),
    ( G^deathmatch =\= 0 ->
        forall(between(0,3,I), ( at(G^playeringame,I) =:= 1 ->
            P is at(G^players,I), P^mo := 0, dm_spawn_player(I,G) ; true ))
    ; true ),
    G^iquehead := 0, G^iquetail := 0,
    spawn_specials(G).

glink(G,F,T) :- field(F,I), nb_linkarg(I,G,T).

map_label(G,N) :- Map is G^gamemap,
    ( G^gamemode =:= 2 -> ( Map < 10 -> format(atom(N),"MAP0~d",[Map]) ; format(atom(N),"MAP~d",[Map]) )
    ; E is G^gameepisode, format(atom(N),"E~dM~d",[E,Map]) ).

load_vertexes(L,Vs) :- I is L+4, lump_words(I,W), vxl(W,Xs), Vs=..[v|Xs].
vxl([X,Y|R],[p(X1,Y1)|T]) :- !, X1 is X<<16, Y1 is Y<<16, vxl(R,T).
vxl(_,[]).

newrec(Name,T) :- arity_of(Name,N), newarr(N,0,T).

load_sectors(L,G,Secs) :- I is L+8, lump_codes(I,Cs), secl(Cs,0,G,Ss), Secs=..[a|Ss].
secl(Cs,I,G,[S|T]) :-
    le16(Cs,FH,C1), le16(C1,CH,C2), name8(C2,FP,C3), name8(C3,CP,C4), le16(C4,LL,C5), le16(C5,Sp,C6), le16(C6,Tag,C7), !,
    newrec(sector,S), S^sid := I, S^floorheight := FH<<16, S^ceilingheight := CH<<16,
    flat_num(FP,G,FN), flat_num(CP,G,CN), S^floorpic := FN, S^ceilingpic := CN,
    S^lightlevel := LL, S^sspecial := Sp, S^stag := Tag,
    I1 is I+1, secl(C7,I1,G,T).
secl(_,_,_,[]).

load_sides(L,Secs,Sides) :- I is L+3, lump_codes(I,Cs), sidl(Cs,0,Secs,Ss), Sides=..[a|Ss].
sidl(Cs,I,Secs,[S|T]) :-
    le16(Cs,TO,C1), le16(C1,RO,C2), name8(C2,TT,C3), name8(C3,BT,C4), name8(C4,MT,C5), le16(C5,Sec,C6), !,
    arg(Sec+1,Secs,SS),
    TO1 is TO<<16, RO1 is RO<<16, tex_num(TT,T1), tex_num(BT,B1), tex_num(MT,M1),
    S = side(TO1,RO1,T1,B1,M1,SS,I),
    I1 is I+1, sidl(C6,I1,Secs,T).
sidl(_,_,_,[]).

load_lines(L,Vs,Sides,Lines) :- I is L+2, lump_words(I,Ws), linl(Ws,0,Vs,Sides,Ls), Lines=..[a|Ls].
linl([V1,V2,Fl,Sp,Tag,S0,S1|R],I,Vs,Sides,[Ln|T]) :- !,
    newrec(line,Ln), vtx(V1,Vs,X1,Y1), vtx(V2,Vs,X2,Y2),
    Ln^lid := I, Ln^l1x := X1, Ln^l1y := Y1, Ln^l2x := X2, Ln^l2y := Y2,
    DX is w(X2-X1), DY is w(Y2-Y1), Ln^ldx := DX, Ln^ldy := DY,
    Ln^lflags := Fl, Ln^lspecial := Sp, Ln^ltag := Tag, Ln^side0 := S0, Ln^side1 := S1,
    ( DX =:= 0 -> SL=1 ; DY =:= 0 -> SL=0 ; fdiv(DY,DX) > 0 -> SL=2 ; SL=3 ), Ln^lslope := SL,
    Ln^bbl := min(X1,X2), Ln^bbr := max(X1,X2), Ln^bbb := min(Y1,Y2), Ln^bbt := max(Y1,Y2),
    ( S0 =\= -1 -> arg(S0+1,Sides,Sd0), FS is Sd0^sidesec, lset(Ln,frontsec,FS), lset(Ln,lside0,Sd0) ; true ),
    ( S1 =\= -1 -> arg(S1+1,Sides,Sd1), BS is Sd1^sidesec, lset(Ln,backsec,BS), lset(Ln,lside1,Sd1) ; true ),
    I1 is I+1, linl(R,I1,Vs,Sides,T).
linl(_,_,_,_,[]).
lset(T,F,V) :- field(F,I), setarg(I,T,V).
vtx(V0,Vs,X,Y) :- V is (V0/\0xFFFF)+1, arg(V,Vs,p(X,Y)).

load_segs(L,Vs,Lines,Sides,Segs) :- I is L+5, lump_words(I,Ws), segl(Ws,Vs,Lines,Sides,Ss), Segs=..[a|Ss].
segl([V1,V2,An,Li,Sd,Of|R],Vs,Lines,Sides,[S|T]) :- !,
    vtx(V1,Vs,X1,Y1), vtx(V2,Vs,X2,Y2), arg((Li/\0xFFFF)+1,Lines,Ln),
    Ang is (An/\0xFFFF)<<16, O is Of<<16,
    ( Sd =:= 0 -> A is Ln^side0, B is Ln^side1 ; A is Ln^side1, B is Ln^side0 ),
    arg(A+1,Sides,SA), F is SA^sidesec,
    ( Ln^lflags /\ 4 =\= 0, B =\= -1 -> arg(B+1,Sides,SB), Bk is SB^sidesec ; Bk=0 ),
    S = seg(X1,Y1,X2,Y2,Ang,O,Ln,SA,F,Bk),
    segl(R,Vs,Lines,Sides,T).
segl(_,_,_,_,[]).

load_subsectors(L,Segs,SSs) :- I is L+6, lump_words(I,Ws), ssl(Ws,0,Segs,Ss), SSs=..[a|Ss].
ssl([N,F0|R],I,Segs,[S|T]) :- !, F is F0/\0xFFFF,
    findseg(0,N,F,Segs,L), LT=..[a|L], arg(1,LT,S1), Sd is S1^sgside, Sec is Sd^sidesec,
    S = ss(Sec,N,LT,I), I1 is I+1, ssl(R,I1,Segs,T).
ssl(_,_,_,[]).
findseg(N,N,_,_,[]) :- !.
findseg(I,N,F,Segs,[S|T]) :- arg(F+I+1,Segs,S), I1 is I+1, findseg(I1,N,F,Segs,T).

load_nodes(L,SSs,Root) :- I is L+7, lump_words(I,Ws), nodl(Ws,Ns),
    ( Ns==[] -> arg(1,SSs,Root)
    ; NT=..[a|Ns], functor(NT,_,N), forall_link(1,N,NT,SSs), arg(N,NT,Root) ).
nodl([X,Y,DX,DY,A0,A1,A2,A3,B0,B1,B2,B3,C0,C1|R],[N|T]) :- !,
    maplist([P,Q]>>(Q is P<<16),[X,Y,DX,DY,A0,A1,A2,A3,B0,B1,B2,B3],[X1,Y1,DX1,DY1,E0,E1,E2,E3,F0,F1,F2,F3]),
    N = node(X1,Y1,DX1,DY1,C0,C1,bb(E0,E1,E2,E3),bb(F0,F1,F2,F3)), nodl(R,T).
nodl(_,[]).
forall_link(I,N,_,_) :- I > N, !.
forall_link(I,N,NT,SSs) :- arg(I,NT,Nd), nlink(child0,Nd,NT,SSs), nlink(child1,Nd,NT,SSs), I1 is I+1, forall_link(I1,N,NT,SSs).
nlink(F,Nd,NT,SSs) :- field(F,K), arg(K,Nd,C0), C is C0/\0xFFFF,
    ( C /\ 0x8000 =\= 0 -> arg((C/\0x7FFF)+1,SSs,R) ; arg(C+1,NT,R) ), setarg(K,Nd,R).

% reject: 32 bits per cell
load_reject(L,G) :- I is L+9, lump_codes(I,Cs), rejl(Cs,Ws), T=..[a,0|Ws], functor(T,_,N), G^rejectlen := N, glink(G,reject,T).
rejl([A,B,C,D|R],[W|T]) :- !, W is A \/ (B<<8) \/ (C<<16) \/ (D<<24), rejl(R,T).
rejl([],[]) :- !.
rejl(L,[W]) :- append(L,[0,0,0],L2), L2=[A,B,C|_], W is A \/ (B<<8) \/ (C<<16).

load_blockmap_hdr(L,G,T,N) :- I is L+10, lump_words(I,Ws), Ws=[OX,OY,W,H|_],
    G^bmaporgx := OX<<16, G^bmaporgy := OY<<16, G^bmapwidth := W, G^bmapheight := H,
    N is W*H, newarr(N,0,Bl), glink(G,blocklinks,Bl), T=..[a|Ws].
build_blocklists(T,N,Lines,BM) :- bbl(0,N,T,Lines,Ls), BM=..[a|Ls].
bbl(N,N,_,_,[]) :- !.
bbl(I,N,T,Lines,[L|R]) :- arg(I+5,T,Off), blist(Off,T,Lines,L), I1 is I+1, bbl(I1,N,T,Lines,R).
blist(O,T,Lines,L) :- O1 is O+1, arg(O1,T,V),
    ( V =:= -1 -> L=[] ; arg(V+1,Lines,Ln), L=[Ln|R], blist(O1,T,Lines,R) ).

group_lines(G) :-
    Lines is G^lines, Lines=..[_|LL], NS is G^numsectors,
    functor(Acc,a,NS), Acc=..[_|As], allv(As,[]),
    group1(LL,Acc),
    group2(0,NS,0,Acc,G,Sh), ST=..[a|Sh], functor(ST,_,Tot), glink(G,sharedlines,ST), G^totallines := Tot.
group1([],_).
group1([L|T],Acc) :-
    F is L^frontsec, B is L^backsec,
    ( F \== 0 -> FI is F^sid+1, arg(FI,Acc,A1), setarg(FI,Acc,[L|A1]) ; FI=0 ),
    ( B \== 0 -> BI is B^sid+1, ( BI =\= FI -> arg(BI,Acc,A2), setarg(BI,Acc,[L|A2]) ; true ) ; true ),
    group1(T,Acc).
group2(N,N,_,_,_,[]) :- !.
group2(I,N,First,Acc,G,Sh) :-
    arg(I+1,Acc,RL), reverse(RL,LL), append(LL,Rest,Sh), length(LL,Cnt),
    S is at(G^sectors,I), LT=..[a|LL], lset(S,slines,LT), S^linecount := Cnt, S^sfirst := First,
    bboxl(LL,-0x80000000,0x7FFFFFFF,0x7FFFFFFF,-0x80000000,T,B,L,R),
    S^sox := w(R+L)//2, S^soy := w(T+B)//2,
    OX is G^bmaporgx, OY is G^bmaporgy, MR is 32<<16,
    S^sbt := min((T-OY+MR)>>23, G^bmapheight-1), S^sbb := max((B-OY-MR)>>23,0),
    S^sbr := min((R-OX+MR)>>23, G^bmapwidth-1), S^sbl := max((L-OX-MR)>>23,0),
    I1 is I+1, F1 is First+Cnt, group2(I1,N,F1,Acc,G,Rest).
bboxl([],T,B,L,R,T,B,L,R).
bboxl([Ln|Ls],T,B,L,R,T2,B2,L2,R2) :-
    addbox(Ln^l1x,Ln^l1y,T,B,L,R,Ta,Ba,La,Ra), addbox(Ln^l2x,Ln^l2y,Ta,Ba,La,Ra,Tb,Bb,Lb,Rb),
    bboxl(Ls,Tb,Bb,Lb,Rb,T2,B2,L2,R2).
addbox(X,Y,T,B,L,R,T2,B2,L2,R2) :-
    ( X < L -> L2=X,R2=R ; X > R -> R2=X,L2=L ; L2=L,R2=R ),
    ( Y < B -> B2=Y,T2=T ; Y > T -> T2=Y,B2=B ; B2=B,T2=T ).

% Thinker slots are preallocated outside the per-tic failure-driven region.
ensure_alloc(G,Want) :-
    A is G^allocid, Need is G^nextid+Want,
    ( Need > A -> P is G^pool, arity_of(mobj,N), alloc_(A,Need,N,P), G^allocid := Need ; true ).
alloc_(I,N,_,_) :- I >= N, !.
alloc_(I,N,K,P) :- I1 is I+1, newarr(K,0,T), T^id := I1, T^tkind := -1, nb_setarg(I1,P,T), alloc_(I1,N,K,P).

load_things(L,G) :- I is L+1, lump_words(I,Ws), things(Ws,G).
things([X,Y,A,T,O|R],G) :-
    \+ ( G^gamemode =\= 2, memberchk(T,[68,64,88,89,69,67,71,65,66,84]) ), !,
    spawn_mapthing(mt(X,Y,A,T,O),G), things(R,G).
things(_,_).

spawn_mapthing(M,G) :- T is M^mttype, smt(T,M,G).
smt(11,M,G) :- !, N is G^numdmstarts,
    ( N < 10 -> at(G^dmstarts,N) := M, G^numdmstarts := N+1 ; true ).
smt(T,M,G) :- T =< 4, !,
    ( T >= 1 -> at(G^playerstarts,T-1) := M, ( G^deathmatch =:= 0 -> spawn_player(M,G) ; true ) ; true ).
smt(_,M,G) :- G^netgame =:= 0, M^mtopt /\ 16 =\= 0, !.
smt(_,M,G) :- Sk is G^gameskill,
    ( Sk =:= 0 -> Bit=1 ; Sk =:= 4 -> Bit=4 ; Bit is 1<<(Sk-1) ),
    M^mtopt /\ Bit =:= 0, !.
smt(T,M,G) :-
    ( type_for_ednum(T,G,I) -> true ; X is M^mtx, Y is M^mty, fatal("P_SpawnMapThing: Unknown type ~w at (~w, ~w)",[T,X,Y]) ),
    Inf is at(G^mobjinfo,I), Fl is Inf^iflags,
    ( G^deathmatch =\= 0, Fl /\ mf_notdmatch =\= 0 -> true
    ; G^nomonsters =\= 0, ( I =:= mt_skull ; Fl /\ mf_countkill =\= 0 ) -> true
    ; ( Fl /\ mf_spawnceiling =\= 0 -> Z = 0x7FFFFFFF ; Z = -0x80000000 ),
      spawn_mobj(M^mtx<<16,M^mty<<16,Z,I,G,Mo),
      set_spawnpoint(Mo,M),
      ( Mo^tics > 0 -> R is prandom(G), Mo^tics := 1+(R mod Mo^tics) ; true ),
      ( Mo^flags /\ mf_countkill =\= 0 -> G^totalkills := G^totalkills+1 ; true ),
      ( Mo^flags /\ mf_countitem =\= 0 -> G^totalitems := G^totalitems+1 ; true ),
      angle45(M^mtang,An), Mo^angle := An,
      ( M^mtopt /\ 8 =\= 0 -> Mo^flags := Mo^flags \/ mf_ambush ; true ) ).

set_spawnpoint(Mo,M) :- Mo^spx := M^mtx, Mo^spy := M^mty, Mo^spang := M^mtang, Mo^sptype := M^mttype, Mo^spopt := M^mtopt.
type_for_ednum(T,G,I) :- MI is G^mobjinfo, between(0,136,I), Inf is at(MI,I), Inf^doomednum =:= T, !.

spawn_player(M,G) :-
    Ty is M^mttype, Pn is Ty-1,
    ( at(G^playeringame,Pn) =:= 0 -> true
    ; P is at(G^players,Pn),
      ( P^playerstate =:= 2 -> player_reborn(P) ; true ),
      spawn_mobj(M^mtx<<16,M^mty<<16,-0x80000000,mt_player,G,Mo),
      ( Ty > 1 -> Mo^flags := Mo^flags \/ (Pn<<26) ; true ),
      angle45(M^mtang,An), Mo^angle := An, Mo^player := Ty, Mo^health := P^phealth,
      P^mo := Mo^id, P^playerstate := 0, P^refire := 0, P^message := 0, P^damagecount := 0, P^bonuscount := 0,
      P^extralight := 0, P^fixedcolormap := 0, P^viewheight := 41<<16,
      setup_psprites(P,G),
      ( G^deathmatch =\= 0 -> Cs is P^cards, fill(Cs,6,1) ; true ),
      ( Pn =:= G^consoleplayer -> st_start(G), hu_start(G) ; true ) ).

player_reborn(P) :-
    ( field(F,I), memberchk(F,[mo,cfwd,cside,cangle,cbuttons,viewz,viewheight,deltaviewheight,bob,armorpoints,armortype,
        backpack,damagecount,bonuscount,extralight,fixedcolormap,refire,cheats,attacker,message,didsecret]),
      nb_setarg(I,P,0), fail ; true ),
    P^usedown := 1, P^attackdown := 1, P^playerstate := 0, P^phealth := 100,
    P^readyweapon := 1, P^pendingweapon := 1,
    W is P^weaponowned, fill(W,9,0), at(W,0) := 1, at(W,1) := 1,
    C is P^cards, fill(C,6,0), Pw is P^powers, fill(Pw,6,0),
    A is P^ammo, fill(A,4,0), at(A,0) := 50,
    MA is P^maxammo, at(MA,0) := 200, at(MA,1) := 50, at(MA,2) := 300, at(MA,3) := 50,
    Ps is P^psps, forall(between(0,1,J),( S is at(Ps,J), S^pstate := -1, S^ptics := 0, S^psx := 0, S^psy := 0 )).

% G_CheckSpot (spec 01 8.3)
check_spot(Pn,M,G) :-
    P is at(G^players,Pn), X is M^mtx<<16, Y is M^mty<<16,
    ( P^mo =:= 0 ->
        \+ ( N1 is Pn-1, between(0,N1,I), at(G^playeringame,I) =:= 1, Q is at(G^players,I), Q^mo =\= 0,
             QM is mobj(Q^mo,G), QM^x =:= X, QM^y =:= Y )
    ; PM is mobj(P^mo,G), check_position(PM,X,Y,G),
      BS is G^bodyqueslot,
      ( BS >= 32 -> Old is mobj(at(G^bodyque,BS mod 32),G), remove_mobj(Old,G) ; true ),
      at(G^bodyque,BS mod 32) := PM^id, G^bodyqueslot := BS+1,
      sector_at(X,Y,G,Sec), angle45(M^mtang,A), An is A>>19,
      Sin is G^finesine, Tan is G^finetangent,
      ( An < 4096 -> XA is at(Sin,An+2048), YA is at(Sin,An)
      ; An =:= 4096 -> XA is at(Tan,2048), YA is at(Tan,0)
      ; An =:= 5120 -> XA is at(Tan,3072), YA is at(Tan,1024)
      ; An =:= 6144 -> XA is at(Sin,0), YA is at(Tan,2048)
      ; XA is at(Sin,1024), YA is at(Tan,3072) ),
      spawn_mobj(w(X+20*XA),w(Y+20*YA),Sec^floorheight,mt_tfog,G,Fog),
      CP is at(G^players,G^consoleplayer),
      ( CP^viewz =\= 1 -> start_sound(Fog,sfx_telept,G) ; true ) ).

dm_spawn_player(Pn,G) :- Sel is G^numdmstarts,
    ( Sel < 4 -> fatal("Only ~w deathmatch spots, 4 required",[Sel]) ; true ),
    ( between(1,20,_), I is prandom(G) mod Sel, M is at(G^dmstarts,I), check_spot(Pn,M,G) ->
        M^mttype := Pn+1, spawn_player(M,G)
    ; M is at(G^playerstarts,Pn), spawn_player(M,G) ).

do_reborn(Pn,G) :- G^netgame =:= 0, !, G^gameaction := loadlevel.
do_reborn(Pn,G) :-
    P is at(G^players,Pn), PM is mobj(P^mo,G), PM^player := 0,
    ( G^deathmatch =\= 0 -> dm_spawn_player(Pn,G)
    ; M is at(G^playerstarts,Pn),
      ( check_spot(Pn,M,G) -> spawn_player(M,G)
      ; between(0,3,I), M2 is at(G^playerstarts,I), M2 \== 0, check_spot(Pn,M2,G) ->
            M2^mttype := Pn+1, spawn_player(M2,G), M2^mttype := I+1
      ; spawn_player(M,G) ) ).
