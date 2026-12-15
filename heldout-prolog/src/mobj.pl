% Map objects, thinkers, players (spec 04)
new_thinker(G,T) :- Id is G^nextid, G^nextid := Id+1,
    ( Id >= G^allocid -> ensure_alloc(G,1000) ; true ),
    T is mobj(Id,G),
    Tl is G^ttail, ( Tl =:= 0 -> G^thead := Id ; TT is mobj(Tl,G), TT^tnext := Id ), G^ttail := Id.

set_state(M,S,G) :-
    ( S =:= 0 -> M^state := 0, remove_mobj(M,G), fail
    ; St is at(G^states,S), M^state := S, M^tics := St^st_tics, M^sprite := St^st_sprite, M^frame := St^st_frame,
      A is St^st_action, ( A == 0 -> true ; act(A,M,G) -> true ; fatal("action ~w failed",[A]) ),
      ( M^tics =:= 0 -> N is St^st_next, set_state(M,N,G) ; true ) ).
% for callers that ignore the result
setst(M,S,G) :- ( set_state(M,S,G) -> true ; true ).

spawn_mobj(X,Y,Z,Type,G,M) :-
    new_thinker(G,M), Inf is at(G^mobjinfo,Type),
    M^tkind := 0, M^type := Type, M^x := X, M^y := Y, M^radius := Inf^iradius, M^height := Inf^iheight,
    M^flags := Inf^iflags, M^health := Inf^spawnhealth,
    ( G^gameskill =\= 4 -> M^reactiontime := Inf^ireactiontime ; true ),
    M^lastlook := prandom(G) /\ 3,
    S is Inf^spawnstate, St is at(G^states,S),
    M^state := S, M^tics := St^st_tics, M^sprite := St^st_sprite, M^frame := St^st_frame,
    sector_at(X,Y,G,Sec), set_position(M,Sec,G),
    Fz is Sec^floorheight, Cz is Sec^ceilingheight, M^floorz := Fz, M^ceilingz := Cz,
    ( Z =:= -0x80000000 -> M^z := Fz ; Z =:= 0x7FFFFFFF -> M^z := w(Cz-Inf^iheight) ; M^z := Z ).

remove_mobj(M,G) :-
    ( M^flags /\ mf_special =\= 0, M^flags /\ mf_dropped =:= 0, M^type =\= mt_inv, M^type =\= mt_ins ->
        H is G^iquehead,
        X is M^spx, Y is M^spy, A is M^spang, T is M^sptype, O is M^spopt,
        Qm = mt(X,Y,A,T,O), at(G^itemque,H) := Qm, at(G^itemtime,H) := G^leveltime,
        H1 is (H+1)/\127, G^iquehead := H1,
        ( H1 =:= G^iquetail -> G^iquetail := (H1+1)/\127 ; true )
    ; true ),
    unset_position(M,G), stop_sound(M,G), M^tkind := -1.

explode_missile(M,G) :-
    M^momx := 0, M^momy := 0, M^momz := 0, Inf is at(G^mobjinfo,M^type),
    setst(M,Inf^deathstate,G),
    R is prandom(G), M^tics := max(1,M^tics-(R/\3)),
    M^flags := M^flags /\ \mf_missile,
    ( Inf^deathsound =\= 0 -> start_sound(M,Inf^deathsound,G) ; true ).

% ---- thinker loop ----
run_thinkers(G) :- H is G^thead, runth(H,0,G).
runth(Id,Prev,G) :-
    ( Id =:= 0 -> true
    ; T is mobj(Id,G), K is T^tkind,
      ( K < 0 ->
          N is T^tnext,
          ( Prev =:= 0 -> G^thead := N ; PT is mobj(Prev,G), PT^tnext := N ),
          ( N =:= 0 -> G^ttail := Prev ; true ),
          runth(N,Prev,G)
      ; ( K =:= 0 -> mobj_thinker(T,G) ; think(K,T,G) ),
        N is T^tnext, runth(N,Id,G) ) ).

mobj_thinker(M,G) :-
    ( M^momx =:= 0, M^momy =:= 0, M^flags /\ mf_skullfly =:= 0 -> true ; xy_movement(M,G) ),
    ( M^tkind < 0 -> true
    ; ( M^z =:= M^floorz, M^momz =:= 0 -> true ; z_movement(M,G) ),
      ( M^tkind < 0 -> true
      ; T is M^tics,
        ( T =\= -1 -> T1 is T-1, M^tics := T1,
            ( T1 =:= 0 -> St is at(G^states,M^state), setst(M,St^st_next,G) ; true )
        ; M^flags /\ mf_countkill =:= 0 -> true
        ; G^respawnmonsters =:= 0 -> true
        ; MC is M^movecount+1, M^movecount := MC,
          ( MC < 420 -> true ; G^leveltime /\ 31 =\= 0 -> true ; prandom(G) > 4 -> true ; nightmare_respawn(M,G) ) ) ) ).

clampmove(V,C) :- ( V > 0x1E0000 -> C=0x1E0000 ; V < -0x1E0000 -> C= -0x1E0000 ; C=V ).
xy_movement(M,G) :-
    MX0 is M^momx, MY0 is M^momy,
    ( MX0 =:= 0, MY0 =:= 0 ->
        ( M^flags /\ mf_skullfly =\= 0 -> M^flags := M^flags /\ \mf_skullfly, M^momz := 0,
            Inf is at(G^mobjinfo,M^type), setst(M,Inf^spawnstate,G) ; true )
    ; clampmove(MX0,MX), clampmove(MY0,MY), M^momx := MX, M^momy := MY,
      ( xy_steps(MX,MY,M,G) -> xy_friction(M,G) ; true ) ).
% fails when the missile vanished into the sky
xy_steps(XM,YM,M,G) :-
    ( ( XM > 0xF0000 ; YM > 0xF0000 ) ->
        PX is w(M^x+XM//2), PY is w(M^y+YM//2), XM1 is XM>>1, YM1 is YM>>1
    ; PX is w(M^x+XM), PY is w(M^y+YM), XM1=0, YM1=0 ),
    ( try_move(M,PX,PY,G) -> true
    ; M^player =\= 0 -> slide_move(M,G)
    ; M^flags /\ mf_missile =\= 0 ->
        CL is G^ceilingline,
        ( CL =\= 0, L is at(G^lines,CL-1), B is L^backsec, B \== 0, B^ceilingpic =:= G^skyflat ->
            remove_mobj(M,G), fail
        ; explode_missile(M,G) )
    ; M^momx := 0, M^momy := 0 ),
    ( XM1 =:= 0, YM1 =:= 0 -> true ; xy_steps(XM1,YM1,M,G) ).
xy_friction(M,G) :-
    Pn is M^player, Fl is M^flags,
    ( Pn =\= 0, P is at(G^players,Pn-1), P^cheats /\ 4 =\= 0 -> M^momx := 0, M^momy := 0
    ; Fl /\ (mf_missile \/ mf_skullfly) =\= 0 -> true
    ; M^z > M^floorz -> true
    ; MX is M^momx, MY is M^momy,
      ( Fl /\ mf_corpse =\= 0, ( MX > 0x4000 ; MX < -0x4000 ; MY > 0x4000 ; MY < -0x4000 ),
        S is at(G^sectors,M^secnum), M^floorz =\= S^floorheight -> true
      ; MX > -0x1000, MX < 0x1000, MY > -0x1000, MY < 0x1000,
        ( Pn =:= 0 -> true ; P2 is at(G^players,Pn-1), P2^cfwd =:= 0, P2^cside =:= 0 ) ->
          ( Pn =\= 0, P3 is at(G^players,Pn-1), PM is mobj(P3^mo,G), D is PM^state-s_play_run1, D >= 0, D < 4 ->
              setst(PM,s_play,G) ; true ),
          M^momx := 0, M^momy := 0
      ; M^momx := fmul(MX,0xE800), M^momy := fmul(MY,0xE800) ) ).

z_movement(M,G) :-
    Pn is M^player,
    ( Pn =\= 0, M^z < M^floorz -> P is at(G^players,Pn-1),
        VH is P^viewheight-(M^floorz-M^z), P^viewheight := VH, P^deltaviewheight := (0x290000-VH)>>3 ; true ),
    M^z := w(M^z+M^momz),
    Fl is M^flags,
    ( Fl /\ mf_float =\= 0, M^target =\= 0, Fl /\ (mf_skullfly \/ mf_infloat) =:= 0 ->
        T is mobj(M^target,G), Ds is approxdist(w(M^x-T^x),w(M^y-T^y)), De is w(T^z+(M^height>>1)-M^z),
        ( De < 0, Ds < -w(De*3) -> M^z := M^z-0x40000 ; De > 0, Ds < w(De*3) -> M^z := M^z+0x40000 ; true )
    ; true ),
    ( M^z =< M^floorz ->
        ( Fl /\ mf_skullfly =\= 0, G^gameversion >= 7 -> M^momz := -M^momz ; true ),
        ( M^momz < 0 ->
            ( Pn =\= 0, M^momz < -0x80000 -> P1 is at(G^players,Pn-1), P1^deltaviewheight := M^momz>>3, start_sound(M,sfx_oof,G) ; true ),
            M^momz := 0
        ; true ),
        M^z := M^floorz,
        ( Fl /\ mf_skullfly =\= 0, G^gameversion < 7 -> M^momz := -M^momz ; true ),
        ( Fl /\ mf_missile =\= 0, Fl /\ mf_noclip =:= 0 -> explode_missile(M,G), Ex=1 ; Ex=0 )
    ; Fl /\ mf_nogravity =:= 0 -> Ex=0,
        ( M^momz =:= 0 -> M^momz := -0x20000 ; M^momz := w(M^momz-0x10000) )
    ; Ex=0 ),
    ( Ex =:= 1 -> true
    ; M^z+M^height > M^ceilingz ->
        ( M^momz > 0 -> M^momz := 0 ; true ),
        M^z := w(M^ceilingz-M^height),
        ( Fl /\ mf_skullfly =\= 0 -> M^momz := -M^momz ; true ),
        ( Fl /\ mf_missile =\= 0, Fl /\ mf_noclip =:= 0 -> explode_missile(M,G) ; true )
    ; true ).

nightmare_respawn(M,G) :-
    X is M^spx<<16, Y is M^spy<<16,
    ( check_position(M,X,Y,G) ->
        S is at(G^sectors,M^secnum), spawn_mobj(M^x,M^y,S^floorheight,mt_tfog,G,F1), start_sound(F1,sfx_telept,G),
        sector_at(X,Y,G,S2), spawn_mobj(X,Y,S2^floorheight,mt_tfog,G,F2), start_sound(F2,sfx_telept,G),
        Inf is at(G^mobjinfo,M^type),
        ( Inf^iflags /\ mf_spawnceiling =\= 0 -> Z=0x7FFFFFFF ; Z= -0x80000000 ),
        spawn_mobj(X,Y,Z,M^type,G,N),
        N^spx := M^spx, N^spy := M^spy, N^spang := M^spang, N^sptype := M^sptype, N^spopt := M^spopt,
        angle45(M^spang,A), N^angle := A,
        ( M^spopt /\ 8 =\= 0 -> N^flags := N^flags \/ mf_ambush ; true ),
        N^reactiontime := 18, remove_mobj(M,G)
    ; true ).

respawn_specials(G) :-
    ( G^deathmatch =\= 2 -> true ; G^iquehead =:= G^iquetail -> true
    ; T is G^iquetail, G^leveltime-at(G^itemtime,T) < 1050 -> true
    ; T is G^iquetail, Mt is at(G^itemque,T), X is Mt^mtx<<16, Y is Mt^mty<<16,
      sector_at(X,Y,G,S), spawn_mobj(X,Y,S^floorheight,mt_ifog,G,F), start_sound(F,sfx_itmbk,G),
      ( type_for_ednum(Mt^mttype,G,I) -> true ; fatal("respawn: unknown thing",[]) ),
      Inf is at(G^mobjinfo,I), ( Inf^iflags /\ mf_spawnceiling =\= 0 -> Z=0x7FFFFFFF ; Z= -0x80000000 ),
      spawn_mobj(X,Y,Z,I,G,M), set_spawnpoint(M,Mt), angle45(Mt^mtang,A), M^angle := A,
      G^iquetail := (T+1)/\127 ).

% ---- spawn helpers ----
spawn_puff(X,Y,Z,G) :-
    Z1 is w(Z+((prandom(G)-prandom(G))<<10)),
    spawn_mobj(X,Y,Z1,mt_puff,G,T), T^momz := 0x10000,
    R is prandom(G), T^tics := max(1,T^tics-(R/\3)),
    ( G^attackrange =:= 0x400000 -> setst(T,s_puff3,G) ; true ).
spawn_blood(X,Y,Z,D,G) :-
    Z1 is w(Z+((prandom(G)-prandom(G))<<10)),
    spawn_mobj(X,Y,Z1,mt_blood,G,T), T^momz := 0x20000,
    R is prandom(G), T^tics := max(1,T^tics-(R/\3)),
    ( D >= 9, D =< 12 -> setst(T,s_blood2,G) ; D < 9 -> setst(T,s_blood3,G) ; true ).
check_missile_spawn(T,G) :-
    R is prandom(G), T^tics := max(1,T^tics-(R/\3)),
    X is w(T^x+(T^momx>>1)), Y is w(T^y+(T^momy>>1)), T^x := X, T^y := Y, T^z := w(T^z+(T^momz>>1)),
    ( try_move(T,X,Y,G) -> true ; explode_missile(T,G) ).
spawn_missile(Src,Dst,Type,G,T) :-
    SX is Src^x, SY is Src^y, SZ is Src^z, DX is Dst^x, DY is Dst^y,
    spawn_mobj(SX,SY,w(SZ+0x200000),Type,G,T), Inf is at(G^mobjinfo,Type),
    ( Inf^seesound =\= 0 -> start_sound(T,Inf^seesound,G) ; true ),
    T^target := Src^id,
    A0 is pta2(SX,SY,DX,DY,G),
    ( Dst^flags /\ mf_shadow =\= 0 -> A is u(A0+((prandom(G)-prandom(G))<<20)) ; A=A0 ),
    T^angle := A, Sp is Inf^ispeed, set_mom(T,Sp,A,G),
    D is max(1,approxdist(w(DX-SX),w(DY-SY))//Sp),
    T^momz := w(Dst^z-SZ)//D,
    check_missile_spawn(T,G).
set_mom(T,Sp,A,G) :- An is A>>19, Sin is G^finesine,
    T^momx := fmul(Sp,at(Sin,An+2048)), T^momy := fmul(Sp,at(Sin,An)).
% three-way autoaim used by player missiles and bullets
auto_aim(M,G,An,Sl) :- A is M^angle,
    aim_line_attack(M,A,0x4000000,G,S1),
    ( G^linetarget =\= 0 -> An=A, Sl=S1
    ; A2 is u(A+0x4000000), aim_line_attack(M,A2,0x4000000,G,S2),
      ( G^linetarget =\= 0 -> An=A2, Sl=S2
      ; A3 is u(A-0x4000000), aim_line_attack(M,A3,0x4000000,G,S3),
        ( G^linetarget =\= 0 -> An=A3, Sl=S3 ; An=A, Sl=0 ) ) ).
spawn_player_missile(Src,Type,G) :-
    auto_aim(Src,G,An,Sl),
    spawn_mobj(Src^x,Src^y,w(Src^z+0x200000),Type,G,T), Inf is at(G^mobjinfo,Type),
    ( Inf^seesound =\= 0 -> start_sound(T,Inf^seesound,G) ; true ),
    T^target := Src^id, T^angle := An, Sp is Inf^ispeed, set_mom(T,Sp,An,G), T^momz := fmul(Sp,Sl),
    check_missile_spawn(T,G).

% ---- players ----
thrust(M,A,Mv,G) :- An is u(A)>>19, Sin is G^finesine,
    M^momx := w(M^momx+fmul(Mv,at(Sin,An+2048))), M^momy := w(M^momy+fmul(Mv,at(Sin,An))).

player_think(P,G) :-
    M is mobj(P^mo,G),
    ( P^cheats /\ 1 =\= 0 -> M^flags := M^flags \/ mf_noclip ; M^flags := M^flags /\ \mf_noclip ),
    ( M^flags /\ mf_justattacked =\= 0 ->
        P^cangle := 0, P^cfwd := 100, P^cside := 0, M^flags := M^flags /\ \mf_justattacked ; true ),
    ( P^playerstate =:= 1 -> death_think(P,M,G)
    ; ( M^reactiontime =\= 0 -> M^reactiontime := M^reactiontime-1 ; move_player(P,M,G) ),
      calc_height(P,M,G),
      S is at(G^sectors,M^secnum), ( S^sspecial =\= 0 -> player_in_special_sector(P,M,S,G) ; true ),
      ( P^cbuttons /\ 128 =\= 0 -> P^cbuttons := 0 ; true ),
      B is P^cbuttons,
      ( B /\ 4 =\= 0 -> change_weapon((B/\0x38)>>3,P,G) ; true ),
      ( B /\ 2 =\= 0 -> ( P^usedown =:= 0 -> use_lines(P,G), P^usedown := 1 ; true ) ; P^usedown := 0 ),
      move_psprites(P,G),
      Pw is P^powers,
      ( at(Pw,1) =\= 0 -> at(Pw,1) := at(Pw,1)+1 ; true ),
      ( at(Pw,0) =\= 0 -> at(Pw,0) := at(Pw,0)-1 ; true ),
      ( at(Pw,2) =\= 0 -> V2 is at(Pw,2)-1, at(Pw,2) := V2, ( V2 =:= 0 -> M^flags := M^flags /\ \mf_shadow ; true ) ; true ),
      ( at(Pw,5) =\= 0 -> at(Pw,5) := at(Pw,5)-1 ; true ),
      ( at(Pw,3) =\= 0 -> at(Pw,3) := at(Pw,3)-1 ; true ),
      ( P^damagecount =\= 0 -> P^damagecount := P^damagecount-1 ; true ),
      ( P^bonuscount =\= 0 -> P^bonuscount := P^bonuscount-1 ; true ),
      Inv is at(Pw,0), Ir is at(Pw,5),
      ( Inv =\= 0 -> ( ( Inv > 128 ; Inv /\ 8 =\= 0 ) -> C=32 ; C=0 )
      ; Ir =\= 0 -> ( ( Ir > 128 ; Ir /\ 8 =\= 0 ) -> C=1 ; C=0 ) ; C=0 ),
      P^fixedcolormap := C ).

change_weapon(N0,P,G) :-
    W is P^weaponowned, RW is P^readyweapon,
    ( N0 =:= 0, at(W,7) =\= 0, \+ ( RW =:= 7, at(P^powers,1) =\= 0 ) -> N1=7 ; N1=N0 ),
    ( G^gamemode =:= 2, N1 =:= 2, at(W,8) =\= 0, RW =\= 8 -> N=8 ; N=N1 ),
    ( at(W,N) =\= 0, N =\= RW, ( N =\= 5, N =\= 6 -> true ; G^gamemode =\= 0 ) -> P^pendingweapon := N ; true ).

move_player(P,M,G) :-
    A is u(M^angle+(P^cangle<<16)), M^angle := A,
    ( M^z =< M^floorz -> On=1 ; On=0 ), G^onground := On,
    F is P^cfwd, S is P^cside,
    ( F =\= 0, On =:= 1 -> thrust(M,A,F*2048,G) ; true ),
    ( S =\= 0, On =:= 1 -> thrust(M,A-0x40000000,S*2048,G) ; true ),
    ( ( F =\= 0 ; S =\= 0 ), M^state =:= s_play -> setst(M,s_play_run1,G) ; true ).

calc_height(P,M,G) :-
    B is min(0x100000,w(fmul(M^momx,M^momx)+fmul(M^momy,M^momy))>>2), P^bob := B,
    ( ( P^cheats /\ 4 =\= 0 ; G^onground =:= 0 ) -> P^viewz := w(M^z+P^viewheight)
    ; An is (409*G^leveltime)/\8191, Bb is fmul(B//2,at(G^finesine,An)),
      ( P^playerstate =:= 0 ->
          V1 is P^viewheight+P^deltaviewheight, P^viewheight := V1,
          ( V1 > 0x290000 -> P^viewheight := 0x290000, P^deltaviewheight := 0 ; true ),
          ( P^viewheight < 0x148000 -> P^viewheight := 0x148000, ( P^deltaviewheight =< 0 -> P^deltaviewheight := 1 ; true ) ; true ),
          ( P^deltaviewheight =\= 0 -> D is P^deltaviewheight+0x4000, ( D =:= 0 -> P^deltaviewheight := 1 ; P^deltaviewheight := D ) ; true )
      ; true ),
      Vz is w(M^z+P^viewheight+Bb), Mx is w(M^ceilingz-0x40000),
      ( Vz > Mx -> P^viewz := Mx ; P^viewz := Vz ) ).

death_think(P,M,G) :-
    move_psprites(P,G),
    ( P^viewheight > 0x60000 -> P^viewheight := P^viewheight-0x10000 ; true ),
    ( P^viewheight < 0x60000 -> P^viewheight := 0x60000 ; true ),
    P^deltaviewheight := 0,
    ( M^z =< M^floorz -> G^onground := 1 ; G^onground := 0 ),
    calc_height(P,M,G),
    At is P^attacker,
    ( At =\= 0, At =\= M^id ->
        AM is mobj(At,G), A is pta2(M^x,M^y,AM^x,AM^y,G), D is u(A-M^angle),
        ( ( D < 0x038E38E3 ; D > 0xFC71C71D ) -> M^angle := A, ( P^damagecount =\= 0 -> P^damagecount := P^damagecount-1 ; true )
        ; D < 0x80000000 -> M^angle := u(M^angle+0x038E38E3) ; M^angle := u(M^angle-0x038E38E3) )
    ; P^damagecount =\= 0 -> P^damagecount := P^damagecount-1 ; true ),
    ( P^cbuttons /\ 2 =\= 0 -> P^playerstate := 2 ; true ).

p_ticker(G) :-
    ( G^paused =\= 0 -> true
    ; CP is at(G^players,G^consoleplayer), G^netgame =:= 0, G^menuactive =\= 0, G^demoplayback =:= 0, CP^viewz =\= 1 -> true
    ; forall(between(0,3,I),( at(G^playeringame,I) =\= 0 -> P is at(G^players,I), player_think(P,G) ; true )),
      run_thinkers(G), update_specials(G), respawn_specials(G),
      G^leveltime := G^leveltime+1 ).
