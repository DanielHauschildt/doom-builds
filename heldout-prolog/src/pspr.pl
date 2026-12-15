% Player weapon sprites (spec 07 sections 1-2).  Psp index 0 = weapon, 1 = flash.
set_psprite(P,I,S,G) :-
    Ps is at(P^psps,I),
    ( S =:= 0 -> Ps^pstate := -1
    ; St is at(G^states,S), Ps^pstate := S, Ps^ptics := St^st_tics,
      ( St^st_misc1 =\= 0 -> Ps^psx := St^st_misc1<<16, Ps^psy := St^st_misc2<<16 ; true ),
      A is St^st_action, ( A == 0 -> true ; pact(A,P,Ps,G) -> true ; fatal("psprite action ~w failed",[A]) ),
      S2 is Ps^pstate,
      ( S2 =:= -1 -> true
      ; Ps^ptics =:= 0 -> St2 is at(G^states,S2), N is St2^st_next, set_psprite(P,I,N,G) ; true ) ).
move_psprites(P,G) :- mpsp(0,P,G), mpsp(1,P,G), A is at(P^psps,0), B is at(P^psps,1), B^psx := A^psx, B^psy := A^psy.
mpsp(I,P,G) :- Ps is at(P^psps,I), S is Ps^pstate,
    ( S =:= -1 -> true ; T is Ps^ptics, T =:= -1 -> true
    ; T1 is Ps^ptics-1, Ps^ptics := T1, ( T1 =:= 0 -> St is at(G^states,S), set_psprite(P,I,St^st_next,G) ; true ) ).
setup_psprites(P,G) :- A is at(P^psps,0), B is at(P^psps,1), A^pstate := -1, B^pstate := -1,
    P^pendingweapon := P^readyweapon, bring_up_weapon(P,G).
bring_up_weapon(P,G) :-
    ( P^pendingweapon =:= 10 -> P^pendingweapon := P^readyweapon ; true ),
    W is P^pendingweapon, ( W =:= 7 -> start_sound(mobj(P^mo,G),sfx_sawup,G) ; true ),
    WI is at(G^weaponinfo,W), P^pendingweapon := 10, Ps is at(P^psps,0), Ps^psy := 0x800000,
    set_psprite(P,0,WI^upstate,G).
check_ammo(P,G) :-
    RW is P^readyweapon, WI is at(G^weaponinfo,RW), A is WI^wammo, Am is P^ammo,
    ( RW =:= 6 -> C=40 ; RW =:= 8 -> C=2 ; C=1 ),
    ( A =:= 5 -> true ; at(Am,A) >= C -> true
    ; W is P^weaponowned, GM is G^gamemode,
      ( at(W,5) =\= 0, at(Am,2) > 0, GM =\= 0 -> N=5
      ; at(W,8) =\= 0, at(Am,1) > 2, GM =:= 2 -> N=8
      ; at(W,3) =\= 0, at(Am,0) > 0 -> N=3
      ; at(W,2) =\= 0, at(Am,1) > 0 -> N=2
      ; at(Am,0) > 0 -> N=1
      ; at(W,7) =\= 0 -> N=7
      ; at(W,4) =\= 0, at(Am,3) > 0 -> N=4
      ; at(W,6) =\= 0, at(Am,2) > 40, GM =\= 0 -> N=6 ; N=0 ),
      P^pendingweapon := N, set_psprite(P,0,WI^downstate,G), fail ).
fire_weapon(P,G) :-
    ( check_ammo(P,G) -> M is mobj(P^mo,G), setst(M,s_play_atk1,G), WI is at(G^weaponinfo,P^readyweapon),
        set_psprite(P,0,WI^atkstate,G), noise_alert(M,M,G)
    ; true ).
drop_weapon(P,G) :- WI is at(G^weaponinfo,P^readyweapon), set_psprite(P,0,WI^downstate,G).

pact(a_light0,P,_,_) :- P^extralight := 0.
pact(a_light1,P,_,_) :- P^extralight := 1.
pact(a_light2,P,_,_) :- P^extralight := 2.
pact(a_weaponready,P,Ps,G) :-
    M is mobj(P^mo,G), S is M^state, RW is P^readyweapon,
    ( ( S =:= s_play_atk1 ; S =:= s_play_atk2 ) -> setst(M,s_play,G) ; true ),
    ( RW =:= 7, Ps^pstate =:= s_saw -> start_sound(M,sfx_sawidl,G) ; true ),
    ( ( P^pendingweapon =\= 10 ; P^phealth =:= 0 ) -> WI is at(G^weaponinfo,RW), set_psprite(P,0,WI^downstate,G)
    ; P^cbuttons /\ 1 =\= 0, ( P^attackdown =:= 0 -> true ; RW =\= 4, RW =\= 6 ) -> P^attackdown := 1, fire_weapon(P,G)
    ; ( P^cbuttons /\ 1 =:= 0 -> P^attackdown := 0 ; true ),
      A is (128*G^leveltime)/\8191, B is P^bob, Sin is G^finesine,
      Ps^psx := w(65536+fmul(B,at(Sin,A+2048))), A2 is A/\4095, Ps^psy := w(0x200000+fmul(B,at(Sin,A2))) ).
pact(a_refire,P,_,G) :-
    ( P^cbuttons /\ 1 =\= 0, P^pendingweapon =:= 10, P^phealth =\= 0 -> P^refire := P^refire+1, fire_weapon(P,G)
    ; P^refire := 0, ( check_ammo(P,G) -> true ; true ) ).
pact(a_checkreload,P,_,G) :- ( check_ammo(P,G) -> true ; true ).
pact(a_lower,P,Ps,G) :-
    Y is Ps^psy+0x60000, Ps^psy := Y,
    ( Y < 0x800000 -> true ; P^playerstate =:= 1 -> Ps^psy := 0x800000
    ; P^phealth =:= 0 -> set_psprite(P,0,0,G)
    ; P^readyweapon := P^pendingweapon, bring_up_weapon(P,G) ).
pact(a_raise,P,Ps,G) :-
    Y is Ps^psy-0x60000, Ps^psy := Y,
    ( Y > 0x200000 -> true ; Ps^psy := 0x200000, WI is at(G^weaponinfo,P^readyweapon), set_psprite(P,0,WI^readystate,G) ).
pact(a_gunflash,P,_,G) :- setst(mobj(P^mo,G),s_play_atk2,G), flash(P,0,G).
pact(a_punch,P,_,G) :-
    M is mobj(P^mo,G), D0 is (prandom(G) mod 10+1)<<1, ( at(P^powers,1) =\= 0 -> D is D0*10 ; D=D0 ),
    A is u(M^angle+((prandom(G)-prandom(G))<<18)),
    aim_line_attack(M,A,0x400000,G,Sl), line_attack(M,A,0x400000,Sl,D,G), T is G^linetarget,
    ( T =\= 0 -> start_sound(M,sfx_punch,G), TM is mobj(T,G), M^angle := pta2(M^x,M^y,TM^x,TM^y,G) ; true ).
pact(a_saw,P,_,G) :-
    M is mobj(P^mo,G), D is 2*(prandom(G) mod 10+1),
    A is u(M^angle+((prandom(G)-prandom(G))<<18)),
    aim_line_attack(M,A,0x400001,G,Sl), line_attack(M,A,0x400001,Sl,D,G), T is G^linetarget,
    ( T =:= 0 -> start_sound(M,sfx_sawful,G)
    ; start_sound(M,sfx_sawhit,G), TM is mobj(T,G), An is pta2(M^x,M^y,TM^x,TM^y,G), MA is M^angle, Df is u(An-MA),
      ( Df > 0x80000000 -> ( Df < 0xFCCCCCCD -> M^angle := u(An+0x030C30C3) ; M^angle := u(MA-0x03333333) )
      ; Df > 0x03333333 -> M^angle := u(An-0x030C30C3) ; M^angle := u(MA+0x03333333) ),
      M^flags := M^flags \/ mf_justattacked ).
pact(a_firemissile,P,_,G) :- use_ammo(P,1,G), spawn_player_missile(mobj(P^mo,G),mt_rocket,G).
pact(a_firebfg,P,_,G) :- use_ammo(P,40,G), spawn_player_missile(mobj(P^mo,G),mt_bfg,G).
pact(a_fireplasma,P,_,G) :- use_ammo(P,1,G), R is prandom(G)/\1, flash(P,R,G), spawn_player_missile(mobj(P^mo,G),mt_plasma,G).
pact(a_firepistol,P,_,G) :-
    M is mobj(P^mo,G), start_sound(M,sfx_pistol,G), setst(M,s_play_atk2,G), use_ammo(P,1,G), flash(P,0,G),
    auto_aim(M,G,_,Sl), G^bulletslope := Sl, gunshot(M,P^refire,G).
pact(a_fireshotgun,P,_,G) :-
    M is mobj(P^mo,G), start_sound(M,sfx_shotgn,G), setst(M,s_play_atk2,G), use_ammo(P,1,G), flash(P,0,G),
    auto_aim(M,G,_,Sl), G^bulletslope := Sl, forall(between(1,7,_),gunshot(M,1,G)).
pact(a_fireshotgun2,P,_,G) :-
    M is mobj(P^mo,G), start_sound(M,sfx_dshtgn,G), setst(M,s_play_atk2,G), use_ammo(P,2,G), flash(P,0,G),
    auto_aim(M,G,_,Sl), G^bulletslope := Sl,
    forall(between(1,20,_),( D is 5*(prandom(G) mod 3+1), A is u(M^angle+((prandom(G)-prandom(G))<<19)),
        S is w(G^bulletslope+((prandom(G)-prandom(G))<<5)), line_attack(M,A,0x8000000,S,D,G) )).
pact(a_firecgun,P,Ps,G) :-
    M is mobj(P^mo,G), start_sound(M,sfx_pistol,G), WI is at(G^weaponinfo,P^readyweapon),
    ( at(P^ammo,WI^wammo) =:= 0 -> true
    ; setst(M,s_play_atk2,G), use_ammo(P,1,G), K is Ps^pstate-s_chain1, flash(P,K,G),
      auto_aim(M,G,_,Sl), G^bulletslope := Sl, gunshot(M,P^refire,G) ).
pact(a_bfgsound,P,_,G) :- start_sound(mobj(P^mo,G),sfx_bfg,G).
pact(a_openshotgun2,P,_,G) :- start_sound(mobj(P^mo,G),sfx_dbopn,G).
pact(a_loadshotgun2,P,_,G) :- start_sound(mobj(P^mo,G),sfx_dbload,G).
pact(a_closeshotgun2,P,Ps,G) :- start_sound(mobj(P^mo,G),sfx_dbcls,G), pact(a_refire,P,Ps,G).

use_ammo(P,N,G) :- WI is at(G^weaponinfo,P^readyweapon), A is WI^wammo, Am is P^ammo, at(Am,A) := at(Am,A)-N.
flash(P,K,G) :- WI is at(G^weaponinfo,P^readyweapon), set_psprite(P,1,WI^flashstate+K,G).
gunshot(M,Refire,G) :-
    D is 5*(prandom(G) mod 3+1),
    ( Refire =\= 0 -> A is u(M^angle+((prandom(G)-prandom(G))<<18)) ; A is M^angle ),
    line_attack(M,A,0x8000000,G^bulletslope,D,G).
