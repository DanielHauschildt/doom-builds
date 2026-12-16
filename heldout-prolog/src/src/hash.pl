% State hash (spec 14)
state_hash(G) :-
    enum_mobjs(G^thead,0,G,Cnt),
    ( G^hashfile =\= 0 -> 
      R0 is G^prnd, hv(R0,0x811C9DC5,HR), hash_p(0,G,0x811C9DC5,HP), hv(Cnt,0x811C9DC5,M0), hash_m(G^thead,G,M0,HM),
      Secs is G^sectors, NS is G^numsectors, hash_s(1,NS,Secs,G,0x811C9DC5,HS),
      ( G^ldirty =:= 0 -> HL is G^lhash ; hash_l(G,HL), G^lhash := HL, G^ldirty := 0 ),
      hash_t(G^thead,G,0x811C9DC5,T1), NSp is G^numspechit, hv(NSp,T1,HT),
      LT is G^leveltime, GT is G^gametic, E is G^gameepisode, Mp is G^gamemap,
      hv(LT,0x811C9DC5,A1), hv(GT,A1,A2), hv(E,A2,A3), hv(Mp,A3,A4), hv(HR,A4,A5), hv(HP,A5,A6), hv(HM,A6,A7), hv(HS,A7,A8), hv(HL,A8,A9), hv(HT,A9,ALL),
      hash_out(GT,E,Mp,LT,R0,[HP,HM,HS,HL,HT,ALL]) ; true ).
hash_out(GT,E,Mp,LT,R0,Hs) :- hash_stream(S), format(S,"~d E~dM~d ~d R=",[GT,E,Mp,LT]), hexw(2,R0,S),
    hexs(Hs,[' P=',' M=',' S=',' L=',' T=',' ALL='],S), put_char(S,'\n').
hexs([],_,_).
hexs([H|T],[L|Ls],S) :- write(S,L), hexw(8,H,S), hexs(T,Ls,S).
hexw(N,V,S) :- ( N =:= 0 -> true ; N1 is N-1, D is (V>>(4*N1))/\15, ( D < 10 -> C is 48+D ; C is 87+D ), put_char_code(S,C), hexw(N1,V,S) ).
put_char_code(S,C) :- char_code(Ch,C), put_char(S,Ch).

enum_mobjs(Id,I,G,N) :- ( Id =:= 0 -> N=I ; M is mobj(Id,G), Nx is M^tnext, ( M^tkind =:= 0 -> M^midx := I, I1 is I+1 ; I1=I ), enum_mobjs(Nx,I1,G,N) ).
midx(Id,G,I) :- ( Id =:= 0 -> I= -1 ; M is mobj(Id,G), ( M^tkind =:= 0 -> I is M^midx ; I= -1 ) ).

hash_p(I,G,H0,H) :-
    ( I > 3 -> H=H0
    ; In is at(G^playeringame,I), hv(In,H0,H1), I1 is I+1,
      ( In =:= 0 -> hash_p(I1,G,H1,H) ; player_vals(I,G,Vs), hvl(Vs,H1,H2), hash_p(I1,G,H2,H) ) ).
hvl([],H,H).
hvl([V|T],H0,H) :- hv(V,H0,H1), hvl(T,H1,H).
player_vals(I,G,[PS,Mi|V1]) :-
    P is at(G^players,I), PS is P^playerstate, midx(P^mo,G,Mi), M is mobj(P^mo,G),
    plist([x,y,z,angle,momx,momy,momz],M,V1,V2),
    plist([viewz,viewheight,deltaviewheight,bob,phealth,armorpoints,armortype,readyweapon,pendingweapon],P,V2,V3),
    parr(ammo,P,V3,V4), parr(maxammo,P,V4,V5), parr(weaponowned,P,V5,V6), parr(cards,P,V6,V7), parr(powers,P,V7,V8),
    plist([backpack,killcount,itemcount,secretcount,damagecount,bonuscount,extralight,fixedcolormap,refire,attackdown,usedown,cheats],P,V8,[At|V9]),
    midx(P^attacker,G,At), Ps is P^psps, P0 is at(Ps,0), P1 is at(Ps,1),
    plist([pstate,ptics,psx,psy],P0,V9,V10), plist([pstate,ptics,psx,psy],P1,V10,[]).
plist([],_,T,T).
plist([F|Fs],R,[V|T],T2) :- field(F,I), arg(I,R,V), plist(Fs,R,T,T2).
parr(F,P,L,T) :- field(F,I), arg(I,P,A), A=..[_|As], append(As,T,L).

hash_m(Id,G,H0,H) :-
    ( Id =:= 0 -> H=H0
    ; M is mobj(Id,G), Nx is M^tnext,
      ( M^tkind =\= 0 -> H26=H0
      ; hv(M^type,H0,H1), hv(M^x,H1,H2), hv(M^y,H2,H3), hv(M^z,H3,H4), hv(M^angle,H4,H5), hv(M^momx,H5,H6), hv(M^momy,H6,H7), hv(M^momz,H7,H8),
        hv(M^floorz,H8,H9), hv(M^ceilingz,H9,H10), hv(M^radius,H10,H11), hv(M^height,H11,H12), hv(M^health,H12,H13), hv(M^state,H13,H14),
        hv(M^tics,H14,H15), hv(M^sprite,H15,H16), hv(M^frame,H16,H17), hv(M^flags,H17,H18), hv(M^movedir,H18,H19), hv(M^movecount,H19,H20),
        hv(M^reactiontime,H20,H21), hv(M^threshold,H21,H22), hv(M^lastlook,H22,H23), 
        Tg is M^target, ( Tg =:= 0 -> TI= -1 ; midx(Tg,G,TI) ), hv(TI,H23,H24), Tr is M^tracer, ( Tr =:= 0 -> RI= -1 ; midx(Tr,G,RI) ), hv(RI,H24,H25), hv(M^player-1,H25,H26) ),
      hash_m(Nx,G,H26,H) ).

hash_s(I,N,Secs,G,H0,H) :-
    ( I > N -> H=H0
    ; arg(I,Secs,S), hv(S^floorheight,H0,H1), hv(S^ceilingheight,H1,H2), hv(S^lightlevel,H2,H3), hv(S^sspecial,H3,H4), hv(S^stag,H4,H5), hv(S^floorpic,H5,H6), hv(S^ceilingpic,H6,H7),
      ( S^specialdata =:= 0 -> SD=0 ; SD=1 ), hv(SD,H7,H8), hv(S^soundtraversed,H8,H9), ST is S^soundtarget, ( ST =:= 0 -> TI= -1 ; midx(ST,G,TI) ), hv(TI,H9,H10),
      I1 is I+1, hash_s(I1,N,Secs,G,H10,H) ).
hash_l(G,H) :- NL is G^numlines, Ls is G^lines, hash_l1(1,NL,Ls,0x811C9DC5,H1), ND is G^numsides, Ss is G^sides, hash_l2(1,ND,Ss,H1,H).
hash_l1(I,N,T,H0,H) :- ( I > N -> H=H0 ; arg(I,T,L), hv(L^lspecial,H0,H1), hv(L^lflags/\ \0x100,H1,H2), I1 is I+1, hash_l1(I1,N,T,H2,H) ).
hash_l2(I,N,T,H0,H) :- ( I > N -> H=H0 ; arg(I,T,S), hv(S^textureoffset,H0,H1), hv(S^rowoffset,H1,H2), hv(S^toptexture,H2,H3), hv(S^bottomtexture,H3,H4), hv(S^midtexture,H4,H5), I1 is I+1, hash_l2(I1,N,T,H5,H) ).
tfields(1,[ttype,tsec,topheight,tspeed,tdir,topwait,topcount]).
tfields(2,[ttype,tcrush,tsec,tdir,newspecial,ftexture,fdest,tspeed]).
tfields(3,[ttype,tsec,bottomheight,topheight,tspeed,tcrush,tdir,ttag,olddir]).
tfields(4,[tsec,tspeed,low,high,wait,count,status,oldstatus,tcrush,ttag,ttype]).
tfields(5,[tsec,count,maxlight,minlight,maxtime,mintime]).
tfields(6,[tsec,count,minlight,maxlight,darktime,brighttime]).
tfields(7,[tsec,minlight,maxlight,tdir]).
tfields(8,[tsec,count,maxlight,minlight]).
hash_t(Id,G,H0,H) :- ( Id =:= 0 -> H=H0 ; M is mobj(Id,G), Nx is M^tnext, K is M^tkind,
    ( K > 0 -> hv(K,H0,H1), tfields(K,Fs), plist(Fs,M,Vs,[]), hvl(Vs,H1,H2) ; H2=H0 ), hash_t(Nx,G,H2,H) ).

% ---- JSON dump ----
state_dump(G) :-
    GT is G^gametic, F is G^hashname, format(atom(FN),"~w.~d.json",[F,GT]), open(FN,write,S),
    format(S,"{\"gametic\":~d,\"leveltime\":~d,\"R\":~d,\n\"P\":[",[GT,G^leveltime,G^prnd]),
    findall(I,( between(0,3,I), at(G^playeringame,I) =\= 0 ),Ps), jlist(Ps,S,jplayer(S,G)),
    findall(M,live_id(G,M),Ms), write(S,"],\n\"M\":["), jlist(Ms,S,jmobj(S,G)),
    NS is G^numsectors, numlist(1,NS,Is), write(S,"],\n\"S\":["), jlist(Is,S,jsec(S,G)),
    NL is G^numlines, numlist(1,NL,IL), write(S,"],\n\"L\":["), jlist(IL,S,jline(S,G)),
    ND is G^numsides, numlist(1,ND,ID), write(S,"],\n\"sides\":["), jlist(ID,S,jside(S,G)),
    findall(T,spc_id(G,T),Ts), write(S,"],\n\"T\":["), jlist(Ts,S,jspec(S,G)),
    NSp is G^numspechit, format(S,"],\n\"numspechit\":~d}\n",[NSp]), close(S).
jline(S,G,I) :- Ls is G^lines, arg(I,Ls,L), jobj([special-lspecial],L,S,false), format(S,",\"flags\":~d}",[L^lflags/\ \0x100]).
jside(S,G,I) :- Ss is G^sides, arg(I,Ss,L), jobj([textureoffset-textureoffset,rowoffset-rowoffset,toptexture-toptexture,bottomtexture-bottomtexture,midtexture-midtexture],L,S,true).
live_id(G,Id) :- H is G^thead, lid(H,G,Id,0).
spc_id(G,Id) :- H is G^thead, lid(H,G,Id,1).
lid(H,G,Id,K) :- H =\= 0, M is mobj(H,G), ( ( K =:= 0 -> M^tkind =:= 0 ; M^tkind > 0 ), Id=H ; N is M^tnext, lid(N,G,Id,K) ).
jlist([],_,_).
jlist([A|T],S,P) :- call(P,A), ( T==[] -> true ; write(S,",\n") ), jlist(T,S,P).
jobj(Fs,R,S,Close) :- write(S,"{"), jf(Fs,R,S), ( Close == true -> write(S,"}") ; true ).
jf([],_,_).
jf([N-F|T],R,S) :- field(F,I), arg(I,R,V), format(S,"\"~w\":~w",[N,V]), ( T==[] -> true ; write(S,",") ), jf(T,R,S).
jplayer(S,G,I) :- player_vals(I,G,Vs),
    Ns=[playerstate,mo,'mo.x','mo.y','mo.z','mo.angle','mo.momx','mo.momy','mo.momz',viewz,viewheight,deltaviewheight,bob,health,armorpoints,armortype,readyweapon,pendingweapon,
     'ammo0','ammo1','ammo2','ammo3','maxammo0','maxammo1','maxammo2','maxammo3',weaponowned0,weaponowned1,weaponowned2,weaponowned3,weaponowned4,weaponowned5,weaponowned6,weaponowned7,weaponowned8,
     cards0,cards1,cards2,cards3,cards4,cards5,powers0,powers1,powers2,powers3,powers4,powers5,backpack,killcount,itemcount,secretcount,damagecount,bonuscount,extralight,fixedcolormap,refire,attackdown,usedown,cheats,attacker,
     'psprites0.state','psprites0.tics','psprites0.sx','psprites0.sy','psprites1.state','psprites1.tics','psprites1.sx','psprites1.sy'],
    format(S,"{\"player\":~d",[I]), jnv(Ns,Vs,S), write(S,"}").
jnv([],_,_).
jnv([N|T],[V|Vs],S) :- format(S,",\"~w\":~w",[N,V]), jnv(T,Vs,S).
jmobj(S,G,Id) :- M is mobj(Id,G),
    jobj([type-type,x-x,y-y,z-z,angle-angle,momx-momx,momy-momy,momz-momz,floorz-floorz,ceilingz-ceilingz,radius-radius,height-height,health-health,state-state,tics-tics,sprite-sprite,frame-frame,flags-flags,movedir-movedir,movecount-movecount,reactiontime-reactiontime,threshold-threshold,lastlook-lastlook],M,S,false),
    midx(M^target,G,A), midx(M^tracer,G,B), format(S,",\"target\":~d,\"tracer\":~d,\"player\":~d}",[A,B,M^player-1]).
jsec(S,G,I) :- Ss is G^sectors, arg(I,Ss,Sc), jobj([floorheight-floorheight,ceilingheight-ceilingheight,lightlevel-lightlevel,special-sspecial,tag-stag,floorpic-floorpic,ceilingpic-ceilingpic,soundtraversed-soundtraversed],Sc,S,false),
    ( Sc^specialdata =:= 0 -> D=0 ; D=1 ), midx(Sc^soundtarget,G,T), format(S,",\"specialdata\":~d,\"soundtarget\":~d}",[D,T]).
jspec(S,G,Id) :- M is mobj(Id,G), K is M^tkind, tfields(K,Fs), findall(N-F,( member(F,Fs), tname(F,N) ),L), format(S,"{\"kind\":~d,",[K]), jf(L,M,S), write(S,"}").
tname(F,N) :- ( memberchk(F-N0,[ttype-type,tsec-sector,tspeed-speed,tdir-direction,tcrush-crush,ttag-tag,topcount-topcountdown,ftexture-texture,fdest-floordestheight,olddir-olddirection]) -> N=N0 ; N=F ).
