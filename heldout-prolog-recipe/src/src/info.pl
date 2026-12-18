% Mutable copies of the data tables, and the DEHACKED patch (chapter 15).

:- dynamic text_override/2, bgflat_override/2, cheat_code/2.

% mobj info term fields
mi_field(label,1). mi_field(doomednum,2). mi_field(spawnstate,3). mi_field(spawnhealth,4).
mi_field(seestate,5). mi_field(seesound,6). mi_field(reactiontime,7). mi_field(attacksound,8).
mi_field(painstate,9). mi_field(painchance,10). mi_field(painsound,11). mi_field(meleestate,12).
mi_field(missilestate,13). mi_field(deathstate,14). mi_field(xdeathstate,15). mi_field(deathsound,16).
mi_field(speed,17). mi_field(radius,18). mi_field(height,19). mi_field(mass,20). mi_field(damage,21).
mi_field(activesound,22). mi_field(flags,23). mi_field(raisestate,24).

st_field(sprite,1). st_field(frame,2). st_field(tics,3). st_field(action,4). st_field(next,5).
st_field(misc1,6). st_field(misc2,7).

wi_field(ammo,1). wi_field(upstate,2). wi_field(downstate,3). wi_field(readystate,4).
wi_field(atkstate,5). wi_field(flashstate,6).

user:goal_expansion(minfo(T, F, V), (nb_getval(minfos, A__), T1__ is T + 1, arg(T1__, A__, M__), arg(I, M__, V))) :-
    atom(F), mi_field(F, I).
user:goal_expansion(stinfo(S, F, V), (nb_getval(stinfos, A__), S1__ is S + 1, arg(S1__, A__, M__), arg(I, M__, V))) :-
    atom(F), st_field(F, I).
user:goal_expansion(winfo(W, F, V), (nb_getval(winfos, A__), W1__ is W + 1, arg(W1__, A__, M__), arg(I, M__, V))) :-
    atom(F), wi_field(F, I).

set_stinfo(S, F, V) :- st_field(F, I), nb_getval(stinfos, A), S1 is S + 1, arg(S1, A, M), nb_setarg(I, M, V).
set_minfo(T, F, V) :- mi_field(F, I), nb_getval(minfos, A), T1 is T + 1, arg(T1, A, M), nb_setarg(I, M, V).
set_winfo(W, F, V) :- wi_field(F, I), nb_getval(winfos, A), W1 is W + 1, arg(W1, A, M), nb_setarg(I, M, V).

init_info :-
    findall(mi(L,D,S,H,See,SeeS,R,AS,P,PC,PS,Me,Mi,De,XD,DS,Sp,Ra,He,Ma,Da,AcS,F,Rs),
            mobjinfo(_,L,D,S,H,See,SeeS,R,AS,P,PC,PS,Me,Mi,De,XD,DS,Sp,Ra,He,Ma,Da,AcS,F,Rs), MIs),
    compound_name_arguments(MA, minfos, MIs), nb_setval(minfos, MA),
    findall(st(Spr,Fr,Ti,Ac,Nx,M1,M2), stateinfo(_,Spr,Fr,Ti,Ac,Nx,M1,M2), STs),
    compound_name_arguments(SA, stinfos, STs), nb_setval(stinfos, SA),
    findall(wi(Am,U,D2,Re,At,Fl), weaponinfo0(_,Am,U,D2,Re,At,Fl), WIs),
    compound_name_arguments(WA, winfos, WIs), nb_setval(winfos, WA),
    retractall(text_override(_,_)), retractall(bgflat_override(_,_)),
    retractall(cheat_code(_,_)),
    forall(default_cheat(N, C), assertz(cheat_code(N, C))).

% thing number -> type
:- dynamic doomednum_type/2.
init_doomednums :-
    retractall(doomednum_type(_,_)),
    forall(( mobjinfo(T,_,D,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_), D >= 0,
             \+ doomednum_type(D, _) ),
           assertz(doomednum_type(D, T))).

% texts
txt(Key, Text) :-
    ( text_override(Key, T) -> Text = T ; textinfo(Key, T0, _) -> Text = T0 ; Text = Key ).

default_cheat(music, "idmus").
default_cheat(choppers, "idchoppers").
default_cheat(god, "iddqd").
default_cheat(kfa, "idkfa").
default_cheat(fa, "idfa").
default_cheat(noclip1, "idspispopd").
default_cheat(noclip2, "idclip").
default_cheat(beholdv, "idbeholdv").
default_cheat(beholds, "idbeholds").
default_cheat(beholdi, "idbeholdi").
default_cheat(beholdr, "idbeholdr").
default_cheat(beholda, "idbeholda").
default_cheat(beholdl, "idbeholdl").
default_cheat(behold, "idbehold").
default_cheat(clev, "idclev").
default_cheat(mypos, "idmypos").
default_cheat(automap, "iddt").

deh_cheat_name("change music", music).
deh_cheat_name("chainsaw", choppers).
deh_cheat_name("god mode", god).
deh_cheat_name("ammo & keys", kfa).
deh_cheat_name("ammo", fa).
deh_cheat_name("no clipping 1", noclip1).
deh_cheat_name("no clipping 2", noclip2).
deh_cheat_name("invincibility", beholdv).
deh_cheat_name("berserk", beholds).
deh_cheat_name("invisibility", beholdi).
deh_cheat_name("radiation suit", beholdr).
deh_cheat_name("auto-map", beholda).
deh_cheat_name("lite-amp goggles", beholdl).
deh_cheat_name("behold menu", behold).
deh_cheat_name("level warp", clev).
deh_cheat_name("player position", mypos).
deh_cheat_name("map cheat", automap).

%% DEHACKED -------------------------------------------------------------

apply_dehacked(Opts) :-
    (   check_num_for_name('DEHACKED', N)
    ->  lump_bytes(N, Bytes0),
        exclude(==(0), Bytes0, Bytes),
        split_lines(Bytes, Lines),
        catch(deh_parse(Lines, Opts), deh_error, true)
    ;   true
    ).

split_lines([], []) :- !.
split_lines(Bs, [L|Ls]) :-
    (   append(L0, [10|Rest], Bs) -> true ; L0 = Bs, Rest = [] ),
    ( append(L1, [13], L0) -> L = L1 ; L = L0 ),
    ( Rest == [], \+ append(_, [10], Bs) -> Ls = [] ; split_lines(Rest, Ls) ).

deh_parse([First|Lines], Opts) :-
    atom_codes(F, First),
    (   memberchk(F, ['Patch File for DeHackEd v3.0', 'Patch File for DeHackEd v2.3'])
    ->  nb_setval(deh_ext, false),
        deh_lines(Lines, none, Opts)
    ;   throw(deh_error)
    ).
deh_parse([], _).

ws(C) :- memberchk(C, [32, 9, 10, 11, 12, 13]).   % 10: line breaks from \n at value ends (15 §4)
lstrip([C|T], R) :- ws(C), !, lstrip(T, R).
lstrip(L, L).
strip(L, R) :- lstrip(L, L1), reverse(L1, R1), lstrip(R1, R2), reverse(R2, R).

% Block states: none | skip | frame(N or invalid) | strings | cheat
deh_lines([], _, _).
deh_lines([L0|Ls], Block, Opts) :-
    lstrip(L0, L1),
    (   Block == strings, append(_, [0'\\], L1)
    ->  join_continued(L1, Ls, L, Ls1)
    ;   L = L1, Ls1 = Ls
    ),
    (   L = [0'#|_]
    ->  ( atom_codes(A, L), sub_atom(A, _, _, _, '*allow-extended-strings*') -> nb_setval(deh_ext, true) ; true ),
        deh_lines(Ls1, Block, Opts)
    ;   L == []
    ->  deh_lines(Ls1, none, Opts)
    ;   Block == none
    ->  deh_heading(L, NewBlock), deh_lines(Ls1, NewBlock, Opts)
    ;   deh_block_line(Block, L, Opts), deh_lines(Ls1, Block, Opts)
    ).

join_continued(L1, Ls, L, LsOut) :-
    append(Pre, [0'\\], L1), !,
    ( Ls = [N0|Rest] -> lstrip(N0, N1), append(Pre, N1, J), join_continued(J, Rest, L, LsOut)
    ; L = Pre, LsOut = [] ).
join_continued(L, Ls, L, Ls).

deh_heading(L, Block) :-
    first_word(L, W, Rest),
    atom_codes(WA, W), downcase_atom(WA, Wd),
    (   Wd == frame
    ->  (   WA == 'Frame', strip(Rest, RS), RS \== [], digits(RS, RS), number_codes(N, RS), N >= 0, N =< 966
        ->  Block = frame(N) ; Block = skip )
    ;   Wd == '[strings]'
    ->  ( nb_getval(deh_ext, true) -> Block = strings ; Block = none )
    ;   Wd == cheat -> Block = cheat
    ;   memberchk(Wd, [thing, weapon, ammo, misc, sound, text, pointer]) -> Block = skip
    ;   Block = none
    ).

first_word(L, W, Rest) :- fw(L, W, Rest).
fw([], [], []).
fw([C|T], [], [C|T]) :- ws(C), !.
fw([C|T], [C|W], R) :- fw(T, W, R).

split_eq(L, Name, Val) :-
    append(N0, [0'=|V0], L), !, strip(N0, Name), strip(V0, Val).

deh_block_line(skip, _, _) :- !.
deh_block_line(frame(N), L, _) :- !,
    (   split_eq(L, Name0, Val)
    ->  atom_codes(NA, Name0), downcase_atom(NA, Name),
        deh_int(Val, V),
        ( N =:= 966 -> deh_fist(Name, V) ; deh_frame(N, Name, V) )
    ;   true ).
deh_block_line(strings, L, _) :- !,
    (   split_eq(L, Name0, Val0)
    ->  atom_codes(Name, Name0), deh_unescape(Val0, Val1), strip(Val1, Val),
        string_codes(VS, Val), deh_string(Name, VS)
    ;   true ).
deh_block_line(cheat, L, Opts) :- !,
    (   ( memberchk(nocheats, Opts) ; arg_present('-nocheats') ) -> true
    ;   split_eq(L, Name0, Val)
    ->  atom_codes(NA, Name0), downcase_atom(NA, Nm), atom_string(Nm, NS),
        (   deh_cheat_name(NS, C)
        ->  default_cheat(C, Orig), string_length(Orig, OL),
            cut_255(Val, V1), length(V1, VL),
            ( VL > OL -> length(V2, OL), append(V2, _, V1) ; V2 = V1 ),
            string_codes(VS, V2),
            retractall(cheat_code(C, _)), assertz(cheat_code(C, VS))
        ;   true )
    ;   true ).
deh_block_line(_, _, _).

cut_255([], []).
cut_255([255|_], []) :- !.
cut_255([C|T], [C|R]) :- cut_255(T, R).

deh_int(Val, V) :-
    ( Val = [0'-|D] -> S = -1 ; Val = [0'+|D] -> S = 1 ; D = Val, S = 1 ),
    digits(D, Ds), ( Ds == [] -> V = 0 ; number_codes(N, Ds), V is S * N ).
digits([C|T], [C|R]) :- C >= 0'0, C =< 0'9, !, digits(T, R).
digits(_, []).

deh_frame(N, 'sprite number', V) :- !, set_stinfo(N, sprite, V).
deh_frame(N, 'sprite subnumber', V) :- !, set_stinfo(N, frame, V).
deh_frame(N, 'duration', V) :- !, set_stinfo(N, tics, V).
deh_frame(N, 'next frame', V) :- !, set_stinfo(N, next, V).
deh_frame(N, 'unknown 1', V) :- !, set_stinfo(N, misc1, V).
deh_frame(N, 'unknown 2', V) :- !, set_stinfo(N, misc2, V).
deh_frame(_, _, _).

deh_fist('duration', V) :- !, set_winfo(0, ammo, V).
deh_fist('codep frame', V) :- !, set_winfo(0, upstate, V).
deh_fist('next frame', V) :- !, set_winfo(0, downstate, V).
deh_fist('unknown 1', V) :- !, set_winfo(0, readystate, V).
deh_fist('unknown 2', V) :- !, set_winfo(0, atkstate, V).
deh_fist(_, _) :- throw(deh_error).

deh_unescape([], []).
deh_unescape([0'\\, 0'n|T], [10|R]) :- !, deh_unescape(T, R).
deh_unescape([0'\\, C|T], [C|R]) :- !, deh_unescape(T, R).
deh_unescape([C|T], [C|R]) :- deh_unescape(T, R).

deh_string(Name, _) :- memberchk(Name, ['EMPTYSTRING']), !.
deh_string(Name, _) :- sub_atom(Name, 0, _, _, 'HUSTR_CHATMACRO'), !.
deh_string(Name, V) :-
    memberchk(Name, ['BGFLATE1','BGFLATE2','BGFLATE3','BGFLATE4','BGFLAT06','BGFLAT11',
                     'BGFLAT20','BGFLAT30','BGFLAT15','BGFLAT31','BGCASTCALL']), !,
    atom_string(A, V), upcase_atom(A, U),
    retractall(bgflat_override(Name, _)), assertz(bgflat_override(Name, U)).
deh_string(Name, V) :-
    (   textinfo(Key, Eng, Name), Key \== 'startup CD-ROM'
    ->  (   memberchk(Key, ['ask quicksave', 'ask quickload'])
        ->  ( quick_ok(V) -> set_text_by_wording(Eng, V) ; true )
        ;   set_text_by_wording(Eng, V)
        )
    ;   true ).

set_text_by_wording(Eng, V) :-
    forall(( textinfo(K, Eng, _), K \== 'startup CD-ROM', K \== 'empty slot', \+ sub_atom(K, 0, _, _, 'chat macro') ),
           ( retractall(text_override(K, _)), assertz(text_override(K, V)) )).

quick_ok(V) :-
    string_codes(V, Cs), findall(C, append(_, [0'%, C|_], Cs), Ms),
    ( Ms == [] -> true ; Ms == [0's] ).
