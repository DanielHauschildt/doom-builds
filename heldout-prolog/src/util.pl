% fixed-point maths, RNG, angles (spec 02)
fdiv(A,B,R) :-
    AA is abs(A), AB is abs(B),
    ( AA>>14 >= AB -> ( (A xor B) < 0 -> R = -0x80000000 ; R = 0x7FFFFFFF )
    ; R is (A<<16)//B ).

prandom(G,V) :- I is (G^prnd+1) /\ 255, G^prnd := I, V is at(G^rndtable,I).
mrandom(G,V) :- I is (G^mrnd+1) /\ 255, G^mrnd := I, V is at(G^rndtable,I).

approxdist(DX,DY,D) :- A is abs(DX), B is abs(DY),
    ( A < B -> D is w(A+B-(A>>1)) ; D is w(A+B-(B>>1)) ).

slopediv(N,D,S) :-
    ( D < 512 -> S = 2048
    ; A is ((N<<3)/\0xFFFFFFFF)//(D>>8), ( A =< 2048 -> S = A ; S = 2048 ) ).

pta2(X1,Y1,X2,Y2,G,R) :- X is w(X2-X1), Y is w(Y2-Y1), TT is G^tantoangle, pta(X,Y,TT,R).
% same with the table given directly
ptat(X1,Y1,X2,Y2,TT,R) :- X is w(X2-X1), Y is w(Y2-Y1), pta(X,Y,TT,R).
pta(0,0,_,R) :- !, R = 0.
pta(X,Y,TT,R) :-
    ( X >= 0 ->
        ( Y >= 0 ->
            ( X > Y -> slopediv(Y,X,S), R is at(TT,S)
            ; slopediv(X,Y,S), R is 0x3FFFFFFF - at(TT,S) )
        ; Y1 is -Y,
            ( X > Y1 -> slopediv(Y1,X,S), R is (-at(TT,S)) /\ 0xFFFFFFFF
            ; slopediv(X,Y1,S), R is (0xC0000000 + at(TT,S)) /\ 0xFFFFFFFF ) )
    ; X1 is -X,
        ( Y >= 0 ->
            ( X1 > Y -> slopediv(Y,X1,S), R is 0x7FFFFFFF - at(TT,S)
            ; slopediv(X1,Y,S), R is 0x40000000 + at(TT,S) )
        ; Y1 is -Y,
            ( X1 > Y1 -> slopediv(Y1,X1,S), R is 0x80000000 + at(TT,S)
            ; slopediv(X1,Y1,S), R is 0xBFFFFFFF - at(TT,S) ) ) ).

mobj(Id,G,M) :- P is G^pool, arg(Id,P,M).

fatal(F,A) :- format(string(S),F,A), throw(doom_error(S)).

fill(T,N,V) :- forall(between(1,N,I),nb_setarg(I,T,V)).
newarr(N,V,T) :- functor(T,a,N), T=..[_|As], allv(As,V).
allv([],_). allv([V|T],V) :- allv(T,V).
clone(T,C) :- duplicate_term(T,C).
reclaim(G) :- \+ \+ G.

angle45(Deg,A) :- A is u((Deg//45)*0x20000000).
