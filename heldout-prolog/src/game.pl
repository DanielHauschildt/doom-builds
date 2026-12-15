% Game loop, level flow, demo playback (spec 01, 12) and intermission/finale logic (spec 10.5, 10.6)
:- rec(wi,[wstate,wacc,wcnt,wbcnt,wepsd,wdids,wlast,wnext,wmaxk,wmaxi,wmaxs,wpar,wplyr,sp,wk,wi_,ws,wf,wtime,wpart,wpause,wdofrags,wanims,wpointer]).
:- rec(wplr,[win,wpk,wpi,wps,wpt,wpf]).
:- rec(wan,[wactr,wanext]).

new_game_state(G) :-
    newrec(g,G), newarr(1500000,0,Pool), glink(G,pool,Pool),
    mk_player(1,P1), mk_player(2,P2), mk_player(3,P3), mk_player(4,P4), Ps=a(P1,P2,P3,P4), glink(G,players,Ps),
    mk_arrs([playeringame-4,playerstarts-4,dmstarts-10,bodyque-32,itemque-128,itemtime-128,activeceilings-30,activeplats-30,spechit-64,braintargets-32],G),
    recarr(16,button,Bs), glink(G,buttons,Bs), recarr(3,channel,Cs), glink(G,channels,Cs),
    newrec(wi,W), glink(G,wi,W),
    G^nextid := 1, G^allocid := 0, G^sfxvol := 64, G^ldirty := 1, G^gamestate := demoscreen, G^gameaction := nothing, G^dumptic := -1, G^framedump := -1, G^maxtics := -1, G^nodraw := 1.
mk_arrs([],_).
mk_arrs([F-N|T],G) :- newarr(N,0,A), glink(G,F,A), mk_arrs(T,G).
recarr(N,R,T) :- length(L,N), recl(L,R), T=..[a|L].
recl([],_).
recl([A|T],R) :- newrec(R,A), recl(T,R).
mk_player(I,P) :- newrec(player,P), P^pnum := I-1,
    mk_arrs([ammo-4,maxammo-4,weaponowned-9,cards-6,powers-6,frags-4],P), recarr(2,psp,Ps), glink(P,psps,Ps), P^pendingweapon := 10.

% ---- G_Ticker: phase A (reborn + game actions, may build level structures) ----
ticker_a(G) :-
    ensure_alloc(G,2000),
    forall(between(0,3,I),( at(G^playeringame,I) =\= 0, P is at(G^players,I), P^playerstate =:= 2 -> do_reborn(I,G) ; true )),
    game_actions(G).
game_actions(G) :- A is G^gameaction, ( A == nothing -> true ; G^gameaction := nothing, game_action(A,G), game_actions(G) ).
game_action(loadlevel,G) :- do_load_level(G).
game_action(newgame,G) :- G^demoplayback := 0, G^netdemo := 0, G^netgame := 0, G^deathmatch := 0,
    PI is G^playeringame, at(PI,0) := 1, at(PI,1) := 0, at(PI,2) := 0, at(PI,3) := 0, G^respawnparm := 0, G^fastparm := 0, G^nomonsters := 0, G^consoleplayer := 0,
    init_new(G^d_skill,G^d_episode,G^d_map,G), G^gameaction := nothing.
game_action(playdemo,G) :- do_play_demo(G).
game_action(completed,G) :- do_completed(G).
game_action(victory,G) :- start_finale(G).
game_action(worlddone,G) :- W is G^wi, G^gamestate := level, G^gamemap := W^wnext+1, do_load_level(G), G^gameaction := nothing.
game_action(savegame,_).

init_new(Sk0,Ep0,Map0,G) :-
    G^paused := 0, Sk is min(Sk0,4), Mode is G^gamemode,
    ( G^gameversion >= 7 -> ( Ep0 =:= 0 -> Ep1=4 ; Ep1=Ep0 ) ; Ep1 is max(1,min(3,Ep0)) ),
    ( Ep1 > 1, Mode =:= 0 -> Ep=1 ; Ep=Ep1 ), M1 is max(1,Map0), ( M1 > 9, Mode =\= 2 -> Map=9 ; Map=M1 ),
    G^prnd := 0, G^mrnd := 0,
    ( ( Sk =:= 4 ; G^respawnparm =\= 0 ) -> G^respawnmonsters := 1 ; G^respawnmonsters := 0 ),
    Old is G^gameskill,
    ( ( G^fastparm =\= 0 ; Sk =:= 4, Old =\= 4 ) -> fast_states(1,G), fast_info(20,20,20,G)
    ; Sk =\= 4, Old =:= 4 -> fast_states(-1,G), fast_info(15,10,10,G) ; true ),
    forall(between(1,4,I),( Ps is G^players, arg(I,Ps,P), P^playerstate := 2 )),
    G^usergame := 1, G^demoplayback := 0, G^automap := 0,
    G^gameepisode := Ep, G^gamemap := Map, G^gameskill := Sk,
    ( Mode =:= 2 -> ( Map < 12 -> Sky='SKY1' ; Map < 21 -> Sky='SKY2' ; Sky='SKY3' ) ; format(atom(Sky),"SKY~d",[Ep]) ), G^skytex := Sky, ( G^nodraw =:= 0 -> R is G^rend, tex_num(Sky,SkN), R^skynum := SkN ; true ),
    do_load_level(G).
fast_states(Sh,G) :- forall(between(477,489,I),( St is at(G^states,I), T is St^st_tics, ( Sh > 0 -> St^st_tics := T>>1 ; St^st_tics := T<<1 ) )).
fast_info(A,B,C,G) :- MI is G^mobjinfo, I1 is at(MI,mt_bruisershot), I1^ispeed := A<<16, I2 is at(MI,mt_headshot), I2^ispeed := B<<16, I3 is at(MI,mt_troopshot), I3^ispeed := C<<16.

do_load_level(G) :-
    G^gamestate := level,
    forall(between(1,4,I),( Ps is G^players, arg(I,Ps,P), J is I-1, ( at(G^playeringame,J) =\= 0, P^playerstate =:= 1 -> P^playerstate := 2 ; true ), Fr is P^frags, fill(Fr,4,0) )),
    ( G^nodraw =:= 0 -> force_wipe(G) ; true ),
    retire_thinkers(G^thead,G),
    setup_level(G), G^ldirty := 1,
    G^displayplayer := G^consoleplayer, G^gameaction := nothing, G^paused := 0.
% everything that belonged to the old level no longer counts as a live object
retire_thinkers(Id,G) :- ( Id =:= 0 -> true ; T is mobj(Id,G), N is T^tnext, T^tkind := -1, retire_thinkers(N,G) ).

do_play_demo(G) :-
    D is G^demodata, arg(1,D,V), ( V =:= 109 -> true ; fatal("Demo is from a different game version! (read ~w, should be 109)",[V]) ),
    arg(2,D,Sk), arg(3,D,Ep), arg(4,D,Map), G^deathmatch := at(D,4), G^respawnparm := at(D,5), G^fastparm := at(D,6), G^nomonsters := at(D,7), G^consoleplayer := at(D,8),
    PI is G^playeringame, forall(between(0,3,I),( K is 9+I, at(PI,I) := at(D,K) )),
    ( at(PI,1) =\= 0 -> G^netgame := 1, G^netdemo := 1 ; true ),
    G^demop := 13, init_new(Sk,Ep,Map,G), G^usergame := 0, G^demoplayback := 1.

% ---- G_Ticker: phase B ----
ticker_b(G) :-
    read_cmds(0,G),
    ( G^quit =\= 0 -> true
    ; forall(between(0,3,I),( at(G^playeringame,I) =\= 0, P is at(G^players,I), B is P^cbuttons, B /\ 0x80 =\= 0 ->
          ( B /\ 3 =:= 1 -> G^paused := 1-G^paused ; B /\ 3 =:= 2 -> G^gameaction := savegame ; true ) ; true )),
      GS is G^gamestate, state_tick(GS,G) ).
read_cmds(I,G) :-
    ( I > 3 -> true
    ; at(G^playeringame,I) =:= 0 -> I1 is I+1, read_cmds(I1,G)
    ; P is at(G^players,I),
      ( G^demoplayback =\= 0 -> read_demo_cmd(P,G) ; live_cmd(P,G) ),
      ( G^quit =\= 0 -> true
      ; ( P^cfwd > 0x32, GT is G^gametic, GT /\ 31 =:= 0, (GT>>5)/\3 =:= I -> CP is at(G^players,G^consoleplayer), turbo_msg(I,Tm), CP^message := Tm ; true ),
        I1 is I+1, read_cmds(I1,G) ) ).
turbo_msg(0,turbo0). turbo_msg(1,turbo1). turbo_msg(2,turbo2). turbo_msg(3,turbo3).
read_demo_cmd(P,G) :- D is G^demodata, O is G^demop,
    ( O+1 > G^demoend -> G^quit := 1
    ; at(D,O) =:= 0x80 -> G^quit := 1
    ; A is at(D,O), ( A > 127 -> P^cfwd := A-256 ; P^cfwd := A ),
      B is at(D,O+1), ( B > 127 -> P^cside := B-256 ; P^cside := B ),
      C is at(D,O+2), ( C > 127 -> P^cangle := (C-256)<<8 ; P^cangle := C<<8 ),
      P^cbuttons := at(D,O+3), G^demop := O+4 ).
state_tick(level,G) :- p_ticker(G), ( G^nodraw =:= 0 -> st_ticker(G), am_ticker(G), hu_ticker(G) ; true ).
state_tick(intermission,G) :- wi_ticker(G).
state_tick(finale,G) :- f_ticker(G).
state_tick(demoscreen,_).

% ---- level completion ----
do_completed(G) :-
    forall(between(0,3,I),( at(G^playeringame,I) =\= 0 -> P is at(G^players,I), finish_level(P,G) ; true )),
    G^automap := 0,
    M is G^gamemap, Mode is G^gamemode,
    ( Mode =\= 2, M =:= 8 -> G^gameaction := victory
    ; ( Mode =\= 2, M =:= 9 -> forall(between(0,3,I),( P is at(G^players,I), P^didsecret := 1 )) ; true ),
      W is G^wi, CP is at(G^players,G^consoleplayer), W^wdids := CP^didsecret, W^wepsd := G^gameepisode-1, W^wlast := M-1,
      Sx is G^secretexit, Ep is G^gameepisode,
      ( Mode =:= 2 -> ( Sx =\= 0 -> ( M =:= 15 -> W^wnext := 30 ; M =:= 31 -> W^wnext := 31 ; true )
                      ; ( M =:= 31 ; M =:= 32 ) -> W^wnext := 15 ; W^wnext := M )
      ; Sx =\= 0 -> W^wnext := 8 ; M =:= 9 -> ( Ep =:= 1 -> W^wnext := 3 ; Ep =:= 2 -> W^wnext := 5 ; Ep =:= 3 -> W^wnext := 6 ; W^wnext := 2 )
      ; W^wnext := M ),
      W^wmaxk := G^totalkills, W^wmaxi := G^totalitems, W^wmaxs := G^totalsecret,
      partime(G,PT), W^wpar := PT,
      LT is G^leveltime,
      findall(wplr(In,K,It,S,LT,Fr),( between(0,3,I), In is at(G^playeringame,I), P is at(G^players,I), K is P^killcount, It is P^itemcount, S is P^secretcount, Fr is P^frags ),PL),
      PA=..[a|PL], W^wplyr := PA,
      G^gamestate := intermission, wi_start(W,G) ).
finish_level(P,G) :- Pw is P^powers, fill(Pw,6,0), Cs is P^cards, fill(Cs,6,0), M is mobj(P^mo,G), M^flags := M^flags /\ \mf_shadow,
    P^extralight := 0, P^fixedcolormap := 0, P^damagecount := 0, P^bonuscount := 0.
world_done(G) :-
    G^gameaction := worlddone, Sx is G^secretexit, M is G^gamemap,
    ( Sx =\= 0 -> CP is at(G^players,G^consoleplayer), CP^didsecret := 1 ; true ),
    ( G^gamemode =:= 2, ( Sx =\= 0, ( M =:= 15 ; M =:= 31 ) ; memberchk(M,[6,11,20,30]) ) -> start_finale(G) ; true ).

% ---- intermission ----
wi_start(W,G) :-
    W^wacc := 0, W^wcnt := 0, W^wbcnt := 0,
    ( W^wmaxk =:= 0 -> W^wmaxk := 1 ; true ), ( W^wmaxi =:= 0 -> W^wmaxi := 1 ; true ), ( W^wmaxs =:= 0 -> W^wmaxs := 1 ; true ),
    ( G^gamemode =\= 3, W^wepsd > 2 -> W^wepsd := W^wepsd-3 ; true ),
    W^wstate := stat, W^sp := 1, W^wpause := 35,
    ( G^deathmatch =\= 0 -> newarr(16,0,Fr), W^wf := Fr, newarr(4,0,Tt), W^wk := Tt
    ; G^netgame =\= 0 -> newarr(4,0,Z), W^wk := Z, W^wi_ := Z, W^ws := Z, W^wf := Z,
        findall(F,( between(0,3,I), wplyr_in(W,I), frag_sum(W,I,F) ),Fs), sum_list(Fs,FS0), ( W^wdofrags+FS0 =\= 0 -> W^wdofrags := 1 ; W^wdofrags := 0 )
    ; W^wk := -1, W^wi_ := -1, W^ws := -1, W^wtime := -1, W^wpart := -1 ),
    wi_initanim(W,G).
wplyr_in(W,I) :- A is at(W^wplyr,I), A^win =\= 0.
frag_sum(W,I,F) :- A is at(W^wplyr,I), Fr is A^wpf, findall(V,( between(0,3,J), J =\= I, wplyr_in(W,J), V is at(Fr,J) ),Vs), sum_list(Vs,S), F is S-at(Fr,I).
wianims(0,L) :- findall(always(11,3,X,Y),member(X-Y,[224-104,184-160,112-136,72-112,88-96,64-48,192-40,136-16,80-16,64-24]),L).
wianims(1,[level(1,1),level(1,2),level(1,3),level(1,4),level(1,5),level(1,6),level(1,7),level(3,8),level(1,8)]).
wianims(2,[always(11,3,104,168),always(11,3,40,136),always(11,3,160,96),always(11,3,104,80),always(11,3,120,32),always(8,3,40,0)]).
wi_initanim(W,G) :-
    ( G^gamemode =\= 2, E is W^wepsd, E =< 2 -> wianims(E,L), B is W^wbcnt, wia_init(L,B,G,R), T=..[a|R], W^wanims := T ; true ).
wia_init([],_,_,[]).
wia_init([A|As],B,G,[wan(-1,N)|R]) :- ( A=always(P,_,_,_) -> mrandom(G,V), N is B+1+V mod P ; N is B+1 ), wia_init(As,B,G,R).
wi_updanim(W,G) :-
    ( G^gamemode =\= 2, E is W^wepsd, E =< 2 -> wianims(E,L), B is W^wbcnt, T is W^wanims, wia_upd(L,0,B,T,W) ; true ).
wia_upd([],_,_,_,_).
wia_upd([A|As],I,B,T,W) :- X is at(T,I),
    ( B =\= X^wanext -> true
    ; A=always(P,N,_,_) -> X^wactr := (X^wactr+1) mod N, X^wanext := B+P
    ; A=level(N,D), ( \+ ( W^wstate == stat, I =:= 7 ), W^wnext =:= D -> C is min(X^wactr+1,N-1), X^wactr := C, X^wanext := B+11 ; true ) ),
    I1 is I+1, wia_upd(As,I1,B,T,W).

wi_ticker(G) :-
    W is G^wi, W^wbcnt := W^wbcnt+1,
    forall(between(0,3,I),( at(G^playeringame,I) =\= 0 -> P is at(G^players,I), B is P^cbuttons,
        ( B /\ 1 =\= 0 -> ( P^attackdown =:= 0 -> W^wacc := 1 ; true ), P^attackdown := 1 ; P^attackdown := 0 ),
        ( B /\ 2 =\= 0 -> ( P^usedown =:= 0 -> W^wacc := 1 ; true ), P^usedown := 1 ; P^usedown := 0 ) ; true )),
    S is W^wstate, wi_upd(S,W,G).
wi_upd(stat,W,G) :- wi_updanim(W,G), ( G^deathmatch =\= 0 -> wi_dm(W,G) ; G^netgame =\= 0 -> wi_ng(W,G) ; wi_sp(W,G) ).
wi_upd(next,W,G) :- wi_updanim(W,G), C is W^wcnt-1, W^wcnt := C, ( ( C =:= 0 ; W^wacc =\= 0 ) -> wi_nostate(W) ; C /\ 31 < 20 -> W^wpointer := 1 ; W^wpointer := 0 ).
wi_upd(none,W,G) :- wi_updanim(W,G), C is W^wcnt-1, W^wcnt := C, ( C =:= 0 -> world_done(G) ; true ).
wi_nostate(W) :- W^wstate := none, W^wacc := 0, W^wcnt := 10, W^wpointer := 1.
wi_leave(W,G) :- ( G^gamemode =:= 2 -> wi_nostate(W) ; W^wstate := next, W^wacc := 0, W^wcnt := 140, wi_initanim(W,G) ).
tick_pistol(W,G) :- ( W^wbcnt /\ 3 =:= 0 -> start_sound(0,sfx_pistol,G) ; true ).
wi_pause(W) :- C is W^wpause-1, W^wpause := C, ( C =:= 0 -> W^sp := W^sp+1, W^wpause := 35 ; true ).
wi_targets(W,I,K,It,S,T) :- A is at(W^wplyr,I), K is A^wpk*100//W^wmaxk, It is A^wpi*100//W^wmaxi, S is A^wps*100//W^wmaxs, T is A^wpt//35.
wi_sp(W,G) :-
    CP is G^consoleplayer, wi_targets(W,CP,K,I,S,T), P is W^wpar//35,
    ( W^wacc =\= 0, W^sp =\= 10 -> W^wacc := 0, W^wk := K, W^wi_ := I, W^ws := S, W^wtime := T, W^wpart := P, start_sound(0,sfx_barexp,G), W^sp := 10 ; true ),
    St is W^sp,
    ( St =:= 2 -> sp_count(wk,K,W,G) ; St =:= 4 -> sp_count(wi_,I,W,G) ; St =:= 6 -> sp_count(ws,S,W,G)
    ; St =:= 8 -> tick_pistol(W,G), W^wtime := min(T,W^wtime+3), W^wpart := W^wpart+3,
        ( W^wpart >= P -> W^wpart := P, ( W^wtime >= T -> start_sound(0,sfx_barexp,G), W^sp := 9 ; true ) ; true )
    ; St =:= 10 -> ( W^wacc =\= 0 -> start_sound(0,sfx_sgcock,G), wi_leave(W,G) ; true )
    ; wi_pause(W) ).
sp_count(F,K,W,G) :- field(F,X), arg(X,W,V0), V is V0+2, tick_pistol(W,G), ( V >= K -> nb_setarg(X,W,K), start_sound(0,sfx_barexp,G), W^sp := W^sp+1 ; nb_setarg(X,W,V) ).
wi_ng(W,G) :-
    ( W^wacc =\= 0, W^sp =\= 10 -> W^wacc := 0,
        forall(( between(0,3,I), wplyr_in(W,I) ),( wi_targets(W,I,K,It,S,_), at(W^wk,I) := K, at(W^wi_,I) := It, at(W^ws,I) := S, ( W^wdofrags =\= 0 -> frag_sum(W,I,F), at(W^wf,I) := F ; true ) )),
        start_sound(0,sfx_barexp,G), W^sp := 10 ; true ),
    St is W^sp,
    ( St =:= 2 -> ng_count(wk,2,W,G) ; St =:= 4 -> ng_count(wi_,4,W,G) ; St =:= 6 -> ng_count(ws,6,W,G) ; St =:= 8 -> ng_count(wf,8,W,G)
    ; St =:= 10 -> ( W^wacc =\= 0 -> start_sound(0,sfx_sgcock,G), wi_leave(W,G) ; true )
    ; wi_pause(W) ).
ng_count(F,St,W,G) :- field(F,X), arg(X,W,Arr), tick_pistol(W,G), R=r(0), ( St =:= 8 -> Step=1 ; Step=2 ),
    forall(( between(0,3,I), wplyr_in(W,I) ),( wi_targets(W,I,K,It,S,_), ( St =:= 2 -> Tg=K ; St =:= 4 -> Tg=It ; St =:= 6 -> Tg=S ; frag_sum(W,I,Tg) ),
        V is at(Arr,I)+Step, ( V >= Tg -> at(Arr,I) := Tg ; at(Arr,I) := V, nb_setarg(1,R,1) ) )),
    ( arg(1,R,0) -> ( St =:= 8 -> start_sound(0,sfx_pldeth,G) ; start_sound(0,sfx_barexp,G) ), ( St =:= 6, W^wdofrags =:= 0 -> W^sp := 9 ; W^sp := St+1 ) ; true ).
wi_dm(W,G) :-
    ( W^wacc =\= 0, W^sp =\= 4 -> W^wacc := 0, dm_fill(W), start_sound(0,sfx_barexp,G), W^sp := 4 ; true ),
    St is W^sp,
    ( St =:= 2 -> tick_pistol(W,G), Fr is W^wf, Tt is W^wk, R=r(0),
        forall(( between(0,3,I), wplyr_in(W,I) ),( A is at(W^wplyr,I), PF is A^wpf,
            forall(( between(0,3,J), wplyr_in(W,J) ),( T is at(PF,J), C is at(Fr,I*4+J),
                ( C =\= T -> ( T < 0 -> C1 is C-1 ; C1 is C+1 ), at(Fr,I*4+J) := max(-99,min(99,C1)), nb_setarg(1,R,1) ; true ) )),
            frag_sum(W,I,S), at(Tt,I) := max(-99,min(99,S)) )),
        ( arg(1,R,0) -> start_sound(0,sfx_barexp,G), W^sp := 3 ; true )
    ; St =:= 4 -> ( W^wacc =\= 0 -> start_sound(0,sfx_slop,G), wi_leave(W,G) ; true )
    ; wi_pause(W) ).
dm_fill(W) :- Fr is W^wf, Tt is W^wk, forall(( between(0,3,I), wplyr_in(W,I) ),( A is at(W^wplyr,I), PF is A^wpf,
    forall(( between(0,3,J), wplyr_in(W,J) ),at(Fr,I*4+J) := at(PF,J)), frag_sum(W,I,S), at(Tt,I) := S )).

% ---- finale ----
start_finale(G) :- G^gameaction := nothing, G^gamestate := finale, G^automap := 0, finale_text(G,K,_), str(K,S), string_length(S,L), G^ftextlen := L, G^fstage := 0, G^fcount := 0.
finale_text(G,K,Fl) :- ( G^gamemode =:= 2 -> M is G^gamemap, ft2(M,K,Fl) ; E is G^gameepisode, ft1(E,K,Fl) ).
ft1(1,'E1TEXT','FLOOR4_8'). ft1(2,'E2TEXT','SFLR6_1'). ft1(3,'E3TEXT','MFLR8_4'). ft1(4,'E4TEXT','MFLR8_3').
ft2(6,'C1TEXT','SLIME16'). ft2(11,'C2TEXT','RROCK14'). ft2(20,'C3TEXT','RROCK07'). ft2(30,'C4TEXT','RROCK17'). ft2(15,'C5TEXT','RROCK13'). ft2(31,'C6TEXT','RROCK19').
f_ticker(G) :-
    ( G^gamemode =:= 2, G^fcount > 50, between(0,3,I), P is at(G^players,I), P^cbuttons =\= 0 -> 
        ( G^gamemap =:= 30 -> start_cast(G) ; G^gameaction := worlddone ) ; true ),
    C is G^fcount+1, G^fcount := C,
    ( G^fstage =:= 2 -> cast_ticker(G) ; G^gamemode =:= 2 -> true
    ; G^fstage =:= 0, C > G^ftextlen*3+250 -> G^fcount := 0, G^fstage := 1 ; true ).

% ---- top level ----
run_loop(G) :-
    ticker_a(G),
    ( \+ \+ ticker_b(G) -> true ; GT0 is G^gametic, fatal("ticker failed at ~w",[GT0]) ),
    ( G^quit =\= 0 -> true
    ; ( G^gamestate == level -> ( \+ \+ after_tic(G) -> true ; fatal("state hash failed",[]) ) ; true ),
      % the first tic of a run is never displayed (spec 14, frame output)
      ( G^nodraw =:= 0, G^gametic > 0 -> ( \+ \+ display(G) -> true ; fatal("display failed",[]) ) ; true ),
      GT is G^gametic, G^gametic := GT+1,
      ( G^maxtics >= 0, GT+1 >= G^maxtics -> true ; run_loop(G) ) ).
after_tic(G) :-
    ( opt(trace,_), G^gametic mod 350 =:= 0 -> trace_line(G) ; true ),
    state_hash(G),
    ( G^dumptic =:= G^gametic -> state_dump(G) ; true ).
trace_line(G) :- forall(( between(0,3,I), at(G^playeringame,I) =\= 0 ),( P is at(G^players,I), M is mobj(P^mo,G),
    X is M^x>>16, Y is M^y>>16, Z is M^z>>16,
    format(user_error,"~d E~dM~d t~d p~d hp ~d arm ~d kills ~d/~d items ~d sec ~d wp ~d am ~w pos ~d ~d ~d st ~d~n",
      [G^gametic,G^gameepisode,G^gamemap,G^leveltime,I,P^phealth,P^armorpoints,P^killcount,G^totalkills,P^itemcount,P^secretcount,P^readyweapon,P^ammo,X,Y,Z,P^playerstate]) )).
