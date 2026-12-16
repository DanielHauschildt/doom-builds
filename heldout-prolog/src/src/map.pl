% Movement, collision, hitscan, sight (spec 05).  "return false" is Prolog failure;
% all state changes are nb_setarg and survive it.
sector_at(X,Y,G,S) :- R is G^rootnode, pis(R,X,Y,S).
pis(ss(S,_,_,_),_,_,S).
pis(node(NX,NY,NDX,NDY,C0,C1,_,_),X,Y,S) :-
    ( node_side(X,Y,NX,NY,NDX,NDY) -> pis(C1,X,Y,S) ; pis(C0,X,Y,S) ).
% succeeds for side 1 (back)
node_side(X,Y,NX,NY,NDX,NDY) :-
    ( NDX =:= 0 -> ( X =< NX -> NDY > 0 ; NDY < 0 )
    ; NDY =:= 0 -> ( Y =< NY -> NDX < 0 ; NDX > 0 )
    ; DX is w(X-NX), DY is w(Y-NY),
      ( (NDY xor NDX xor DX xor DY) < 0 -> (NDY xor DX) < 0
      ; (DY*(NDX>>16))>>16 >= ((NDY>>16)*DX)>>16 ) ).

onlineside(X,Y,L,S) :- ( line_back(X,Y,L) -> S=1 ; S=0 ).
line_back(X,Y,L) :-
    LDX is L^ldx, LDY is L^ldy,
    ( LDX =:= 0 -> ( X =< L^l1x -> LDY > 0 ; LDY < 0 )
    ; LDY =:= 0 -> ( Y =< L^l1y -> LDX < 0 ; LDX > 0 )
    ; DX is w(X-L^l1x), DY is w(Y-L^l1y),
      (DY*(LDX>>16))>>16 >= ((LDY>>16)*DX)>>16 ).

% divline side 0/1
dl_side(X,Y,LX,LY,LDX,LDY,S) :- ( dl_back(X,Y,LX,LY,LDX,LDY) -> S=1 ; S=0 ).
dl_back(X,Y,LX,LY,LDX,LDY) :-
    ( LDX =:= 0 -> ( X =< LX -> LDY > 0 ; LDY < 0 )
    ; LDY =:= 0 -> ( Y =< LY -> LDX < 0 ; LDX > 0 )
    ; DX is w(X-LX), DY is w(Y-LY),
      ( (LDY xor LDX xor DX xor DY) < 0 -> (LDY xor DX) < 0
      ; ((DY>>8)*(LDX>>8))>>16 >= ((LDY>>8)*(DX>>8))>>16 ) ).

% -1 result: predicate box_crosses succeeds
box_crosses(T,B,Lf,R,L) :-
    SL is L^lslope,
    ( SL =:= 0 -> Y is L^l1y, ( T > Y -> B =< Y ; B > Y )
    ; SL =:= 1 -> X is L^l1x, ( R < X -> Lf >= X ; Lf < X )
    ; SL =:= 2 -> ( line_back(Lf,T,L) -> \+ line_back(R,B,L) ; line_back(R,B,L) )
    ; ( line_back(R,T,L) -> \+ line_back(Lf,B,L) ; line_back(Lf,B,L) ) ).

intercept_vector(X2,Y2,DX2,DY2,X1,Y1,DX1,DY1,F) :-
    Den is w(fmul(DY1>>8,DX2)-fmul(DX1>>8,DY2)),
    ( Den =:= 0 -> F=0
    ; Num is w(fmul(w(X1-X2)>>8,DY1)+fmul(w(Y2-Y1)>>8,DX1)), F is fdiv(Num,Den) ).

line_opening(L,G) :-
    ( L^side1 =:= -1 -> G^openrange := 0
    ; F is L^frontsec, B is L^backsec,
      FC is F^ceilingheight, BC is B^ceilingheight, FF is F^floorheight, BF is B^floorheight,
      ( FC < BC -> T=FC ; T=BC ), G^opentop := T,
      ( FF > BF -> O=FF, G^lowfloor := BF ; O=BF, G^lowfloor := FF ),
      G^openbottom := O, G^openrange := w(T-O) ).

% ---- linking ----
block_index(X,Y,G,I) :-
    BX is w(X-G^bmaporgx)>>23, BY is w(Y-G^bmaporgy)>>23,
    BX >= 0, BY >= 0, W is G^bmapwidth, BX < W, BY < G^bmapheight, I is BY*W+BX.

unset_position(T,G) :-
    Fl is T^flags, P is G^pool,
    ( Fl /\ mf_nosector =:= 0 ->
        N is T^snext, Pv is T^sprev,
        ( N =\= 0 -> arg(N,P,NM), NM^sprev := Pv ; true ),
        ( Pv =\= 0 -> arg(Pv,P,PM), PM^snext := N ; S is at(G^sectors,T^secnum), S^thinglist := N )
    ; true ),
    ( Fl /\ mf_noblockmap =:= 0 ->
        BN is T^bnext, BP is T^bprev,
        ( BN =\= 0 -> arg(BN,P,BNM), BNM^bprev := BP ; true ),
        ( BP =\= 0 -> arg(BP,P,BPM), BPM^bnext := BN
        ; block_index(T^x,T^y,G,I) -> at(G^blocklinks,I) := BN ; true )
    ; true ).

set_position(T,G) :- sector_at(T^x,T^y,G,S), set_position(T,S,G).
set_position(T,S,G) :-
    T^secnum := S^sid, Fl is T^flags, Id is T^id,
    ( Fl /\ mf_nosector =:= 0 ->
        H is S^thinglist, T^sprev := 0, T^snext := H,
        ( H =\= 0 -> HM is mobj(H,G), HM^sprev := Id ; true ), S^thinglist := Id
    ; true ),
    ( Fl /\ mf_noblockmap =:= 0 ->
        ( block_index(T^x,T^y,G,I) ->
            BL is G^blocklinks, L is at(BL,I), T^bprev := 0, T^bnext := L,
            ( L =\= 0 -> LM is mobj(L,G), LM^bprev := Id ; true ), at(BL,I) := Id
        ; T^bnext := 0, T^bprev := 0 )
    ; true ).

% ---- position checking ----
tm_init(T,X,Y,G) :-
    R is T^radius,
    G^tmthing := T^id, G^tmflags := T^flags, G^tmx := X, G^tmy := Y,
    G^tmtop := w(Y+R), G^tmbottom := w(Y-R), G^tmright := w(X+R), G^tmleft := w(X-R),
    sector_at(X,Y,G,S),
    G^ceilingline := 0, FH is S^floorheight, G^tmfloorz := FH, G^tmdropoffz := FH, G^tmceilingz := S^ceilingheight,
    G^validcount := G^validcount+1, G^numspechit := 0.

check_position(T,X,Y,G) :-
    tm_init(T,X,Y,G),
    ( T^flags /\ mf_noclip =\= 0 -> true
    ; OX is G^bmaporgx, OY is G^bmaporgy,
      L is G^tmleft-OX, R is G^tmright-OX, B is G^tmbottom-OY, Tp is G^tmtop-OY, MR = 0x200000,
      XL is w(L-MR)>>23, XH is w(R+MR)>>23, YL is w(B-MR)>>23, YH is w(Tp+MR)>>23,
      cp_things(XL,XH,YL,YH,YL,T,X,Y,G),
      XL2 is w(L)>>23, XH2 is w(R)>>23, YL2 is w(B)>>23, YH2 is w(Tp)>>23, VC is G^validcount,
      cp_lines(XL2,XH2,YL2,YH2,YL2,VC,T,G) ).

cp_things(BX,XH,YL,YH,BY,T,X,Y,G) :-
    ( BX > XH -> true
    ; BY > YH -> BX1 is BX+1, cp_things(BX1,XH,YL,YH,YL,T,X,Y,G)
    ; ( cell_head(BX,BY,G,H) -> cp_chain(H,T,X,Y,G) ; true ),
      BY1 is BY+1, cp_things(BX,XH,YL,YH,BY1,T,X,Y,G) ).
cell_head(BX,BY,G,H) :- BX >= 0, BY >= 0, W is G^bmapwidth, BX < W, BY < G^bmapheight, H is at(G^blocklinks,BY*W+BX).

cp_chain(H,T,X,Y,G) :-
    ( H =:= 0 -> true
    ; M is mobj(H,G), pit_check_thing(M,T,X,Y,G), N is M^bnext, cp_chain(N,T,X,Y,G) ).

pit_check_thing(M,T,X,Y,G) :-
    MF is M^flags,
    ( MF /\ 7 =:= 0 -> true
    ; BD is M^radius+T^radius,
      ( abs(w(M^x-X)) >= BD -> true
      ; abs(w(M^y-Y)) >= BD -> true
      ; M^id =:= T^id -> true
      ; TF is T^flags, pit_ct(MF,TF,M,T,G) ) ).
pit_ct(MF,TF,M,T,G) :-
    ( TF /\ mf_skullfly =\= 0 ->
        Inf is at(G^mobjinfo,T^type),
        D is ((prandom(G) mod 8)+1)*Inf^damage,
        damage_mobj(M,T,T,D,G),
        T^flags := T^flags /\ \mf_skullfly, T^momx := 0, T^momy := 0, T^momz := 0,
        set_state(T,Inf^spawnstate,G), fail
    ; TF /\ mf_missile =\= 0 ->
        ( T^z > M^z+M^height -> true
        ; T^z+T^height < M^z -> true
        ; Tg is T^target,
          ( Tg =\= 0, TM is mobj(Tg,G), TT is TM^type, MT is M^type,
            ( TT =:= MT ; TT =:= mt_knight, MT =:= mt_bruiser ; TT =:= mt_bruiser, MT =:= mt_knight ) ->
              ( M^id =:= Tg -> true ; MT =\= mt_player -> fail ; missile_hit(MF,M,T,G) )
          ; missile_hit(MF,M,T,G) ) )
    ; MF /\ mf_special =\= 0 ->
        ( G^tmflags /\ mf_pickup =\= 0 -> touch_special(M,T,G) ; true ),
        MF /\ mf_solid =:= 0
    ; MF /\ mf_solid =:= 0 ).
missile_hit(MF,M,T,G) :-
    ( MF /\ mf_shootable =:= 0 -> MF /\ mf_solid =:= 0
    ; Inf is at(G^mobjinfo,T^type), D is ((prandom(G) mod 8)+1)*Inf^damage,
      ( T^target =:= 0 -> Src=0 ; Src is mobj(T^target,G) ),
      damage_mobj(M,T,Src,D,G), fail ).

cp_lines(BX,XH,YL,YH,BY,VC,T,G) :-
    ( BX > XH -> true
    ; BY > YH -> BX1 is BX+1, cp_lines(BX1,XH,YL,YH,YL,VC,T,G)
    ; ( cell_lines(BX,BY,G,Ls) -> cp_linelist(Ls,VC,T,G) ; true ),
      BY1 is BY+1, cp_lines(BX,XH,YL,YH,BY1,VC,T,G) ).
cell_lines(BX,BY,G,Ls) :- BX >= 0, BY >= 0, W is G^bmapwidth, BX < W, BY < G^bmapheight, Ls is at(G^blockmap,BY*W+BX).

cp_linelist([],_,_,_).
cp_linelist([L|Ls],VC,T,G) :-
    ( L^lvalid =:= VC -> true ; L^lvalid := VC, pit_check_line(L,T,G) ),
    cp_linelist(Ls,VC,T,G).

pit_check_line(L,T,G) :-
    Rt is G^tmright,
    ( Rt =< L^bbl -> true
    ; Lf is G^tmleft, Lf >= L^bbr -> true
    ; Tp is G^tmtop, Tp =< L^bbb -> true
    ; Bt is G^tmbottom, Bt >= L^bbt -> true
    ; Lf2 is G^tmleft, Tp2 is G^tmtop, Bt2 is G^tmbottom,
      \+ box_crosses(Tp2,Bt2,Lf2,Rt,L) -> true
    ; L^backsec \== 0,
      LF is L^lflags,
      ( T^flags /\ mf_missile =:= 0 -> LF /\ 1 =:= 0, ( LF /\ 2 =\= 0 -> T^player =\= 0 ; true ) ; true ),
      line_opening(L,G),
      ( G^opentop < G^tmceilingz -> G^tmceilingz := G^opentop, field_set_line(G,L) ; true ),
      ( G^openbottom > G^tmfloorz -> G^tmfloorz := G^openbottom ; true ),
      ( G^lowfloor < G^tmdropoffz -> G^tmdropoffz := G^lowfloor ; true ),
      ( L^lspecial =\= 0 ->
          N is G^numspechit, at(G^spechit,N) := L^lid, N1 is N+1, G^numspechit := N1,
          ( N1 > 8 -> spechit_overrun(N1,L,G) ; true )
      ; true ) ).
field_set_line(G,L) :- G^ceilingline := L^lid+1.
spechit_overrun(N,L,G) :- A is 0x01C09C98+L^lid*0x3E,
    ( N =:= 9 -> G^tmtop := A ; N =:= 10 -> G^tmbottom := A ; N =:= 11 -> G^tmleft := A ; N =:= 12 -> G^tmright := A
    ; N =:= 13 -> G^crushchange := A ; N =:= 14 -> G^nofit := A ; true ).

try_move(T,X,Y,G) :-
    G^floatok := 0,
    check_position(T,X,Y,G),
    Fl is T^flags,
    ( Fl /\ mf_noclip =:= 0 ->
        Fz is G^tmfloorz, Cz is G^tmceilingz, H is T^height,
        w(Cz-Fz) >= H, G^floatok := 1,
        ( Fl /\ mf_teleport =:= 0 -> w(Cz-T^z) >= H, w(Fz-T^z) =< 0x180000 ; true ),
        ( Fl /\ (mf_dropoff \/ mf_float) =:= 0 -> w(Fz-G^tmdropoffz) =< 0x180000 ; true )
    ; true ),
    unset_position(T,G),
    OX is T^x, OY is T^y,
    T^floorz := G^tmfloorz, T^ceilingz := G^tmceilingz, T^x := X, T^y := Y,
    set_position(T,G),
    ( Fl /\ (mf_teleport \/ mf_noclip) =:= 0 -> cross_specials(T,OX,OY,G) ; true ).
cross_specials(T,OX,OY,G) :-
    O is G^numspechit, N is O-1, G^numspechit := N,
    ( O =:= 0 -> true
    ; O < 0 -> true
    ; L is at(G^lines,at(G^spechit,N)),
      S is onlineside(T^x,T^y,L), OS is onlineside(OX,OY,L),
      ( S =\= OS, L^lspecial =\= 0 -> cross_special_line(L,OS,T,G) ; true ),
      cross_specials(T,OX,OY,G) ).

height_clip(T,G) :-
    ( T^z =:= T^floorz -> On=1 ; On=0 ),
    ( check_position(T,T^x,T^y,G) -> true ; true ),
    Fz is G^tmfloorz, Cz is G^tmceilingz,
    T^floorz := Fz, T^ceilingz := Cz,
    ( On =:= 1 -> T^z := Fz ; T^z+T^height > Cz -> T^z := w(Cz-T^height) ; true ),
    w(Cz-Fz) >= T^height.

teleport_move(T,X,Y,G) :-
    tm_init(T,X,Y,G),
    OX is G^bmaporgx, OY is G^bmaporgy, MR = 0x200000,
    XL is w(G^tmleft-OX-MR)>>23, XH is w(G^tmright-OX+MR)>>23,
    YL is w(G^tmbottom-OY-MR)>>23, YH is w(G^tmtop-OY+MR)>>23,
    stomp_cells(XL,XH,YL,YH,YL,T,X,Y,G),
    unset_position(T,G),
    T^floorz := G^tmfloorz, T^ceilingz := G^tmceilingz, T^x := X, T^y := Y,
    set_position(T,G).
stomp_cells(BX,XH,YL,YH,BY,T,X,Y,G) :-
    ( BX > XH -> true
    ; BY > YH -> BX1 is BX+1, stomp_cells(BX1,XH,YL,YH,YL,T,X,Y,G)
    ; ( cell_head(BX,BY,G,H) -> stomp_chain(H,T,X,Y,G) ; true ),
      BY1 is BY+1, stomp_cells(BX,XH,YL,YH,BY1,T,X,Y,G) ).
stomp_chain(H,T,X,Y,G) :-
    ( H =:= 0 -> true
    ; M is mobj(H,G),
      ( M^flags /\ mf_shootable =:= 0 -> true
      ; BD is M^radius+T^radius,
        ( abs(w(M^x-X)) >= BD -> true ; abs(w(M^y-Y)) >= BD -> true
        ; M^id =:= T^id -> true
        ; T^player =:= 0, G^gamemap =\= 30 -> fail
        ; damage_mobj(M,T,T,10000,G) ) ),
      N is M^bnext, stomp_chain(N,T,X,Y,G) ).

% ---- sliding ----
slide_move(Mo,G) :- slide_retry(1,Mo,G).
slide_retry(3,Mo,G) :- !, stairstep(Mo,G).
slide_retry(N,Mo,G) :-
    MX is Mo^momx, MY is Mo^momy, X is Mo^x, Y is Mo^y, R is Mo^radius,
    ( MX > 0 -> LX is X+R, TX is X-R ; LX is X-R, TX is X+R ),
    ( MY > 0 -> LY is Y+R, TY is Y-R ; LY is Y-R, TY is Y+R ),
    G^bestslidefrac := 0x10001,
    slide_trace(LX,LY,MX,MY,Mo,G), slide_trace(TX,LY,MX,MY,Mo,G), slide_trace(LX,TY,MX,MY,Mo,G),
    BF is G^bestslidefrac,
    ( BF =:= 0x10001 -> stairstep(Mo,G)
    ; B1 is BF-0x800,
      ( B1 > 0, NX is fmul(MX,B1), NY is fmul(MY,B1), \+ try_move(Mo,w(Mo^x+NX),w(Mo^y+NY),G) -> stairstep(Mo,G)
      ; B2 is min(0x10000-(B1+0x800),0x10000),
        ( B2 =< 0 -> true
        ; TMX is fmul(Mo^momx,B2), TMY is fmul(Mo^momy,B2),  % live momentum: the partial move may have teleported
          L is at(G^lines,G^bestslideline), hit_slide_line(L,TMX,TMY,Mo,G,SX,SY),
          Mo^momx := SX, Mo^momy := SY,
          ( try_move(Mo,w(Mo^x+SX),w(Mo^y+SY),G) -> true ; N1 is N+1, slide_retry(N1,Mo,G) ) ) ) ).
stairstep(Mo,G) :-
    ( try_move(Mo,Mo^x,w(Mo^y+Mo^momy),G) -> true ; try_move(Mo,w(Mo^x+Mo^momx),Mo^y,G) -> true ; true ).
slide_trace(X,Y,MX,MY,Mo,G) :- path_traverse(w(X),w(Y),w(X+MX),w(Y+MY),1,G,Is), slide_trav(Is,Mo,G).
slide_trav([],_,_).
slide_trav([F-L|Is],Mo,G) :-
    ( F > 0x10000 -> true
    ; ( L^lflags /\ 4 =:= 0 -> ( line_back(Mo^x,Mo^y,L) -> Blk=0 ; Blk=1 )
      ; line_opening(L,G),
        ( G^openrange < Mo^height -> Blk=1
        ; w(G^opentop-Mo^z) < Mo^height -> Blk=1
        ; w(G^openbottom-Mo^z) > 0x180000 -> Blk=1 ; Blk=0 ) ),
      ( Blk =:= 0 -> slide_trav(Is,Mo,G)
      ; F < G^bestslidefrac -> G^bestslidefrac := F, G^bestslideline := L^lid ; true ) ).
hit_slide_line(L,TMX,TMY,Mo,G,SX,SY) :-
    ( L^lslope =:= 0 -> SX=TMX, SY=0
    ; L^lslope =:= 1 -> SX=0, SY=TMY
    ; LA0 is pta2(0,0,L^ldx,L^ldy,G),
      ( line_back(Mo^x,Mo^y,L) -> LA is u(LA0+0x80000000) ; LA=LA0 ),
      MA is pta2(0,0,TMX,TMY,G), DA0 is u(MA-LA),
      ( DA0 > 0x80000000 -> DA is u(DA0+0x80000000) ; DA=DA0 ),
      ML is approxdist(TMX,TMY), Sin is G^finesine,
      NL is fmul(ML,at(Sin,(DA>>19)+2048)), LF is LA>>19,
      SX is fmul(NL,at(Sin,LF+2048)), SY is fmul(NL,at(Sin,LF)) ).

% ---- path traversal: returns intercepts sorted by frac (stable), as Frac-Line or Frac-m(Mobj) ----
path_traverse(X1a,Y1a,X2a,Y2a,Flags,G,Sorted) :-
    VC is G^validcount+1, G^validcount := VC,
    OX is G^bmaporgx, OY is G^bmaporgy,
    ( w(X1a-OX) /\ 0x7FFFFF =:= 0 -> X1b is w(X1a+65536) ; X1b=X1a ),
    ( w(Y1a-OY) /\ 0x7FFFFF =:= 0 -> Y1b is w(Y1a+65536) ; Y1b=Y1a ),
    TDX is w(X2a-X1b), TDY is w(Y2a-Y1b),
    G^trx := X1b, G^try := Y1b, G^trdx := TDX, G^trdy := TDY,
    X1 is w(X1b-OX), Y1 is w(Y1b-OY), X2 is w(X2a-OX), Y2 is w(Y2a-OY),
    XT1 is X1>>23, YT1 is Y1>>23, XT2 is X2>>23, YT2 is Y2>>23,
    ( XT2 > XT1 -> MXS=1, P1 is 65536-((X1>>7)/\65535), YS is fdiv(w(Y2-Y1),abs(w(X2-X1)))
    ; XT2 < XT1 -> MXS= -1, P1 is (X1>>7)/\65535, YS is fdiv(w(Y2-Y1),abs(w(X2-X1)))
    ; MXS=0, P1=65536, YS=0x1000000 ),
    YI is w((Y1>>7)+fmul(P1,YS)),
    ( YT2 > YT1 -> MYS=1, P2 is 65536-((Y1>>7)/\65535), XS is fdiv(w(X2-X1),abs(w(Y2-Y1)))
    ; YT2 < YT1 -> MYS= -1, P2 is (Y1>>7)/\65535, XS is fdiv(w(X2-X1),abs(w(Y2-Y1)))
    ; MYS=0, P2=65536, XS=0x1000000 ),
    XI is w((X1>>7)+fmul(P2,XS)),
    Tr = tr(X1b,Y1b,TDX,TDY),
    ( TDX =< 0x100000, TDY =< 0x100000, TDX >= -0x100000, TDY >= -0x100000 -> Short=1 ; Short=0 ),
    pt_walk(0,XT1,YT1,XT2,YT2,YI,XI,MXS,MYS,YS,XS,Flags,VC,Short,Tr,0,_,[],Rev,G),
    ( Rev=[] -> Sorted=[] ; Rev=[_] -> Sorted=Rev ; reverse(Rev,L), keysort(L,Sorted) ).

pt_walk(Cnt,MX,MY,XT2,YT2,YI,XI,MXS,MYS,YS,XS,Fl,VC,Sh,Tr,N0,N,A0,A,G) :-
    ( Cnt =:= 64 -> N=N0, A=A0
    ; ( cell_lines(MX,MY,G,Ls) -> add_lines(Ls,VC,Sh,Tr,N0,N1,A0,A1,G) ; N1=N0, A1=A0 ),
      ( Fl =:= 3, cell_head(MX,MY,G,H) -> add_things(H,Tr,N1,N2,A1,A2,G) ; N2=N1, A2=A1 ),
      ( MX =:= XT2, MY =:= YT2 -> N=N2, A=A2
      ; C1 is Cnt+1,
        ( YI>>16 =:= MY -> YI1 is w(YI+YS), MX1 is MX+MXS, pt_walk(C1,MX1,MY,XT2,YT2,YI1,XI,MXS,MYS,YS,XS,Fl,VC,Sh,Tr,N2,N,A2,A,G)
        ; XI>>16 =:= MX -> XI1 is w(XI+XS), MY1 is MY+MYS, pt_walk(C1,MX,MY1,XT2,YT2,YI,XI1,MXS,MYS,YS,XS,Fl,VC,Sh,Tr,N2,N,A2,A,G)
        ; pt_walk(C1,MX,MY,XT2,YT2,YI,XI,MXS,MYS,YS,XS,Fl,VC,Sh,Tr,N2,N,A2,A,G) ) ) ).

add_lines([],_,_,_,N,N,A,A,_).
add_lines([L|Ls],VC,Sh,Tr,N0,N,A0,A,G) :-
    ( L^lvalid =:= VC -> add_lines(Ls,VC,Sh,Tr,N0,N,A0,A,G)
    ; L^lvalid := VC, Tr = tr(TX,TY,TDX,TDY),
      ( Sh =:= 0 -> dl_side(L^l1x,L^l1y,TX,TY,TDX,TDY,S1), dl_side(L^l2x,L^l2y,TX,TY,TDX,TDY,S2)
      ; S1 is onlineside(TX,TY,L), S2 is onlineside(w(TX+TDX),w(TY+TDY),L) ),
      ( S1 =:= S2 -> add_lines(Ls,VC,Sh,Tr,N0,N,A0,A,G)
      ; intercept_vector(TX,TY,TDX,TDY,L^l1x,L^l1y,L^ldx,L^ldy,F),
        ( F < 0 -> add_lines(Ls,VC,Sh,Tr,N0,N,A0,A,G)
        ; ( N0 > 128 -> intercept_overrun(N0,F,1,G) ; true ),
          N1 is N0+1, add_lines(Ls,VC,Sh,Tr,N1,N,[F-L|A0],A,G) ) ) ).

add_things(H,Tr,N0,N,A0,A,G) :-
    ( H =:= 0 -> N=N0, A=A0
    ; M is mobj(H,G), Tr = tr(TX,TY,TDX,TDY), R is M^radius, MX is M^x, MY is M^y,
      ( (TDX xor TDY) > 0 -> Y1 is w(MY+R), Y2 is w(MY-R) ; Y1 is w(MY-R), Y2 is w(MY+R) ),
      X1 is w(MX-R), X2 is w(MX+R), Nx is M^bnext,
      dl_side(X1,Y1,TX,TY,TDX,TDY,S1), dl_side(X2,Y2,TX,TY,TDX,TDY,S2),
      ( S1 =:= S2 -> add_things(Nx,Tr,N0,N,A0,A,G)
      ; intercept_vector(TX,TY,TDX,TDY,X1,Y1,w(X2-X1),w(Y2-Y1),F),
        ( F < 0 -> add_things(Nx,Tr,N0,N,A0,A,G)
        ; ( N0 > 128 -> intercept_overrun(N0,F,0,G) ; true ),
          N1 is N0+1, add_things(Nx,Tr,N1,N,[F-m(M)|A0],A,G) ) ) ).

% spec 05 quirk 7
intercept_overrun(N,Frac,IsLine,G) :- Loc is (N-129)*12,
    ov_write(Loc,Frac,G), L4 is Loc+4, ov_write(L4,IsLine,G), L8 is Loc+8, ov_write(L8,0,G).
ov_write(Loc,V,G) :-
    ( Loc =:= 12 -> G^lowfloor := V ; Loc =:= 16 -> G^openbottom := V ; Loc =:= 20 -> G^opentop := V
    ; Loc =:= 24 -> G^openrange := V ; Loc =:= 160 -> G^bulletslope := V
    ; Loc >= 176, Loc < 216 -> I is (Loc-176)//2, ov_ps(I,V,G), I1 is I+1, ov_ps(I1,V>>16,G)
    ; Loc =:= 220 -> G^bmapwidth := V ; Loc =:= 228 -> G^bmaporgx := V ; Loc =:= 232 -> G^bmaporgy := V
    ; Loc =:= 240 -> G^bmapheight := V ; true ).
ov_ps(I,V,G) :- M is at(G^playerstarts,I//5), V1 is ((V+32768)/\65535)-32768,
    ( M == 0 -> true ; K is (I mod 5)+1, nb_setarg(K,M,V1) ).

% ---- hitscan ----
aim_line_attack(T,Angle,Dist,G,Slope) :-
    A is u(Angle)>>19, Sin is G^finesine, D is Dist>>16,
    X is T^x, Y is T^y, X2 is w(X+D*at(Sin,A+2048)), Y2 is w(Y+D*at(Sin,A)),
    G^shootz := w(T^z+(T^height>>1)+0x80000), G^topslope := 40960, G^bottomslope := -40960,
    G^attackrange := Dist, G^linetarget := 0,
    path_traverse(X,Y,X2,Y2,3,G,Is), aim_trav(Is,T^id,G),
    ( G^linetarget =\= 0 -> Slope is G^aimslope ; Slope=0 ).
aim_trav([],_,_).
aim_trav([F-R|Is],Me,G) :-
    ( F > 0x10000 -> true
    ; R = m(M) ->
        ( M^id =:= Me -> aim_trav(Is,Me,G)
        ; M^flags /\ mf_shootable =:= 0 -> aim_trav(Is,Me,G)
        ; D is fmul(G^attackrange,F), SZ is G^shootz,
          TT is fdiv(w(M^z+M^height-SZ),D),
          ( TT < G^bottomslope -> aim_trav(Is,Me,G)
          ; TB is fdiv(w(M^z-SZ),D),
            ( TB > G^topslope -> aim_trav(Is,Me,G)
            ; G^aimslope := (min(TT,G^topslope)+max(TB,G^bottomslope))//2, G^linetarget := M^id ) ) )
    ; R^lflags /\ 4 =:= 0 -> true
    ; line_opening(R,G), OB is G^openbottom, OT is G^opentop,
      ( OB >= OT -> true
      ; D is fmul(G^attackrange,F), SZ is G^shootz, Fr is R^frontsec, Bk is R^backsec,
        ( Fr^floorheight =\= Bk^floorheight -> S1 is fdiv(w(OB-SZ),D), ( S1 > G^bottomslope -> G^bottomslope := S1 ; true ) ; true ),
        ( Fr^ceilingheight =\= Bk^ceilingheight -> S2 is fdiv(w(OT-SZ),D), ( S2 < G^topslope -> G^topslope := S2 ; true ) ; true ),
        ( G^topslope =< G^bottomslope -> true ; aim_trav(Is,Me,G) ) ) ).

line_attack(T,Angle,Dist,Slope,Dmg,G) :-
    A is u(Angle)>>19, Sin is G^finesine, D is Dist>>16, G^ladamage := Dmg,
    X is T^x, Y is T^y, X2 is w(X+D*at(Sin,A+2048)), Y2 is w(Y+D*at(Sin,A)),
    G^shootz := w(T^z+(T^height>>1)+0x80000), G^attackrange := Dist, G^aimslope := Slope,
    path_traverse(X,Y,X2,Y2,3,G,Is), shoot_trav(Is,T,G).
shoot_trav([],_,_).
shoot_trav([F-R|Is],T,G) :-
    ( F > 0x10000 -> true
    ; R = m(M) ->
        ( M^id =:= T^id -> shoot_trav(Is,T,G)
        ; M^flags /\ mf_shootable =:= 0 -> shoot_trav(Is,T,G)
        ; AR is G^attackrange, D is fmul(AR,F), SZ is G^shootz, AS is G^aimslope,
          ( fdiv(w(M^z+M^height-SZ),D) < AS -> shoot_trav(Is,T,G)
          ; fdiv(w(M^z-SZ),D) > AS -> shoot_trav(Is,T,G)
          ; Fr is F-fdiv(0xA0000,AR), shoot_point(Fr,AR,AS,SZ,G,X,Y,Z), LD is G^ladamage,
            ( M^flags /\ mf_noblood =\= 0 -> spawn_puff(X,Y,Z,G) ; spawn_blood(X,Y,Z,LD,G) ),
            ( LD =\= 0 -> damage_mobj(M,T,T,LD,G) ; true ) ) )
    ; ( R^lspecial =\= 0 -> shoot_special_line(T,R,G) ; true ),
      AR is G^attackrange, SZ is G^shootz, AS is G^aimslope,
      ( R^lflags /\ 4 =\= 0, line_opening(R,G), D is fmul(AR,F), FS is R^frontsec, BS is R^backsec,
        ( FS^floorheight =\= BS^floorheight -> fdiv(w(G^openbottom-SZ),D) =< AS ; true ),
        ( FS^ceilingheight =\= BS^ceilingheight -> fdiv(w(G^opentop-SZ),D) >= AS ; true )
      -> shoot_trav(Is,T,G)
      ; Fr is F-fdiv(0x40000,AR), shoot_point(Fr,AR,AS,SZ,G,X,Y,Z), Sky is G^skyflat, F2 is R^frontsec,
        ( F2^ceilingpic =:= Sky, ( Z > F2^ceilingheight -> true ; B2 is R^backsec, B2 \== 0, B2^ceilingpic =:= Sky ) -> true
        ; spawn_puff(X,Y,Z,G) ) ) ).
shoot_point(Fr,AR,AS,SZ,G,X,Y,Z) :-
    X is w(G^trx+fmul(G^trdx,Fr)), Y is w(G^try+fmul(G^trdy,Fr)), Z is w(SZ+fmul(AS,fmul(Fr,AR))).

% ---- use ----
use_lines(P,G) :-
    Mo is mobj(P^mo,G), A is Mo^angle>>19, Sin is G^finesine, X is Mo^x, Y is Mo^y,
    path_traverse(X,Y,w(X+64*at(Sin,A+2048)),w(Y+64*at(Sin,A)),1,G,Is), use_trav(Is,Mo,G).
use_trav([],_,_).
use_trav([F-L|Is],Mo,G) :-
    ( F > 0x10000 -> true
    ; L^lspecial =:= 0 -> line_opening(L,G),
        ( G^openrange =< 0 -> start_sound(Mo,sfx_noway,G) ; use_trav(Is,Mo,G) )
    ; S is onlineside(Mo^x,Mo^y,L), ( use_special_line(Mo,L,S,G) -> true ; true ) ).

% ---- radius attack ----
radius_attack(Spot,Src,Dmg,G) :-
    D is w(Dmg<<16), X is Spot^x, Y is Spot^y, OX is G^bmaporgx, OY is G^bmaporgy,
    YH is w(Y+D-OY)>>23, YL is w(Y-D-OY)>>23, XH is w(X+D-OX)>>23, XL is w(X-D-OX)>>23,
    rad_cells(YL,YH,XL,XH,XL,Spot,Src,Dmg,G).
rad_cells(BY,YH,XL,XH,BX,Sp,Src,Dmg,G) :-
    ( BY > YH -> true
    ; BX > XH -> BY1 is BY+1, rad_cells(BY1,YH,XL,XH,XL,Sp,Src,Dmg,G)
    ; ( cell_head(BX,BY,G,H) -> rad_chain(H,Sp,Src,Dmg,G) ; true ),
      BX1 is BX+1, rad_cells(BY,YH,XL,XH,BX1,Sp,Src,Dmg,G) ).
rad_chain(H,Sp,Src,Dmg,G) :-
    ( H =:= 0 -> true
    ; M is mobj(H,G),
      ( M^flags /\ mf_shootable =:= 0 -> true
      ; M^type =:= mt_cyborg -> true ; M^type =:= mt_spider -> true
      ; DX is abs(w(M^x-Sp^x)), DY is abs(w(M^y-Sp^y)),
        D is max(0,(max(DX,DY)-M^radius)>>16),
        ( D >= Dmg -> true
        ; check_sight(M,Sp,G) -> Dm is Dmg-D, damage_mobj(M,Sp,Src,Dm,G) ; true ) ),
      N is M^bnext, rad_chain(N,Sp,Src,Dmg,G) ).

% ---- sector height changes; succeeds if something did not fit ----
change_sector(S,Crunch,G) :-
    G^nofit := 0, G^crushchange := Crunch,
    L is S^sbl, R is S^sbr, B is S^sbb, T is S^sbt,
    chg_cells(L,R,B,T,B,G), G^nofit =\= 0.
chg_cells(BX,XH,YL,YH,BY,G) :-
    ( BX > XH -> true
    ; BY > YH -> BX1 is BX+1, chg_cells(BX1,XH,YL,YH,YL,G)
    ; ( cell_head(BX,BY,G,H) -> chg_chain(H,G) ; true ),
      BY1 is BY+1, chg_cells(BX,XH,YL,YH,BY1,G) ).
chg_chain(H,G) :-
    ( H =:= 0 -> true
    ; M is mobj(H,G), pit_change_sector(M,G), N is M^bnext, chg_chain(N,G) ).
pit_change_sector(M,G) :-
    ( height_clip(M,G) -> true
    ; M^health =< 0 -> set_state(M,s_gibs,G), M^flags := M^flags /\ \mf_solid, M^height := 0, M^radius := 0
    ; M^flags /\ mf_dropped =\= 0 -> remove_mobj(M,G)
    ; M^flags /\ mf_shootable =:= 0 -> true
    ; G^nofit := 1,
      ( G^crushchange =\= 0, G^leveltime /\ 3 =:= 0 ->
          damage_mobj(M,0,0,10,G),
          spawn_mobj(M^x,M^y,w(M^z+M^height//2),mt_blood,G,Bl),
          Bl^momx := (prandom(G)-prandom(G))<<12, Bl^momy := (prandom(G)-prandom(G))<<12
      ; true ) ).

% ---- sight ----
check_sight(T1,T2,G) :-
    Pn is T1^secnum*G^numsectors+T2^secnum, WI is (Pn>>5)+1,
    ( WI < G^rejectlen -> (at(G^reject,WI)>>(Pn/\31)) /\ 1 =:= 0 ; true ),
    VC is G^validcount+1, G^validcount := VC,
    SZ is w(T1^z+T1^height-(T1^height>>2)), G^sightzstart := SZ,
    G^topslope := w(T2^z+T2^height-SZ), G^bottomslope := w(T2^z-SZ),
    X is T1^x, Y is T1^y, X2 is T2^x, Y2 is T2^y, DX is w(X2-X), DY is w(Y2-Y),
    R is G^rootnode, cross_bsp(R,X,Y,DX,DY,X2,Y2,VC,SZ,G).

sd_side(X,Y,NX,NY,NDX,NDY,S) :-
    ( NDX =:= 0 -> ( X =:= NX -> S=2 ; X < NX -> ( NDY > 0 -> S=1 ; S=0 ) ; NDY < 0 -> S=1 ; S=0 )
    ; NDY =:= 0 -> ( X =:= NY -> S=2 ; Y =< NY -> ( NDX < 0 -> S=1 ; S=0 ) ; NDX > 0 -> S=1 ; S=0 )
    ; L is w((NDY>>16)*(w(X-NX)>>16)), R is w((w(Y-NY)>>16)*(NDX>>16)),
      ( R < L -> S=0 ; L =:= R -> S=2 ; S=1 ) ).

cross_bsp(ss(_,_,Segs,_),X,Y,DX,DY,X2,Y2,VC,SZ,G) :- functor(Segs,_,N), cross_segs(1,N,Segs,X,Y,DX,DY,X2,Y2,VC,SZ,G).
cross_bsp(node(NX,NY,NDX,NDY,C0,C1,_,_),X,Y,DX,DY,X2,Y2,VC,SZ,G) :-
    sd_side(X,Y,NX,NY,NDX,NDY,S0), ( S0 =:= 1 -> A=C1, B=C0, S=1 ; A=C0, B=C1, S=0 ),
    cross_bsp(A,X,Y,DX,DY,X2,Y2,VC,SZ,G),
    sd_side(X2,Y2,NX,NY,NDX,NDY,S2),
    ( S =:= S2 -> true ; cross_bsp(B,X,Y,DX,DY,X2,Y2,VC,SZ,G) ).

cross_segs(I,N,Segs,X,Y,DX,DY,X2,Y2,VC,SZ,G) :-
    ( I > N -> true
    ; arg(I,Segs,Sg), I1 is I+1, L is Sg^sgline,
      ( L^lvalid =:= VC -> true
      ; L^lvalid := VC, LX is L^l1x, LY is L^l1y,
        sd_side(LX,LY,X,Y,DX,DY,S1), sd_side(L^l2x,L^l2y,X,Y,DX,DY,S2),
        ( S1 =:= S2 -> true
        ; LDX is L^ldx, LDY is L^ldy,
          sd_side(X,Y,LX,LY,LDX,LDY,S3), sd_side(X2,Y2,LX,LY,LDX,LDY,S4),
          ( S3 =:= S4 -> true
          ; L^lflags /\ 4 =\= 0,
            F is Sg^sgfront, B is Sg^sgback,
            FF is F^floorheight, BF is B^floorheight, FC is F^ceilingheight, BC is B^ceilingheight,
            ( FF =:= BF, FC =:= BC -> true
            ; OT is min(FC,BC), OB is max(FF,BF), OB < OT,
              intercept_vector(X,Y,DX,DY,LX,LY,LDX,LDY,Fr),
              ( FF =\= BF -> SB is fdiv(w(OB-SZ),Fr), ( SB > G^bottomslope -> G^bottomslope := SB ; true ) ; true ),
              ( FC =\= BC -> ST is fdiv(w(OT-SZ),Fr), ( ST < G^topslope -> G^topslope := ST ; true ) ; true ),
              G^topslope > G^bottomslope ) ) ) ),
      cross_segs(I1,N,Segs,X,Y,DX,DY,X2,Y2,VC,SZ,G) ).
