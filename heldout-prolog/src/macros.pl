% Source-to-source macros: record fields, 32-bit arithmetic, named constants.
%   T^field            field read inside an expression
%   T^field :== V      backtrackable write (setarg), for per-frame structures
%   at(T,I)            0-based array read
%   T^field := E       destructive field write;  at(T,I) := E  array write
%   w(E) / u(E)        wrap to int32 / uint32
%   fmul(A,B)          FixedMul
%   cond(C,A,B)        conditional expression
%   f(A..)             for fn(f/N): calls f(A..,Result) before the expression
:- op(700,xfx,:=).
:- op(700,xfx,:==).
:- dynamic field/2, fn/2, arity_of/2.
:- multifile const/2.
:- discontiguous const/2.

rec(Name,Fields) :- length(Fields,N), assertz(arity_of(Name,N)), rec_(Fields,1).
rec_([],_).
rec_([F|Fs],I) :-
    ( F == '_' -> true
    ; field(F,J) -> ( J =:= I -> true ; format(user_error,"field ~w conflict ~w ~w~n",[F,I,J]), halt(1) )
    ; assertz(field(F,I)) ),
    I1 is I+1, rec_(Fs,I1).

cst(T,T) :- var(T), !.
cst(T,V) :- atom(T), !, ( const(T,V0) -> V=V0 ; V=T ).
cst(T,T) :- atomic(T), !.
cst(T,T2) :- compound_name_arguments(T,N,As), cstl(As,Bs), compound_name_arguments(T2,N,Bs).
cstl([],[]).
cstl([A|As],[B|Bs]) :- cst(A,B), cstl(As,Bs).

mterm((:- _),_) :- !, fail.
mterm((_ --> _),_) :- !, fail.
mterm((H:-B),(H2:-B3)) :- !, cst(H,H2), cst(B,B2), mbody(B2,B3).
mterm(H,H2) :- compound(H), cst(H,H2), H2 \== H.

mbody(V,V) :- var(V), !.
mbody((A,B),R) :- !, mbody(A,A2), mbody(B,B2), conj(A2,B2,R).
mbody((A;B),(A2;B2)) :- !, mbody(A,A2), mbody(B,B2).
mbody((A->B),(A2->B2)) :- !, mbody(A,A2), mbody(B,B2).
mbody((A*->B),(A2*->B2)) :- !, mbody(A,A2), mbody(B,B2).
mbody(\+A,\+A2) :- !, mbody(A,A2).
mbody(forall(A,B),forall(A2,B2)) :- !, mbody(A,A2), mbody(B,B2).
mbody(findall(T,A,L),findall(T,A2,L)) :- !, mbody(A,A2).
mbody(once(A),once(A2)) :- !, mbody(A,A2).
mbody(ignore(A),ignore(A2)) :- !, mbody(A,A2).
mbody(L := E, R) :- !, ex(E,E2,G1), massign(L,E2,G1,R).
mbody(T^F :== E, R) :- !, ( evaluable(E) -> val(E,V,G1) ; V=E, G1=true ), base(T,T2,G2), fidx(F,I), conj(G2,setarg(I,T2,V),G3), conj(G1,G3,R).
mbody(X is E, R) :- !, 
    ( fetch(E,X,G) -> R=G
    ; ex(E,E2,G1), conj(G1,X is E2,R) ).
mbody(hv(E,A,B),R) :- !, val(E,V,G1), PP=0x01000193, M=0xFFFFFFFF,
    X=( V >= 0, V < 256 -> B is ((A xor V)*(1345077009))/\M
      ; B is (((((((((((A xor (V/\255))*PP)/\M) xor ((V>>8)/\255))*PP)/\M) xor ((V>>16)/\255))*PP)/\M) xor ((V>>24)/\255))*PP)/\M ),
    conj(G1,X,R).
mbody(G,R) :- cmp(G,A,B,Op), !, ex(A,A2,G1), ex(B,B2,G2), C=..[Op,A2,B2], conj(G1,G2,G3), conj(G3,C,R).
mbody(format(S,F,L),R) :- is_list(L), !, evl(L,L2,G1), conj(G1,format(S,F,L2),R).
mbody(G,R) :- compound(G), functor(G,N,_), libp(N), !,
    G=..[F|As], evlib(As,Bs,G1), G2=..[F|Bs], conj(G1,G2,R).
mbody(G,R) :- compound(G), functor(G,N,Ar), evalargs(N,Ar,G), !,
    G=..[F|As], evl(As,Bs,G1), G2=..[F|Bs], conj(G1,G2,R).
mbody(G,G).

evalargs(between,3,_) :- !.
evalargs(arg,3,_) :- !.
evalargs(==,2,_) :- !.
evalargs(\==,2,_) :- !.
evalargs(nb_setarg,3,_) :- !.
evalargs(put_byte,2,_) :- !.
evalargs(N,Ar,_) :- functor(T,N,Ar), \+ predicate_property(system:T,defined).

libp(memberchk). libp(member). libp(append). libp(maplist). libp(nth0). libp(nth1). libp(last). libp(reverse). libp(numlist).
libp(exclude). libp(include). libp(foldl). libp(sum_list). libp(max_list). libp(msort). libp(split_string). libp(assertz). libp(retractall). libp(pairs_values).
evlib([],[],true).
evlib([A|As],[B|Bs],G) :- ( nonvar(A), ( A=(_^_) ; A=at(_,_) ) -> val(A,B,G1) ; B=A, G1=true ), evlib(As,Bs,G2), conj(G1,G2,G).
cmp(A<B,A,B,<). cmp(A>B,A,B,>). cmp(A=<B,A,B,=<). cmp(A>=B,A,B,>=). cmp(A=:=B,A,B,=:=). cmp(A=\=B,A,B,=\=).

conj(true,B,B) :- !.
conj(A,true,A) :- !.
conj((A,B),C,(A,D)) :- !, conj(B,C,D).
conj(A,B,(A,B)).

evl([],[],true).
evl([A|As],[B|Bs],G) :-
    ( evaluable(A) -> val(A,B,G1) ; B=A, G1=true ), evl(As,Bs,G2), conj(G1,G2,G).
evaluable(A) :- compound(A), functor(A,N,Ar), evf(N,Ar), !.
evf(^,2). evf(+,2). evf(-,2). evf(*,2). evf(//,2). evf(>>,2). evf(<<,2). evf(/\,2). evf(\/,2).
evf(at,2). evf(w,1). evf(u,1). evf(fmul,2). evf(cond,3). evf(\,1). evf(-,1). evf(mod,2). evf(xor,2). evf(max,2). evf(min,2). evf(abs,1).
evf(N,A) :- fn(N,A).

% val(E,V,Goals): V is an atomic/variable holding the value
val(E,V,G) :- fetch(E,V,G), !.
val(E,V,G) :- ex(E,E2,G1), ( atomic(E2) -> V=E2,G=G1 ; var(E2) -> V=E2,G=G1 ; conj(G1,V is E2,G) ).

% fetch: pure reads that can deliver straight into X
fetch(E,_,_) :- var(E), !, fail.
fetch(T^F,X,G) :- !, base(T,T2,G1), fidx(F,I), conj(G1,arg(I,T2,X),G).
fetch(at(T,I),X,G) :- !, base(T,T2,G1),
    ( integer(I) -> I2 is I+1, G2=true ; ex(I,IE,G0), conj(G0,I2 is IE+1,G2) ),
    conj(G1,G2,G3), conj(G3,arg(I2,T2,X),G).
fetch(mobj(I,G0),X,G) :- !, val(I,I2,G1), fidx(pool,K), conj(G1,(arg(K,G0,P),arg(I2,P,X)),G).
fetch(cond(C,A,B),X,(C2->A2;B2)) :- !, mbody(C,C2), mbody(X is A,A2), mbody(X is B,B2).
fetch(E,X,G) :- compound(E), functor(E,N,A), fn(N,A), !,
    E=..[N|As], evl(As,Bs,G1), append(Bs,[X],Cs), G2=..[N|Cs], conj(G1,G2,G).

fidx(F,I) :- atom(F), field(F,I), !.
fidx(F,_) :- format(user_error,"*** unknown field ~q~n",[F]), halt(1).

base(T,T,true) :- var(T), !.
base(T,V,G) :- fetch(T,V,G), !.
base(T,_,_) :- format(user_error,"*** bad base ~q~n",[T]), halt(1).

ex(V,V,true) :- var(V), !.
ex(N,N,true) :- number(N), !.
ex(N,N,true) :- N==[], !.
ex(A,_,_) :- atom(A), \+ okatom(A), !, format(user_error,"*** unknown constant ~q~n",[A]), halt(1).
ex(A,A,true) :- atom(A), !.
ex(E,V,G) :- fetch(E,V,G), !.
ex(w(E),((E2+0x80000000)/\0xFFFFFFFF)-0x80000000,G) :- !, ex(E,E2,G).
ex(u(E),E2/\0xFFFFFFFF,G) :- !, ex(E,E2,G).
ex(fmul(A,B),E,G) :- !, ex(w((A*B)>>16),E,G).
ex(E,E2,G) :- functor(E,N,A), functor(T,N,A), 
    ( current_arithmetic_function(T) -> true ; format(user_error,"*** unknown function ~q~n",[E]), halt(1) ),
    E=..[F|As], exl(As,Bs,G), E2=..[F|Bs].
okatom(A) :- memberchk(A,[true,false,loadlevel,newgame,playdemo,completed,victory,worlddone,savegame,loadgame,nothing,level,intermission,finale,demoscreen,stat,next,none]), !.
okatom(A) :- sub_atom(A,0,1,_,C), char_type(C,upper).
exl([],[],true).
exl([A|As],[B|Bs],G) :- ex(A,B,G1), exl(As,Bs,G2), conj(G1,G2,G).

massign(T^F,E,G1,R) :- !, base(T,T2,G2), fidx(F,I), asg(E,I,T2,G3), conj(G2,G3,G4), conj(G1,G4,R).
massign(at(T,I),E,G1,R) :- !, base(T,T2,G2),
    ( integer(I) -> I2 is I+1, G5=true ; ex(I,IE,G0), conj(G0,I2 is IE+1,G5) ),
    asg(E,I2,T2,G3), conj(G2,G5,G6), conj(G6,G3,G4), conj(G1,G4,R).
asg(E,I,T,nb_setarg(I,T,E)) :- ( var(E) ; atomic(E) ), !.
asg(E,I,T,(V is E, nb_setarg(I,T,V))).

:- dynamic macros_on/0.
user:term_expansion(T,T2) :- macros_on, nonvar(T), mterm(T,T2).

decl_fn(L) :- forall(member(N/A,L),assertz(fn(N,A))).
