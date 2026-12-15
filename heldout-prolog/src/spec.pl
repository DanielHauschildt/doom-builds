% Sector and line specials (spec 08)
next_sector(L,S,O) :- L^lflags /\ 4 =\= 0, F is L^frontsec, ( F^sid =:= S^sid -> O is L^backsec ; O=F ), O \== 0.
neighbours(S,Os) :- N is S^linecount, Ls is S^slines, nbs(1,N,Ls,S,Os).
nbs(I,N,Ls,S,Os) :- ( I > N -> Os=[] ; arg(I,Ls,L), I1 is I+1, ( next_sector(L,S,O) -> Os=[O|R] ; Os=R ), nbs(I1,N,Ls,S,R) ).

lowest_floor(S,V) :- neighbours(S,Os), F is S^floorheight, lf(Os,F,V).
lf([],V,V). lf([O|T],A,V) :- B is min(A,O^floorheight), lf(T,B,V).
highest_floor(S,V) :- neighbours(S,Os), hf(Os,-32768000,V).
hf([],V,V). hf([O|T],A,V) :- B is max(A,O^floorheight), hf(T,B,V).
lowest_ceiling(S,V) :- neighbours(S,Os), lc(Os,0x7FFFFFFF,V).
lc([],V,V). lc([O|T],A,V) :- B is min(A,O^ceilingheight), lc(T,B,V).
highest_ceiling(S,V) :- neighbours(S,Os), hc(Os,0,V).
hc([],V,V). hc([O|T],A,V) :- B is max(A,O^ceilingheight), hc(T,B,V).
min_light(S,M,V) :- neighbours(S,Os), ml(Os,M,V).
ml([],V,V). ml([O|T],A,V) :- B is min(A,O^lightlevel), ml(T,B,V).
next_highest(S,Cur,V) :- neighbours(S,Os), nh(Os,Cur,0,0x7FFFFFFF,V,Cur).
nh([],_,H,Mn,V,Cur) :- ( H =:= 0 -> V=Cur ; V=Mn ).
nh([O|T],Ht,H,Mn,V,Cur) :- F is O^floorheight,
    ( F > Ht -> ( H =:= 21 -> Ht1=F ; H =:= 22 -> fatal("Sector with more than 22 adjoining sectors",[]) ; Ht1=Ht ), H1 is H+1, Mn1 is min(Mn,F), nh(T,Ht1,H1,Mn1,V,Cur)
    ; nh(T,Ht,H,Mn,V,Cur) ).
tagged(Tag,G,S) :- Ss is G^sectors, N is G^numsectors, between(1,N,I), arg(I,Ss,S), S^stag =:= Tag.

% ---- mover core: Res 0 ok, 1 crushed, 2 pastdest ----
move_plane(S,Sp,Dest,Cr,0,-1,G,Res) :- !, H is S^floorheight,
    ( w(H-Sp) < Dest -> S^floorheight := Dest, ( change_sector(S,Cr,G) -> S^floorheight := H, chs(S,Cr,G) ; true ), Res=2
    ; S^floorheight := w(H-Sp), ( change_sector(S,Cr,G) -> S^floorheight := H, chs(S,Cr,G), Res=1 ; Res=0 ) ).
move_plane(S,Sp,Dest,Cr,0,1,G,Res) :- !, H is S^floorheight,
    ( w(H+Sp) > Dest -> S^floorheight := Dest, ( change_sector(S,Cr,G) -> S^floorheight := H, chs(S,Cr,G) ; true ), Res=2
    ; S^floorheight := w(H+Sp), ( change_sector(S,Cr,G) -> ( Cr =:= 1 -> true ; S^floorheight := H, chs(S,Cr,G) ), Res=1 ; Res=0 ) ).
move_plane(S,Sp,Dest,Cr,1,-1,G,Res) :- !, H is S^ceilingheight,
    ( w(H-Sp) < Dest -> S^ceilingheight := Dest, ( change_sector(S,Cr,G) -> S^ceilingheight := H, chs(S,Cr,G) ; true ), Res=2
    ; S^ceilingheight := w(H-Sp), ( change_sector(S,Cr,G) -> ( Cr =:= 1 -> true ; S^ceilingheight := H, chs(S,Cr,G) ), Res=1 ; Res=0 ) ).
move_plane(S,Sp,Dest,Cr,1,1,G,Res) :- !, H is S^ceilingheight,
    ( w(H+Sp) > Dest -> S^ceilingheight := Dest, ( change_sector(S,Cr,G) -> S^ceilingheight := H, chs(S,Cr,G) ; true ), Res=2
    ; S^ceilingheight := w(H+Sp), chs(S,Cr,G), Res=0 ).
move_plane(_,_,_,_,_,_,_,0).
chs(S,Cr,G) :- ( change_sector(S,Cr,G) -> true ; true ).

new_special(K,S,G,T) :- new_thinker(G,T), T^tkind := K, T^tsec := S^sid.
new_mover(K,S,G,T) :- new_special(K,S,G,T), S^specialdata := T^id.
end_mover(T,S) :- S^specialdata := 0, T^tkind := -1.

think(K,T,G) :- S is at(G^sectors,T^tsec), think_(K,T,S,G).
think_(1,D,S,G) :- Dir is D^tdir, t_door(Dir,D,S,G).
think_(2,F,S,G) :-
    move_plane(S,F^tspeed,F^fdest,F^tcrush,0,F^tdir,G,R),
    ( G^leveltime /\ 7 =:= 0 -> start_sound_sec(S,sfx_stnmov,G) ; true ),
    ( R =:= 2 -> Ty is F^ttype, Dir is F^tdir,
        ( ( Dir =:= 1, Ty =:= 11 ; Dir =:= -1, Ty =:= 6 ) -> S^sspecial := F^newspecial, S^floorpic := F^ftexture ; true ),
        end_mover(F,S), start_sound_sec(S,sfx_pstop,G) ; true ).
think_(3,C,S,G) :- ( C^tstasis =:= 1 -> true ; t_ceiling(C^tdir,C,S,G) ).
think_(4,P,S,G) :- ( P^tstasis =:= 1 -> true ; t_plat(P^status,P,S,G) ).
think_(5,L,S,G) :- C is L^count-1, L^count := C,
    ( C =\= 0 -> true
    ; S^lightlevel =:= L^maxlight -> S^lightlevel := L^minlight, L^count := (prandom(G)/\L^mintime)+1
    ; S^lightlevel := L^maxlight, L^count := (prandom(G)/\L^maxtime)+1 ).
think_(6,L,S,_) :- C is L^count-1, L^count := C,
    ( C =\= 0 -> true
    ; S^lightlevel =:= L^minlight -> S^lightlevel := L^maxlight, L^count := L^brighttime
    ; S^lightlevel := L^minlight, L^count := L^darktime ).
think_(7,L,S,_) :- LL is S^lightlevel,
    ( L^tdir =:= -1 -> ( LL-8 =< L^minlight -> L^tdir := 1 ; S^lightlevel := LL-8 )
    ; LL+8 >= L^maxlight -> L^tdir := -1 ; S^lightlevel := LL+8 ).
think_(8,L,S,G) :- C is L^count-1, L^count := C,
    ( C =\= 0 -> true
    ; A is (prandom(G)/\3)*16, ( S^lightlevel-A < L^minlight -> S^lightlevel := L^minlight ; S^lightlevel := L^maxlight-A ), L^count := 4 ).

% ---- doors: 0 normal 1 close30 2 close 3 open 4 raiseIn5 5 blazeRaise 6 blazeOpen 7 blazeClose ----
t_door(0,D,S,G) :- !, C is D^topcount-1, D^topcount := C,
    ( C =\= 0 -> true ; Ty is D^ttype,
      ( Ty =:= 5 -> D^tdir := -1, start_sound_sec(S,sfx_bdcls,G) ; Ty =:= 0 -> D^tdir := -1, start_sound_sec(S,sfx_dorcls,G)
      ; Ty =:= 1 -> D^tdir := 1, start_sound_sec(S,sfx_doropn,G) ; true ) ).
t_door(2,D,S,G) :- !, C is D^topcount-1, D^topcount := C,
    ( C =:= 0, D^ttype =:= 4 -> D^tdir := 1, D^ttype := 0, start_sound_sec(S,sfx_doropn,G) ; true ).
t_door(-1,D,S,G) :- !, move_plane(S,D^tspeed,S^floorheight,0,1,-1,G,R), Ty is D^ttype,
    ( R =:= 2 -> ( ( Ty =:= 5 ; Ty =:= 7 ) -> end_mover(D,S), start_sound_sec(S,sfx_bdcls,G)
                 ; ( Ty =:= 0 ; Ty =:= 2 ) -> end_mover(D,S)
                 ; Ty =:= 1 -> D^tdir := 0, D^topcount := 1050 ; true )
    ; R =:= 1 -> ( ( Ty =:= 7 ; Ty =:= 2 ) -> true ; D^tdir := 1, start_sound_sec(S,sfx_doropn,G) ) ; true ).
t_door(1,D,S,G) :- !, move_plane(S,D^tspeed,D^topheight,0,1,1,G,R), Ty is D^ttype,
    ( R =:= 2 -> ( ( Ty =:= 5 ; Ty =:= 0 ) -> D^tdir := 0, D^topcount := D^topwait
                 ; ( Ty =:= 1 ; Ty =:= 6 ; Ty =:= 3 ) -> end_mover(D,S) ; true ) ; true ).
t_door(_,_,_,_).

do_door_tag(Tag,Ty,G,Rtn) :- R=r(0),
    forall(( tagged(Tag,G,S), S^specialdata =:= 0 ),
      ( nb_setarg(1,R,1), new_mover(1,S,G,D), D^ttype := Ty, D^topwait := 150, D^tspeed := 0x20000,
        ( Ty =:= 1 -> D^topheight := S^ceilingheight ; lowest_ceiling(S,LC), D^topheight := w(LC-0x40000) ),
        ( Ty =:= 7 -> D^tdir := -1, D^tspeed := 0x80000, start_sound_sec(S,sfx_bdcls,G)
        ; ( Ty =:= 2 ; Ty =:= 1 ) -> D^tdir := -1, start_sound_sec(S,sfx_dorcls,G)
        ; ( Ty =:= 5 ; Ty =:= 6 ) -> D^tdir := 1, D^tspeed := 0x80000, ( D^topheight =\= S^ceilingheight -> start_sound_sec(S,sfx_bdopn,G) ; true )
        ; D^tdir := 1, ( D^topheight =\= S^ceilingheight -> start_sound_sec(S,sfx_doropn,G) ; true ) ) )),
    arg(1,R,Rtn).

door_key(26,0,'PD_BLUEK'). door_key(32,0,'PD_BLUEK'). door_key(27,1,'PD_YELLOWK'). door_key(34,1,'PD_YELLOWK'). door_key(28,2,'PD_REDK'). door_key(33,2,'PD_REDK').
has_key(P,K) :- Cs is P^cards, ( at(Cs,K) =\= 0 -> true ; at(Cs,K+3) =\= 0 ).
vertical_door(L,T,G) :-
    Sp is L^lspecial, Pn is T^player,
    ( door_key(Sp,K,Msg), ( Pn =:= 0 -> true ; P is at(G^players,Pn-1), \+ has_key(P,K), P^message := Msg, start_sound(0,sfx_oof,G) ) -> true
    ; Sd is L^lside1, ( Sd == 0 -> fatal("EV_VerticalDoor: one-sided line",[]) ; true ), S is Sd^sidesec, Cur is S^specialdata,
      ( Cur =\= 0, memberchk(Sp,[1,26,27,28,117]) -> D is mobj(Cur,G), reuse_door(D^tkind,D,Pn)
      ; ( ( Sp =:= 117 ; Sp =:= 118 ) -> start_sound_sec(S,sfx_bdopn,G) ; start_sound_sec(S,sfx_doropn,G) ),
        new_mover(1,S,G,D), D^tdir := 1, D^topwait := 150, D^tspeed := 0x20000,
        ( Sp =:= 117 -> D^ttype := 5, D^tspeed := 0x80000
        ; Sp =:= 118 -> D^ttype := 6, D^tspeed := 0x80000, L^lspecial := 0, G^ldirty := 1
        ; memberchk(Sp,[31,32,33,34]) -> D^ttype := 3, L^lspecial := 0, G^ldirty := 1 ; D^ttype := 0 ),
        lowest_ceiling(S,LC), D^topheight := w(LC-0x40000) ) ).
reuse_door(1,D,Pn) :- ( D^tdir =:= -1 -> D^tdir := 1 ; Pn =\= 0 -> D^tdir := -1 ; true ).
reuse_door(2,D,Pn) :- ( D^newspecial =:= -1 -> D^newspecial := 1 ; Pn =\= 0 -> D^newspecial := -1 ; true ).
reuse_door(3,D,Pn) :- ( D^tspeed =:= -1 -> D^tspeed := 1 ; Pn =\= 0 -> D^tspeed := -1 ; true ).
reuse_door(4,D,Pn) :- ( D^wait =:= -1 -> D^wait := 1 ; Pn =\= 0 -> D^wait := -1 ; true ).

% ---- floors: 0 lower 1 lowest 2 turboLower 3 raise 4 toNearest 5 toTexture 6 lowerAndChange 7 +24 8 +24change 9 crush 10 turbo 11 donut 12 +512 ----
do_floor_tag(Tag,Ty,L,G,Rtn) :- R=r(0),
    forall(( tagged(Tag,G,S), S^specialdata =:= 0 ),
      ( nb_setarg(1,R,1), new_mover(2,S,G,F), F^ttype := Ty, F^tspeed := 65536, F^tdir := 1, do_floor(Ty,F,S,L,G) )),
    arg(1,R,Rtn).
do_floor(0,F,S,_,_) :- F^tdir := -1, highest_floor(S,H), F^fdest := H.
do_floor(1,F,S,_,_) :- F^tdir := -1, lowest_floor(S,H), F^fdest := H.
do_floor(2,F,S,_,_) :- F^tdir := -1, F^tspeed := 0x40000, highest_floor(S,H), ( H =\= S^floorheight -> F^fdest := H+0x80000 ; F^fdest := H ).
do_floor(3,F,S,_,_) :- lowest_ceiling(S,H), F^fdest := min(H,S^ceilingheight).
do_floor(9,F,S,_,_) :- F^tcrush := 1, lowest_ceiling(S,H), F^fdest := min(H,S^ceilingheight)-0x80000.
do_floor(10,F,S,_,_) :- F^tspeed := 0x40000, next_highest(S,S^floorheight,H), F^fdest := H.
do_floor(4,F,S,_,_) :- next_highest(S,S^floorheight,H), F^fdest := H.
do_floor(7,F,S,_,_) :- F^fdest := w(S^floorheight+0x180000).
do_floor(12,F,S,_,_) :- F^fdest := w(S^floorheight+0x2000000).
do_floor(8,F,S,L,_) :- F^fdest := w(S^floorheight+0x180000), FS is L^frontsec, S^floorpic := FS^floorpic, S^sspecial := FS^sspecial.
do_floor(5,F,S,_,G) :- N is S^linecount, Ls is S^slines, TH is G^textureheight, short_tex(1,N,Ls,TH,0x7FFFFFFF,M), F^fdest := w(S^floorheight+M).
do_floor(6,F,S,_,G) :- F^tdir := -1, lowest_floor(S,D), F^fdest := D, F^ftexture := S^floorpic, lac(0,S,S,D,F,G).
short_tex(I,N,Ls,TH,M0,M) :- ( I > N -> M=M0 ; arg(I,Ls,L), I1 is I+1,
    ( L^lflags /\ 4 =\= 0 -> A is L^lside0, B is L^lside1, M1 is min(M0,min(at(TH,A^bottomtexture),at(TH,B^bottomtexture))) ; M1=M0 ), short_tex(I1,N,Ls,TH,M1,M) ).
lac_other(L,S0,N) :- A is L^lside0, AS is A^sidesec, AS^sid =:= S0^sid, !, B is L^lside1, N is B^sidesec.
lac_other(L,_,N) :- A is L^lside0, N is A^sidesec.
lac(I,S0,Sec,D,F,G) :-
    ( I >= Sec^linecount -> true
    ; X is S0^sfirst+I,
      ( X >= G^totallines -> true
    ; L is at(G^sharedlines,X), I1 is I+1,
      ( L^lflags /\ 4 =\= 0 -> lac_other(L,S0,N),
          ( N^floorheight =:= D -> F^ftexture := N^floorpic, F^newspecial := N^sspecial ; lac(I1,S0,N,D,F,G) )
      ; lac(I1,S0,Sec,D,F,G) ) ) ).

build_stairs(L,Ty,G,Rtn) :- ( Ty =:= 0 -> Sp=0x4000, Sz=0x80000 ; Sp=0x40000, Sz=0x100000 ), Tag is L^ltag, stairs(0,Tag,Sp,Sz,G,0,Rtn).
stairs(I,Tag,Sp,Sz,G,R0,R) :-
    ( I >= G^numsectors -> R=R0
    ; S is at(G^sectors,I), I1 is I+1,
      ( S^stag =:= Tag, S^specialdata =:= 0 ->
          H is w(S^floorheight+Sz), stair_floor(S,Sp,H,G), Tx is S^floorpic,
          stair_steps(S,H,Tx,Sp,Sz,G,Last), I2 is Last+1, stairs(I2,Tag,Sp,Sz,G,1,R)
      ; stairs(I1,Tag,Sp,Sz,G,R0,R) ) ).
stair_floor(S,Sp,H,G) :- new_mover(2,S,G,F), F^tdir := 1, F^tspeed := Sp, F^fdest := H, F^tcrush := 10.
stair_steps(S,H,Tx,Sp,Sz,G,Last) :- N is S^linecount, Ls is S^slines,
    ( stair_next(1,N,Ls,S,H,Tx,Sz,H1,S1) -> stair_floor(S1,Sp,H1,G), stair_steps(S1,H1,Tx,Sp,Sz,G,Last) ; Last is S^sid ).
stair_next(I,N,Ls,S,H,Tx,Sz,H2,S2) :- I =< N, arg(I,Ls,L), I1 is I+1,
    ( L^lflags /\ 4 =\= 0, F is L^frontsec, F^sid =:= S^sid, T is L^backsec, T^floorpic =:= Tx ->
        H1 is w(H+Sz), ( T^specialdata =:= 0 -> H2=H1, S2=T ; stair_next(I1,N,Ls,S,H1,Tx,Sz,H2,S2) )
    ; stair_next(I1,N,Ls,S,H,Tx,Sz,H2,S2) ).

do_donut(L,G,Rtn) :- R=r(0),
    forall(( tagged(L^ltag,G,S1), S1^specialdata =:= 0 ),
      ( nb_setarg(1,R,1), Ls is S1^slines, arg(1,Ls,L0),
        ( next_sector(L0,S1,S2), N is S2^linecount, L2 is S2^slines, between(1,N,I), arg(I,L2,Lx), B is Lx^backsec, \+ ( B \== 0, B^sid =:= S1^sid ) ->
            ( B == 0 -> true
            ; H is B^floorheight, new_mover(2,S2,G,A), A^ttype := 11, A^tdir := 1, A^tspeed := 0x8000, A^ftexture := B^floorpic, A^fdest := H,
              new_mover(2,S1,G,C), C^ttype := 0, C^tdir := -1, C^tspeed := 0x8000, C^fdest := H )
        ; true ) )),
    arg(1,R,Rtn).

% ---- ceilings: 0 lowerToFloor 1 raiseToHighest 2 lowerAndCrush 3 crushAndRaise 4 fast 5 silent ----
t_ceiling(1,C,S,G) :- !, move_plane(S,C^tspeed,C^topheight,0,1,1,G,R), Ty is C^ttype,
    ( G^leveltime /\ 7 =:= 0, Ty =\= 5 -> start_sound_sec(S,sfx_stnmov,G) ; true ),
    ( R =:= 2 -> ( Ty =:= 1 -> remove_active_ceiling(C,S,G) ; Ty =:= 5 -> start_sound_sec(S,sfx_pstop,G), C^tdir := -1 ; ( Ty =:= 4 ; Ty =:= 3 ) -> C^tdir := -1 ; true ) ; true ).
t_ceiling(-1,C,S,G) :- !, move_plane(S,C^tspeed,C^bottomheight,C^tcrush,1,-1,G,R), Ty is C^ttype,
    ( G^leveltime /\ 7 =:= 0, Ty =\= 5 -> start_sound_sec(S,sfx_stnmov,G) ; true ),
    ( R =:= 2 -> ( Ty =:= 5 -> start_sound_sec(S,sfx_pstop,G), C^tspeed := 65536, C^tdir := 1 ; Ty =:= 3 -> C^tspeed := 65536, C^tdir := 1
                 ; Ty =:= 4 -> C^tdir := 1 ; ( Ty =:= 2 ; Ty =:= 0 ) -> remove_active_ceiling(C,S,G) ; true )
    ; R =:= 1 -> ( ( Ty =:= 5 ; Ty =:= 3 ; Ty =:= 2 ) -> C^tspeed := 0x2000 ; true ) ; true ).
t_ceiling(_,_,_,_).
do_ceiling(L,Ty,G,Rtn) :- R=r(0), Tag is L^ltag,
    ( Ty >= 3 -> forall(( between(0,29,I), Id is at(G^activeceilings,I), Id =\= 0 ), ( C0 is mobj(Id,G),
        ( C0^ttag =:= Tag, C0^tdir =:= 0 -> C0^tdir := C0^olddir, C0^tstasis := 0 ; true ) )) ; true ),
    forall(( tagged(Tag,G,S), S^specialdata =:= 0 ),
      ( nb_setarg(1,R,1), new_mover(3,S,G,C), C^tspeed := 65536, C^tdir := -1, Fh is S^floorheight, Ch is S^ceilingheight,
        ( Ty =:= 4 -> C^tcrush := 1, C^topheight := Ch, C^bottomheight := Fh+0x80000, C^tspeed := 0x20000
        ; ( Ty =:= 5 ; Ty =:= 3 ) -> C^tcrush := 1, C^topheight := Ch, C^bottomheight := Fh+0x80000
        ; Ty =:= 2 -> C^bottomheight := Fh+0x80000
        ; Ty =:= 0 -> C^bottomheight := Fh
        ; highest_ceiling(S,H), C^topheight := H, C^tdir := 1 ),
        C^ttag := S^stag, C^ttype := Ty, AC is G^activeceilings,
        ( between(0,29,K), at(AC,K) =:= 0 -> at(AC,K) := C^id ; true ) )),
    arg(1,R,Rtn).
remove_active_ceiling(C,S,G) :- AC is G^activeceilings, ( between(0,29,K), at(AC,K) =:= C^id -> at(AC,K) := 0, end_mover(C,S) ; true ).
crush_stop(L,G,Rtn) :- R=r(0), Tag is L^ltag,
    forall(( between(0,29,I), Id is at(G^activeceilings,I), Id =\= 0, C is mobj(Id,G), C^ttag =:= Tag, C^tdir =\= 0 ),
      ( C^olddir := C^tdir, C^tstasis := 1, C^tdir := 0, nb_setarg(1,R,1) )), arg(1,R,Rtn).

% ---- plats: 0 perpetual 1 downWaitUpStay 2 raiseAndChange 3 raiseToNearestAndChange 4 blazeDWUS; status 0 up 1 down 2 waiting 3 stasis ----
t_plat(0,P,S,G) :- !, Cr is P^tcrush, move_plane(S,P^tspeed,P^high,Cr,0,1,G,R), Ty is P^ttype,
    ( ( Ty =:= 2 ; Ty =:= 3 ), G^leveltime /\ 7 =:= 0 -> start_sound_sec(S,sfx_stnmov,G) ; true ),
    ( R =:= 1, Cr =:= 0 -> P^count := P^wait, P^status := 1, start_sound_sec(S,sfx_pstart,G)
    ; R =:= 2 -> P^count := P^wait, P^status := 2, start_sound_sec(S,sfx_pstop,G), ( Ty =\= 0 -> remove_active_plat(P,S,G) ; true ) ; true ).
t_plat(1,P,S,G) :- !, move_plane(S,P^tspeed,P^low,0,0,-1,G,R),
    ( R =:= 2 -> P^count := P^wait, P^status := 2, start_sound_sec(S,sfx_pstop,G) ; true ).
t_plat(2,P,S,G) :- !, C is P^count-1, P^count := C,
    ( C =:= 0 -> ( S^floorheight =:= P^low -> P^status := 0 ; P^status := 1 ), start_sound_sec(S,sfx_pstart,G) ; true ).
t_plat(_,_,_,_).
do_plat(L,Ty,Amt,G,Rtn) :- R=r(0), Tag is L^ltag, AP is G^activeplats,
    ( Ty =:= 0 -> forall(( between(0,29,I), Id is at(AP,I), Id =\= 0 ), ( P0 is mobj(Id,G),
        ( P0^ttag =:= Tag, P0^status =:= 3 -> P0^status := P0^oldstatus, P0^tstasis := 0 ; true ) )) ; true ),
    forall(( tagged(Tag,G,S), S^specialdata =:= 0 ),
      ( nb_setarg(1,R,1), new_mover(4,S,G,P), P^ttype := Ty, P^ttag := Tag, Fh is S^floorheight, do_plat_(Ty,P,S,Fh,Amt,L,G),
        ( between(0,29,K), at(AP,K) =:= 0 -> at(AP,K) := P^id ; fatal("no more plats!",[]) ) )),
    arg(1,R,Rtn).
do_plat_(3,P,S,Fh,_,L,G) :- P^tspeed := 0x8000, Sd is L^lside0, FS is Sd^sidesec, S^floorpic := FS^floorpic, next_highest(S,Fh,H), P^high := H, S^sspecial := 0, start_sound_sec(S,sfx_stnmov,G).
do_plat_(2,P,S,Fh,Amt,L,G) :- P^tspeed := 0x8000, Sd is L^lside0, FS is Sd^sidesec, S^floorpic := FS^floorpic, P^high := Fh+Amt*65536, start_sound_sec(S,sfx_stnmov,G).
do_plat_(1,P,S,Fh,_,_,G) :- P^tspeed := 0x40000, lowest_floor(S,Lo), P^low := min(Lo,Fh), P^high := Fh, P^wait := 105, P^status := 1, start_sound_sec(S,sfx_pstart,G).
do_plat_(4,P,S,Fh,_,_,G) :- P^tspeed := 0x80000, lowest_floor(S,Lo), P^low := min(Lo,Fh), P^high := Fh, P^wait := 105, P^status := 1, start_sound_sec(S,sfx_pstart,G).
do_plat_(0,P,S,Fh,_,_,G) :- P^tspeed := 65536, lowest_floor(S,Lo), P^low := min(Lo,Fh), highest_floor(S,Hi), P^high := max(Hi,Fh), P^wait := 105, P^status := prandom(G)/\1, start_sound_sec(S,sfx_pstart,G).
remove_active_plat(P,S,G) :- AP is G^activeplats, ( between(0,29,K), at(AP,K) =:= P^id -> at(AP,K) := 0, end_mover(P,S) ; fatal("can't find plat!",[]) ).
stop_plat(L,G) :- Tag is L^ltag,
    forall(( between(0,29,I), Id is at(G^activeplats,I), Id =\= 0, P is mobj(Id,G), P^status =\= 3, P^ttag =:= Tag ),
      ( P^oldstatus := P^status, P^status := 3, P^tstasis := 1 )).

% ---- lights ----
spawn_flash(S,G) :- S^sspecial := 0, new_special(5,S,G,L), LL is S^lightlevel, L^maxlight := LL, min_light(S,LL,M), L^minlight := M, L^maxtime := 64, L^mintime := 7, L^count := (prandom(G)/\64)+1.
spawn_strobe(S,Dark,Sync,G) :- new_special(6,S,G,L), LL is S^lightlevel, L^darktime := Dark, L^brighttime := 5, L^maxlight := LL,
    min_light(S,LL,M), ( M =:= LL -> L^minlight := 0 ; L^minlight := M ), S^sspecial := 0, ( Sync =:= 1 -> L^count := 1 ; L^count := (prandom(G)/\7)+1 ).
spawn_glow(S,G) :- new_special(7,S,G,L), LL is S^lightlevel, min_light(S,LL,M), L^minlight := M, L^maxlight := LL, L^tdir := -1, S^sspecial := 0.
spawn_flicker(S,G) :- S^sspecial := 0, new_special(8,S,G,L), LL is S^lightlevel, L^maxlight := LL, min_light(S,LL,M), L^minlight := M+16, L^count := 4.
light_on(Tag,B0,G) :- Br=b(B0), forall(tagged(Tag,G,S), ( arg(1,Br,B),
    ( B =:= 0 -> neighbours(S,Os), maxl(Os,0,B1), nb_setarg(1,Br,B1) ; B1=B ), S^lightlevel := B1 )).
maxl([],V,V). maxl([O|T],A,V) :- B is max(A,O^lightlevel), maxl(T,B,V).
lights_off(Tag,G) :- forall(tagged(Tag,G,S), ( min_light(S,S^lightlevel,M), S^lightlevel := M )).

spawn_specials(G) :-
    G^leveltimer := 0, G^scrollers := 0, N is G^numsectors, ss_(0,N,G),
    findall(I,( NL is G^numlines, between(1,NL,I), arg(I,G^lines,L), L^lspecial =:= 48 ),Is),
    length(Is,K), ( K > 64 -> fatal("Too many scrolling wall linedefs!",[]) ; true ), G^scrollers := Is,
    AC is G^activeceilings, fill(AC,30,0), AP is G^activeplats, fill(AP,30,0),
    Bs is G^buttons, forall(between(1,16,I),( arg(I,Bs,B), clear_button(B) )).
clear_button(B) :- B^btline := 0, B^btwhere := 0, B^bttexture := 0, B^bttimer := 0.
ss_(I,N,G) :- ( I >= N -> true ; S is at(G^sectors,I), Sp is S^sspecial, ( Sp =:= 0 -> true ; ss1(Sp,S,G) -> true ; true ), I1 is I+1, ss_(I1,N,G) ).
ss1(1,S,G) :- spawn_flash(S,G).
ss1(2,S,G) :- spawn_strobe(S,15,0,G).
ss1(3,S,G) :- spawn_strobe(S,35,0,G).
ss1(4,S,G) :- spawn_strobe(S,15,0,G), S^sspecial := 4.
ss1(8,S,G) :- spawn_glow(S,G).
ss1(9,_,G) :- G^totalsecret := G^totalsecret+1.
ss1(10,S,G) :- new_mover(1,S,G,D), S^sspecial := 0, D^tspeed := 0x20000, D^topcount := 1050.
ss1(12,S,G) :- spawn_strobe(S,35,1,G).
ss1(13,S,G) :- spawn_strobe(S,15,1,G).
ss1(14,S,G) :- new_mover(1,S,G,D), S^sspecial := 0, D^tdir := 2, D^ttype := 4, D^tspeed := 0x20000, lowest_ceiling(S,LC), D^topheight := w(LC-0x40000), D^topwait := 150, D^topcount := 10500.
ss1(17,S,G) :- spawn_flicker(S,G).

player_in_special_sector(P,M,S,G) :-
    ( M^z =\= S^floorheight -> true
    ; Sp is S^sspecial, Pw is P^powers, Iron is at(Pw,3), LT is G^leveltime/\31,
      ( Sp =:= 5 -> ( Iron =:= 0, LT =:= 0 -> damage_mobj(M,0,0,10,G) ; true )
      ; Sp =:= 7 -> ( Iron =:= 0, LT =:= 0 -> damage_mobj(M,0,0,5,G) ; true )
      ; ( Sp =:= 16 ; Sp =:= 4 ) -> ( ( Iron =:= 0 -> true ; prandom(G) < 5 ), LT =:= 0 -> damage_mobj(M,0,0,20,G) ; true )
      ; Sp =:= 9 -> P^secretcount := P^secretcount+1, S^sspecial := 0
      ; Sp =:= 11 -> P^cheats := P^cheats /\ \2, ( LT =:= 0 -> damage_mobj(M,0,0,20,G) ; true ), ( P^phealth =< 10 -> exit_level(G) ; true )
      ; fatal("P_PlayerInSpecialSector: unknown special ~w",[Sp]) ) ).

exit_level(G) :- G^secretexit := 0, G^gameaction := completed.
secret_exit(G) :- ( G^gamemode =:= 2, \+ check_lump('MAP31',_) -> G^secretexit := 0 ; G^secretexit := 1 ), G^gameaction := completed.

% ---- line special dispatch ----
% walk(Number, clears(1)/repeat(0), Action)
walk(2,1,door(3)). walk(3,1,door(2)). walk(4,1,door(0)). walk(5,1,floor(3)). walk(6,1,ceil(4)). walk(8,1,stairs(0)).
walk(10,1,plat(1)). walk(12,1,light(0)). walk(13,1,light(255)). walk(16,1,door(1)). walk(17,1,strobe). walk(19,1,floor(0)).
walk(22,1,plat(3)). walk(25,1,ceil(3)). walk(30,1,floor(5)). walk(35,1,light(35)). walk(36,1,floor(2)). walk(37,1,floor(6)).
walk(38,1,floor(1)). walk(39,1,tele). walk(40,1,ceilfloor). walk(44,1,ceil(2)). walk(52,0,exit). walk(53,1,plat(0)). walk(54,1,stopplat).
walk(56,1,floor(9)). walk(57,1,crushstop). walk(58,1,floor(7)). walk(59,1,floor(8)). walk(100,1,stairs(1)). walk(104,1,lightsoff).
walk(108,1,door(5)). walk(109,1,door(6)). walk(110,1,door(7)). walk(119,1,floor(4)). walk(121,1,plat(4)). walk(124,0,secret).
walk(125,1,montele). walk(130,1,floor(10)). walk(141,1,ceil(5)).
walk(72,0,ceil(2)). walk(73,0,ceil(3)). walk(74,0,crushstop). walk(75,0,door(2)). walk(76,0,door(1)). walk(77,0,ceil(4)). walk(79,0,light(35)).
walk(80,0,light(0)). walk(81,0,light(255)). walk(82,0,floor(1)). walk(83,0,floor(0)). walk(84,0,floor(6)). walk(86,0,door(3)). walk(87,0,plat(0)).
walk(88,0,plat(1)). walk(89,0,stopplat). walk(90,0,door(0)). walk(91,0,floor(3)). walk(92,0,floor(7)). walk(93,0,floor(8)). walk(94,0,floor(9)).
walk(95,0,plat(3)). walk(96,0,floor(5)). walk(97,0,tele). walk(98,0,floor(2)). walk(105,0,door(5)). walk(106,0,door(6)). walk(107,0,door(7)).
walk(120,0,plat(4)). walk(126,0,montele). walk(128,0,floor(4)). walk(129,0,floor(10)).
% use(Number, again, Action)
use(7,0,stairs(0)). use(9,0,donut). use(14,0,plat(2,32)). use(15,0,plat(2,24)). use(18,0,floor(4)). use(20,0,plat(3)). use(21,0,plat(1)).
use(23,0,floor(1)). use(29,0,door(0)). use(41,0,ceil(0)). use(49,0,ceil(3)). use(50,0,door(2)). use(55,0,floor(9)). use(71,0,floor(2)).
use(101,0,floor(3)). use(102,0,floor(0)). use(103,0,door(3)). use(111,0,door(5)). use(112,0,door(6)). use(113,0,door(7)). use(122,0,plat(4)).
use(127,0,stairs(1)). use(131,0,floor(10)). use(133,0,lock(0,'PD_BLUEO')). use(135,0,lock(2,'PD_REDO')). use(137,0,lock(1,'PD_YELLOWO')). use(140,0,floor(12)).
use(42,1,door(2)). use(43,1,ceil(0)). use(45,1,floor(0)). use(60,1,floor(1)). use(61,1,door(3)). use(62,1,plat(1)). use(63,1,door(0)).
use(64,1,floor(3)). use(65,1,floor(9)). use(66,1,plat(2,24)). use(67,1,plat(2,32)). use(68,1,plat(3)). use(69,1,floor(4)). use(70,1,floor(2)).
use(114,1,door(5)). use(115,1,door(6)). use(116,1,door(7)). use(123,1,plat(4)). use(132,1,floor(10)).
use(99,1,lock(0,'PD_BLUEO')). use(134,1,lock(2,'PD_REDO')). use(136,1,lock(1,'PD_YELLOWO')).

ev(door(T),L,_,_,G,R) :- do_door_tag(L^ltag,T,G,R).
ev(floor(T),L,_,_,G,R) :- do_floor_tag(L^ltag,T,L,G,R).
ev(ceil(T),L,_,_,G,R) :- do_ceiling(L,T,G,R).
ev(plat(T),L,_,_,G,R) :- do_plat(L,T,0,G,R).
ev(plat(T,A),L,_,_,G,R) :- do_plat(L,T,A,G,R).
ev(stairs(T),L,_,_,G,R) :- build_stairs(L,T,G,R).
ev(donut,L,_,_,G,R) :- do_donut(L,G,R).
ev(light(B),L,_,_,G,1) :- light_on(L^ltag,B,G).
ev(strobe,L,_,_,G,1) :- forall(( tagged(L^ltag,G,S), S^specialdata =:= 0 ), spawn_strobe(S,35,0,G)).
ev(lightsoff,L,_,_,G,1) :- lights_off(L^ltag,G).
ev(stopplat,L,_,_,G,1) :- stop_plat(L,G).
ev(crushstop,L,_,_,G,R) :- crush_stop(L,G,R).
ev(ceilfloor,L,_,_,G,1) :- do_ceiling(L,1,G,_), do_floor_tag(L^ltag,1,L,G,_).
ev(tele,L,T,Sd,G,R) :- ( teleport(L,Sd,T,G) -> R=1 ; R=0 ).
ev(montele,L,T,Sd,G,R) :- ( teleport(L,Sd,T,G) -> R=1 ; R=0 ).
ev(exit,_,_,_,G,1) :- exit_level(G).
ev(secret,_,_,_,G,1) :- secret_exit(G).
ev(lock(K,Msg),L,T,_,G,R) :- Pn is T^player,
    ( Pn =:= 0 -> R=0 ; P is at(G^players,Pn-1), ( has_key(P,K) -> do_door_tag(L^ltag,6,G,R) ; P^message := Msg, start_sound(0,sfx_oof,G), R=0 ) ).

cross_special_line(L,Side,T,G) :-
    Sp is L^lspecial,
    ( T^player =:= 0, ( memberchk(T^type,[mt_rocket,mt_plasma,mt_bfg,mt_troopshot,mt_headshot,mt_bruisershot]) -> true ; \+ memberchk(Sp,[39,97,125,126,4,10,88]) ) -> true
    ; walk(Sp,Once,A) ->
        ( A == montele, T^player =\= 0 -> true
        ; ev(A,L,T,Side,G,_), ( Once =:= 1 -> L^lspecial := 0, G^ldirty := 1 ; true ) )
    ; true ).

use_special_line(T,L,Side,G) :-
    Sp is L^lspecial,
    ( Side =\= 0 -> Sp =:= 124 ; true ),
    ( T^player =:= 0 -> L^lflags /\ 32 =:= 0, memberchk(Sp,[1,32,33,34]) ; true ),
    ( memberchk(Sp,[1,26,27,28,31,32,33,34,117,118]) -> vertical_door(L,T,G)
    ; use(Sp,Ag,A) -> ev(A,L,T,0,G,R), ( R =\= 0 -> change_switch(L,Ag,G) ; true )
    ; Sp =:= 11 -> change_switch(L,0,G), exit_level(G)
    ; Sp =:= 51 -> change_switch(L,0,G), secret_exit(G)
    ; Sp =:= 138 -> light_on(L^ltag,255,G), change_switch(L,1,G)
    ; Sp =:= 139 -> light_on(L^ltag,35,G), change_switch(L,1,G)
    ; true ).

shoot_special_line(T,L,G) :-
    Sp is L^lspecial,
    ( T^player =:= 0, Sp =\= 46 -> true
    ; Sp =:= 24 -> do_floor_tag(L^ltag,3,L,G,_), change_switch(L,0,G)
    ; Sp =:= 46 -> do_door_tag(L^ltag,3,G,_), change_switch(L,1,G)
    ; Sp =:= 47 -> do_plat(L,3,0,G,_), change_switch(L,0,G) ; true ).

% ---- switches and buttons ----
change_switch(L,Again,G) :-
    G^ldirty := 1,
    ( Again =:= 0 -> L^lspecial := 0, G^ldirty := 1 ; true ),
    Sd is L^lside0, T is Sd^toptexture, M is Sd^midtexture, B is Sd^bottomtexture,
    ( sw_find(G^switchlist,T,M,B,W,Old,New) ->
        B0 is at(G^buttons,0), ( B0^bttimer =\= 0 -> BL is at(G^lines,B0^btline), FS is BL^frontsec, start_sound_sec(FS,sfx_swtchn,G) ; start_sound(0,sfx_swtchn,G) ),
        ( W =:= 0 -> Sd^toptexture := New ; W =:= 1 -> Sd^midtexture := New ; Sd^bottomtexture := New ),
        ( Again =:= 1 -> start_button(L,W,Old,G) ; true )
    ; true ).
sw_find([A-B|R],T,M,Bt,W,Old,New) :-
    ( A =:= T -> W=0, Old=A, New=B ; A =:= M -> W=1, Old=A, New=B ; A =:= Bt -> W=2, Old=A, New=B
    ; sw_find(R,T,M,Bt,W,Old,New) ).
start_button(L,W,Old,G) :- Bs is G^buttons, Li is L^lid,
    ( between(1,16,I), arg(I,Bs,B), B^bttimer =\= 0, B^btline =:= Li -> true
    ; between(1,16,I), arg(I,Bs,B), B^bttimer =:= 0 -> B^btline := Li, B^btwhere := W, B^bttexture := Old, B^bttimer := 35
    ; fatal("P_StartButton: no button slots left!",[]) ).

update_specials(G) :-
    ( G^leveltimer =\= 0 -> C is G^leveltimecount-1, G^leveltimecount := C, ( C =:= 0 -> exit_level(G) ; true ) ; true ),
    ( G^nodraw =:= 0 -> animate(G) ; true ),
    scroll(G^scrollers,G),
    Bs is G^buttons, buttons(1,Bs,G).
scroll([],_).
scroll([I|T],G) :- arg(I,G^lines,L), ( L^lspecial =:= 48 -> Sd is L^lside0, Sd^textureoffset := w(Sd^textureoffset+65536), G^ldirty := 1 ; true ), scroll(T,G).
buttons(I,Bs,G) :-
    ( I > 16 -> true
    ; arg(I,Bs,B), T is B^bttimer,
      ( T =:= 0 -> true
      ; T1 is T-1, B^bttimer := T1,
        ( T1 =:= 0 -> G^ldirty := 1, L is at(G^lines,B^btline), Sd is L^lside0, W is B^btwhere,
            ( W =:= 0 -> Sd^toptexture := B^bttexture ; W =:= 1 -> Sd^midtexture := B^bttexture ; Sd^bottomtexture := B^bttexture ),
            ( I < 16 -> arg(I+1,Bs,B2), OX is B2^bttimer ; OX=0 ), start_sound_xy(OX,0,sfx_swtchn,G), clear_button(B) ; true ) ),
      I1 is I+1, buttons(I1,Bs,G) ).
animate(G) :- LT is G^leveltime, forall(member(an(Tex,Base,Num,Sp),G^anims),
    ( E is Base+Num-1, ( Tex == true -> A is G^textrans ; A is G^flattrans ),
      forall(between(Base,E,I),( P is Base+((LT//Sp+I) mod Num), at(A,I) := P )) )).

% ---- teleport ----
teleport(L,Side,T,G) :-
    T^flags /\ mf_missile =:= 0, Side =\= 1,
    ( tagged(L^ltag,G,S), live_mobj(G,M), M^type =:= mt_teleportman, M^secnum =:= S^sid -> true ),
    OX is T^x, OY is T^y, OZ is T^z, MX is M^x, MY is M^y,
    teleport_move(T,MX,MY,G),
    ( G^gameversion =\= 8 -> T^z := T^floorz ; true ),
    Pn is T^player, ( Pn =\= 0 -> P is at(G^players,Pn-1), P^viewz := w(T^z+P^viewheight) ; true ),
    spawn_mobj(OX,OY,OZ,mt_tfog,G,F1), start_sound(F1,sfx_telept,G),
    An is M^angle>>19, Sin is G^finesine,
    spawn_mobj(w(MX+20*at(Sin,An+2048)),w(MY+20*at(Sin,An)),T^z,mt_tfog,G,F2), start_sound(F2,sfx_telept,G),
    ( Pn =\= 0 -> T^reactiontime := 18 ; true ),
    T^angle := M^angle, T^momx := 0, T^momy := 0, T^momz := 0.
