% Graphics resources for drawing (spec 03 section 5, spec 09 sections 2-5)
% Lump bytes are kept in compounds as byte+1 so that a texel indexes a colormap term directly.
:- rec(rend,[fb,bg,stbg,texcols,flats,sprlumps,sprframes,cmaps,ft,vatox,xtova,yslope,distscale,scalelight,zlight,
   viewwidth,rviewh,scaledvw,centerx,centery,centerxfrac,centeryfrac,projection,clipangle,detail,vwx,vwy,pspscale,pspiscale,
   fuzzpos,fuzzoff,cclip,fclip,clipbot,cliptop,skynum,transl,vcount,uip,top255,bot0,colbase,
   vx,vy,vz,vangle,vsin,vcos,xlight,fixedcm,
   tantoa,wipegs,oldgs,viewact,bordercnt,redraw,palettes,palnum,vout,fullsc]).
:- rec(patch,[pw,ph,plo,pto,pbuf,pcols]).
:- dynamic uiname/2.

lump_bytes(I,Pad,T) :- findall(X,( lump_codes(I,Cs), addone(Cs,Pad,L), X=..[b|L] ),[T]).
addone([],Pad,Pad).
addone([C|T],Pad,[D|R]) :- D is C+1, addone(T,Pad,R).
pad1(N,L) :- length(L,N), allv(L,1).

% patch(W,H,Left,Top,Buf,Cols): each column is a list of post(TopDelta,Length,Pos) with Pos = index of first pixel
load_patch(I,P) :- pad1(130,Pad), lump_bytes(I,Pad,B), findall(X,mk_patch(B,X),[patch(W,H,L,T,_,Cs)]), P=patch(W,H,L,T,B,Cs).
mk_patch(B,patch(W,H,LO,TO,0,Cs)) :- b16(B,0,W), b16(B,2,H), b16(B,4,LO), b16(B,6,TO), functor(B,_,N), mk_cols(0,W,B,N,L), Cs=..[a|L].
b8(B,O,V) :- V is at(B,O)-1.
b16(B,O,V) :- V0 is at(B,O)-1+((at(B,O+1)-1)<<8), ( V0 >= 32768 -> V is V0-65536 ; V=V0 ).
b32(B,O,V) :- b16(B,O,L), b16(B,O+2,H), V is (L/\0xFFFF) \/ (H<<16).
mk_cols(W,W,_,_,[]) :- !.
mk_cols(I,W,B,N,[Ps|R]) :- b32(B,8+4*I,O), posts(B,O+1,N,Ps), I1 is I+1, mk_cols(I1,W,B,N,R).
% posts(Buf,Index1,N,List)
posts(B,O,N,Ps) :-
    ( O >= 1, O+1 =< N, arg(O,B,T), T =\= 256 -> L is at(B,O)-1, T1 is T-1, P is O+3, O2 is O+L+4, Ps=[post(T1,L,P)|R], posts(B,O2,N,R) ; Ps=[] ).

chunks([],_,[]) :- !.
chunks(L,N,Cs) :- ( length(M,N), append(M,R,L) -> T=..[c|M], Cs=[T|Cr], chunks(R,N,Cr) ; Cs=[] ).

load_gfx(G) :-
    newrec(rend,R), glink(G,rend,R),
    newarr(64000,0,FB), glink(R,fb,FB), newarr(64000,0,BG), glink(R,bg,BG), newarr(10240,0,SB), glink(R,stbg,SB),
    get_lump('COLORMAP',CL), lump_codes(CL,CC), chunks(CC,256,CMs), CMT=..[a|CMs], glink(R,cmaps,CMT),
    get_lump('PLAYPAL',PL), lump_codes(PL,PC), table(gamma0,Gm), GmT=..[g|Gm], gamma(PC,GmT,PC2), chunks(PC2,768,Pals), PT=..[a|Pals], glink(R,palettes,PT),
    table(finetangent,Tn), table(finesine,Sn), append(Tn,Sn,FTL), FT=..[a|FTL], glink(R,ft,FT),
    TA is G^tantoangle, glink(R,tantoa,TA),
    load_wtextures(G,R), load_wflats(G,R), load_sprites(G,R), load_uipatches(G,R),
    numlist(0,255,Id), maplist(trans1(0x60),Id,A0), maplist(trans1(0x40),Id,A1), maplist(trans1(0x20),Id,A2), B0=..[t|A0], B1=..[t|A1], B2=..[t|A2], glink(R,transl,a(B0,B1,B2)),
    newarr(322,255,T255), glink(R,top255,T255), newarr(322,0,B00), glink(R,bot0,B00),
    newarr(320,0,X1), glink(R,cclip,X1), newarr(320,0,X2), glink(R,fclip,X2), newarr(320,0,X3), glink(R,clipbot,X3), newarr(320,0,X4), glink(R,cliptop,X4),
    glink(R,fuzzoff,z(320,-320,320,-320,320,320,-320,320,320,-320,320,320,320,-320,320,320,320,-320,-320,-320,-320,320,-320,-320,320,320,320,320,-320,320,-320,320,320,-320,-320,320,320,-320,-320,-320,-320,320,320,320,320,-320,320,320,-320,320)),
    R^fuzzpos := 0, R^wipegs := demoscreen, R^oldgs := none, R^viewact := 0, R^palnum := 0.
gamma([],_,[]).
gamma([C|T],G,[D|R]) :- D is at(G,C) /\ 0xFC, gamma(T,G,R).
% translation tables are indexed by byte+1 and give byte+1
trans1(Base,I,V) :- ( I >= 0x70, I =< 0x7F -> V is Base+(I/\15)+1 ; V is I+1 ).

% ---- wall textures: tx(Mask,Cols), Cols = a(tc(Buf,Pos),...) with Pos the 1-based index of texel 0 ----
load_wtextures(G,R) :-
    findall(L,( texdef(_,_,_,_,Ps,_), member(p(_,_,L),Ps), L >= 0 ),Ls0), sort(Ls0,Ls), load_pl(Ls,Pats), list_to_ord_assoc(Pats,As),
    findall(t(W,H,Ps),texdef(_,_,W,H,Ps,_),Ts), wtx(Ts,As,Txs), TT=..[a|Txs], glink(R,texcols,TT).
list_to_ord_assoc(Ps,As) :- list_to_assoc(Ps,As).
load_pl([],[]).
load_pl([L|T],[L-P|R]) :- load_patch(L,P), load_pl(T,R).
wtx([],_,[]).
wtx([t(W,H,Ps)|T],As,[tx(Mask,Cols)|R]) :- widthmask(1,W,Mask), tex_lookup(W,H,Ps,As,Cols), wtx(T,As,R).
widthmask(J,W,M) :- ( J*2 =< W -> J2 is J*2, widthmask(J2,W,M) ; M is J-1 ).
tex_lookup(W,H,Ps,As,Cols) :-
    newarr(W,0,Cnt), newarr(W,0,Lst), tcount(Ps,W,As,Cnt,Lst),
    dircols(0,W,H,Cnt,Lst,0,CSize,CL), Cols=..[a|CL],
    ( CSize > 0 -> al8(CSize,A), Tot is A+40+130, newarr(Tot,1,Blk), bput32(Blk,A,A+40), bput32(Blk,A+16,1), bput32(Blk,A+20,0x1D4A11),
        compose(Ps,W,H,As,Cols,Blk), fixcols(1,W,Cols,Blk) ; true ).
al8(N,A) :- A is (N+7)/\ \7.
bput32(B,O,V) :- at(B,O) := (V/\255)+1, at(B,O+1) := ((V>>8)/\255)+1, at(B,O+2) := ((V>>16)/\255)+1, at(B,O+3) := ((V>>24)/\255)+1.
tcount([],_,_,_,_).
tcount([p(OX,_,L)|T],W,As,Cnt,Lst) :-
    ( get_assoc(L,As,P) -> PW is P^pw, X0 is max(OX,0), X1 is min(OX+PW,W)-1, tcnt(X0,X1,OX,P,Cnt,Lst) ; fatal("missing patch in texture",[]) ),
    tcount(T,W,As,Cnt,Lst).
tcnt(X,E,OX,P,Cnt,Lst) :- ( X > E -> true ; at(Cnt,X) := at(Cnt,X)+1, C is X-OX, I is X+1, B is P^pbuf, b32(B,8+4*C,O), Ps is O+4, setarg(I,Lst,tc(B,Ps)), X2 is X+1, tcnt(X2,E,OX,P,Cnt,Lst) ).
% composite columns get comp(Offset) first, patched to tc/2 once the block exists
dircols(X,W,H,Cnt,Lst,CS,CSize,L) :-
    ( X >= W -> L=[], CSize=CS
    ; N is at(Cnt,X),
      ( N =:= 0 -> CSize=CS, rest0(X,W,L)
      ; X1 is X+1, ( N > 1 -> Ps is CS+1, L=[comp(Ps)|R], CS1 is CS+H ; C is at(Lst,X), L=[C|R], CS1=CS ), dircols(X1,W,H,Cnt,Lst,CS1,CSize,R) ) ).
rest0(X,W,L) :- ( X >= W -> L=[] ; pad1(130,P), B=..[b|P], L=[tc(B,1)|R], X1 is X+1, rest0(X1,W,R) ).
compose([],_,_,_,_,_).
compose([p(OX,OY,L)|T],W,H,As,Cols,Blk) :- get_assoc(L,As,P), PW is P^pw, X0 is max(OX,0), X1 is min(OX+PW,W)-1, comp1(X0,X1,OX,OY,H,P,Cols,Blk), compose(T,W,H,As,Cols,Blk).
comp1(X,E,OX,OY,H,P,Cols,Blk) :- ( X > E -> true ; C is at(Cols,X), ( C=comp(Base) -> PC is P^pcols, Posts is at(PC,X-OX), B is P^pbuf, comp2(Posts,OY,H,B,Base,Blk) ; true ), X1 is X+1, comp1(X1,E,OX,OY,H,P,Cols,Blk) ).
comp2([],_,_,_,_,_).
comp2([post(Td,Ln,Src)|T],OY,H,B,Base,Blk) :- P0 is OY+Td, ( P0 < 0 -> N0 is Ln+P0, P1=0 ; N0=Ln, P1=P0 ), ( P1+N0 > H -> N is H-P1 ; N=N0 ), D is Base+P1, copyb(N,Src,B,D,Blk), comp2(T,OY,H,B,Base,Blk).
copyb(N,S,B,D,Blk) :- ( N =< 0 -> true ; arg(S,B,V), nb_setarg(D,Blk,V), N1 is N-1, S1 is S+1, D1 is D+1, copyb(N1,S1,B,D1,Blk) ).
fixcols(I,W,Cols,Blk) :- ( I > W -> true ; arg(I,Cols,C), ( C=comp(P) -> setarg(I,Cols,tc(Blk,P)) ; true ), I1 is I+1, fixcols(I1,W,Cols,Blk) ).

load_wflats(G,R) :- N is G^numflats, F is G^firstflat, wfl(0,N,F,L), T=..[a|L], glink(R,flats,T).
wfl(I,N,F,L) :- ( I >= N -> L=[] ; Lu is F+I, lump_len(Lu,Len), ( Len >= 4096 -> lump_bytes(Lu,[],B) ; B=0 ), L=[B|R], I1 is I+1, wfl(I1,N,F,R) ).

% ---- sprites ----
load_sprites(G,R) :-
    get_lump('S_START',S), get_lump('S_END',E), F is S+1, L is E-1,
    spl(F,L,Ps), PT=..[a|Ps], glink(R,sprlumps,PT),
    findall(Nm-L1,( between(F,L,I), lump(I,Nm,_,_), L1 is I-F ),Names),
    findall(N4-sl(Fr,Ro,Fr2,Ro2,L2),( member(Nm2-L2,Names), atom_codes(Nm2,[A,B,C,D,X,Y|Z]), atom_codes(N4,[A,B,C,D]), Fr is X-65, Ro is Y-48, ( Z=[P,Q|_] -> Fr2 is P-65, Ro2 is Q-48 ; Fr2= -1, Ro2= -1 ) ),Ents),
    findall(Sn,sprname(_,Sn),Sns), sprdefs(Sns,Ents,Ds), DT=..[a|Ds], glink(R,sprframes,DT).
spl(I,E,L) :- ( I > E -> L=[] ; lump_len(I,Len), ( Len > 8 -> load_patch(I,P) ; P=0 ), L=[P|R], I1 is I+1, spl(I1,E,R) ).
sprdefs([],_,[]).
sprdefs([S|T],Ents,[D|R]) :- upcase_atom(S,U), findall(E,member(U-E,Ents),Es),
    ( Es==[] -> D=0 ; findall(M,( member(sl(A,_,B,_,_),Es), M is max(A,B) ),Ms), max_list(Ms,Mx), N is Mx+1, sprfr(N,FL), inst(Es,FL), D=..[a|FL] ), sprdefs(T,Ents,R).
sprfr(N,L) :- ( N =:= 0 -> L=[] ; L=[fr(-1,a(-1,-1,-1,-1,-1,-1,-1,-1),a(0,0,0,0,0,0,0,0))|R], N1 is N-1, sprfr(N1,R) ).
inst([],_).
inst([sl(F,Ro,F2,R2,L)|T],FL) :- inst1(FL,F,Ro,L,0), ( F2 >= 0 -> inst1(FL,F2,R2,L,1) ; true ), inst(T,FL).
inst1(FL,F,Ro,L,Fl) :- nth0(F,FL,Fr), arg(2,Fr,Lu), arg(3,Fr,Fs),
    ( Ro =:= 0 -> setarg(1,Fr,0), inst8(1,Lu,Fs,L,Fl) ; setarg(1,Fr,1), setarg(Ro,Lu,L), setarg(Ro,Fs,Fl) ).
inst8(I,Lu,Fs,L,Fl) :- ( I > 8 -> true ; setarg(I,Lu,L), setarg(I,Fs,Fl), I1 is I+1, inst8(I1,Lu,Fs,L,Fl) ).

% ---- UI patches ----
load_uipatches(G,R) :-
    findall(Nm,( lump(_,Nm,_,Len), Len > 8, uiprefix(Pf), sub_atom(Nm,0,_,_,Pf) ),Ns0), sort(Ns0,Ns), uil(Ns,1,Ps), T=..[a|Ps], glink(R,uip,T).
uiprefix(P) :- member(P,['ST','BRDR_','M_','WI','CWILV','INTERPIC','TITLEPIC','CREDIT','HELP','AMMNUM','END','PFUB','VICTORY2','BOSSBACK']).
uil([],_,[]).
uil([N|T],I,[P|R]) :- ( check_lump(N,L), N \== 'START', looks_patch(L), catch(load_patch(L,P),_,fail) -> true ; P=0 ), retractall(uiname(N,_)), assertz(uiname(N,I)), I1 is I+1, uil(T,I1,R).
looks_patch(L) :- lump_string(L,S), sle16(S,0,W), sle16(S,2,H), W > 0, W =< 640, H > 0, H =< 400, sle32(S,8,O), O =:= 8+4*W.
ui_patch(N,R,P) :- uiname(N,I), U is R^uip, arg(I,U,P), P \== 0.

% ---- 2D drawing ----
% draw_patch(X,Y,Name,Screen,R)
draw_patch(X,Y,N,S,R) :- ( ui_patch(N,R,P) -> blit_patch(X,Y,P,S) ; true ).
blit_patch(X0,Y0,P,S) :- X is X0-P^plo, Y is Y0-P^pto, W is P^pw, H is P^ph,
    ( X >= 0, Y >= 0, X+W =< 320, Y+H =< 200 -> Cs is P^pcols, B is P^pbuf, I is Y*320+X+1, blit_cols(1,W,Cs,B,I,S) ; true ).
blit_cols(C,W,Cs,B,I,S) :- ( C > W -> true ; arg(C,Cs,Ps), blit_posts(Ps,B,I,S), C1 is C+1, I1 is I+1, blit_cols(C1,W,Cs,B,I1,S) ).
blit_posts([],_,_,_).
blit_posts([post(T,L,P)|R],B,I,S) :- I1 is I+T*320, blit_run(L,P,B,I1,S), blit_posts(R,B,I,S).
blit_run(N,P,B,I,S) :- ( N =:= 0 -> true ; V is at(B,P-1)-1, nb_setarg(I,S,V), N1 is N-1, P1 is P+1, I1 is I+320, blit_run(N1,P1,B,I1,S) ).
copy_run(N,I,A,B) :- ( N =< 0 -> true ; arg(I,A,V), nb_setarg(I,B,V), N1 is N-1, I1 is I+1, copy_run(N1,I1,A,B) ).

% ---- view size (spec 09 section 5) ----
set_view_size(Blocks,Det,G) :- R is G^rend,
    ( Blocks =:= 11 -> SW=320, VH=200 ; SW is Blocks*32, VH is (Blocks*168//10)/\ \7 ),
    VW is SW>>Det, CY is VH//2, CX is VW//2, CXF is CX<<16, CYF is CY<<16,
    R^detail := Det, R^scaledvw := SW, R^viewwidth := VW, R^rviewh := VH, R^centerx := CX, R^centery := CY, R^centerxfrac := CXF, R^centeryfrac := CYF, R^projection := CXF,
    WX is (320-SW)>>1, ( SW =:= 320 -> WY=0 ; WY is (168-VH)>>1 ), R^vwx := WX, R^vwy := WY, R^colbase := WY*320+WX+1,
    FT is R^ft, T3072 is at(FT,3072), fdiv(CXF,T3072,Foc),
    findall(V,( between(0,4095,I), Tg0 is at(FT,I), vatox(Tg0,Foc,CXF,VW,V) ),VL0), VT0=..[a|VL0],
    findall(A,( between(0,VW,X), firstle(0,VT0,X,I), A is ((I<<19)-0x40000000)/\0xFFFFFFFF ),XL), XT=..[a|XL], glink(R,xtova,XT),
    VW1 is VW+1, maplist(fence(VW1,VW),VL0,VL), VT=..[a|VL], glink(R,vatox,VT), arg(1,XT,Clip), R^clipangle := Clip,
    R^pspscale := 65536*VW//320, R^pspiscale := 65536*320//VW,
    VH1 is VH-1, VW2 is VW-1,
    findall(S,( between(0,VH1,I), Dy is abs(((I-VH//2)<<16)+32768), fdiv(((VW<<Det)//2)*65536,Dy,S) ),YS), YT=..[a|YS], glink(R,yslope,YT),
    findall(S,( between(0,VW2,I), At is at(XT,I), Ca is abs(at(FT,4096+2048+(At>>19))), fdiv(65536,Ca,S) ),DS), DT=..[a|DS], glink(R,distscale,DT),
    CMs is R^cmaps,
    VWD is VW<<Det, slights(0,VWD,CMs,SL), SLT=..[a|SL], glink(R,scalelight,SLT),
    zlights(0,CMs,ZL), ZLT=..[a|ZL], glink(R,zlight,ZLT).
vatox(T,Foc,CXF,VW,V) :- ( T > 131072 -> V= -1 ; T < -131072 -> V is VW+1 ; A is fmul(T,Foc), B is (CXF-A+65535)>>16, V is max(-1,min(B,VW+1)) ).
firstle(I,T,X,J) :- ( at(T,I) > X -> I1 is I+1, firstle(I1,T,X,J) ; J=I ).
fence(V1,VW,A,B) :- ( A =:= -1 -> B=0 ; A =:= V1 -> B=VW ; B=A ).
slights(I,VWD,CMs,L) :- ( I > 15 -> L=[] ; sl1(0,I,VWD,CMs,A), T=..[l|A], L=[T|R], I1 is I+1, slights(I1,VWD,CMs,R) ).
sl1(J,I,VWD,CMs,L) :- ( J > 47 -> L=[] ; Lv is max(0,min(31,(15-I)*4-J*320//VWD//2)), C is at(CMs,Lv), L=[C|R], J1 is J+1, sl1(J1,I,VWD,CMs,R) ).
zlights(I,CMs,L) :- ( I > 15 -> L=[] ; zl1(0,I,CMs,A), T=..[l|A], L=[T|R], I1 is I+1, zlights(I1,CMs,R) ).
zl1(J,I,CMs,L) :- ( J > 127 -> L=[] ; D is (J+1)<<20, fdiv(160*65536,D,S0), S is S0>>12, Lv is max(0,min(31,(15-I)*4-S//2)), C is at(CMs,Lv), L=[C|R], J1 is J+1, zl1(J1,I,CMs,R) ).
