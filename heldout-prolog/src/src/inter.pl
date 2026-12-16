% Items, damage, death (spec 07)
clipammo(0,10). clipammo(1,4). clipammo(2,20). clipammo(3,1).
give_ammo(P,A,Num,G) :-
    A =\= 5, Am is P^ammo, Old is at(Am,A), Mx is at(P^maxammo,A), Old =\= Mx,
    clipammo(A,Cl), ( Num =\= 0 -> N0 is Num*Cl ; N0 is Cl//2 ),
    ( ( G^gameskill =:= 0 ; G^gameskill =:= 4 ) -> N is N0*2 ; N=N0 ),
    at(Am,A) := min(Mx,Old+N),
    ( Old =\= 0 -> true
    ; RW is P^readyweapon, W is P^weaponowned,
      ( A =:= 0 -> ( RW =:= 0 -> ( at(W,3) =\= 0 -> P^pendingweapon := 3 ; P^pendingweapon := 1 ) ; true )
      ; A =:= 1 -> ( RW =< 1, at(W,2) =\= 0 -> P^pendingweapon := 2 ; true )
      ; A =:= 2 -> ( RW =< 1, at(W,5) =\= 0 -> P^pendingweapon := 5 ; true )
      ; ( RW =:= 0, at(W,4) =\= 0 -> P^pendingweapon := 4 ; true ) ) ).

give_weapon(P,Wp,Dropped,G) :-
    W is P^weaponowned, WI is at(G^weaponinfo,Wp), A is WI^wammo,
    ( G^netgame =\= 0, G^deathmatch =\= 2, Dropped =:= 0 ->
        ( at(W,Wp) =\= 0 -> true
        ; P^bonuscount := P^bonuscount+6, at(W,Wp) := 1,
          ( G^deathmatch =\= 0 -> N=5 ; N=2 ), ( give_ammo(P,A,N,G) -> true ; true ),
          P^pendingweapon := Wp,
          ( P^pnum =:= G^consoleplayer -> start_sound(0,sfx_wpnup,G) ; true ) ),
        fail
    ; ( A =\= 5 -> ( Dropped =\= 0 -> N=1 ; N=2 ), ( give_ammo(P,A,N,G) -> GA=1 ; GA=0 ) ; GA=0 ),
      ( at(W,Wp) =\= 0 -> GA =:= 1 ; at(W,Wp) := 1, P^pendingweapon := Wp ) ).

give_body(P,N,G) :- H is P^phealth, H < 100, H1 is min(100,H+N), P^phealth := H1, M is mobj(P^mo,G), M^health := H1.
give_armor(P,T) :- H is T*100, P^armorpoints < H, P^armortype := T, P^armorpoints := H.
give_card(P,C) :- Cs is P^cards, ( at(Cs,C) =\= 0 -> true ; P^bonuscount := 6, at(Cs,C) := 1 ).
give_power(P,Pw,G) :- Ps is P^powers,
    ( Pw =:= 0 -> at(Ps,0) := 1050
    ; Pw =:= 2 -> at(Ps,2) := 2100, M is mobj(P^mo,G), M^flags := M^flags \/ mf_shadow
    ; Pw =:= 5 -> at(Ps,5) := 4200
    ; Pw =:= 3 -> at(Ps,3) := 2100
    ; Pw =:= 1 -> ( give_body(P,100,G) -> true ; true ), at(Ps,1) := 1
    ; at(Ps,Pw) =:= 0, at(Ps,Pw) := 1 ).

touch_special(Sp,To,G) :-
    D is w(Sp^z-To^z),
    ( D > To^height -> true ; D < -0x80000 -> true ; To^health =< 0 -> true
    ; P is at(G^players,To^player-1), Dr is Sp^flags /\ mf_dropped,
      ( item(Sp^sprite,P,Dr,G,Snd) ->
          ( Sp^flags /\ mf_countitem =\= 0 -> P^itemcount := P^itemcount+1 ; true ),
          remove_mobj(Sp,G), P^bonuscount := P^bonuscount+6,
          ( P^pnum =:= G^consoleplayer -> start_sound(0,Snd,G) ; true )
      ; true ) ).
msg(P,M) :- P^message := M.
item(S,P,Dr,G,Snd) :- item_(S,P,Dr,G,Snd).
item(S,_,_,_,_) :- \+ clause(item_(S,_,_,_,_),_), fatal("P_SpecialThing: Unknown gettable thing",[]).
item_(spr_arm1,P,_,_,sfx_itemup) :- !, give_armor(P,1), msg(P,'GOTARMOR').
item_(spr_arm2,P,_,_,sfx_itemup) :- !, give_armor(P,2), msg(P,'GOTMEGA').
item_(spr_bon1,P,_,G,sfx_itemup) :- !, H is min(200,P^phealth+1), P^phealth := H, M is mobj(P^mo,G), M^health := H, msg(P,'GOTHTHBONUS').
item_(spr_bon2,P,_,_,sfx_itemup) :- !, P^armorpoints := min(200,P^armorpoints+1),
    ( P^armortype =:= 0 -> P^armortype := 1 ; true ), msg(P,'GOTARMBONUS').
item_(spr_soul,P,_,G,sfx_getpow) :- !, H is min(200,P^phealth+100), P^phealth := H, M is mobj(P^mo,G), M^health := H, msg(P,'GOTSUPER').
item_(spr_mega,P,_,G,sfx_getpow) :- !, G^gamemode =:= 2, P^phealth := 200, M is mobj(P^mo,G), M^health := 200,
    ( give_armor(P,2) -> true ; true ), msg(P,'GOTMSPHERE').
item_(spr_bkey,P,_,G,sfx_itemup) :- !, key(0,'GOTBLUECARD',P,G).
item_(spr_ykey,P,_,G,sfx_itemup) :- !, key(1,'GOTYELWCARD',P,G).
item_(spr_rkey,P,_,G,sfx_itemup) :- !, key(2,'GOTREDCARD',P,G).
item_(spr_bsku,P,_,G,sfx_itemup) :- !, key(3,'GOTBLUESKUL',P,G).
item_(spr_ysku,P,_,G,sfx_itemup) :- !, key(4,'GOTYELWSKUL',P,G).
item_(spr_rsku,P,_,G,sfx_itemup) :- !, key(5,'GOTREDSKULL',P,G).
item_(spr_stim,P,_,G,sfx_itemup) :- !, give_body(P,10,G), msg(P,'GOTSTIM').
item_(spr_medi,P,_,G,sfx_itemup) :- !, give_body(P,25,G), ( P^phealth < 25 -> msg(P,'GOTMEDINEED') ; msg(P,'GOTMEDIKIT') ).
item_(spr_pinv,P,_,G,sfx_getpow) :- !, give_power(P,0,G), msg(P,'GOTINVUL').
item_(spr_pstr,P,_,G,sfx_getpow) :- !, give_power(P,1,G), msg(P,'GOTBERSERK'), ( P^readyweapon =\= 0 -> P^pendingweapon := 0 ; true ).
item_(spr_pins,P,_,G,sfx_getpow) :- !, give_power(P,2,G), msg(P,'GOTINVIS').
item_(spr_suit,P,_,G,sfx_getpow) :- !, give_power(P,3,G), msg(P,'GOTSUIT').
item_(spr_pmap,P,_,G,sfx_getpow) :- !, give_power(P,4,G), msg(P,'GOTMAP').
item_(spr_pvis,P,_,G,sfx_getpow) :- !, give_power(P,5,G), msg(P,'GOTVISOR').
item_(spr_clip,P,D,G,sfx_itemup) :- !, ( D =\= 0 -> N=0 ; N=1 ), give_ammo(P,0,N,G), msg(P,'GOTCLIP').
item_(spr_ammo,P,_,G,sfx_itemup) :- !, give_ammo(P,0,5,G), msg(P,'GOTCLIPBOX').
item_(spr_rock,P,_,G,sfx_itemup) :- !, give_ammo(P,3,1,G), msg(P,'GOTROCKET').
item_(spr_brok,P,_,G,sfx_itemup) :- !, give_ammo(P,3,5,G), msg(P,'GOTROCKBOX').
item_(spr_cell,P,_,G,sfx_itemup) :- !, give_ammo(P,2,1,G), msg(P,'GOTCELL').
item_(spr_celp,P,_,G,sfx_itemup) :- !, give_ammo(P,2,5,G), msg(P,'GOTCELLBOX').
item_(spr_shel,P,_,G,sfx_itemup) :- !, give_ammo(P,1,1,G), msg(P,'GOTSHELLS').
item_(spr_sbox,P,_,G,sfx_itemup) :- !, give_ammo(P,1,5,G), msg(P,'GOTSHELLBOX').
item_(spr_bpak,P,_,G,sfx_itemup) :- !,
    ( P^backpack =:= 0 -> MA is P^maxammo, forall(between(0,3,I), at(MA,I) := at(MA,I)*2), P^backpack := 1 ; true ),
    forall(between(0,3,I), ( give_ammo(P,I,1,G) -> true ; true )), msg(P,'GOTBACKPACK').
item_(spr_bfug,P,_,G,sfx_wpnup) :- !, give_weapon(P,6,0,G), msg(P,'GOTBFG9000').
item_(spr_mgun,P,D,G,sfx_wpnup) :- !, give_weapon(P,3,D,G), msg(P,'GOTCHAINGUN').
item_(spr_csaw,P,_,G,sfx_wpnup) :- !, give_weapon(P,7,0,G), msg(P,'GOTCHAINSAW').
item_(spr_laun,P,_,G,sfx_wpnup) :- !, give_weapon(P,4,0,G), msg(P,'GOTLAUNCHER').
item_(spr_plas,P,_,G,sfx_wpnup) :- !, give_weapon(P,5,0,G), msg(P,'GOTPLASMA').
item_(spr_shot,P,D,G,sfx_wpnup) :- !, give_weapon(P,2,D,G), msg(P,'GOTSHOTGUN').
item_(spr_sgn2,P,D,G,sfx_wpnup) :- !, give_weapon(P,8,D,G), msg(P,'GOTSHOTGUN2').
key(C,Msg,P,G) :- ( at(P^cards,C) =:= 0 -> msg(P,Msg) ; true ), give_card(P,C), G^netgame =:= 0.

kill_mobj(Src,T,G) :-
    Ty is T^type,
    F1 is T^flags /\ \(mf_shootable\/mf_float\/mf_skullfly),
    ( Ty =\= mt_skull -> F2 is F1 /\ \mf_nogravity ; F2=F1 ),
    T^flags := F2 \/ mf_corpse \/ mf_dropoff, T^height := T^height>>2,
    TP is T^player,
    ( Src \== 0, SP is Src^player, SP =\= 0 -> P is at(G^players,SP-1),
        ( T^flags /\ mf_countkill =\= 0 -> P^killcount := P^killcount+1 ; true ),
        ( TP =\= 0 -> Fr is P^frags, at(Fr,TP-1) := at(Fr,TP-1)+1 ; true )
    ; G^netgame =:= 0, T^flags /\ mf_countkill =\= 0 -> P0 is at(G^players,0), P0^killcount := P0^killcount+1
    ; true ),
    ( TP =\= 0 -> Pl is at(G^players,TP-1),
        ( Src == 0 -> Fg is Pl^frags, at(Fg,TP-1) := at(Fg,TP-1)+1 ; true ),
        T^flags := T^flags /\ \mf_solid, Pl^playerstate := 1, drop_weapon(Pl,G)
    ; true ),
    Inf is at(G^mobjinfo,Ty),
    ( T^health < -Inf^spawnhealth, Inf^xdeathstate =\= 0 -> setst(T,Inf^xdeathstate,G) ; setst(T,Inf^deathstate,G) ),
    R is prandom(G), T^tics := max(1,T^tics-(R/\3)),
    ( drop_item(Ty,It) -> spawn_mobj(T^x,T^y,-0x80000000,It,G,M), M^flags := M^flags \/ mf_dropped ; true ).
drop_item(mt_wolfss,mt_clip). drop_item(mt_possessed,mt_clip).
drop_item(mt_shotguy,mt_shotgun). drop_item(mt_chainguy,mt_chaingun).

damage_mobj(T,Infl,Src,D0,G) :-
    ( T^flags /\ mf_shootable =:= 0 -> true ; T^health =< 0 -> true
    ; ( T^flags /\ mf_skullfly =\= 0 -> T^momx := 0, T^momy := 0, T^momz := 0 ; true ),
      Pn is T^player, ( Pn =\= 0 -> P is at(G^players,Pn-1) ; P=0 ),
      ( Pn =\= 0, G^gameskill =:= 0 -> D1 is D0>>1 ; D1=D0 ),
      Inf is at(G^mobjinfo,T^type),
      ( Infl \== 0, T^flags /\ mf_noclip =:= 0,
        ( Src == 0 -> true ; Src^player =:= 0 -> true ; SPl is at(G^players,Src^player-1), SPl^readyweapon =\= 7 ) ->
          A0 is pta2(Infl^x,Infl^y,T^x,T^y,G), Th0 is w(w(D1*8192)*100)//Inf^mass,
          ( D1 < 40, D1 > T^health, w(T^z-Infl^z) > 0x400000, prandom(G) /\ 1 =\= 0 ->
              A is u(A0+0x80000000), Th is w(Th0*4) ; A=A0, Th=Th0 ),
          thrust(T,A,Th,G)
      ; true ),
      ( Pn =\= 0 -> S is at(G^sectors,T^secnum),
          ( S^sspecial =:= 11, D1 >= T^health -> D2 is T^health-1 ; D2=D1 ),
          ( D2 < 1000, ( P^cheats /\ 2 =\= 0 ; at(P^powers,0) =\= 0 ) -> D=none
          ; At is P^armortype,
            ( At =\= 0 -> ( At =:= 1 -> S0 is D2//3 ; S0 is D2//2 ),
                ( P^armorpoints =< S0 -> S1 is P^armorpoints, P^armortype := 0 ; S1=S0 ),
                P^armorpoints := P^armorpoints-S1, D is D2-S1
            ; D=D2 ),
            P^phealth := max(0,P^phealth-D),
            ( Src == 0 -> P^attacker := 0 ; P^attacker := Src^id ),
            P^damagecount := min(100,P^damagecount+D) )
      ; D=D1 ),
      ( D == none -> true
      ; H is T^health-D, T^health := H,
        ( H =< 0 -> kill_mobj(Src,T,G)
        ; ( prandom(G) < Inf^painchance, T^flags /\ mf_skullfly =:= 0 ->
              T^flags := T^flags \/ mf_justhit, setst(T,Inf^painstate,G) ; true ),
          T^reactiontime := 0,
          ( ( T^threshold =:= 0 ; T^type =:= mt_vile ), Src \== 0, Src^id =\= T^id, Src^type =\= mt_vile ->
              T^target := Src^id, T^threshold := 100,
              ( T^state =:= Inf^spawnstate, Inf^seestate =\= 0 -> setst(T,Inf^seestate,G) ; true )
          ; true ) ) ) ).
