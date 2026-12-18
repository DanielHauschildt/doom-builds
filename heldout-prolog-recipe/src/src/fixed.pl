% Fixed-point math, angles, random numbers (chapter 02).

:- arithmetic_function(w32/1).

% wrap to signed 32 bits
w32(X, Y) :- Y is ((X + 0x80000000) /\ 0xFFFFFFFF) - 0x80000000.
% wrap to unsigned 32 bits (angles)
u32(X, Y) :- Y is X /\ 0xFFFFFFFF.

fixmul(A, B, C) :- C is (((A * B) >> 16) + 0x80000000) /\ 0xFFFFFFFF - 0x80000000.

fixdiv(A, B, C) :-
    abs32(A, AA), abs32(B, AB),
    (   (AA >> 14) >= AB
    ->  ( (A xor B) < 0 -> C = -2147483648 ; C = 2147483647 )
    ;   B =:= 0
    ->  throw(doom_fatal('fixed division by zero'))
    ;   Q is (A * 65536) // B, w32(Q, C)
    ).

% size of a number: the lowest number stays negative
abs32(X, Y) :- ( X =:= -2147483648 -> Y = X ; Y is abs(X) ).

% table lookups (0-based)
fsin(I, V) :- finesine(I, V).
fcos(I, V) :- J is I + 2048, finesine(J, V).
ftan(I, V) :- ( I < 4096 -> finetangent(I, V) ; J is I - 4096, finesine(J, V) ).

angle_fine(A, F) :- F is (A /\ 0xFFFFFFFF) >> 19.

% R_PointToAngle2 (02 §5)
point_to_angle2(X1, Y1, X2, Y2, A) :-
    DX0 is X2 - X1, DY0 is Y2 - Y1, w32(DX0, X), w32(DY0, Y),
    point_to_angle(X, Y, A).

point_to_angle(X, Y, A) :-
    (   X =:= 0, Y =:= 0 -> A = 0
    ;   X >= 0
    ->  (   Y >= 0
        ->  ( X > Y -> slope_div(Y, X, S), tantoangle(S, A)
            ; slope_div(X, Y, S), tantoangle(S, T), A is (0x40000000 - 1 - T) /\ 0xFFFFFFFF )
        ;   abs32(Y, NY),
            ( X > NY -> slope_div(NY, X, S), tantoangle(S, T), A is (0 - T) /\ 0xFFFFFFFF
            ; slope_div(X, NY, S), tantoangle(S, T), A is (0xC0000000 + T) /\ 0xFFFFFFFF )
        )
    ;   abs32(X, NX),
        (   Y >= 0
        ->  ( NX > Y -> slope_div(Y, NX, S), tantoangle(S, T), A is (0x80000000 - 1 - T) /\ 0xFFFFFFFF
            ; slope_div(NX, Y, S), tantoangle(S, T), A is (0x40000000 + T) /\ 0xFFFFFFFF )
        ;   abs32(Y, NY),
            ( NX > NY -> slope_div(NY, NX, S), tantoangle(S, T), A is (0x80000000 + T) /\ 0xFFFFFFFF
            ; slope_div(NX, NY, S), tantoangle(S, T), A is (0xC0000000 - 1 - T) /\ 0xFFFFFFFF )
        )
    ).

% SlopeDiv: both taken unsigned; num*8 keeps low 32 bits
slope_div(Num, Den, S) :-
    UD is Den /\ 0xFFFFFFFF,
    (   UD < 512 -> S = 2048
    ;   UN is Num /\ 0xFFFFFFFF,
        A is ((UN << 3) /\ 0xFFFFFFFF) // (UD >> 8),
        ( A =< 2048 -> S = A ; S = 2048 )
    ).

% P_AproxDistance
approx_distance(DX0, DY0, D) :-
    abs32(DX0, DX), abs32(DY0, DY),
    ( DX < DY -> D0 is DX + DY - (DX >> 1) ; D0 is DX + DY - (DY >> 1) ),
    w32(D0, D).

% Random numbers (02 §9)
p_random(V) :-
    nb_getval(prndindex, I0), I is (I0 + 1) /\ 255, nb_setval(prndindex, I),
    rndtable(I, V).
m_random(V) :-
    nb_getval(rndindex, I0), I is (I0 + 1) /\ 255, nb_setval(rndindex, I),
    rndtable(I, V).
clear_random :- nb_setval(prndindex, 0), nb_setval(rndindex, 0).

% spread n: (first - second) << n
p_spread(N, V) :- p_random(A), p_random(B), V is (A - B) << N.
