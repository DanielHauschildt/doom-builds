% Software renderer (spec 09).  R = persistent rend record, F = per-frame record.
:- rec(frame,[fplanes,fnplanes,fsegs,fnsegs,fsprites,fnspr,fsolid,fopen,ffloor,fceil,fsky]).
:- rec(vp,[vph,vppic,vplight,vpminx,vpmaxx,vptop,vpbot]).
:- rec(ds,[dx1,dx2,dscale1,dscale2,dsstep,dsil,dbsil,dtsil,dtopc,dbotc,dmask,dseg]).
:- rec(vs,[vx1,vx2,vgx,vgy,vgz,vgzt,vsf,vscale,vxis,vtm,vpatch,vcm,vmf]).
% constants of one wall range
:- rec(wk,[wkstop,wkscstep,wktopstep,wkbotstep,wkct,wkcb,wkft,wkfb,wkmc,wkmf,wkca,wkdist,wkoff,wklights,wktex,
   wkmidt,wkmidm,wktopt,wktopm,wkbott,wkbotm,wkphs,wkpls,wkmask,wkmb,wkcc,wkfc,wkftab,wkxtova,wkfbuf,wkvh,wkcol,wkcy,wkdet]).

render_view(G) :-
    R is G^rend, P is at(G^players,G^displayplayer), M is mobj(P^mo,G),
    VA is M^angle, R^vx := M^x, R^vy := M^y, R^vz := P^viewz, R^vangle := VA, R^xlight := P^extralight,
    FT is R^ft, R^vsin := at(FT,4096+(VA>>19)), R^vcos := at(FT,6144+(VA>>19)), R^fixedcm := P^fixedcolormap,
    R^vcount := R^vcount+1,
    VW is R^viewwidth, VH is R^rviewh, CC is R^cclip, FC is R^fclip, clearclip(1,VW,VH,CC,FC),
    newrec(frame,F), F^fplanes :== [], F^fsegs :== [], F^fsprites :== [], Z0=[(-1000000)-(-1),VW-1000000], F^fsolid :== Z0, SkyT is R^skynum, F^fsky := SkyT,
    Root is G^rootnode, bsp(Root,G,R,F),
    draw_planes(G,R,F),
    draw_masked(G,R,F,P,M).
clearclip(I,N,VH,CC,FC) :- ( I > N -> true ; nb_setarg(I,CC,-1), nb_setarg(I,FC,VH), I1 is I+1, clearclip(I1,N,VH,CC,FC) ).

% ---- BSP ----
bsp(N,G,R,F) :- ( N=node(_,_,_,_,_,_,_,_) -> bsp_node(N,G,R,F) ; subsector(N,G,R,F) ).
bsp_node(N,G,R,F) :-
    X is R^vx, Y is R^vy,
    ( node_side(X,Y,N) -> B is N^nb0, C1 is N^child1, C2 is N^child0 ; B is N^nb1, C1 is N^child0, C2 is N^child1 ),
    bsp(C1,G,R,F),
    ( check_bbox(B,R,F) -> bsp(C2,G,R,F) ; true ).
% succeeds when the point is on the back side (R_PointOnSide = 1)
node_side(X,Y,N) :- NX is N^nx, NY is N^ny, DX is N^ndx, DY is N^ndy, back_side(X,Y,NX,NY,DX,DY).
back_side(X,Y,LX,LY,LDX,LDY) :-
    ( LDX =:= 0 -> ( X =< LX -> LDY > 0 ; LDY < 0 )
    ; LDY =:= 0 -> ( Y =< LY -> LDX < 0 ; LDX > 0 )
    ; DX is w(X-LX), DY is w(Y-LY),
      ( (LDY xor LDX xor DX xor DY) < 0 -> (LDY xor DX) < 0
      ; A is fmul(LDY>>16,DX), B is fmul(DY,LDX>>16), B >= A ) ).

check_bbox(bb(T,B,L,Rt),R,F) :-
    X is R^vx, Y is R^vy,
    ( X =< L -> BX=0 ; X < Rt -> BX=1 ; BX=2 ), ( Y >= T -> BY=0 ; Y > B -> BY=1 ; BY=2 ),
    bbcorner(BY,BX,T,B,L,Rt,X1,Y1,X2,Y2),
    ( X1 == inside -> true
    ; TT is R^tantoa, ptat(X,Y,X1,Y1,TT,A1), ptat(X,Y,X2,Y2,TT,A2), VA is R^vangle, Span is u(A1-A2),
      ( Span >= 0x80000000 -> true
      ; Clip is R^clipangle, B1 is u(A1-VA), B2 is u(A2-VA), clip_angles(B1,B2,Span,Clip,C1,C2),
        VT is R^vatox, I1 is at(VT,((C1+0x40000000)/\0xFFFFFFFF)>>19), I2 is at(VT,((C2+0x40000000)/\0xFFFFFFFF)>>19),
        I1 =\= I2, S2 is I2-1, Sol is F^fsolid, not_covered(Sol,I1,S2) ) ).
not_covered([F-L|T],A,B) :- ( L < B -> not_covered(T,A,B) ; \+ ( A >= F, B =< L ) ).
clip_angles(A1,A2,Span,Clip,C1,C2) :-
    Cl2 is 2*Clip, T1 is u(A1+Clip), ( T1 > Cl2 -> T1-Cl2 < Span, C1=Clip ; C1=A1 ),
    T2 is u(Clip-A2), ( T2 > Cl2 -> T2-Cl2 < Span, C2 is u(-Clip) ; C2=A2 ).
% checkcoord table: indices 0 top 1 bottom 2 left 3 right
bbcorner(0,0,T,B,L,R,R,T,L,B). bbcorner(0,1,T,_,L,R,R,T,L,T). bbcorner(0,2,T,B,L,R,R,B,L,T).
bbcorner(1,0,T,B,L,_,L,T,L,B). bbcorner(1,1,_,_,_,_,inside,0,0,0). bbcorner(1,2,T,B,_,R,R,B,R,T).
bbcorner(2,0,T,B,L,R,L,T,R,B). bbcorner(2,1,_,B,L,R,L,B,R,B). bbcorner(2,2,T,B,L,R,L,B,R,T).

subsector(S,G,R,F) :-
    Sec is S^sssector, VZ is R^vz, FH is Sec^floorheight, CH is Sec^ceilingheight, LL is Sec^lightlevel, Sky is G^skyflat, CP is Sec^ceilingpic,
    ( FH < VZ -> FP is Sec^floorpic, find_plane(FH,FP,LL,Sky,R,F,P1), F^ffloor :== P1 ; F^ffloor :== 0 ),
    ( ( CH > VZ ; CP =:= Sky ) -> find_plane(CH,CP,LL,Sky,R,F,P2), F^fceil :== P2 ; F^fceil :== 0 ),
    ( Sec^srvalid =:= R^vcount -> true ; Sec^srvalid := R^vcount, light_row(LL,0,R,Lts), Th is Sec^thinglist, add_sprites(Th,Lts,G,R,F) ),
    N is S^sscount, Segs is S^sssegs, add_lines(1,N,Segs,Sec,G,R,F).
light_row(LL,D,R,Row) :- N is max(0,min(15,(LL>>4)+R^xlight+D)), Row is at(R^scalelight,N).
add_sprites(Id,Lts,G,R,F) :- ( Id =:= 0 -> true ; T is mobj(Id,G), project_sprite(T,Lts,G,R,F), Nx is T^snext, add_sprites(Nx,Lts,G,R,F) ).
add_lines(I,N,Segs,Sec,G,R,F) :- ( I > N -> true ; arg(I,Segs,Sg), add_line(Sg,Sec,G,R,F), I1 is I+1, add_lines(I1,N,Segs,Sec,G,R,F) ).

add_line(Sg,Fs,G,R,F) :-
    Vx is R^vx, Vy is R^vy, TT is R^tantoa, ptat(Vx,Vy,Sg^sg1x,Sg^sg1y,TT,A1), ptat(Vx,Vy,Sg^sg2x,Sg^sg2y,TT,A2), Span is u(A1-A2),
    ( Span >= 0x80000000 -> true
    ; VA is R^vangle, Clip is R^clipangle, B1 is u(A1-VA), B2 is u(A2-VA),
      ( clip_angles(B1,B2,Span,Clip,C1,C2) ->
          VT is R^vatox, X1 is at(VT,((C1+0x40000000)/\0xFFFFFFFF)>>19), X2 is at(VT,((C2+0x40000000)/\0xFFFFFFFF)>>19),
          ( X1 =:= X2 -> true
          ; Bs is Sg^sgback, X3 is X2-1, line_kind(Bs,Fs,Sg,K),
            ( K =:= 0 -> true
            ; K =:= 1 -> Sol is F^fsolid, clip_pass(Sol,X1,X3,s(Sg,Fs,Bs,A1),G,R,F)
            ; Sol is F^fsolid, clip_solid(Sol,X1,X3,s(Sg,Fs,Bs,A1),G,R,F,Sol2), F^fsolid :== Sol2 ) )
      ; true ) ).
line_kind(Bs,Fs,Sg,K) :-
    ( Bs == 0 -> K=2
    ; BC is Bs^ceilingheight, BF is Bs^floorheight, FC is Fs^ceilingheight, FF is Fs^floorheight,
      ( BC =< FF -> K=2 ; BF >= FC -> K=2 ; BC =\= FC -> K=1 ; BF =\= FF -> K=1
      ; Bs^ceilingpic =:= Fs^ceilingpic, Bs^floorpic =:= Fs^floorpic, Bs^lightlevel =:= Fs^lightlevel, Sd is Sg^sgside, Sd^midtexture =:= 0 -> K=0 ; K=1 ) ).

clip_solid([SF-SL|T],A,B,S,G,R,F,Out) :-
    ( SL < A-1 -> Out=[SF-SL|O2], clip_solid(T,A,B,S,G,R,F,O2)
    ; A < SF, B < SF-1 -> store_wall(A,B,S,G,R,F), Out=[A-B,SF-SL|T]
    ; ( A < SF -> E is SF-1, store_wall(A,E,S,G,R,F), SF1=A ; SF1=SF ),
      ( B =< SL -> Out=[SF1-SL|T] ; solid_gap(T,SL,SF1,B,S,G,R,F,Out) ) ).
solid_gap(L,Last,SF,B,S,G,R,F,Out) :- L=[NF-NL|T], A is Last+1,
    ( B >= NF-1 -> E is NF-1, store_wall(A,E,S,G,R,F), ( B =< NL -> Out=[SF-NL|T] ; solid_gap(T,NL,SF,B,S,G,R,F,Out) )
    ; store_wall(A,B,S,G,R,F), Out=[SF-B|L] ).
clip_pass([SF-SL|T],A,B,S,G,R,F) :-
    ( SL < A-1 -> clip_pass(T,A,B,S,G,R,F)
    ; A < SF, B < SF-1 -> store_wall(A,B,S,G,R,F)
    ; ( A < SF -> E is SF-1, store_wall(A,E,S,G,R,F) ; true ), ( B =< SL -> true ; pass_gap(T,SL,B,S,G,R,F) ) ).
pass_gap([NF-NL|T],Last,B,S,G,R,F) :- A is Last+1,
    ( B >= NF-1 -> E is NF-1, store_wall(A,E,S,G,R,F), ( B =< NL -> true ; pass_gap(T,NL,B,S,G,R,F) ) ; store_wall(A,B,S,G,R,F) ).

% ---- planes ----
find_plane(H0,Pic,L0,Sky,R,F,P) :-
    ( Pic =:= Sky -> H=0, L=0 ; H=H0, L=L0 ), Ps is F^fplanes,
    ( plane_match(Ps,H,Pic,L,0,P0), P0 \== 0 -> P=P0
    ; N is F^fnplanes, ( N >= 128 -> fatal("R_FindPlane: no more visplanes",[]) ; true ),
      new_plane(H,Pic,L,320,-1,R,F,P) ).
% list is newest first; the original returns the oldest match
plane_match([],_,_,_,P,P).
plane_match([Q|T],H,Pic,L,P0,P) :- ( Q^vph =:= H, Q^vppic =:= Pic, Q^vplight =:= L -> plane_match(T,H,Pic,L,Q,P) ; plane_match(T,H,Pic,L,P0,P) ).
new_plane(H,Pic,L,Mn,Mx,R,F,P) :- T0 is R^top255, duplicate_term(T0,Top), B0 is R^bot0, duplicate_term(B0,Bot),
    P=vp(H,Pic,L,Mn,Mx,Top,Bot), Ps is F^fplanes, F^fplanes :== [P|Ps], F^fnplanes := F^fnplanes+1.
check_plane(P,St,Sp,R,F,P2) :-
    Mn is P^vpminx, Mx is P^vpmaxx,
    ( St < Mn -> IL=Mn, UL=St ; UL=Mn, IL=St ), ( Sp > Mx -> IH=Mx, UH=Sp ; UH=Mx, IH=Sp ),
    Top is P^vptop,
    ( all_free(IL,IH,Top) -> P^vpminx := UL, P^vpmaxx := UH, P2=P
    ; new_plane(P^vph,P^vppic,P^vplight,St,Sp,R,F,P2) ).
all_free(X,E,T) :- ( X > E -> true ; I is X+2, arg(I,T,255), X1 is X+1, all_free(X1,E,T) ).

% ---- walls ----
scale_from_angle(VisA,R,NA,Dist,Sc) :-
    FT is R^ft, A is u(0x40000000+VisA-R^vangle)>>19, B is u(0x40000000+VisA-NA)>>19,
    Num is fmul(R^projection,at(FT,4096+B))<<R^detail, Den is fmul(Dist,at(FT,4096+A)),
    ( Den > Num>>16 -> fdiv(Num,Den,S), Sc is max(256,min(S,0x400000)) ; Sc=0x400000 ).

point_to_dist(X,Y,R,D) :- A is abs(w(X-R^vx)), B is abs(w(Y-R^vy)), ( B > A -> DX=B, DY=A ; DX=A, DY=B ),
    ( DX =:= 0 -> D=0 ; fdiv(DY,DX,Q), FT is R^ft, TA is at(R^tantoa,Q>>5), An is ((TA+0x40000000)/\0xFFFFFFFF)>>19, fdiv(DX,at(FT,4096+An),D) ).

store_wall(A,B,_,_,_,_) :- A > B, !.
store_wall(A,B,s(Sg,Fs,Bs,Ang1),G,R,F) :-
    NSeg is F^fnsegs,
    ( NSeg >= 256 -> true
    ; Sd is Sg^sgside, Ln is Sg^sgline, Fl is Ln^lflags, Ln^lflags := Fl \/ 256,
      NA is u(Sg^sgangle+0x40000000), OA0 is abs(w(NA-Ang1)), OA is min(OA0,0x40000000),
      point_to_dist(Sg^sg1x,Sg^sg1y,R,Hyp), FT is R^ft, DA is (0x40000000-OA)>>19, Dist is fmul(Hyp,at(FT,4096+DA)),
      VA is R^vangle, XV is R^xtova,
      scale_from_angle(u(VA+at(XV,A)),R,NA,Dist,Sc1),
      ( B > A -> scale_from_angle(u(VA+at(XV,B)),R,NA,Dist,Sc2), Step is (Sc2-Sc1)//(B-A) ; Sc2=Sc1, Step=0 ),
      VZ is R^vz, FCH is Fs^ceilingheight, FFH is Fs^floorheight, WT0 is FCH-VZ, WB is FFH-VZ, TH is G^textureheight, TTr is G^textrans, Row is Sd^rowoffset,
      DS=ds(A,B,Sc1,Sc2,Step,0,0,0,0,0,0,Sg),
      Sky is G^skyflat, W is A+0,
      ( Bs == 0 ->
          WT=WT0, MT is Sd^midtexture, MidT is at(TTr,MT), TopT=0, BotT=0, TopM=0, BotM=0, MkF0=1, MkC0=1, Mask=0, MBase=0, WHi=0, WLo=0,
          ( Fl /\ 16 =\= 0 -> MidM is w(FFH+at(TH,MT)-VZ+Row) ; MidM is w(WT0+Row) ),
          VHt is R^rviewh, DS^dsil := 3, DS^dtopc := VHt, DS^dbotc := -1, DS^dbsil := 0x7FFFFFFF, DS^dtsil := -0x80000000, HasB=0, Msk=0
      ; HasB=1, MidT=0, MidM=0, BCH is Bs^ceilingheight, BFH is Bs^floorheight,
        ( FFH > BFH -> S1=1, BS1=FFH ; BFH > VZ -> S1=1, BS1=0x7FFFFFFF ; S1=0, BS1=0 ),
        ( FCH < BCH -> S2=2, TS1=FCH ; BCH < VZ -> S2=2, TS1= -0x80000000 ; S2=0, TS1=0 ),
        ( BCH =< FFH -> DS^dbotc := -1, DS^dbsil := 0x7FFFFFFF, S3=1 ; DS^dbotc := none, DS^dbsil := BS1, S3=S1 ),
        ( BFH >= FCH -> VHt is R^rviewh, DS^dtopc := VHt, DS^dtsil := -0x80000000, S4=2 ; DS^dtopc := none, DS^dtsil := TS1, S4=S2 ),
        DS^dsil := S3+S4,
        WHi is BCH-VZ, WLo is BFH-VZ,
        ( Fs^ceilingpic =:= Sky, Bs^ceilingpic =:= Sky -> WT=WHi ; WT=WT0 ),
        ( ( BCH =< FFH ; BFH >= FCH ) -> MkF0=1, MkC0=1
        ; LL1 is Fs^lightlevel, LL2 is Bs^lightlevel,
          ( ( WLo =\= WB ; Bs^floorpic =\= Fs^floorpic ; LL1 =\= LL2 ) -> MkF0=1 ; MkF0=0 ),
          ( ( WHi =\= WT ; Bs^ceilingpic =\= Fs^ceilingpic ; LL1 =\= LL2 ) -> MkC0=1 ; MkC0=0 ) ),
        ( WHi < WT -> TT0 is Sd^toptexture, TopT is at(TTr,TT0), ( Fl /\ 8 =\= 0 -> TopM is w(WT+Row) ; TopM is w(BCH+at(TH,TT0)-VZ+Row) ) ; TopT=0, TopM=0 ),
        ( WLo > WB -> BotT is at(TTr,Sd^bottomtexture), ( Fl /\ 16 =\= 0 -> BotM is w(WT+Row) ; BotM is w(WLo+Row) ) ; BotT=0, BotM=0 ),
        ( Sd^midtexture =\= 0 -> Msk=1, Len is B-A+1, functor(Mask,m,Len), allmax(Len,Mask), MBase=A, DS^dmask :== Mask, F^fopen := F^fopen+Len ; Msk=0, Mask=0, MBase=0 ) ),
      ( MidT \/ TopT \/ BotT \/ Msk =\= 0 ->
          Tex=1, D1 is u(NA-Ang1), ( D1 > 0x80000000 -> D2 is u(-D1) ; D2=D1 ), D3 is min(D2,0x40000000),
          Of0 is fmul(Hyp,at(FT,4096+(D3>>19))), ( D1 < 0x80000000 -> Of1 is -Of0 ; Of1=Of0 ), Off is w(Of1+Sd^textureoffset+Sg^sgoffset),
          CA is u(0x40000000+VA-NA),
          FCM is R^fixedcm,
          ( FCM =:= 0 -> ( Sg^sg1y =:= Sg^sg2y -> Adj= -1 ; Sg^sg1x =:= Sg^sg2x -> Adj=1 ; Adj=0 ), light_row(Fs^lightlevel,Adj,R,Lts)
          ; CMx is at(R^cmaps,FCM), Lts=CMx )
      ; Tex=0, Off=0, CA=0, Lts=0 ),
      ( FFH >= VZ -> MkF=0 ; MkF=MkF0 ),
      ( FCH =< VZ, Fs^ceilingpic =\= Sky -> MkC=0 ; MkC=MkC0 ),
      CYF is R^centeryfrac>>4,
      WT4 is WT>>4, WB4 is WB>>4,
      TStep is -fmul(Step,WT4), TFr is w(CYF-fmul(WT4,Sc1)), BStep is -fmul(Step,WB4), BFr is w(CYF-fmul(WB4,Sc1)),
      WH4 is WHi>>4, WL4 is WLo>>4,
      ( HasB =:= 1, WH4 < WT4 -> PH is w(CYF-fmul(WH4,Sc1)), PHS is -fmul(Step,WH4) ; PH=0, PHS=0 ),
      ( HasB =:= 1, WL4 > WB4 -> PL is w(CYF-fmul(WL4,Sc1)), PLS is -fmul(Step,WL4) ; PL=0, PLS=0 ),
      ( MkC =:= 1 -> CP0 is F^fceil, check_plane(CP0,A,B,R,F,CP), F^fceil :== CP, CT is CP^vptop, CB is CP^vpbot ; CT=0, CB=0 ),
      ( MkF =:= 1 -> FP0 is F^ffloor, check_plane(FP0,A,B,R,F,FP), F^ffloor :== FP, FTp is FP^vptop, FB0 is FP^vpbot ; FTp=0, FB0=0 ),
      TC is R^texcols, CC is R^cclip, FC is R^fclip, FBuf is R^fb, VH is R^rviewh, Col is R^colbase, CY is R^centery, Det is R^detail,
      ( MidT =\= 0 -> MTx is at(TC,MidT) ; MTx=0 ), ( TopT =\= 0 -> TTx is at(TC,TopT) ; TTx=0 ), ( BotT =\= 0 -> BTx is at(TC,BotT) ; BTx=0 ),
      K=wk(B,Step,TStep,BStep,CT,CB,FTp,FB0,MkC,MkF,CA,Dist,Off,Lts,Tex,MTx,MidM,TTx,TopM,BTx,BotM,PHS,PLS,Mask,MBase,CC,FC,FT,XV,FBuf,VH,Col,CY,Det),
      ( MidT =\= 0 -> seg_mid(A,Sc1,TFr,BFr,K) ; seg_two(A,Sc1,TFr,BFr,PH,PL,K) ),
      Sil is DS^dsil, Len2 is B-A+1,
      ( ( Sil /\ 2 =\= 0 ; Msk =:= 1 ), DS^dtopc == none -> functor(CA1,c,Len2), copy_clip(1,Len2,W,CC,CA1), DS^dtopc :== CA1, F^fopen := F^fopen+Len2 ; true ),
      ( ( Sil /\ 1 =\= 0 ; Msk =:= 1 ), DS^dbotc == none -> functor(CA2,c,Len2), copy_clip(1,Len2,W,FC,CA2), DS^dbotc :== CA2, F^fopen := F^fopen+Len2 ; true ),
      ( Msk =:= 1 -> ( Sil /\ 2 =:= 0 -> DS^dtsil := -0x80000000 ; true ), ( Sil /\ 1 =:= 0 -> DS^dbsil := 0x7FFFFFFF ; true ), DS^dsil := 3 ; true ),
      Segs is F^fsegs, F^fsegs :== [DS|Segs], F^fnsegs := NSeg+1 ).
allmax(N,T) :- ( N =:= 0 -> true ; arg(N,T,32767), N1 is N-1, allmax(N1,T) ).
copy_clip(I,N,Off,S,T) :- ( I > N -> true ; J is I+Off, arg(J,S,V), arg(I,T,V), I1 is I+1, copy_clip(I1,N,Off,S,T) ).

% one-sided walls
seg_mid(X,Sc,TF,BF,K) :-
    ( X > K^wkstop -> true
    ; X1 is X+1, CC is K^wkcc, FC is K^wkfc, arg(X1,CC,C), arg(X1,FC,Fl),
      YL is max((TF+4095)>>12,C+1), YH is min(BF>>12,Fl-1), XI is X+2,
      ( K^wkmc =:= 1 -> T is C+1, B is min(YL-1,Fl-1), ( T =< B -> CT is K^wkct, CB is K^wkcb, nb_setarg(XI,CT,T), nb_setarg(XI,CB,B) ; true ) ; true ),
      ( K^wkmf =:= 1 -> T2 is max(YH+1,C+1), B2 is Fl-1, ( T2 =< B2 -> FTp is K^wkft, FB is K^wkfb, nb_setarg(XI,FTp,T2), nb_setarg(XI,FB,B2) ; true ) ; true ),
      ( YL =< YH ->
          tex_col(X1,K,TCol), light_for(K^wklights,Sc,CM), IS is 0xFFFFFFFF//Sc, MTx is K^wkmidt, MidM is K^wkmidm,
          wall_col(MTx,TCol,YL,YH,MidM,IS,X,CM,K) ; true ),
      VH is K^wkvh, nb_setarg(X1,CC,VH), nb_setarg(X1,FC,-1),
      Sc2 is Sc+K^wkscstep, TF2 is w(TF+K^wktopstep), BF2 is w(BF+K^wkbotstep), seg_mid(X1,Sc2,TF2,BF2,K) ).
tex_col(X1,K,TCol) :- XV is K^wkxtova, arg(X1,XV,XA), A is u(K^wkca+XA)>>19, TCol is w(K^wkoff-fmul(at(K^wkftab,A),K^wkdist))>>16.
light_for(L,Sc,CM) :- ( functor(L,l,_) -> I is min(Sc>>12,47)+1, arg(I,L,CM) ; CM=L ).

seg_two(X,Sc,TF,BF,PH,PL,K) :-
    ( X > K^wkstop -> true
    ; X1 is X+1, CC is K^wkcc, FC is K^wkfc, arg(X1,CC,C), arg(X1,FC,Fl),
      YL is max((TF+4095)>>12,C+1), YH is min(BF>>12,Fl-1), XI is X+2,
      ( K^wkmc =:= 1 -> T is C+1, B is min(YL-1,Fl-1), ( T =< B -> CT is K^wkct, CB is K^wkcb, nb_setarg(XI,CT,T), nb_setarg(XI,CB,B) ; true ) ; true ),
      ( K^wkmf =:= 1 -> T2 is max(YH+1,C+1), B2 is Fl-1, ( T2 =< B2 -> FTp is K^wkft, FB is K^wkfb, nb_setarg(XI,FTp,T2), nb_setarg(XI,FB,B2) ; true ) ; true ),
      ( K^wktex =:= 1 -> tex_col(X1,K,TCol), light_for(K^wklights,Sc,CM), IS is 0xFFFFFFFF//Sc ; TCol=0, CM=0, IS=0 ),
      TTx is K^wktopt,
      ( TTx \== 0 -> Mid is min(PH>>12,Fl-1), PH2 is w(PH+K^wkphs),
          ( Mid >= YL -> TopM is K^wktopm, wall_col(TTx,TCol,YL,Mid,TopM,IS,X,CM,K), C2=Mid ; C2 is YL-1 ), nb_setarg(X1,CC,C2)
      ; PH2=PH, ( K^wkmc =:= 1 -> C2 is YL-1, nb_setarg(X1,CC,C2) ; C2=C ) ),
      BTx is K^wkbott,
      ( BTx \== 0 -> Mid2 is max((PL+4095)>>12,C2+1), PL2 is w(PL+K^wkpls),
          ( Mid2 =< YH -> BotM is K^wkbotm, wall_col(BTx,TCol,Mid2,YH,BotM,IS,X,CM,K), nb_setarg(X1,FC,Mid2) ; F2 is YH+1, nb_setarg(X1,FC,F2) )
      ; PL2=PL, ( K^wkmf =:= 1 -> F2 is YH+1, nb_setarg(X1,FC,F2) ; true ) ),
      Mk is K^wkmask, ( Mk \== 0 -> MI is X-K^wkmb+1, MV is ((TCol+32768)/\0xFFFF)-32768, nb_setarg(MI,Mk,MV) ; true ),
      Sc2 is Sc+K^wkscstep, TF2 is w(TF+K^wktopstep), BF2 is w(BF+K^wkbotstep), seg_two(X1,Sc2,TF2,BF2,PH2,PL2,K) ).

wall_col(tx(Mask,Cols),TCol,YL,YH,TM,IS,X,CM,K) :-
    C is (TCol/\Mask)+1, arg(C,Cols,tc(Buf,Pos)), N is YH-YL+1, Fr is TM+(YL-K^wkcy)*IS, FB is K^wkfbuf,
    ( K^wkdet =:= 0 -> I is K^wkcol+YL*320+X, dcol(N,I,Fr,IS,Buf,Pos,CM,FB)
    ; I is K^wkcol+YL*320+2*X, dcol(N,I,Fr,IS,Buf,Pos,CM,FB), I2 is I+1, dcol(N,I2,Fr,IS,Buf,Pos,CM,FB) ).
% the inner loop: one vertical run of texels through a colormap
dcol(N,I,Fr,St,Src,P,CM,FB) :-
    ( N > 0 -> T is P+((Fr>>16)/\127), arg(T,Src,V), arg(V,CM,C), nb_setarg(I,FB,C),
        N1 is N-1, I1 is I+320, F1 is Fr+St, dcol(N1,I1,F1,St,Src,P,CM,FB) ; true ).

% ---- flats and sky ----
draw_planes(G,R,F) :-
    ( F^fnplanes > 128 -> N is F^fnplanes, fatal("R_DrawPlanes: visplane overflow (~w)",[N]) ; true ),
    ( F^fopen > 20480 -> N2 is F^fopen, fatal("R_DrawPlanes: opening overflow (~w)",[N2]) ; true ),
    Ps0 is F^fplanes, reverse(Ps0,Ps), Sky is G^skyflat, newarr(200,0,SS), planes(Ps,Sky,SS,G,R).
planes([],_,_,_,_).
planes([P|T],Sky,SS,G,R) :-
    Mn is P^vpminx, Mx is P^vpmaxx,
    ( Mn > Mx -> true
    ; Top is P^vptop, Bot is P^vpbot, Pic is P^vppic,
      ( Pic =:= Sky ->
          Tx is at(R^texcols,R^skynum), CM is at(R^cmaps,0), IS is R^pspiscale>>R^detail, sky_cols(Mn,Mx,Top,Bot,Tx,CM,IS,R)
      ; Fl is at(R^flats,at(G^flattrans,Pic)), PH is abs(P^vph-R^vz), L is max(0,min(15,(P^vplight>>4)+R^xlight)), FCM is R^fixedcm,
        ( FCM =:= 0 -> ZL is at(R^zlight,L) ; ZL is at(R^cmaps,FCM) ),
        I1 is Mx+3, nb_setarg(I1,Top,255), I0 is Mn+1, nb_setarg(I0,Top,255),
        VA is R^vangle, FT is R^ft, An is u(VA-0x40000000)>>19, CXF is R^centerxfrac, fdiv(at(FT,6144+An),CXF,BX), fdiv(at(FT,4096+An),CXF,BY0), BY is -BY0,
        VX is R^vx, VY is R^vy, YS is R^yslope, DSc is R^distscale, XV is R^xtova, FB is R^fb, CB is R^colbase, Det is R^detail,
        Q=q(PH,BX,BY,ZL,Fl,VA,FT,VX,VY,YS,DSc,XV,FB,CB,Det), arg(I0,Bot,B0), E is Mx+1, plane_cols(Mn,E,255,B0,Top,Bot,SS,Q) ) ),
    planes(T,Sky,SS,G,R).
sky_cols(X,E,Top,Bot,Tx,CM,IS,R) :-
    ( X > E -> true
    ; I is X+2, arg(I,Top,YL), arg(I,Bot,YH),
      ( YL =< YH -> A is u(R^vangle+at(R^xtova,X))>>22, Tx=tx(Mask,Cols), C is (A/\Mask)+1, arg(C,Cols,tc(Buf,Pos)),
          Fr is 0x640000+(YL-R^centery)*IS, N is YH-YL+1, FB is R^fb,
          ( R^detail =:= 0 -> J is R^colbase+YL*320+X, dcol(N,J,Fr,IS,Buf,Pos,CM,FB)
          ; J is R^colbase+YL*320+2*X, dcol(N,J,Fr,IS,Buf,Pos,CM,FB), J2 is J+1, dcol(N,J2,Fr,IS,Buf,Pos,CM,FB) ) ; true ),
      X1 is X+1, sky_cols(X1,E,Top,Bot,Tx,CM,IS,R) ).
plane_cols(X,E,T1,B1,Top,Bot,SS,Q) :-
    ( X > E -> true
    ; I is X+2, arg(I,Top,T2), arg(I,Bot,B2), XP is X-1,
      spans_a(T1,B1,T2,XP,SS,Q,T1a), spans_b(B1,B2,T1a,XP,SS,Q), open_a(T2,B2,T1,X,SS,T2a), open_b(B2,B1,T2a,X,SS),
      X1 is X+1, plane_cols(X1,E,T2,B2,Top,Bot,SS,Q) ).
spans_a(T1,B1,T2,X,SS,Q,T) :- ( T1 < T2, T1 =< B1 -> Y1 is T1+1, arg(Y1,SS,S), map_plane(T1,S,X,Q), spans_a(Y1,B1,T2,X,SS,Q,T) ; T=T1 ).
spans_b(B1,B2,T1,X,SS,Q) :- ( B1 > B2, B1 >= T1 -> Y1 is B1+1, arg(Y1,SS,S), map_plane(B1,S,X,Q), B is B1-1, spans_b(B,B2,T1,X,SS,Q) ; true ).
% note: the third and fourth loops compare with the values left by the first two
open_a(T2,B2,T1,X,SS,T) :- ( T2 < T1, T2 =< B2 -> Y1 is T2+1, nb_setarg(Y1,SS,X), open_a(Y1,B2,T1,X,SS,T) ; T=T2 ).
open_b(B2,B1,T2,X,SS) :- ( B2 > B1, B2 >= T2 -> Y1 is B2+1, nb_setarg(Y1,SS,X), B is B2-1, open_b(B,B1,T2,X,SS) ; true ).
map_plane(Y,X1,X2,q(PH,BX,BY,ZL,Fl,VA,FT,VX,VY,YS,DSc,XV,FB,CB,Det)) :-
    Dist is fmul(PH,at(YS,Y)), XS is fmul(Dist,BX), YSt is fmul(Dist,BY), Len is fmul(Dist,at(DSc,X1)), A is ((VA+at(XV,X1))/\0xFFFFFFFF)>>19,
    XF is w(VX+fmul(at(FT,6144+A),Len)), YF is w(-VY-fmul(at(FT,4096+A),Len)),
    ( functor(ZL,l,_) -> Z is min(Dist>>20,127)+1, arg(Z,ZL,CM) ; CM=ZL ),
    Pos is ((XF<<10)/\0xFFFF0000) \/ ((YF>>6)/\0xFFFF), St is ((XS<<10)/\0xFFFF0000) \/ ((YSt>>6)/\0xFFFF), N is X2-X1+1,
    ( Det =:= 0 -> I is CB+Y*320+X1, dspan(N,I,Pos,St,Fl,CM,FB) ; I is CB+Y*320+2*X1, dspan2(N,I,Pos,St,Fl,CM,FB) ).
dspan(N,I,Pos,St,Fl,CM,FB) :-
    ( N > 0 -> S is (((Pos>>26)/\63)\/((Pos>>4)/\0xFC0))+1, arg(S,Fl,V), arg(V,CM,C), nb_setarg(I,FB,C),
        N1 is N-1, I1 is I+1, P1 is Pos+St, dspan(N1,I1,P1,St,Fl,CM,FB) ; true ).
dspan2(N,I,Pos,St,Fl,CM,FB) :-
    ( N > 0 -> S is (((Pos>>26)/\63)\/((Pos>>4)/\0xFC0))+1, arg(S,Fl,V), arg(V,CM,C), nb_setarg(I,FB,C), I1 is I+1, nb_setarg(I1,FB,C),
        N1 is N-1, I2 is I+2, P1 is Pos+St, dspan2(N1,I2,P1,St,Fl,CM,FB) ; true ).

% ---- things ----
project_sprite(T,Lts,G,R,F) :-
    X is T^x, Y is T^y, TX is w(X-R^vx), TY is w(Y-R^vy), VS is R^vsin, VC is R^vcos,
    TZ is w(fmul(TX,VC)+fmul(TY,VS)),
    ( TZ < 0x40000 -> true
    ; fdiv(R^projection,TZ,XSc), TXv is -w(fmul(TY,VC)-fmul(TX,VS)),
      ( abs(TXv) > w(TZ<<2) -> true
      ; Fr is T^frame, SF is at(R^sprframes,T^sprite), FrI is (Fr/\0x7FFF)+1, ( SF \== 0, arg(FrI,SF,fr(Rot,Ls,Fls)) -> true ; fatal("R_ProjectSprite: invalid sprite frame",[]) ),
        ( Rot =:= 1 -> ptat(R^vx,R^vy,X,Y,R^tantoa,An), Ri is (u(An-T^angle+0x90000000)>>29)+1 ; Ri=1 ),
        arg(Ri,Ls,Lump), arg(Ri,Fls,Flip), Pa is at(R^sprlumps,Lump), Wd is (Pa^pw)<<16, CXF is R^centerxfrac,
        TX2 is w(TXv-((Pa^plo)<<16)), X1 is w(CXF+fmul(TX2,XSc))>>16, VW is R^viewwidth,
        ( X1 > VW -> true
        ; TX3 is w(TX2+Wd), X2 is (w(CXF+fmul(TX3,XSc))>>16)-1,
          ( X2 < 0 -> true
          ; N is F^fnspr, F^fnspr := N+1,
            ( N >= 128 -> true
            ; Z is T^z, GZT is w(Z+((Pa^pto)<<16)), Mid is w(GZT-R^vz), VX1 is max(X1,0), VX2 is min(X2,VW-1), fdiv(65536,XSc,IS),
              ( Flip =:= 1 -> SF0 is Wd-1, XIS is -IS ; SF0=0, XIS=IS ), ( VX1 > X1 -> SFr is SF0+XIS*(VX1-X1) ; SFr=SF0 ),
              MF is T^flags, FCM is R^fixedcm, Det is R^detail, Sc is XSc<<Det,
              ( MF /\ mf_shadow =\= 0 -> CM=fuzz ; FCM =\= 0 -> CM is at(R^cmaps,FCM) ; Fr /\ 0x8000 =\= 0 -> CM is at(R^cmaps,0)
              ; LI is min(XSc>>(12-Det),47), CM is at(Lts,LI) ),
              V=vs(VX1,VX2,X,Y,Z,GZT,SFr,Sc,XIS,Mid,Pa,CM,MF), L is F^fsprites, F^fsprites :== [Sc-V|L] ) ) ) ) ).

draw_masked(G,R,F,P,M) :-
    L0 is F^fsprites, reverse(L0,L1), keysort(L1,L2), Segs is F^fsegs, sil_segs(Segs,SS), draw_sprites(L2,SS,G,R),
    rest_masked(Segs,G,R), player_sprites(P,M,G,R).
sil_segs([],[]).
sil_segs([D|T],L) :- ( D^dsil =:= 0, D^dmask == 0 -> L=L2 ; L=[D|L2] ), sil_segs(T,L2).
rest_masked([],_,_).
rest_masked([D|T],G,R) :- ( D^dmask \== 0 -> X1 is D^dx1, X2 is D^dx2, masked_range(D,X1,X2,G,R) ; true ), rest_masked(T,G,R).
draw_sprites([],_,_,_).
draw_sprites([_-V|T],SS,G,R) :-
    X1 is V^vx1, X2 is V^vx2, CB is R^clipbot, CT is R^cliptop, A is X1+1, B is X2+1, fillr(A,B,CB,-2), fillr(A,B,CT,-2),
    clip_segs(SS,X1,X2,V,CB,CT,G,R), VH is R^rviewh, fin_clip(A,B,CB,VH), fin_clip(A,B,CT,-1),
    draw_vissprite(V,CB,CT,R), draw_sprites(T,SS,G,R).
fillr(I,N,T,V) :- ( I > N -> true ; nb_setarg(I,T,V), I1 is I+1, fillr(I1,N,T,V) ).
fin_clip(I,N,T,V) :- ( I > N -> true ; arg(I,T,O), ( O =:= -2 -> nb_setarg(I,T,V) ; true ), I1 is I+1, fin_clip(I1,N,T,V) ).
clip_segs([],_,_,_,_,_,_,_).
clip_segs([D|T],X1,X2,V,CB,CT,G,R) :-
    ( D^dx1 > X2 -> true ; D^dx2 < X1 -> true
    ; R1 is max(D^dx1,X1), R2 is min(D^dx2,X2), S1 is D^dscale1, S2 is D^dscale2, Sc is V^vscale,
      ( ( max(S1,S2) < Sc -> true ; min(S1,S2) < Sc, Sg is D^dseg, SX is Sg^sg1x, SY is Sg^sg1y, \+ back_side(V^vgx,V^vgy,SX,SY,w(Sg^sg2x-SX),w(Sg^sg2y-SY)) ) ->
          ( D^dmask \== 0 -> masked_range(D,R1,R2,G,R) ; true )
      ; Sil0 is D^dsil, ( V^vgz >= D^dbsil -> Sil1 is Sil0/\2 ; Sil1=Sil0 ), ( V^vgzt =< D^dtsil -> Sil is Sil1/\1 ; Sil=Sil1 ),
        Of is D^dx1,
        ( Sil /\ 1 =\= 0 -> Bc is D^dbotc, set_clip(R1,R2,Bc,Of,CB) ; true ),
        ( Sil /\ 2 =\= 0 -> Tc is D^dtopc, set_clip(R1,R2,Tc,Of,CT) ; true ) ) ),
    clip_segs(T,X1,X2,V,CB,CT,G,R).
set_clip(X,E,C,Of,T) :-
    ( X > E -> true ; X1 is X+1, arg(X1,T,O), ( O =:= -2 -> ( integer(C) -> nb_setarg(X1,T,C) ; J is X-Of+1, arg(J,C,V), nb_setarg(X1,T,V) ) ; true ), set_clip(X1,E,C,Of,T) ).

draw_vissprite(V,CB,CT,R) :-
    Pa is V^vpatch, Cols is Pa^pcols, Buf is Pa^pbuf, CM0 is V^vcm, MF is V^vmf, Sc is V^vscale, Mid is V^vtm, XIS is V^vxis, IS is abs(XIS)>>R^detail,
    ( CM0 == fuzz -> Md=fuzz ; T is (MF/\0xC000000)>>26, T =\= 0 -> Tr is at(R^transl,T-1), Md=tr(Tr,CM0) ; Md=CM0 ),
    ST is w(R^centeryfrac-fmul(Mid,Sc)), X1 is V^vx1, X2 is V^vx2, Fr is V^vsf, vis_cols(X1,X2,Fr,XIS,Cols,Buf,ST,Sc,Mid,IS,Md,CB,CT,R).
vis_cols(X,E,Fr,XIS,Cols,Buf,ST,Sc,Mid,IS,Md,CB,CT,R) :-
    ( X > E -> true
    ; C is (Fr>>16)+1, arg(C,Cols,Ps), X1 is X+1, ( integer(CB) -> Fl=CB, Ce=CT ; arg(X1,CB,Fl), arg(X1,CT,Ce) ),
      masked_col(Ps,X,Fl,Ce,ST,Sc,Mid,IS,Buf,Md,R), F1 is Fr+XIS, vis_cols(X1,E,F1,XIS,Cols,Buf,ST,Sc,Mid,IS,Md,CB,CT,R) ).
masked_col([],_,_,_,_,_,_,_,_,_,_).
masked_col([post(T,L,P)|Ps],X,Fl,Ce,ST,Sc,Mid,IS,Buf,Md,R) :-
    TS is w(ST+Sc*T), BS is w(TS+Sc*L), YL is max((TS+65535)>>16,Ce+1), YH is min((BS-1)>>16,Fl-1),
    ( YL =< YH -> TM is Mid-(T<<16), mcol(Md,X,YL,YH,TM,IS,Buf,P,R) ; true ),
    masked_col(Ps,X,Fl,Ce,ST,Sc,Mid,IS,Buf,Md,R).
mcol(Md,X,YL,YH,TM,IS,Buf,P,R) :-
    ( Md == fuzz ->
        Y1 is max(YL,1), Y2 is min(YH,R^rviewh-2), N is Y2-Y1+1, FB is R^fb, CM is at(R^cmaps,6), FP is R^fuzzpos, FO is R^fuzzoff,
        ( N =< 0 -> true ; R^detail =:= 0 -> I is R^colbase+Y1*320+X, dfuzz(N,I,FP,FO,CM,FB,FP2), R^fuzzpos := FP2
        ; I is R^colbase+Y1*320+2*X, dfuzz2(N,I,FP,FO,CM,FB,FP2), R^fuzzpos := FP2 )
    ; Fr is TM+(YL-R^centery)*IS, N is YH-YL+1, FB is R^fb, Det is R^detail, I is R^colbase+YL*320+(X<<Det),
      ( Md=tr(Tr,CM) -> dtrans(N,I,Fr,IS,Buf,P,Tr,CM,FB), ( Det =:= 0 -> true ; I2 is I+1, dtrans(N,I2,Fr,IS,Buf,P,Tr,CM,FB) )
      ; dcol(N,I,Fr,IS,Buf,P,Md,FB), ( Det =:= 0 -> true ; I2 is I+1, dcol(N,I2,Fr,IS,Buf,P,Md,FB) ) ) ).
dfuzz(N,I,FP,FO,CM,FB,FP2) :-
    ( N > 0 -> F1 is FP+1, arg(F1,FO,O), J is I+O, arg(J,FB,V), V1 is V+1, arg(V1,CM,C), nb_setarg(I,FB,C),
        ( F1 =:= 50 -> F2=0 ; F2=F1 ), N1 is N-1, I1 is I+320, dfuzz(N1,I1,F2,FO,CM,FB,FP2) ; FP2=FP ).
dfuzz2(N,I,FP,FO,CM,FB,FP2) :-
    ( N > 0 -> F1 is FP+1, arg(F1,FO,O), J is I+O, arg(J,FB,V), V1 is V+1, arg(V1,CM,C), nb_setarg(I,FB,C),
        I2 is I+1, J2 is J+1, arg(J2,FB,W), W1 is W+1, arg(W1,CM,C2), nb_setarg(I2,FB,C2),
        ( F1 =:= 50 -> F2=0 ; F2=F1 ), N1 is N-1, I1 is I+320, dfuzz2(N1,I1,F2,FO,CM,FB,FP2) ; FP2=FP ).
dtrans(N,I,Fr,St,Src,P,Tr,CM,FB) :-
    ( N > 0 -> T is P+(Fr>>16), ( T >= 1, arg(T,Src,V0) -> V=V0 ; V=1 ), arg(V,Tr,V2), arg(V2,CM,C), nb_setarg(I,FB,C),
        N1 is N-1, I1 is I+320, F1 is Fr+St, dtrans(N1,I1,F1,St,Src,P,Tr,CM,FB) ; true ).

masked_range(D,X1,X2,G,R) :-
    Sg is D^dseg, Fs is Sg^sgfront, Bs is Sg^sgback, Sd is Sg^sgside, Ln is Sg^sgline, Tx is at(G^textrans,Sd^midtexture), VZ is R^vz,
    ( Sg^sg1y =:= Sg^sg2y -> Adj= -1 ; Sg^sg1x =:= Sg^sg2x -> Adj=1 ; Adj=0 ),
    FCM is R^fixedcm, ( FCM =:= 0 -> light_row(Fs^lightlevel,Adj,R,Lts) ; Lts is at(R^cmaps,FCM) ),
    Step is D^dsstep, Sc is D^dscale1+(X1-D^dx1)*Step,
    ( Ln^lflags /\ 16 =\= 0 -> M0 is max(Fs^floorheight,Bs^floorheight)+at(G^textureheight,Tx)-VZ ; M0 is min(Fs^ceilingheight,Bs^ceilingheight)-VZ ),
    Mid is w(M0+Sd^rowoffset), TX is at(R^texcols,Tx), Mk is D^dmask, Of is D^dx1, Bc is D^dbotc, Tc is D^dtopc,
    mr(X1,X2,Sc,Step,Mk,Of,Bc,Tc,Mid,TX,Lts,R).
mr(X,E,Sc,Step,Mk,Of,Bc,Tc,Mid,TX,Lts,R) :-
    ( X > E -> true
    ; J is X-Of+1, arg(J,Mk,TC), X1 is X+1,
      ( TC =:= 32767 -> true
      ; light_for(Lts,Sc,CM), ST is w(R^centeryfrac-fmul(Mid,Sc)), IS is 0xFFFFFFFF//(Sc/\0xFFFFFFFF), TX=tx(Mask,Cols), C is (TC/\Mask)+1, arg(C,Cols,tc(Buf,Pos)),
        functor(Buf,_,N), O is Pos-3, posts(Buf,O,N,Ps),
        ( integer(Bc) -> Fl=Bc ; arg(J,Bc,Fl) ), ( integer(Tc) -> Ce=Tc ; arg(J,Tc,Ce) ),
        masked_col(Ps,X,Fl,Ce,ST,Sc,Mid,IS,Buf,CM,R), nb_setarg(J,Mk,32767) ),
      Sc2 is Sc+Step, mr(X1,E,Sc2,Step,Mk,Of,Bc,Tc,Mid,TX,Lts,R) ).

player_sprites(P,M,G,R) :-
    Sec is at(G^sectors,M^secnum), light_row(Sec^lightlevel,0,R,Lts), Ps is P^psps, P0 is at(Ps,0), P1 is at(Ps,1), draw_psp(P0,P,Lts,G,R), draw_psp(P1,P,Lts,G,R).
draw_psp(S,P,Lts,G,R) :-
    StI is S^pstate,
    ( StI =< 0 -> true
    ; St is at(G^states,StI), Fr is St^st_frame, SF is at(R^sprframes,St^st_sprite), FrI is (Fr/\0x7FFF)+1, arg(FrI,SF,fr(_,Ls,Fls)), arg(1,Ls,Lu), arg(1,Fls,Flip),
      Pa is at(R^sprlumps,Lu), PS is R^pspscale, CXF is R^centerxfrac, VW is R^viewwidth, Wd is (Pa^pw)<<16,
      TX is w(S^psx-160*65536-((Pa^plo)<<16)), X1 is w(CXF+fmul(TX,PS))>>16, TX2 is TX+Wd, X2 is (w(CXF+fmul(TX2,PS))>>16)-1,
      ( ( X1 > VW ; X2 < 0 ) -> true
      ; Mid is w(0x640000+32768-(S^psy-((Pa^pto)<<16))), VX1 is max(X1,0), VX2 is min(X2,VW-1), Sc is PS<<R^detail, PIS is R^pspiscale,
        ( Flip =:= 1 -> XIS is -PIS, SF0 is Wd-1 ; XIS=PIS, SF0=0 ), ( VX1 > X1 -> SFr is SF0+XIS*(VX1-X1) ; SFr=SF0 ),
        Inv is at(P^powers,2), FCM is R^fixedcm,
        ( ( Inv > 128 ; Inv /\ 8 =\= 0 ) -> CM=fuzz ; FCM =\= 0 -> CM is at(R^cmaps,FCM) ; Fr /\ 0x8000 =\= 0 -> CM is at(R^cmaps,0) ; CM is at(Lts,47) ),
        VH is R^rviewh, draw_vissprite(vs(VX1,VX2,0,0,0,0,SFr,Sc,XIS,Mid,Pa,CM,0),VH,-1,R) ) ).
