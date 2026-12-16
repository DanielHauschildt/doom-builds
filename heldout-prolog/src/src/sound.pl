% Sound logic (spec 11).  Channels: channel(sfx,originkind,ox,oy,handle)
% origin kinds: 0 none, mobj id > 0, -(sector+1), -1000000 button slot pseudo origin
start_sound(O,S,G) :- ( G^nodraw =\= 0 -> true ; O == 0 -> snd(0,0,0,S,G) ; snd(O^id,O^x,O^y,S,G) ).
start_sound_sec(Sec,S,G) :- ( G^nodraw =\= 0 -> true ; K is -(Sec^sid+1), snd(K,Sec^sox,Sec^soy,S,G) ).
start_sound_xy(X,Y,S,G) :- ( G^nodraw =\= 0 -> true ; snd(-1000000,X,Y,S,G) ).
stop_sound(M,G) :- ( G^nodraw =\= 0 -> true ; stop_origin(M^id,G) ).
s_start(G) :- ( G^nodraw =\= 0 -> true ; forall(between(0,2,I),( C is at(G^channels,I), stop_channel(C,G) )) ).

listener(G,M) :- P is at(G^players,G^consoleplayer), M is mobj(P^mo,G).
snd(K,X,Y,S,G) :-
    P is at(G^players,G^consoleplayer), LM is P^mo,
    ( K =\= 0, K =\= LM ->
        L is mobj(LM,G), adjust_sound(L,X,Y,G,V,Sep0), V > 0,
        ( X =:= L^x, Y =:= L^y -> Sep=128 ; Sep=Sep0 )
    ; V is G^sfxvol, Sep=128 ), !,
    ( ( S =:= sfx_itemup ; S =:= sfx_tink ) -> true ; mrandom(G,_) ),
    stop_origin(K,G),
    ( get_channel(K,S,G,C) -> C^chsfx := S, C^chorigin := K, C^chox := X, C^choy := Y, voice_start(C,S,V,Sep,G) ; true ).
snd(_,_,_,_,_).

adjust_sound(L,X,Y,G,V,Sep) :-
    LX is L^x, LY is L^y, AX is abs(LX-X), AY is abs(LY-Y), D is AX+AY-(min(AX,AY)>>1), M8 is G^gamemap,
    ( M8 =\= 8, D > 78643200 -> fail ; true ),
    pta2(LX,LY,X,Y,G,A), LA is L^angle,
    ( A > LA -> A1 is A-LA ; A1 is (A+0xFFFFFFFF-LA)/\0xFFFFFFFF ), A2 is A1>>19,
    Sep is 128-((0x600000*at(G^finesine,A2))>>32), SV is G^sfxvol,
    ( D < 13107200 -> V=SV
    ; M8 =:= 8 -> D1 is min(D,78643200), V is 15+((SV-15)*((78643200-D1)>>16))//1000
    ; V is (SV*((78643200-D)>>16))//1000 ).

stop_origin(K,G) :- Cs is G^channels, ( arg(_,Cs,C), C^chsfx =\= 0, C^chorigin =:= K -> stop_channel(C,G) ; true ).
stop_channel(C,G) :- ( C^chsfx =\= 0 -> voice_stop(C,G), C^chsfx := 0 ; true ).
get_channel(K,S,G,C) :- Cs is G^channels,
    ( arg(_,Cs,C0), ( C0^chsfx =:= 0 -> true ; K =\= 0, C0^chorigin =:= K ) -> C=C0, stop_channel(C,G)
    ; Pr is at(G^sfxdefs,S), arg(_,Cs,C0), at(G^sfxdefs,C0^chsfx) >= Pr -> C=C0, stop_channel(C,G) ).
