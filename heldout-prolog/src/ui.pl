% Status bar, HUD text, view border and frame composition (spec 10.1, 10.2, spec 09 section 13-15)
:- rec(uis,[stfirst,stclock,strand,stface,stfacecnt,stprio,stlastatk,stoldhealth,stpalette,stoldweap,stpainhealth,stpainoff,
    stmold,starmsold,sttallw,sttallh,stshortw,stshorth,
    humsgon,humsgcnt,humsg,hulaston,huneeds,hufonth,showmsgs,usegamma]).
init_ui(G) :-
    newrec(uis,U), glink(G,ui,U), newarr(9,0,W), glink(U,stoldweap,W), newarr(10,-1,M), glink(U,stmold,M),
    U^stlastatk := -1, U^stpainhealth := -1, U^showmsgs := 1, U^stpalette := -1, R is G^rend,
    ui_patch('STTNUM0',R,A), U^sttallw := A^pw, U^sttallh := A^ph, ui_patch('STYSNUM0',R,B), U^stshortw := B^pw, U^stshorth := B^ph,
    ui_patch('STCFN033',R,C), U^hufonth := C^ph.

% ---- status bar logic ----
st_start(G) :- U is G^ui,
    ( U == 0 -> true
    ; P is at(G^players,G^consoleplayer), U^stfirst := 1, U^stclock := 0, U^stface := 0, U^stpalette := -1, U^stoldhealth := -1,
      W is U^stoldweap, O is P^weaponowned, forall(between(0,8,I),at(W,I) := at(O,I)), M is U^stmold, fill(M,10,-1), U^starmsold := 0 ).
pain_offset(P,U,Of) :- H is min(P^phealth,100),
    ( H =:= U^stpainhealth -> Of is U^stpainoff ; Of is 8*(((100-H)*5)//101), U^stpainoff := Of, U^stpainhealth := H ).
st_ticker(G) :-
    U is G^ui, P is at(G^players,G^consoleplayer), U^stclock := U^stclock+1, mrandom(G,Rn), U^strand := Rn,
    face_dead(P,U), face_grin(P,U), face_hit(P,U,G), face_hurt(P,U), face_rampage(P,U), face_god(P,U),
    ( U^stfacecnt =:= 0 -> pain_offset(P,U,Of), U^stface := Of+(Rn mod 3), U^stfacecnt := 17, U^stprio := 0 ; true ),
    U^stfacecnt := U^stfacecnt-1, U^stoldhealth := P^phealth.
face_dead(P,U) :- ( U^stprio < 10, P^phealth =:= 0 -> U^stprio := 9, U^stface := 41, U^stfacecnt := 1 ; true ).
face_grin(P,U) :-
    ( U^stprio < 9, P^bonuscount =\= 0 -> Ch=c(0), O is U^stoldweap, W is P^weaponowned,
        forall(between(0,8,I),( at(O,I) =\= at(W,I) -> nb_setarg(1,Ch,1), at(O,I) := at(W,I) ; true )),
        ( arg(1,Ch,1) -> U^stprio := 8, U^stfacecnt := 70, pain_offset(P,U,Of), U^stface := Of+6 ; true ) ; true ).
face_hit(P,U,G) :-
    ( U^stprio < 8, P^damagecount =\= 0, P^attacker =\= 0, P^attacker =\= P^mo ->
        U^stprio := 7, U^stfacecnt := 35, pain_offset(P,U,Of),
        ( P^phealth-U^stoldhealth > 20 -> U^stface := Of+5
        ; M is mobj(P^mo,G), A is mobj(P^attacker,G), pta2(M^x,M^y,A^x,A^y,G,Ba), MA is M^angle,
          ( Ba > MA -> D is Ba-MA, ( D > 0x80000000 -> I=1 ; I=0 ) ; D is MA-Ba, ( D =< 0x80000000 -> I=1 ; I=0 ) ),
          ( D < 0x20000000 -> U^stface := Of+7 ; I =:= 1 -> U^stface := Of+3 ; U^stface := Of+4 ) ) ; true ).
face_hurt(P,U) :-
    ( U^stprio < 7, P^damagecount =\= 0 -> U^stfacecnt := 35, pain_offset(P,U,Of),
        ( P^phealth-U^stoldhealth > 20 -> U^stprio := 7, U^stface := Of+5 ; U^stprio := 6, U^stface := Of+7 ) ; true ).
face_rampage(P,U) :-
    ( U^stprio < 6 ->
        ( P^attackdown =\= 0 ->
            L is U^stlastatk,
            ( L =:= -1 -> U^stlastatk := 70
            ; L1 is L-1, U^stlastatk := L1, ( L1 =:= 0 -> U^stprio := 5, pain_offset(P,U,Of), U^stface := Of+7, U^stfacecnt := 1, U^stlastatk := 1 ; true ) )
        ; U^stlastatk := -1 ) ; true ).
face_god(P,U) :- ( U^stprio < 5, ( P^cheats /\ 2 =\= 0 ; at(P^powers,0) =\= 0 ) -> U^stprio := 4, U^stface := 40, U^stfacecnt := 1 ; true ).
face_lump(I,N) :- ( I =:= 40 -> N='STFGOD0' ; I =:= 41 -> N='STFDEAD0' ; P is I//8, K is I mod 8,
    ( K < 3 -> format(atom(N),"STFST~d~d",[P,K]) ; K =:= 3 -> format(atom(N),"STFTR~d0",[P]) ; K =:= 4 -> format(atom(N),"STFTL~d0",[P])
    ; K =:= 5 -> format(atom(N),"STFOUCH~d",[P]) ; K =:= 6 -> format(atom(N),"STFEVL~d",[P]) ; format(atom(N),"STFKILL~d",[P]) ) ).

% ---- status bar drawing ----
palette_for(P,Pal) :-
    Pw is P^powers, C0 is P^damagecount, St is at(Pw,1), ( St =\= 0 -> C is max(C0,12-(St>>6)) ; C=C0 ), B is P^bonuscount, Ir is at(Pw,3),
    ( C =\= 0 -> Pal is min((C+7)>>3,7)+1 ; B =\= 0 -> Pal is min((B+7)>>3,3)+9 ; ( Ir > 128 ; Ir /\ 8 =\= 0 ) -> Pal=13 ; Pal=0 ).
st_drawer(Full,Refresh,G,R) :-
    U is G^ui, P is at(G^players,G^consoleplayer), palette_for(P,Pal), ( Pal =\= U^stpalette -> U^stpalette := Pal, R^palnum := Pal ; true ),
    ( Refresh =:= 1 -> U^stfirst := 1 ; true ), On is cond(( Full =:= 0 ; G^automap =\= 0 ),1,0),
    ( U^stfirst =:= 1 -> U^stfirst := 0,
        ( On =:= 1 -> SB is R^stbg, sb_patch(0,0,'STBAR',SB,R), ( G^netgame =\= 0 -> sb_patch(143,0,'STFB0',SB,R) ; true ), FB is R^fb, sb_copy(1,10240,SB,FB) ; true ), Rf=1
    ; Rf=0 ),
    ( On =:= 1 -> st_widgets(Rf,P,U,G,R) ; true ).
% patches into the 320x32 background buffer
sb_patch(X0,Y0,N,S,R) :- ( ui_patch(N,R,P) -> X is X0-P^plo, Y is Y0-P^pto, Cs is P^pcols, B is P^pbuf, W is P^pw, I is Y*320+X+1, blit_cols(1,W,Cs,B,I,S) ; true ).
sb_copy(I,N,A,B) :- ( I > N -> true ; arg(I,A,V), J is I+53760, nb_setarg(J,B,V), I1 is I+1, sb_copy(I1,N,A,B) ).
sb_erase(X,Y,W,H,R) :- SB is R^stbg, FB is R^fb, sb_er(H,X,Y,W,SB,FB).
sb_er(H,X,Y,W,SB,FB) :- ( H =< 0 -> true ; I is (Y-168)*320+X+1, sb_row(W,I,SB,FB), H1 is H-1, Y1 is Y+1, sb_er(H1,X,Y1,W,SB,FB) ).
sb_row(N,I,A,B) :- ( N =< 0 -> true ; arg(I,A,V), J is I+53760, nb_setarg(J,B,V), N1 is N-1, I1 is I+1, sb_row(N1,I1,A,B) ).
dig(tall,N,A) :- arg(N,d('STTNUM1','STTNUM2','STTNUM3','STTNUM4','STTNUM5','STTNUM6','STTNUM7','STTNUM8','STTNUM9'),A), !.
dig(tall,0,'STTNUM0').
dig(short,N,A) :- arg(N,d('STYSNUM1','STYSNUM2','STYSNUM3','STYSNUM4','STYSNUM5','STYSNUM6','STYSNUM7','STYSNUM8','STYSNUM9'),A), !.
dig(short,0,'STYSNUM0').
draw_num(Kind,X,Y,Wd,V0,U,R) :-
    ( Kind == tall -> W is U^sttallw, H is U^sttallh ; W is U^stshortw, H is U^stshorth ),
    ( V0 < 0 -> Neg=1, ( Wd =:= 2, V0 < -9 -> V=9 ; Wd =:= 3, V0 < -99 -> V=99 ; V is -V0 ) ; Neg=0, V=V0 ),
    EX is X-Wd*W, EW is Wd*W, sb_erase(EX,Y,EW,H,R), FB is R^fb,
    ( V =:= 1994 -> true
    ; V =:= 0 -> XX is X-W, dig(Kind,0,A), draw_patch(XX,Y,A,FB,R)
    ; num_digits(V,Wd,Kind,X,Y,W,FB,R,XE), ( Neg =:= 1 -> XM is XE-8, draw_patch(XM,Y,'STTMINUS',FB,R) ; true ) ).
num_digits(V,N,K,X,Y,W,FB,R,XE) :- ( ( V =:= 0 ; N =:= 0 ) -> XE=X ; X1 is X-W, D is V mod 10, dig(K,D,A), draw_patch(X1,Y,A,FB,R), V1 is V//10, N1 is N-1, num_digits(V1,N1,K,X1,Y,W,FB,R,XE) ).
multicon(Slot,X,Y,New,Name,Rf,U,R) :-
    M is U^stmold, Old is at(M,Slot),
    ( New =\= -1, ( Old =\= New -> true ; Rf =:= 1 ) ->
        ( Old =\= -1 -> call(Name,Old,ON), ( ui_patch(ON,R,P) -> EX is X-P^plo, EY is Y-P^pto, EW is P^pw, EH is P^ph, sb_erase(EX,EY,EW,EH,R) ; true ) ; true ),
        call(Name,New,NN), FB is R^fb, draw_patch(X,Y,NN,FB,R), at(M,Slot) := New ; true ).
arms_name(I,V,N) :- K is I+2, ( V =:= 0 -> format(atom(N),"STGNUM~d",[K]) ; dig(short,K,N) ).
key_name(I,N) :- format(atom(N),"STKEYS~d",[I]).
st_widgets(Rf,P,U,G,R) :-
    FB is R^fb, DM is G^deathmatch,
    Wp is at(G^weaponinfo,P^readyweapon), Am is Wp^wammo, Ammo is P^ammo, Mx is P^maxammo,
    ( Am =:= 5 -> Rd=1994 ; Rd is at(Ammo,Am) ), draw_num(tall,44,171,3,Rd,U,R),
    am_rows([0-173,1-179,2-191,3-185],Ammo,Mx,U,R),
    ( Rf =:= 1 -> draw_patch(90,171,'STTPRCNT',FB,R) ; true ), H is P^phealth, draw_num(tall,90,171,3,H,U,R),
    ( Rf =:= 1 -> draw_patch(221,171,'STTPRCNT',FB,R) ; true ), Ar is P^armorpoints, draw_num(tall,221,171,3,Ar,U,R),
    ( DM =:= 0 -> ( ( Rf =:= 1 ; U^starmsold =:= 0 ) -> draw_patch(104,168,'STARMS',FB,R), U^starmsold := 1 ; true ),
        W is P^weaponowned, arms(0,W,Rf,U,R) ; true ),
    Fc is U^stface, multicon(6,143,168,Fc,face_lump,Rf,U,R),
    Cs is P^cards, keys(0,Cs,Rf,U,R),
    ( DM =\= 0 -> Fr is P^frags, CP is G^consoleplayer, frag_count(0,CP,Fr,0,Ct), draw_num(tall,138,171,2,Ct,U,R) ; true ).
am_rows([],_,_,_,_).
am_rows([I-Y|T],A,M,U,R) :- V is at(A,I), draw_num(short,288,Y,3,V,U,R), V2 is at(M,I), draw_num(short,314,Y,3,V2,U,R), am_rows(T,A,M,U,R).
arms(I,W,Rf,U,R) :- ( I > 5 -> true ; X is 111+(I mod 3)*12, Y is 172+(I//3)*10, V is at(W,I+1), multicon(I,X,Y,V,arms_name(I),Rf,U,R), I1 is I+1, arms(I1,W,Rf,U,R) ).
keys(I,C,Rf,U,R) :- ( I > 2 -> true ; ( at(C,I+3) =\= 0 -> K is I+3 ; at(C,I) =\= 0 -> K=I ; K= -1 ), Y is 171+10*I, S is 7+I, multicon(S,239,Y,K,key_name,Rf,U,R), I1 is I+1, keys(I1,C,Rf,U,R) ).
frag_count(I,CP,F,A,S) :- ( I > 3 -> S=A ; ( I =:= CP -> B is A-at(F,I) ; B is A+at(F,I) ), I1 is I+1, frag_count(I1,CP,F,B,S) ).

% ---- HUD messages ----
hu_start(G) :- U is G^ui, ( U == 0 -> true ; U^humsgon := 0 ).
hu_ticker(G) :-
    U is G^ui, P is at(G^players,G^consoleplayer),
    ( U^humsgcnt =\= 0 -> C is U^humsgcnt-1, U^humsgcnt := C, ( C =:= 0 -> U^humsgon := 0 ; true ) ; true ),
    M is P^message, ( M \== 0, U^showmsgs =:= 1 -> U^humsg := M, P^message := 0, U^humsgon := 1, U^humsgcnt := 140, U^huneeds := 4 ; true ).
msg_text(M,S) :- ( str(M,S) -> true ; turbo_text(M,S) -> true ; S=M ).
turbo_text(M,S) :- turbo_msg(I,M), arg(1,x(I),_), nth0(I,['HUSTR_PLRGREEN','HUSTR_PLRINDIGO','HUSTR_PLRBROWN','HUSTR_PLRRED'],K), str(K,N), string_concat(N," is turbo!",S).
draw_text(X,Y,S,FB,R) :- string_codes(S,Cs), dtext(Cs,X,Y,FB,R,_).
dtext([],X,_,_,_,X).
dtext([C0|T],X,Y,FB,R,XE) :- ( C0 >= 97, C0 =< 122 -> C is C0-32 ; C=C0 ),
    ( C > 32, C =< 95, font_patch(C,R,P) -> W is P^pw, ( X+W > 320 -> XE=X ; blit_patch(X,Y,P,FB), X1 is X+W, dtext(T,X1,Y,FB,R,XE) )
    ; X1 is X+4, ( X1 >= 320 -> XE=X1 ; dtext(T,X1,Y,FB,R,XE) ) ).
font_patch(C,R,P) :- ( C < 100 -> atom_concat('STCFN0',C,N) ; atom_concat('STCFN',C,N) ), ui_patch(N,R,P).
hu_erase(G,R) :- U is G^ui,
    ( U^hulaston =\= 0, U^humsgon =:= 0 -> U^huneeds := 4 ; true ),
    ( U^huneeds > 0 -> ( G^automap =:= 0, R^vwx =\= 0 -> H is U^hufonth+1, erase_rows(0,H,R) ; true ), U^huneeds := U^huneeds-1 ; true ),
    U^hulaston := U^humsgon.
erase_rows(Y,E,R) :- ( Y >= E -> true ; BG is R^bg, FB is R^fb, WY is R^vwy, I is Y*320+1,
    ( ( Y < WY ; Y >= WY+R^rviewh ) -> copy_run(320,I,BG,FB) ; WX is R^vwx, copy_run(WX,I,BG,FB), J is I+WX+R^scaledvw, copy_run(WX,J,BG,FB) ), Y1 is Y+1, erase_rows(Y1,E,R) ).
hu_drawer(G,R) :- U is G^ui, ( U^humsgon =\= 0 -> M is U^humsg, msg_text(M,S), FB is R^fb, draw_text(0,0,S,FB,R) ; true ),
    ( G^automap =\= 0 -> map_title(G,K), ( str(K,T) -> true ; T="" ), Y is 167-U^hufonth, FB2 is R^fb, draw_text(0,Y,T,FB2,R) ; true ).
map_title(G,K) :- M is G^gamemap, ( G^gamemode =:= 2 -> format(atom(K),"HUSTR_~d",[M]) ; E is G^gameepisode, format(atom(K),"HUSTR_E~dM~d",[E,M]) ).

% ---- border ----
fill_back(G,R) :- ( R^scaledvw =:= 320 -> true
    ; ( G^gamemode =:= 2 -> N='GRNROCK' ; N='FLOOR7_2' ), flat_num(N,G,FN), Fl is at(R^flats,FN), BG is R^bg, fb_tile(0,168,Fl,BG),
      WX is R^vwx, WY is R^vwy, SW is R^scaledvw, VH is R^rviewh, YT is WY-8, YB is WY+VH, XL is WX-8, XR is WX+SW,
      brow(0,SW,WX,YT,'BRDR_T',BG,R), brow(0,SW,WX,YB,'BRDR_B',BG,R), bcol(0,VH,XL,WY,'BRDR_L',BG,R), bcol(0,VH,XR,WY,'BRDR_R',BG,R),
      draw_patch(XL,YT,'BRDR_TL',BG,R), draw_patch(XR,YT,'BRDR_TR',BG,R), draw_patch(XL,YB,'BRDR_BL',BG,R), draw_patch(XR,YB,'BRDR_BR',BG,R) ).
fb_tile(Y,E,Fl,S) :- ( Y >= E -> true ; tile_row(0,Y,Fl,S), Y1 is Y+1, fb_tile(Y1,E,Fl,S) ).
tile_row(X,Y,Fl,S) :- ( X >= 320 -> true ; I is (Y/\63)*64+(X/\63)+1, arg(I,Fl,V), J is Y*320+X+1, V1 is V-1, nb_setarg(J,S,V1), X1 is X+1, tile_row(X1,Y,Fl,S) ).
brow(X,E,X0,Y,N,S,R) :- ( X >= E -> true ; A is X0+X, draw_patch(A,Y,N,S,R), X1 is X+8, brow(X1,E,X0,Y,N,S,R) ).
bcol(Y,E,X,Y0,N,S,R) :- ( Y >= E -> true ; A is Y0+Y, draw_patch(X,A,N,S,R), Y1 is Y+8, bcol(Y1,E,X,Y0,N,S,R) ).
draw_border(R) :- VH is R^rviewh, SW is R^scaledvw, BG is R^bg, FB is R^fb,
    ( SW =:= 320 -> true
    ; T is (168-VH)//2, S is (320-SW)//2, N is T*320+S, copy_run(N,1,BG,FB), O is (VH+T)*320-S+1, copy_run(N,O,BG,FB), O2 is T*320+320-S+1, S2 is 2*S, bord_rows(1,VH,O2,S2,BG,FB) ).
bord_rows(I,VH,O,S2,BG,FB) :- ( I >= VH -> true ; copy_run(S2,O,BG,FB), O1 is O+320, I1 is I+1, bord_rows(I1,VH,O1,S2,BG,FB) ).

% ---- D_Display ----
force_wipe(G) :- R is G^rend, ( R^wipegs == level -> R^wipegs := none ; true ).
display(G) :-
    R is G^rend, GS is G^gamestate, ( GS == R^wipegs -> Wipe=0 ; Wipe=1 ), GT is G^gametic,
    ( GS == level, GT > 0 ->
        Full is cond(R^rviewh =:= 200,1,0), Rd is cond(( Wipe =:= 1 ; Full =:= 0, R^fullsc =:= 1 ),1,0),
        hu_erase(G,R), ( G^automap =\= 0 -> am_drawer(G,R) ; true ), st_drawer(Full,Rd,G,R), R^fullsc := Full,
        ( G^automap =:= 0 -> render_view(G) ; true ), hu_drawer(G,R)
    ; draw_other(GS,G,R) ),
    Old is R^oldgs, ( GS \== level, Old \== GS -> R^palnum := 0 ; true ),
    ( GS == level, Old \== level -> R^viewact := 0, fill_back(G,R) ; true ),
    ( GS == level, G^automap =:= 0, R^scaledvw =\= 320 ->
        ( ( G^menuactive =\= 0 ; R^viewact =:= 0 ) -> R^bordercnt := 3 ; true ),
        ( R^bordercnt > 0 -> draw_border(R), R^bordercnt := R^bordercnt-1 ; true ) ; true ),
    ( GS == level -> R^viewact := 1 ; R^viewact := 0 ), R^oldgs := GS,
    ( G^paused =\= 0 -> PX is R^vwx+(R^scaledvw-68)//2, PY is cond(G^automap =\= 0,4,R^vwy+4), FB is R^fb, draw_patch(PX,PY,'M_PAUSE',FB,R) ; true ),
    ( G^menuactive =\= 0 -> menu_drawer(G,R) ; true ),
    ( Wipe =:= 1 -> G^mrnd := (G^mrnd+320)/\255, R^wipegs := GS ; true ),
    output_tic(G,R).
