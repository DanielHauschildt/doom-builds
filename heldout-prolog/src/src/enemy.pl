% Monster AI and actions (spec 06)
noise_alert(T,E,G) :- VC is G^validcount+1, G^validcount := VC, S is at(G^sectors,E^secnum), rec_sound(S,0,T^id,VC,G).
rec_sound(S,SB,T,VC,G) :-
    ( S^svalid =:= VC, S^soundtraversed =< SB+1 -> true
    ; S^svalid := VC, S^soundtraversed := SB+1, S^soundtarget := T,
      Ls is S^slines, N is S^linecount, rec_lines(1,N,Ls,S,SB,T,VC,G) ).
rec_lines(I,N,Ls,S,SB,T,VC,G) :-
    ( I > N -> true
    ; arg(I,Ls,L), I1 is I+1, F is L^lflags,
      ( F /\ 4 =:= 0 -> true
      ; line_opening(L,G), G^openrange =< 0 -> true
      ; Sd0 is L^lside0, Sc0 is Sd0^sidesec, Sd1 is L^lside1, Sc1 is Sd1^sidesec,
        ( Sc0^sid =:= S^sid -> O=Sc1 ; O=Sc0 ),
        ( F /\ 64 =\= 0 -> ( SB =:= 0 -> rec_sound(O,1,T,VC,G) ; true ) ; rec_sound(O,SB,T,VC,G) ) ),
      rec_lines(I1,N,Ls,S,SB,T,VC,G) ).

check_melee_range(A,G) :-
    A^target =\= 0, P is mobj(A^target,G), Inf is at(G^mobjinfo,P^type),
    D is approxdist(w(P^x-A^x),w(P^y-A^y)), D < 44*65536+Inf^iradius, check_sight(A,P,G).

check_missile_range(A,G) :-
    T is mobj(A^target,G), check_sight(A,T,G),
    ( A^flags /\ mf_justhit =\= 0 -> A^flags := A^flags /\ \mf_justhit
    ; A^reactiontime =:= 0,
      Ty is A^type, Inf is at(G^mobjinfo,Ty),
      D0 is approxdist(w(A^x-T^x),w(A^y-T^y))-0x400000,
      ( Inf^meleestate =:= 0 -> D1 is (D0-0x800000)>>16 ; D1 is D0>>16 ),
      ( Ty =:= mt_vile -> D1 =< 896 ; true ),
      ( Ty =:= mt_undead -> D1 >= 196, D2 is D1>>1 ; D2=D1 ),
      ( ( Ty =:= mt_cyborg ; Ty =:= mt_spider ; Ty =:= mt_skull ) -> D3 is D2>>1 ; D3=D2 ),
      D4 is min(200,D3), ( Ty =:= mt_cyborg -> D5 is min(160,D4) ; D5=D4 ),
      prandom(G) >= D5 ).

dirspeed(0,65536,0). dirspeed(1,47000,47000). dirspeed(2,0,65536). dirspeed(3,-47000,47000).
dirspeed(4,-65536,0). dirspeed(5,-47000,-47000). dirspeed(6,0,-65536). dirspeed(7,47000,-47000).
opposite(0,4). opposite(1,5). opposite(2,6). opposite(3,7). opposite(4,0). opposite(5,1). opposite(6,2). opposite(7,3). opposite(8,8).

p_move(A,G) :-
    D is A^movedir, D =\= 8, dirspeed(D,XS,YS), Inf is at(G^mobjinfo,A^type), Sp is Inf^ispeed,
    X is w(A^x+Sp*XS), Y is w(A^y+Sp*YS),
    ( try_move(A,X,Y,G) ->
        F is A^flags /\ \mf_infloat, A^flags := F,
        ( F /\ mf_float =:= 0 -> A^z := A^floorz ; true )
    ; A^flags /\ mf_float =\= 0, G^floatok =\= 0 ->
        ( A^z < G^tmfloorz -> A^z := A^z+0x40000 ; A^z := A^z-0x40000 ),
        A^flags := A^flags \/ mf_infloat
    ; N is G^numspechit, N =\= 0, A^movedir := 8, move_specials(N,A,0,Good,G), Good =:= 1 ).
move_specials(O,A,Gd0,Gd,G) :- N is O-1, G^numspechit := N,
    ( O =:= 0 -> Gd=Gd0
    ; L is at(G^lines,at(G^spechit,N)),
      ( use_special_line(A,L,0,G) -> Gd1=1 ; Gd1=Gd0 ),
      N2 is G^numspechit, move_specials(N2,A,Gd1,Gd,G) ).

try_walk(A,G) :- p_move(A,G), A^movecount := prandom(G)/\15.

new_chase_dir(A,G) :-
    Old is A^movedir, opposite(Old,TA), T is mobj(A^target,G),
    DX is w(T^x-A^x), DY is w(T^y-A^y),
    ( DX > 0xA0000 -> D1=0 ; DX < -0xA0000 -> D1=4 ; D1=8 ),
    ( DY < -0xA0000 -> D2=6 ; DY > 0xA0000 -> D2=2 ; D2=8 ),
    ( D1 =\= 8, D2 =\= 8,
      ( DY < 0 -> ( DX > 0 -> Dg=7 ; Dg=5 ) ; DX > 0 -> Dg=1 ; Dg=3 ),
      A^movedir := Dg, Dg =\= TA, try_walk(A,G) -> true
    ; R is prandom(G),
      ( ( R > 200 ; abs(DY) > abs(DX) ) -> E1=D2, E2=D1 ; E1=D1, E2=D2 ),
      ( E1 =:= TA -> F1=8 ; F1=E1 ), ( E2 =:= TA -> F2=8 ; F2=E2 ),
      ( F1 =\= 8, A^movedir := F1, try_walk(A,G) -> true
      ; F2 =\= 8, A^movedir := F2, try_walk(A,G) -> true
      ; Old =\= 8, A^movedir := Old, try_walk(A,G) -> true
      ; R2 is prandom(G)/\1, ( R2 =:= 1 -> Ds=[0,1,2,3,4,5,6,7] ; Ds=[7,6,5,4,3,2,1,0] ),
        try_dirs(Ds,TA,A,G) -> true
      ; TA =\= 8, A^movedir := TA, try_walk(A,G) -> true
      ; A^movedir := 8 ) ).
try_dirs([D|Ds],TA,A,G) :-
    ( D =\= TA, A^movedir := D, try_walk(A,G) -> true ; try_dirs(Ds,TA,A,G) ).

look_for_players(A,All,G) :- St is (A^lastlook-1)/\3, lfp(0,St,A,All,G).
lfp(C,Stop,A,All,G) :-
    LL is A^lastlook,
    ( at(G^playeringame,LL) =:= 0 -> lfp_next(C,Stop,A,All,G)
    ; C =:= 2 -> fail ; LL =:= Stop -> fail
    ; C1 is C+1, P is at(G^players,LL),
      ( P^phealth =< 0 -> lfp_next(C1,Stop,A,All,G)
      ; PM is mobj(P^mo,G), \+ check_sight(A,PM,G) -> lfp_next(C1,Stop,A,All,G)
      ; PM is mobj(P^mo,G),
        ( All =:= 0, An is u(pta2(A^x,A^y,PM^x,PM^y,G)-A^angle), An > 0x40000000, An < 0xC0000000,
          approxdist(w(PM^x-A^x),w(PM^y-A^y)) > 0x400000 -> lfp_next(C1,Stop,A,All,G)
        ; A^target := PM^id ) ) ).
lfp_next(C,Stop,A,All,G) :- A^lastlook := (A^lastlook+1)/\3, lfp(C,Stop,A,All,G).

boss_sound(A,S,G) :- ( ( A^type =:= mt_spider ; A^type =:= mt_cyborg ) -> start_sound(0,S,G) ; start_sound(A,S,G) ).
face(A,G) :-
    T0 is A^target,
    ( T0 =:= 0 -> true
    ; T is mobj(T0,G), A^flags := A^flags /\ \mf_ambush, An is pta2(A^x,A^y,T^x,T^y,G),
      ( T^flags /\ mf_shadow =\= 0 -> A^angle := u(An+((prandom(G)-prandom(G))<<21)) ; A^angle := An ) ).
targ(A,G,T) :- A^target =\= 0, T is mobj(A^target,G).
bullet(A,An,Sl,G) :- A2 is u(An+((prandom(G)-prandom(G))<<20)), D is ((prandom(G) mod 5)+1)*3, line_attack(A,A2,0x8000000,Sl,D,G).
refire(A,Th,G) :- face(A,G),
    ( prandom(G) < Th -> true
    ; targ(A,G,T), T^health > 0, check_sight(A,T,G) -> true
    ; Inf is at(G^mobjinfo,A^type), setst(A,Inf^seestate,G) ).
missile(A,Ty,G) :- T is mobj(A^target,G), spawn_missile(A,T,Ty,G,_).
melee_or_missile(A,Snd,Md,Mul,Ty,G) :-
    ( check_melee_range(A,G) -> ( Snd =\= 0 -> start_sound(A,Snd,G) ; true ),
        D is (prandom(G) mod Md+1)*Mul, T is mobj(A^target,G), damage_mobj(T,A,A,D,G)
    ; missile(A,Ty,G) ).

act(a_look,A,G) :-
    A^threshold := 0, S is at(G^sectors,A^secnum), Tg is S^soundtarget,
    ( Tg =\= 0, TM is mobj(Tg,G), TM^flags /\ mf_shootable =\= 0, A^target := Tg,
      ( A^flags /\ mf_ambush =\= 0 -> check_sight(A,TM,G) ; true ) -> see_you(A,G)
    ; look_for_players(A,0,G) -> see_you(A,G) ; true ).
act(a_chase,A,G) :- chase(A,G).
act(a_facetarget,A,G) :- face(A,G).
act(a_posattack,A,G) :- ( targ(A,G,_) -> face(A,G), An is A^angle, aim_line_attack(A,An,0x8000000,G,Sl), start_sound(A,sfx_pistol,G), bullet(A,An,Sl,G) ; true ).
act(a_sposattack,A,G) :- ( targ(A,G,_) -> start_sound(A,sfx_shotgn,G), face(A,G), An is A^angle, aim_line_attack(A,An,0x8000000,G,Sl),
    bullet(A,An,Sl,G), bullet(A,An,Sl,G), bullet(A,An,Sl,G) ; true ).
act(a_cposattack,A,G) :- ( targ(A,G,_) -> start_sound(A,sfx_shotgn,G), face(A,G), An is A^angle, aim_line_attack(A,An,0x8000000,G,Sl), bullet(A,An,Sl,G) ; true ).
act(a_cposrefire,A,G) :- refire(A,40,G).
act(a_spidrefire,A,G) :- refire(A,10,G).
act(a_bspiattack,A,G) :- ( targ(A,G,_) -> face(A,G), missile(A,mt_arachplaz,G) ; true ).
act(a_troopattack,A,G) :- ( targ(A,G,_) -> face(A,G), melee_or_missile(A,sfx_claw,8,3,mt_troopshot,G) ; true ).
act(a_sargattack,A,G) :- ( targ(A,G,T) -> face(A,G),
    ( check_melee_range(A,G) -> D is ((prandom(G) mod 10)+1)*4, damage_mobj(T,A,A,D,G) ; true ) ; true ).
act(a_headattack,A,G) :- ( targ(A,G,_) -> face(A,G), melee_or_missile(A,0,6,10,mt_headshot,G) ; true ).
act(a_cyberattack,A,G) :- ( targ(A,G,_) -> face(A,G), missile(A,mt_rocket,G) ; true ).
act(a_bruisattack,A,G) :- ( targ(A,G,_) -> melee_or_missile(A,sfx_claw,8,10,mt_bruisershot,G) ; true ).
act(a_skelmissile,A,G) :- ( targ(A,G,T) -> face(A,G), A^z := w(A^z+0x100000), spawn_missile(A,T,mt_tracer,G,M), A^z := w(A^z-0x100000),
    M^x := w(M^x+M^momx), M^y := w(M^y+M^momy), M^tracer := T^id ; true ).
act(a_tracer,A,G) :- ( G^gametic /\ 3 =\= 0 -> true ; tracer(A,G) ).
act(a_skelwhoosh,A,G) :- ( targ(A,G,_) -> face(A,G), start_sound(A,sfx_skeswg,G) ; true ).
act(a_skelfist,A,G) :- ( targ(A,G,T) -> face(A,G),
    ( check_melee_range(A,G) -> D is ((prandom(G) mod 10)+1)*6, start_sound(A,sfx_skepch,G), damage_mobj(T,A,A,D,G) ; true ) ; true ).
act(a_vilechase,A,G) :- vile_chase(A,G).
act(a_vilestart,A,G) :- start_sound(A,sfx_vilatk,G).
act(a_viletarget,A,G) :- ( targ(A,G,T) -> face(A,G), spawn_mobj(T^x,T^x,T^z,mt_fire,G,F), A^tracer := F^id, F^target := A^id, F^tracer := T^id, fire(F,G) ; true ).
act(a_startfire,A,G) :- start_sound(A,sfx_flamst,G), fire(A,G).
act(a_firecrackle,A,G) :- start_sound(A,sfx_flame,G), fire(A,G).
act(a_fire,A,G) :- fire(A,G).
act(a_vileattack,A,G) :-
    ( targ(A,G,T) -> face(A,G),
        ( check_sight(A,T,G) -> start_sound(A,sfx_barexp,G), damage_mobj(T,A,A,20,G),
            Inf is at(G^mobjinfo,T^type), T^momz := 65536000//Inf^mass, An is A^angle>>19, Sin is G^finesine,
            ( A^tracer =\= 0 -> F is mobj(A^tracer,G), F^x := w(T^x-fmul(0x180000,at(Sin,An+2048))), F^y := w(T^y-fmul(0x180000,at(Sin,An))),
                radius_attack(F,A,70,G) ; true )
        ; true ) ; true ).
act(a_fatraise,A,G) :- face(A,G), start_sound(A,sfx_manatk,G).
act(a_fatattack1,A,G) :- face(A,G), A^angle := u(A^angle+0x08000000), missile(A,mt_fatshot,G), fat_missile(A,0x08000000,G).
act(a_fatattack2,A,G) :- face(A,G), A^angle := u(A^angle-0x08000000), missile(A,mt_fatshot,G), fat_missile(A,-0x10000000,G).
act(a_fatattack3,A,G) :- face(A,G), fat_missile(A,-0x04000000,G), fat_missile(A,0x04000000,G).
act(a_skullattack,A,G) :- skull_attack(A,G).
act(a_painattack,A,G) :- ( targ(A,G,_) -> face(A,G), pain_shoot(A,A^angle,G) ; true ).
act(a_paindie,A,G) :- A^flags := A^flags /\ \mf_solid, pain_shoot(A,u(A^angle+0x40000000),G), pain_shoot(A,u(A^angle+0x80000000),G), pain_shoot(A,u(A^angle+0xC0000000),G).
act(a_scream,A,G) :- Inf is at(G^mobjinfo,A^type), S is Inf^deathsound,
    ( S =:= 0 -> true
    ; ( S >= sfx_podth1, S =< sfx_podth3 -> S1 is sfx_podth1+prandom(G) mod 3 ; S >= sfx_bgdth1, S =< sfx_bgdth2 -> S1 is sfx_bgdth1+prandom(G) mod 2 ; S1=S ),
      boss_sound(A,S1,G) ).
act(a_xscream,A,G) :- start_sound(A,sfx_slop,G).
act(a_pain,A,G) :- Inf is at(G^mobjinfo,A^type), ( Inf^painsound =\= 0 -> start_sound(A,Inf^painsound,G) ; true ).
act(a_fall,A,_) :- A^flags := A^flags /\ \mf_solid.
act(a_explode,A,G) :- ( A^target =\= 0 -> S is mobj(A^target,G) ; S=0 ), radius_attack(A,S,128,G).
act(a_playerscream,A,G) :- ( G^gamemode =:= 2, A^health < -50 -> S=sfx_pdiehi ; S=sfx_pldeth ), start_sound(A,S,G).
act(a_keendie,A,G) :- A^flags := A^flags /\ \mf_solid, ( other_alive(A,G) -> true ; do_door_tag(666,3,G,_) ).
act(a_bossdeath,A,G) :- boss_death(A,G).
act(a_bfgspray,A,G) :- forall(between(0,39,I),bfg_ray(I,A,G)).
act(a_hoof,A,G) :- start_sound(A,sfx_hoof,G), chase(A,G).
act(a_metal,A,G) :- start_sound(A,sfx_metal,G), chase(A,G).
act(a_babymetal,A,G) :- start_sound(A,sfx_bspwlk,G), chase(A,G).
act(a_brainawake,_,G) :- G^numbraintargets := 0, G^braintargeton := 0,
    forall(live_mobj(G,M),( M^type =:= mt_bosstarget -> N is G^numbraintargets, at(G^braintargets,N) := M^id, G^numbraintargets := N+1 ; true )),
    start_sound(0,sfx_bossit,G).
act(a_brainpain,_,G) :- start_sound(0,sfx_bospn,G).
act(a_brainscream,A,G) :-
    forall(between(0,64,I),( X is w(A^x-196*65536+I*8*65536), Y is w(A^y-320*65536), brain_rocket(X,Y,G) )), start_sound(0,sfx_bosdth,G).
act(a_brainexplode,A,G) :- X is w(A^x+(prandom(G)-prandom(G))*2048), brain_rocket(X,A^y,G).
act(a_braindie,_,G) :- exit_level(G).
act(a_brainspit,A,G) :-
    E is G^braineasy xor 1, G^braineasy := E,
    ( G^gameskill =< 1, E =:= 0 -> true ; G^numbraintargets =:= 0 -> true
    ; BT is G^braintargeton, T is mobj(at(G^braintargets,BT),G), G^braintargeton := (BT+1) mod G^numbraintargets,
      spawn_missile(A,T,mt_spawnshot,G,M), M^target := T^id, St is at(G^states,M^state),
      ( M^momy =:= 0 -> R=0 ; R is (w(T^y-A^y)//M^momy)//St^st_tics ), M^reactiontime := R, start_sound(0,sfx_bospit,G) ).
act(a_spawnsound,A,G) :- start_sound(A,sfx_boscub,G), spawn_fly(A,G).
act(a_spawnfly,A,G) :- spawn_fly(A,G).

see_you(A,G) :- Inf is at(G^mobjinfo,A^type), S is Inf^seesound,
    ( S =\= 0 ->
        ( S >= sfx_posit1, S =< sfx_posit3 -> S1 is sfx_posit1+prandom(G) mod 3 ; S >= sfx_bgsit1, S =< sfx_bgsit2 -> S1 is sfx_bgsit1+prandom(G) mod 2 ; S1=S ),
        boss_sound(A,S1,G) ; true ),
    setst(A,Inf^seestate,G).

chase(A,G) :-
    ( A^reactiontime =\= 0 -> A^reactiontime := A^reactiontime-1 ; true ),
    Tg is A^target,
    ( A^threshold =\= 0 -> ( ( Tg =:= 0 ; TM0 is mobj(Tg,G), TM0^health =< 0 ) -> A^threshold := 0 ; A^threshold := A^threshold-1 ) ; true ),
    MD is A^movedir,
    ( MD < 8 -> An is A^angle /\ 0xE0000000, Dl is w(An-(MD<<29)),
        ( Dl > 0 -> A^angle := u(An-0x20000000) ; Dl < 0 -> A^angle := u(An+0x20000000) ; A^angle := An ) ; true ),
    Inf is at(G^mobjinfo,A^type),
    ( ( Tg =:= 0 ; TM is mobj(Tg,G), TM^flags /\ mf_shootable =:= 0 ) ->
        ( look_for_players(A,1,G) -> true ; setst(A,Inf^spawnstate,G) )
    ; A^flags /\ mf_justattacked =\= 0 -> A^flags := A^flags /\ \mf_justattacked,
        ( G^gameskill =\= 4, G^fastparm =:= 0 -> new_chase_dir(A,G) ; true )
    ; Inf^meleestate =\= 0, check_melee_range(A,G) ->
        ( Inf^attacksound =\= 0 -> start_sound(A,Inf^attacksound,G) ; true ), setst(A,Inf^meleestate,G)
    ; Inf^missilestate =\= 0, \+ ( G^gameskill < 4, G^fastparm =:= 0, A^movecount =\= 0 ), check_missile_range(A,G) ->
        setst(A,Inf^missilestate,G), A^flags := A^flags \/ mf_justattacked
    ; G^netgame =\= 0, A^threshold =:= 0, TM2 is mobj(Tg,G), \+ check_sight(A,TM2,G), look_for_players(A,1,G) -> true
    ; MC is A^movecount-1, A^movecount := MC,
      ( MC >= 0, p_move(A,G) -> true ; new_chase_dir(A,G) ),
      ( Inf^activesound =\= 0, prandom(G) < 3 -> start_sound(A,Inf^activesound,G) ; true ) ).

tracer(A,G) :-
    spawn_puff(A^x,A^y,A^z,G),
    spawn_mobj(w(A^x-A^momx),w(A^y-A^momy),A^z,mt_smoke,G,T), T^momz := 0x10000,
    R is prandom(G), T^tics := max(1,T^tics-(R/\3)),
    ( A^tracer =\= 0, D is mobj(A^tracer,G), D^health > 0 ->
        Ex is pta2(A^x,A^y,D^x,D^y,G), An is A^angle,
        ( Ex =:= An -> true
        ; u(Ex-An) > 0x80000000 -> N is u(An-0x0C000000), ( u(Ex-N) < 0x80000000 -> A^angle := Ex ; A^angle := N )
        ; N is u(An+0x0C000000), ( u(Ex-N) > 0x80000000 -> A^angle := Ex ; A^angle := N ) ),
        Inf is at(G^mobjinfo,A^type), Sp is Inf^ispeed, set_mom(A,Sp,A^angle,G),
        Ds is max(1,approxdist(w(D^x-A^x),w(D^y-A^y))//Sp), Sl is w(D^z+0x280000-A^z)//Ds,
        ( Sl < A^momz -> A^momz := A^momz-0x2000 ; A^momz := A^momz+0x2000 )
    ; true ).

fire(F,G) :-
    ( F^tracer =:= 0 -> true
    ; D is mobj(F^tracer,G), V is mobj(F^target,G),
      ( check_sight(V,D,G) -> An is D^angle>>19, Sin is G^finesine,
          unset_position(F,G), F^x := w(D^x+fmul(0x180000,at(Sin,An+2048))), F^y := w(D^y+fmul(0x180000,at(Sin,An))), F^z := D^z,
          set_position(F,G) ; true ) ).

vile_chase(A,G) :-
    MD is A^movedir,
    ( MD =\= 8, dirspeed(MD,XS,YS), Inf is at(G^mobjinfo,A^type), Sp is Inf^ispeed, VX is w(A^x+Sp*XS), VY is w(A^y+Sp*YS),
      OX is G^bmaporgx, OY is G^bmaporgy,
      XL is w(VX-OX-0x400000)>>23, XH is w(VX-OX+0x400000)>>23, YL is w(VY-OY-0x400000)>>23, YH is w(VY-OY+0x400000)>>23,
      vile_cells(XL,XH,YL,YH,YL,VX,VY,G,C) ->
        Old is A^target, A^target := C^id, face(A,G), A^target := Old,
        setst(A,s_vile_heal1,G), start_sound(C,sfx_slop,G), CI is at(G^mobjinfo,C^type),
        setst(C,CI^raisestate,G), C^height := C^height<<2, C^flags := CI^iflags, C^health := CI^spawnhealth, C^target := 0
    ; chase(A,G) ).
vile_cells(BX,XH,YL,YH,BY,VX,VY,G,C) :-
    ( BX > XH -> fail
    ; BY > YH -> BX1 is BX+1, vile_cells(BX1,XH,YL,YH,YL,VX,VY,G,C)
    ; cell_head(BX,BY,G,H), vile_chain(H,VX,VY,G,C) -> true
    ; BY1 is BY+1, vile_cells(BX,XH,YL,YH,BY1,VX,VY,G,C) ).
vile_chain(H,VX,VY,G,C) :-
    H =\= 0, M is mobj(H,G),
    ( M^flags /\ mf_corpse =\= 0, M^tics =:= -1, Inf is at(G^mobjinfo,M^type), Inf^raisestate =\= 0,
      MD is Inf^iradius+0x140000, abs(w(M^x-VX)) =< MD, abs(w(M^y-VY)) =< MD,
      M^momx := 0, M^momy := 0, M^height := M^height<<2,
      ( check_position(M,M^x,M^y,G) -> Ok=1 ; Ok=0 ), M^height := M^height>>2, Ok =:= 1 -> C=M
    ; N is M^bnext, vile_chain(N,VX,VY,G,C) ).

fat_missile(A,DA,G) :- T is mobj(A^target,G), spawn_missile(A,T,mt_fatshot,G,M), An is u(M^angle+DA), M^angle := An,
    Inf is at(G^mobjinfo,mt_fatshot), set_mom(M,Inf^ispeed,An,G).

skull_attack(A,G) :-
    ( A^target =:= 0 -> true
    ; D is mobj(A^target,G), A^flags := A^flags \/ mf_skullfly, Inf is at(G^mobjinfo,A^type),
      start_sound(A,Inf^attacksound,G), face(A,G), set_mom(A,0x140000,A^angle,G),
      Ds is max(1,approxdist(w(D^x-A^x),w(D^y-A^y))//0x140000), A^momz := w(D^z+(D^height>>1)-A^z)//Ds ).
pain_shoot(A,An,G) :-
    count_skulls(G^thead,0,C,G),
    ( C > 20 -> true
    ; AI is at(G^mobjinfo,A^type), SI is at(G^mobjinfo,mt_skull), Ps is 0x40000+3*(AI^iradius+SI^iradius)//2,
      F is An>>19, Sin is G^finesine,
      spawn_mobj(w(A^x+fmul(Ps,at(Sin,F+2048))),w(A^y+fmul(Ps,at(Sin,F))),w(A^z+0x80000),mt_skull,G,N),
      ( try_move(N,N^x,N^y,G) -> N^target := A^target, skull_attack(N,G) ; damage_mobj(N,A,A,10000,G) ) ).
count_skulls(Id,C0,C,G) :- ( Id =:= 0 -> C=C0 ; M is mobj(Id,G), ( M^tkind =:= 0, M^type =:= mt_skull -> C1 is C0+1 ; C1=C0 ), N is M^tnext, count_skulls(N,C1,C,G) ).

% enumerate live mobjs in thinker order (nondeterministic)
live_mobj(G,M) :- H is G^thead, lmo(H,G,M).
lmo(Id,G,M) :- Id =\= 0, T is mobj(Id,G), ( T^tkind =:= 0, M=T ; N is T^tnext, lmo(N,G,M) ).
other_alive(A,G) :- live_mobj(G,M), M^type =:= A^type, M^id =\= A^id, M^health > 0, !.

boss_death(A,G) :-
    Ty is A^type, Map is G^gamemap, Ep is G^gameepisode,
    ( boss_ok(G^gamemode,Ep,Map,Ty,G),
      ( between(0,3,I), at(G^playeringame,I) =\= 0, P is at(G^players,I), P^phealth > 0 -> true ),
      \+ other_alive(A,G) ->
        ( G^gamemode =:= 2 ->
            ( Ty =:= mt_fatso -> do_floor_tag(666,1,0,G,_) ; Ty =:= mt_baby -> do_floor_tag(667,5,0,G,_) ; exit_level(G) )
        ; Ep =:= 1 -> do_floor_tag(666,1,0,G,_)
        ; Ep =:= 4, Map =:= 6 -> do_door_tag(666,6,G,_)
        ; Ep =:= 4, Map =:= 8 -> do_floor_tag(666,1,0,G,_)
        ; exit_level(G) )
    ; true ).
boss_ok(GM,Ep,Map,Ty,G) :-
    ( GM =:= 2 -> Map =:= 7, ( Ty =:= mt_fatso -> true ; Ty =:= mt_baby )
    ; G^gameversion < 7 -> Map =:= 8, ( Ty =:= mt_bruiser -> Ep =:= 1 ; true )
    ; Ep =:= 1 -> Map =:= 8, Ty =:= mt_bruiser
    ; Ep =:= 2 -> Map =:= 8, Ty =:= mt_cyborg
    ; Ep =:= 3 -> Map =:= 8, Ty =:= mt_spider
    ; Ep =:= 4 -> ( Map =:= 6 -> Ty =:= mt_cyborg ; Map =:= 8, Ty =:= mt_spider )
    ; Map =:= 8 ).

bfg_ray(I,A,G) :-
    An is u(A^angle-0x20000000+0x01999999*I), S is mobj(A^target,G), aim_line_attack(S,An,0x4000000,G,_), L is G^linetarget,
    ( L =:= 0 -> true
    ; T is mobj(L,G), spawn_mobj(T^x,T^y,w(T^z+(T^height>>2)),mt_extrabfg,G,_), bfg_dmg(15,0,D,G), damage_mobj(T,S,S,D,G) ).
bfg_dmg(N,D0,D,G) :- ( N =:= 0 -> D=D0 ; D1 is D0+(prandom(G)/\7)+1, N1 is N-1, bfg_dmg(N1,D1,D,G) ).

brain_rocket(X,Y,G) :- Z is 128+prandom(G)*131072, spawn_mobj(X,Y,Z,mt_rocket,G,T), T^momz := prandom(G)*512,
    setst(T,s_brainexplode1,G), R is prandom(G), T^tics := max(1,T^tics-(R/\7)).

spawn_fly(A,G) :-
    R0 is A^reactiontime-1, A^reactiontime := R0,
    ( R0 =\= 0 -> true
    ; T is mobj(A^target,G), spawn_mobj(T^x,T^y,T^z,mt_spawnfire,G,F), start_sound(F,sfx_telept,G),
      R is prandom(G),
      ( R<50 -> Ty=mt_troop ; R<90 -> Ty=mt_sergeant ; R<120 -> Ty=mt_shadows ; R<130 -> Ty=mt_pain ; R<160 -> Ty=mt_head
      ; R<162 -> Ty=mt_vile ; R<172 -> Ty=mt_undead ; R<192 -> Ty=mt_baby ; R<222 -> Ty=mt_fatso ; R<246 -> Ty=mt_knight ; Ty=mt_bruiser ),
      spawn_mobj(T^x,T^y,T^z,Ty,G,N),
      ( look_for_players(N,1,G) -> Inf is at(G^mobjinfo,Ty), setst(N,Inf^seestate,G) ; true ),
      ( teleport_move(N,N^x,N^y,G) -> true ; true ), remove_mobj(A,G) ).
