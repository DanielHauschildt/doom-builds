% Terminal front end: keyboard, menus, automap, intermission/finale drawing, half-block display.
% UI state that the simulation never reads is kept in uv(Key,Value) facts.
:- dynamic uv/2, kd/2, scr/3.
gput(K,V) :- retractall(uv(K,_)), assertz(uv(K,V)).
gget(K,V) :- uv(K,V), !.
held(K,G) :- kd(K,E), G^gametic < E, !.

% ---------------------------------------------------------------- main loop
interactive(G) :-
    ( G^nodraw =:= 0 -> true ; usage("-nodraw needs -playdemo",[]) ),
    init_outputs(G), ui_init(G),
    ( opt(warp,A) -> warp_args(A,G,E,M), intopt(skill,3,Sk), G^d_skill := max(0,min(4,Sk-1)), G^d_episode := E, G^d_map := M, G^gameaction := newgame
    ; G^gamestate := demoscreen, G^menuactive := 1, start_menu ),
    ( opt(script,F) -> load_script(F), script_loop(G) ; term_session(G) ).
warp_args(A/B,_,E,M) :- !, atom_number(A,E), atom_number(B,M).
warp_args(A,G,E,M) :- atom_number(A,N), ( G^gamemode =:= 2 -> E=1, M=N ; N > 9 -> E is N//10, M is N mod 10 ; E=1, M=N ).
ui_init(G) :-
    forall(member(K-V,[skull-0,skullcnt-10,msgbox-none,kitty-0,run-0,turnheld-0,pausekey-0,follow-1,grid-0,iddt-0,ambig-0,amlevel-none,amoldloc-none,marks-[],nmark-0,sens-5,musv-8,typed-[],laststage-0]),gput(K,V)),
    intopt(screenblocks,9,SB), gput(blocks,SB), intopt(detail,0,D), gput(detail,D),
    forall(member(M-I,[main-0,epi-0,new-2,options-0,sound-0,read1-0,read2-0]),gput(laston(M),I)), gput(menu,main), gput(item,0).
one_tic(G) :-
    ticker_a(G),
    ( \+ \+ ticker_b(G) -> true ; fatal("ticker failed",[]) ),
    ( G^gamestate == level -> ( \+ \+ after_tic(G) -> true ; true ) ; true ), menu_ticker,
    T is G^gametic+1, G^gametic := T.

% Scripted session for tests: lines "tic key", "tic +key", "tic -key", "tic shot:file", "tic exit" or "tic secretexit"
load_script(F) :- read_file_to_string(F,S,[]), split_string(S,"\n","\r ",Ls),
    forall(( member(L,Ls), split_string(L," ","",[A,B]) ),( number_string(T,A), atom_string(K,B), assertz(scr(T,K,x)) )).
script_loop(G) :-
    one_tic(G), ( \+ \+ display(G) -> true ; fatal("display failed",[]) ), T is G^gametic,
    findall(K,scr(T,K,_),Ks), script_keys(Ks,G), M is G^maxtics,
    ( ( G^quit =\= 0 ; M >= 0, T >= M ) -> true ; script_loop(G) ).
script_keys([],_).
script_keys([K|T],G) :-
    ( atom_concat('shot:',F,K) -> R is G^rend, dump_frame(F,R)
    ; K == exit -> G^secretexit := 0, G^gameaction := completed
    ; K == secretexit -> G^secretexit := 1, G^gameaction := completed
    ; atom_length(K,N), N > 1, sub_atom(K,0,1,_,C), sub_atom(K,1,_,0,K1), memberchk(C,[+,-]) -> ( C == (+) -> Ev=down ; Ev=up ), key_event(K1,Ev,1,G)
    ; key_event(K,down,0,G) ),
    script_keys(T,G).

term_session(G) :-
    ( stream_property(user_input,tty(true)) -> true ; usage("interactive play needs a terminal (use -playdemo for headless runs)",[]) ),
    setup_call_cleanup(term_open,term_loop(G),term_close).
term_open :-
    shell('stty -icanon -echo -isig -ixon min 1 time 0 </dev/tty'),
    set_stream(user_output,encoding(octet)), set_stream(user_output,buffer(full)), set_stream(user_output,newline(posix)),
    format("\e[?1049h\e[?25l\e[2J\e[>11u",[]), flush_output,
    % a blocking reader thread delivers bytes; wait_for_input/3 reports terminals as always ready
    thread_self(Me), open('/dev/tty',read,S,[type(binary),buffer(none)]), thread_create(tty_reader(S,Me),_,[detached(true)]).
tty_reader(S,Me) :- get_byte(S,C), ( C < 0 -> true ; thread_send_message(Me,key(C)), tty_reader(S,Me) ).
term_close :- format("\e[<u\e[0m\e[?25h\e[?1049l",[]), flush_output, shell('stty sane </dev/tty').
term_loop(G) :- get_time(T0), term_loop(G,T0,0).
term_loop(G,T0,Done) :-
    findall(C,in_code(C),Cs), ( Cs == [] -> true ; keys(Cs,Evs), do_events(Evs,G) ),
    get_time(T), Due is truncate((T-T0)*35)-Done,
    ( G^quit =\= 0 -> true
    ; Due =< 0 -> sleep(0.004), term_loop(G,T0,Done)
    ; N is min(Due,4), run_tics(N,G),
      ( \+ \+ ( display(G), R is G^rend, term_frame(R) ) -> true ; fatal("display failed",[]) ),
      % too slow for real time: drop the backlog instead of racing to catch up
      ( Due > 4 -> T1 is T0+(Due-4)/35.0 ; T1=T0 ), D1 is Done+N, M is G^maxtics,
      ( M >= 0, D1 >= M -> true ; term_loop(G,T1,D1) ) ).
run_tics(N,G) :- ( N =:= 0 -> true ; one_tic(G), N1 is N-1, run_tics(N1,G) ).
in_code(C) :- repeat, ( thread_peek_message(key(_)) -> thread_get_message(key(C)) ; !, fail ).

% ---------------------------------------------------------------- keyboard decoding
keys([],[]).
keys([27,0'[|T],Es) :- !, csi(T,Ps,F,R), ( csi_key(F,Ps,K,E) -> Es=[ev(K,E)|Es1] ; Es=Es1 ), keys(R,Es1).
keys([27,0'O,C|T],[ev(K,press)|Es]) :- csi_final(C,K), !, keys(T,Es).
keys([C|T],Es) :- ( code_key(C,K) -> Es=[ev(K,press)|Es1] ; Es=Es1 ), keys(T,Es1).
csi([],[],0,[]).
csi([C|T],Ps,F,R) :- ( C >= 64, C =< 126 -> Ps=[], F=C, R=T ; Ps=[C|P1], csi(T,P1,F,R) ).
csi_key(F,Ps0,K,E) :-
    string_codes(S,Ps0), split_string(S,";","",Fs), ( Fs=[A|B] -> true ; A="", B=[] ),
    ( B=[Md|_], split_string(Md,":","",[_,Ty|_]) -> gput(kitty,1), ( Ty="3" -> E=up ; Ty="2" -> E=repeat ; E=down ) ; F =:= 0'u -> gput(kitty,1), E=down ; E=press ),
    ( F =:= 0'u -> split_string(A,":","",[A1|_]), number_string(N,A1), code_key(N,K) ; F =:= 0'~ -> number_string(N,A), tilde_key(N,K) ; csi_final(F,K) ).
csi_final(0'A,up). csi_final(0'B,down). csi_final(0'C,right). csi_final(0'D,left). csi_final(0'P,f1). csi_final(0'Q,f2). csi_final(0'R,f3). csi_final(0'S,f4).
tilde_key(15,f5). tilde_key(17,f6). tilde_key(18,f7). tilde_key(19,f8). tilde_key(20,f9). tilde_key(21,f10). tilde_key(23,f11).
code_key(13,enter) :- !. code_key(10,enter) :- !. code_key(27,esc) :- !. code_key(127,bs) :- !. code_key(8,bs) :- !. code_key(9,tab) :- !. code_key(32,space) :- !.
code_key(3,f10) :- !. code_key(57441,shift) :- !. code_key(57442,ctrl) :- !. code_key(57447,shift) :- !. code_key(57448,ctrl) :- !.
code_key(C,K) :- C > 32, C < 127, char_code(K0,C), downcase_atom(K0,K).
do_events([],_).
do_events([ev(K,E)|T],G) :- ( E == press -> key_event(K,down,0,G) ; key_event(K,E,1,G) ), do_events(T,G).

% Rel=1: the terminal reports key releases; otherwise a press counts as held for a few tics
key_event(K,up,_,G) :- !, retractall(kd(K,_)), ( memberchk(K,[up,down,left,right]) -> gput(ampan,0/0) ; memberchk(K,[=,-]) -> gput(amzoom,65536/65536) ; true ).
key_event(K,E,Rel,G) :-
    ( menu_key(K,G) -> true
    ; G^gamestate == finale, G^fstage =:= 2 -> cast_die(G)
    ; G^gamestate == level, cheat_key(K,G), fail -> true
    ; G^gamestate == level, am_key(K,Rel,G) -> true
    ; E == repeat -> ( Rel =:= 1 -> true ; hold(K,Rel,G) )
    ; K == r -> gget(run,V), gput(run,1-V)
    ; K == p -> gput(pausekey,1)
    ; hold(K,Rel,G) ).
hold(K,Rel,G) :- ( Rel =:= 1 -> N=1000000000 ; memberchk(K,[up,down,w,s,a,d]) -> N=8 ; N=3 ), E is G^gametic+N, retractall(kd(K,_)), assertz(kd(K,E)).

% ---------------------------------------------------------------- G_BuildTiccmd
live_cmd(P,G) :-
    gget(run,R0), ( held(shift,G) -> Sp is 1-R0 ; Sp=R0 ),
    ( Sp =:= 1 -> FM=50, SM=40, TF=1280 ; FM=25, SM=24, TF=640 ),
    ( ( held(left,G) ; held(right,G) ) -> gget(turnheld,TH0), TH is TH0+1 ; TH=0 ), gput(turnheld,TH), ( TH < 6 -> Tn=320 ; Tn=TF ),
    ax(up,w,down,s,G,FA), ax(d,'.',a,',',G,SA), ax(left,left,right,right,G,TA),
    P^cfwd := FA*FM, P^cside := SA*SM, P^cangle := TA*Tn,
    ( ( held(f,G) ; held(ctrl,G) ) -> B1=1 ; B1=0 ), ( ( held(space,G) ; held(e,G) ) -> B2=2 ; B2=0 ),
    ( nth0(I,['1','2','3','4','5','6','7','8'],K), held(K,G) -> B3 is 4 \/ (I<<3) ; B3=0 ),
    ( gget(pausekey,1) -> gput(pausekey,0), P^cbuttons := 0x81 ; P^cbuttons := B1 \/ B2 \/ B3 ).
ax(A,B,C,D,G,V) :- ( ( held(A,G) ; held(B,G) ) -> X=1 ; X=0 ), ( ( held(C,G) ; held(D,G) ) -> Y=1 ; Y=0 ), V is X-Y.

% ---------------------------------------------------------------- cheats
cheat_key(K,G) :-
    gget(typed,L0), length(L0,N0), ( N0 >= 12 -> length(L1,11), append(L1,_,L0) ; L1=L0 ), L=[K|L1], gput(typed,L),
    G^netgame =:= 0, cheat(C,W), atom_chars(W,Cs), reverse(Cs,Rv), append(Rv,_,L), !, P is at(G^players,G^consoleplayer), do_cheat(C,P,G).
cheat_key([_,_],_) :- fail.
cheat(god,iddqd). cheat(kfa,idkfa). cheat(fa,idfa). cheat(clip,idclip). cheat(clip,idspispopd). cheat(chop,idchoppers).
cheat(pow(0),idbeholdv). cheat(pow(1),idbeholds). cheat(pow(2),idbeholdi). cheat(pow(3),idbeholdr). cheat(pow(4),idbeholda). cheat(pow(5),idbeholdl). cheat(beh,idbehold).
do_cheat(god,P,G) :- X is P^cheats xor 2, P^cheats := X, ( X /\ 2 =\= 0 -> M is mobj(P^mo,G), M^health := 100, P^phealth := 100, msg(P,'STSTR_DQDON') ; msg(P,'STSTR_DQDOFF') ).
do_cheat(clip,P,_) :- X is P^cheats xor 1, P^cheats := X, ( X /\ 1 =\= 0 -> msg(P,'STSTR_NCON') ; msg(P,'STSTR_NCOFF') ).
do_cheat(fa,P,_) :- arm_all(P), msg(P,'STSTR_FAADDED').
do_cheat(kfa,P,_) :- arm_all(P), C is P^cards, fill(C,6,1), msg(P,'STSTR_KFAADDED').
do_cheat(chop,P,_) :- W is P^weaponowned, at(W,7) := 1, Q is P^powers, at(Q,0) := 1, msg(P,'STSTR_CHOPPERS').
do_cheat(beh,P,_) :- msg(P,'STSTR_BEHOLD').
do_cheat(pow(I),P,G) :- Q is P^powers, ( at(Q,I) =:= 0 -> ignore(give_power(P,I,G)) ; I =\= 1 -> at(Q,I) := 1 ; at(Q,I) := 0 ), msg(P,'STSTR_BEHOLDX').
arm_all(P) :- P^armorpoints := 200, P^armortype := 2, W is P^weaponowned, fill(W,9,1), A is P^ammo, X is P^maxammo, forall(between(0,3,I),at(A,I) := at(X,I)).

% ---------------------------------------------------------------- menus (spec 10.4)
% item(Patch,Hotkey,Action,Status)
menu_def(main,G,97,Y,none,Is) :- L0=[it('M_NGAME',n,newgame,1),it('M_OPTION',o,go(options),1),it('M_LOADG',l,nosave,1),it('M_SAVEG',s,nosave,1)],
    Q=it('M_QUITG',q,quit,1), ( G^gamemode =:= 2 -> Y=72, append(L0,[Q],Is) ; Y=64, append(L0,[it('M_RDTHIS',r,go(read1),1),Q],Is) ).
menu_def(epi,G,48,63,main,Is) :- L=[it('M_EPI1',k,epi(1),1),it('M_EPI2',t,epi(2),1),it('M_EPI3',i,epi(3),1)], ( G^gamemode =:= 3 -> append(L,[it('M_EPI4',t,epi(4),1)],Is) ; Is=L ).
menu_def(new,G,48,63,Pv,[it('M_JKILL',i,skill(0),1),it('M_ROUGH',h,skill(1),1),it('M_HURT',h,skill(2),1),it('M_ULTRA',u,skill(3),1),it('M_NMARE',n,nightmare,1)]) :- ( G^gamemode =:= 2 -> Pv=main ; Pv=epi ).
menu_def(options,_,60,37,main,[it('M_ENDGAM',e,endgame,1),it('M_MESSG',m,messages,1),it('M_DETAIL',g,detail,1),it('M_SCRNSZ',s,size,2),it(none,none,none,-1),it('M_MSENS',m,sens,2),it(none,none,none,-1),it('M_SVOL',s,go(sound),1)]).
menu_def(sound,_,80,64,options,[it('M_SFXVOL',s,sfxvol,2),it(none,none,none,-1),it('M_MUSVOL',m,musvol,2),it(none,none,none,-1)]).
menu_def(read1,G,X,Y,main,[it(none,none,A,1)]) :- ( G^gamemode =:= 2 -> X=330, Y=165, A=go(main) ; X=280, Y=185, A=go(read2) ).
menu_def(read2,_,330,175,read1,[it(none,none,go(main),1)]).
start_menu :- gput(menuon,1), goto_menu(main).
goto_menu(M) :- gget(laston(M),I), gput(menu,M), gput(item,I).
sfx(S,G) :- start_sound(0,S,G).
set_active(V,G) :- gput(menuon,V), G^menuactive := V.
menu_ticker :- gget(skullcnt,C), ( C =< 1 -> gput(skullcnt,8), gget(skull,S), gput(skull,1-S) ; gput(skullcnt,C-1) ).
message(S,Act,G) :- ( string(S) -> T=S ; str(S,T) ), gput(msgbox,mb(T,Act)), set_active(1,G).

menu_key(K,G) :- gget(msgbox,mb(_,Act)), !,
    ( Act \== none, \+ memberchk(K,[space,n,y,esc]) -> true
    ; gput(msgbox,none), set_active(0,G), ( K == y, Act \== none -> confirmed(Act,G) ; true ), sfx(sfx_swtchx,G) ).
menu_key(K,G) :- ( uv(menuon,1) -> On=1 ; On=0 ), ( On =:= 1 -> G^menuactive := 1, menu_nav(K,G) ; menu_open(K,G) ).
menu_open(esc,G) :- set_active(1,G), goto_menu(main), sfx(sfx_swtchn,G).
menu_open(f1,G) :- set_active(1,G), ( G^gamemode =:= 3 -> goto_menu(read2) ; goto_menu(read1) ), sfx(sfx_swtchn,G).
menu_open(f4,G) :- set_active(1,G), goto_menu(sound), sfx(sfx_swtchn,G).
menu_open(f5,G) :- mact(detail,1,G), sfx(sfx_swtchn,G).
menu_open(f7,G) :- sfx(sfx_swtchn,G), mact(endgame,1,G).
menu_open(f8,G) :- mact(messages,1,G), sfx(sfx_swtchn,G).
menu_open(f10,G) :- sfx(sfx_swtchn,G), mact(quit,1,G).
menu_open(K,G) :- memberchk(K,[=,-]), G^automap =:= 0, ( K == (=) -> mact(size,1,G) ; mact(size,0,G) ), sfx(sfx_stnmov,G).
menu_nav(K,G) :-
    gget(menu,M), gget(item,I), menu_def(M,G,_,_,Pv,Is), length(Is,N), nth0(I,Is,it(_,_,A,St)),
    ( K == down -> nav(1,I,N,Is,G) ; K == up -> nav(-1,I,N,Is,G)
    ; K == left -> ( St =:= 2 -> sfx(sfx_stnmov,G), mact(A,0,G) ; true )
    ; K == right -> ( St =:= 2 -> sfx(sfx_stnmov,G), mact(A,1,G) ; true )
    ; K == enter -> gput(laston(M),I), mact(A,1,G), ( St =:= 2 -> sfx(sfx_stnmov,G) ; sfx(sfx_pistol,G) )
    ; ( K == esc ; K == f10 ) -> gput(laston(M),I), set_active(0,G), sfx(sfx_swtchx,G)
    ; K == bs -> gput(laston(M),I), ( Pv \== none -> goto_menu(Pv), sfx(sfx_swtchn,G) ; true )
    ; findall(J,( between(1,N,D), J is (I+D) mod N, nth0(J,Is,it(_,K,_,_)) ),[J1|_]) -> gput(item,J1), sfx(sfx_pstop,G)
    ; true ).
nav(D,I,N,Is,G) :- J is (I+D+N) mod N, sfx(sfx_pstop,G), ( nth0(J,Is,it(_,_,_,-1)) -> nav(D,J,N,Is,G) ; gput(item,J) ).

mact(none,_,_).
mact(go(M),_,_) :- goto_menu(M).
mact(newgame,_,G) :- gput(epi,1), ( G^gamemode =:= 2 -> goto_menu(new) ; goto_menu(epi) ).
mact(epi(E),_,G) :- ( G^gamemode =:= 0, E > 1 -> goto_menu(read1), message('SWSTRING',none,G) ; gput(epi,E), goto_menu(new) ).
mact(skill(S),_,G) :- new_game(S,G).
mact(nightmare,_,G) :- message('NIGHTMARE',nightmare,G).
mact(nosave,_,G) :- message("saved games are not\nimplemented in this port.\n\npress a key.",none,G).
mact(quit,_,G) :- str('DOSY',S), string_concat("are you sure you want to\nquit this great game?\n\n",S,T), message(T,quit,G).
mact(endgame,_,G) :- ( G^usergame =:= 0 -> sfx(sfx_oof,G) ; message('ENDGAME',endgame,G) ).
mact(messages,_,G) :- U is G^ui, V is 1-U^showmsgs, P is at(G^players,G^consoleplayer), ( V =:= 1 -> msg(P,'MSGON') ; msg(P,'MSGOFF') ), U^showmsgs := V.
mact(detail,_,G) :- gget(detail,D0), D is 1-D0, gput(detail,D), P is at(G^players,G^consoleplayer), ( D =:= 0 -> msg(P,'DETAILHI') ; msg(P,'DETAILLO') ), resize(G).
mact(size,Dir,G) :- gget(blocks,B0), ( Dir =:= 1 -> B is min(11,B0+1) ; B is max(3,B0-1) ), gput(blocks,B), resize(G).
mact(sens,Dir,_) :- gget(sens,V), step(Dir,V,9,V1), gput(sens,V1).
mact(musvol,Dir,_) :- gget(musv,V), step(Dir,V,15,V1), gput(musv,V1).
mact(sfxvol,Dir,G) :- V is G^sfxvol//8, step(Dir,V,15,V1), G^sfxvol := V1*8.
step(D,V,M,V1) :- ( D =:= 1 -> V1 is min(M,V+1) ; V1 is max(0,V-1) ).
resize(G) :- gget(blocks,B), gget(detail,D), set_view_size(B,D,G), R is G^rend, R^oldgs := none, R^bordercnt := 3.
confirmed(nightmare,G) :- new_game(4,G).
confirmed(quit,G) :- G^quit := 1.
confirmed(endgame,G) :- G^gamestate := demoscreen, G^usergame := 0, G^automap := 0, G^paused := 0.
new_game(S,G) :- gget(epi,E), G^d_skill := S, G^d_episode := E, G^d_map := 1, G^gameaction := newgame, set_active(0,G).

menu_drawer(G,R) :- FB is R^fb,
    ( gget(msgbox,mb(S,_)) -> split_string(S,"\n","",Ls), U is G^ui, H is U^hufonth, length(Ls,N), Y is 100-H*N//2, msg_lines(Ls,Y,H,FB,R)
    ; gget(menu,M), gget(item,I), menu_def(M,G,X,Y,_,Is), menu_head(M,G,FB,R), menu_items(Is,X,Y,FB,R),
      gget(skull,Sk), SX is X-32, SY is Y-5+16*I, ( Sk =:= 0 -> draw_patch(SX,SY,'M_SKULL1',FB,R) ; draw_patch(SX,SY,'M_SKULL2',FB,R) ) ).
msg_lines([],_,_,_,_).
msg_lines([L|T],Y,H,FB,R) :- centred(L,Y,FB,R), Y1 is Y+H, msg_lines(T,Y1,H,FB,R).
centred(S,Y,FB,R) :- text_width(S,R,W), X is max(0,160-W//2), draw_text(X,Y,S,FB,R).
text_width(S,R,W) :- string_upper(S,U), string_codes(U,Cs), findall(V,( member(C,Cs), ( C > 32, C =< 95, font_patch(C,R,P) -> V is P^pw ; V=4 ) ),Vs), sum_list(Vs,W).
menu_items([],_,_,_,_).
menu_items([it(N,_,_,_)|T],X,Y,FB,R) :- ( N == none -> true ; draw_patch(X,Y,N,FB,R) ), Y1 is Y+16, menu_items(T,X,Y1,FB,R).
menu_head(main,_,FB,R) :- draw_patch(94,2,'M_DOOM',FB,R).
menu_head(epi,_,FB,R) :- draw_patch(54,38,'M_EPISOD',FB,R).
menu_head(new,_,FB,R) :- draw_patch(96,14,'M_NEWG',FB,R), draw_patch(54,38,'M_SKILL',FB,R).
menu_head(options,G,FB,R) :- draw_patch(108,15,'M_OPTTTL',FB,R), gget(detail,D), ( D =:= 0 -> draw_patch(235,69,'M_GDHIGH',FB,R) ; draw_patch(235,69,'M_GDLOW',FB,R) ),
    U is G^ui, ( U^showmsgs =:= 1 -> draw_patch(180,53,'M_MSGON',FB,R) ; draw_patch(180,53,'M_MSGOFF',FB,R) ),
    gget(sens,S), thermo(60,133,10,S,FB,R), gget(blocks,B), B1 is B-3, thermo(60,101,9,B1,FB,R).
menu_head(sound,G,FB,R) :- draw_patch(60,38,'M_SVOL',FB,R), V is G^sfxvol//8, thermo(80,80,16,V,FB,R), gget(musv,W), thermo(80,112,16,W,FB,R).
menu_head(read1,G,FB,R) :- ( G^gamemode =:= 2 -> draw_patch(0,0,'HELP',FB,R) ; draw_patch(0,0,'HELP1',FB,R) ).
menu_head(read2,G,FB,R) :- ( G^gamemode >= 2 -> draw_patch(0,0,'CREDIT',FB,R) ; draw_patch(0,0,'HELP2',FB,R) ).
thermo(X,Y,W,D,FB,R) :- draw_patch(X,Y,'M_THERML',FB,R), forall(between(1,W,K),( A is X+8*K, draw_patch(A,Y,'M_THERMM',FB,R) )), B is X+8+8*W, draw_patch(B,Y,'M_THERMR',FB,R), C is X+8+8*D, draw_patch(C,Y,'M_THERMO',FB,R).

% ---------------------------------------------------------------- automap (spec 10.3)
% am(X,Y,W,H,ScaleMtoF,ScaleFtoM), bounds bn(MinX,MaxX,MinY,MaxY,MinScale,MaxScale)
ftom(X,FM,V) :- V is fmul(X<<16,FM).
am_key(K,_,G) :- G^automap =:= 0, !, K == tab, am_start(G).
am_key(K,Rel,G) :-
    P is at(G^players,G^consoleplayer), gget(follow,Fo), gget(am,am(X,Y,W,H,S,FM)), ftom(4,FM,Pan), NPan is -Pan,
    ( K == tab -> G^automap := 0, R is G^rend, R^viewact := 0, R^bordercnt := 3
    ; memberchk(K,[up,down,left,right]) -> Fo =:= 0, ( K == right -> V=Pan/0 ; K == left -> V=NPan/0 ; K == up -> V=0/Pan ; V=0/NPan ), gput(ampan,V), expire(Rel,G)
    ; K == (-) -> gput(amzoom,64250/66846), expire(Rel,G)
    ; K == (=) -> gput(amzoom,66846/64250), expire(Rel,G)
    ; K == '0' -> gget(ambig,B), gput(ambig,1-B),
        ( B =:= 0 -> gput(amold,am(X,Y,W,H,S,FM)), gget(bounds,bn(_,_,_,_,Mn,_)), new_scale(Mn) ; gget(amold,O), gput(am,O), gput(amoldloc,none) )
    ; K == f -> gput(follow,1-Fo), gput(amoldloc,none), ( Fo =:= 0 -> msg(P,'AMSTR_FOLLOWON') ; msg(P,'AMSTR_FOLLOWOFF') )
    ; K == g -> gget(grid,Gr), gput(grid,1-Gr), ( Gr =:= 0 -> msg(P,'AMSTR_GRIDON') ; msg(P,'AMSTR_GRIDOFF') )
    ; K == m -> gget(nmark,N), gget(marks,Ms), CX is X+W//2, CY is Y+H//2, exclude(mark_is(N),Ms,M1), gput(marks,[mk(N,CX,CY)|M1]), gput(nmark,(N+1) mod 10),
        str('AMSTR_MARKEDSPOT',T0), format(string(T),"~s ~d",[T0,N]), P^message := T
    ; K == c -> gput(marks,[]), gput(nmark,0), msg(P,'AMSTR_MARKSCLEARED')
    ; K == t, gget(typed,[t,d,d,i|_]) -> gget(iddt,C), gput(iddt,(C+1) mod 3) ).
mark_is(N,mk(N,_,_)).
expire(Rel,G) :- ( Rel =:= 1 -> E=1000000000 ; E is G^gametic+4 ), gput(amexp,E).
am_start(G) :-
    G^automap := 1, ( uv(amlevel,L) -> true ; L=none ), E is G^gameepisode, M is G^gamemap,
    ( L == E/M -> true ; gput(amlevel,E/M), am_level_init(G) ),
    gput(ampan,0/0), gput(amzoom,65536/65536), gput(amexp,0), gput(amoldloc,none),
    gget(am,am(_,_,_,_,S,FM)), ftom(320,FM,W), ftom(168,FM,H), P is at(G^players,G^consoleplayer), Mo is mobj(P^mo,G),
    X is Mo^x-W//2, Y is Mo^y-H//2, gput(am,am(X,Y,W,H,S,FM)).
am_level_init(G) :-
    gput(marks,[]), gput(nmark,0), Ls is G^lines,
    findall(X,( arg(_,Ls,L), L \== 0, ( X is L^l1x ; X is L^l2x ) ),Xs), findall(Y,( arg(_,Ls,L), L \== 0, ( Y is L^l1y ; Y is L^l2y ) ),Ys),
    min_list(Xs,X0), max_list(Xs,X1), min_list(Ys,Y0), max_list(Ys,Y1),
    DX is X1-X0, DY is Y1-Y0, fdiv(320<<16,DX,A), fdiv(168<<16,DY,B), Mn is min(A,B), gput(bounds,bn(X0,X1,Y0,Y1,Mn,344064)),
    fdiv(Mn,45875,S0), ( S0 > 344064 -> S=Mn ; S=S0 ), fdiv(65536,S,FM), gput(am,am(0,0,0,0,S,FM)).
new_scale(S) :- gget(am,am(X,Y,W,H,_,_)), fdiv(65536,S,FM), ftom(320,FM,W1), ftom(168,FM,H1), X1 is X+W//2-W1//2, Y1 is Y+H//2-H1//2, gput(am,am(X1,Y1,W1,H1,S,FM)).
am_ticker(G) :-
    ( G^automap =:= 0 -> true
    ; ( gget(amexp,E), G^gametic >= E -> gput(ampan,0/0), gput(amzoom,65536/65536) ; true ),
      P is at(G^players,G^consoleplayer), Mo is mobj(P^mo,G), MX is Mo^x, MY is Mo^y,
      ( gget(follow,1), \+ uv(amoldloc,MX/MY) -> gget(am,am(_,_,W,H,S,FM)), A is fmul(MX,S)>>16, B is fmul(MY,S)>>16, ftom(A,FM,A1), ftom(B,FM,B1),
          X is A1-W//2, Y is B1-H//2, gput(am,am(X,Y,W,H,S,FM)), gput(amoldloc,MX/MY) ; true ),
      gget(amzoom,ZM/_), ( ZM =\= 65536 -> gget(am,am(_,_,_,_,S2,_)), gget(bounds,bn(_,_,_,_,Mn,Mx)), S3 is max(Mn,min(Mx,fmul(S2,ZM))), new_scale(S3) ; true ),
      gget(ampan,PX/PY), ( ( PX =\= 0 ; PY =\= 0 ) -> gput(follow,0), gget(am,am(X5,Y5,W5,H5,S5,F5)), gget(bounds,bn(X0,X1,Y0,Y1,_,_)),
          X6 is max(X0,min(X1,X5+PX+W5//2))-W5//2, Y6 is max(Y0,min(Y1,Y5+PY+H5//2))-H5//2, gput(am,am(X6,Y6,W5,H5,S5,F5)) ; true ) ).
am_drawer(G,R) :-
    FB is R^fb, clear_run(1,53760,FB), gget(am,A), P is at(G^players,G^consoleplayer), gget(iddt,Ch),
    ( gget(grid,1) -> A=am(X,Y,W,H,_,_), BX is G^bmaporgx, BY is G^bmaporgy, X2 is X+W, Y2 is Y+H, grid_start(X,BX,GX), grid_start(Y,BY,GY), gridv(GX,X2,Y,Y2,A,FB), gridh(GY,Y2,X,X2,A,FB) ; true ),
    Ls is G^lines, NL is G^numlines, AllMap is at(P^powers,4), am_walls(1,NL,Ls,Ch,AllMap,A,FB), am_players(G,P,Ch,A,FB),
    ( Ch =:= 2 -> am_things(G^thead,G,A,FB) ; true ), nb_setarg(27041,FB,96),
    gget(marks,Ms), am_marks(Ms,A,FB,R).
clear_run(I,E,FB) :- ( I > E -> true ; nb_setarg(I,FB,0), I1 is I+1, clear_run(I1,E,FB) ).
grid_start(S,B,V) :- M is (S-B) rem 8388608, ( M =\= 0 -> V is S+8388608-M ; V=S ).
gridv(X,E,Y0,Y1,A,FB) :- ( X >= E -> true ; mline(X,Y0,X,Y1,104,A,FB), X1 is X+8388608, gridv(X1,E,Y0,Y1,A,FB) ).
gridh(Y,E,X0,X1,A,FB) :- ( Y >= E -> true ; mline(X0,Y,X1,Y,104,A,FB), Y1 is Y+8388608, gridh(Y1,E,X0,X1,A,FB) ).
am_walls(I,N,Ls,Ch,AM,A,FB) :-
    ( I > N -> true
    ; arg(I,Ls,L), Fl is L^lflags,
      ( ( Ch =\= 0 ; Fl /\ 256 =\= 0 ) ->
          ( Fl /\ 128 =\= 0, Ch =:= 0 -> C= -1 ; F is L^frontsec, B is L^backsec,
            ( B == 0 -> C=176 ; L^lspecial =:= 39 -> C=184 ; Fl /\ 32 =\= 0 -> C=176 ; B^floorheight =\= F^floorheight -> C=64
            ; B^ceilingheight =\= F^ceilingheight -> C=231 ; Ch =\= 0 -> C=96 ; C= -1 ) )
      ; AM =\= 0, Fl /\ 128 =:= 0 -> C=99 ; C= -1 ),
      ( C >= 0 -> mline(L^l1x,L^l1y,L^l2x,L^l2y,C,A,FB) ; true ),
      I1 is I+1, am_walls(I1,N,Ls,Ch,AM,A,FB) ).
am_players(G,P,Ch,A,FB) :-
    ( G^netgame =:= 0 -> Mo is mobj(P^mo,G), ( Ch =\= 0 -> findall(L,cheat_arrow(L),Sh) ; findall(L,arrow(L),Sh) ), shape(Sh,Mo^angle,209,Mo^x,Mo^y,G,A,FB)
    ; findall(L,arrow(L),Sh), forall(( between(0,3,I), at(G^playeringame,I) =\= 0, Q is at(G^players,I), ( G^deathmatch =:= 0 ; G^singledemo =\= 0 ; same_term(P,Q) ) ),
        ( Mo is mobj(Q^mo,G), ( at(Q^powers,2) =\= 0 -> C=246 ; arg(K,c(112,96,64,176),C), K =:= I+1 -> true ), shape(Sh,Mo^angle,C,Mo^x,Mo^y,G,A,FB) )) ).
am_things(Id,G,A,FB) :- ( Id =:= 0 -> true ; T is mobj(Id,G), ( T^tkind =:= 0 -> shape([l(-524288,-734000,1048576,0),l(1048576,0,-524288,734000),l(-524288,734000,-524288,-734000)],T^angle,112,T^x,T^y,G,A,FB) ; true ), am_things(T^tnext,G,A,FB) ).
shape([],_,_,_,_,_,_,_).
shape([l(X1,Y1,X2,Y2)|T],An,C,X,Y,G,A,FB) :- F is An>>19, S is at(G^finesine,F), K is at(G^finesine,F+2048),
    A1 is fmul(X1,K)-fmul(Y1,S)+X, B1 is fmul(X1,S)+fmul(Y1,K)+Y, A2 is fmul(X2,K)-fmul(Y2,S)+X, B2 is fmul(X2,S)+fmul(Y2,K)+Y,
    mline(A1,B1,A2,B2,C,A,FB), shape(T,An,C,X,Y,G,A,FB).
arrow(l(-1048576,0,1198372,0)). arrow(l(1198372,0,599186,299593)). arrow(l(1198372,0,599186,-299593)). arrow(l(-1048576,0,-1348168,299593)).
arrow(l(-1048576,0,-1348168,-299593)). arrow(l(-748983,0,-1048576,299593)). arrow(l(-748983,0,-1048576,-299593)).
cheat_arrow(L) :- member(L,[l(-1048576,0,1198372,0),l(1198372,0,599186,199728),l(1198372,0,599186,-199728),l(-1048576,0,-1348168,199728),l(-1048576,0,-1348168,-199728),
    l(-748983,0,-1048576,199728),l(-748983,0,-1048576,-199728),l(-599186,0,-599186,-199728),l(-599186,-199728,-399458,-199728),l(-399458,-199728,-399458,299593),
    l(-199728,0,-199728,-199728),l(-199728,-199728,0,-199728),l(0,-199728,0,299593),l(199728,299593,199728,-171196),l(199728,-171196,237177,-208645),l(237177,-208645,319565,-171196)]).
am_marks([],_,_,_).
am_marks([mk(N,X,Y)|T],A,FB,R) :- A=am(MX,MY,_,_,S,_), FX is fmul(X-MX,S)>>16, FY is 168-(fmul(Y-MY,S)>>16),
    ( FX >= 0, FX =< 315, FY >= 0, FY =< 162 -> atom_concat('AMMNUM',N,P), draw_patch(FX,FY,P,FB,R) ; true ), am_marks(T,A,FB,R).
mline(AX,AY,BX,BY,C,am(MX,MY,W,H,S,_),FB) :-
    ( X2 is MX+W, Y2 is MY+H,
      ( AY > Y2, BY > Y2 ; AY < MY, BY < MY ; AX < MX, BX < MX ; AX > X2, BX > X2 ) -> true
    ; FX is fmul(AX-MX,S)>>16, FY is 168-(fmul(AY-MY,S)>>16), GX is fmul(BX-MX,S)>>16, GY is 168-(fmul(BY-MY,S)>>16),
      ( clipl(0,FX,FY,GX,GY,P,Q,U,V) -> bres(P,Q,U,V,C,FB) ; true ) ).
outc(X,Y,O) :- ( Y < 0 -> A=8 ; Y >= 168 -> A=4 ; A=0 ), ( X < 0 -> O is A+1 ; X >= 320 -> O is A+2 ; O=A ).
clipl(N,AX,AY,BX,BY,P,Q,U,V) :- N < 12, outc(AX,AY,O1), outc(BX,BY,O2), O1 /\ O2 =:= 0,
    ( O1 \/ O2 =:= 0 -> P=AX, Q=AY, U=BX, V=BY
    ; ( O1 =\= 0 -> O=O1 ; O=O2 ), DX is BX-AX, DY is BY-AY,
      ( O /\ 8 =\= 0 -> D is AY-BY, TX is AX+DX*AY//D, TY=0 ; O /\ 4 =\= 0 -> D is AY-BY, TX is AX+DX*(AY-168)//D, TY=167
      ; O /\ 2 =\= 0 -> TX=319, TY is AY+DY*(319-AX)//DX ; TX=0, TY is AY+DY*(-AX)//DX ),
      N1 is N+1, ( O1 =\= 0 -> clipl(N1,TX,TY,BX,BY,P,Q,U,V) ; clipl(N1,AX,AY,TX,TY,P,Q,U,V) ) ).
bres(X,Y,X2,Y2,C,FB) :- DX is X2-X, DY is Y2-Y, AX is 2*abs(DX), AY is 2*abs(DY), SX is cond(DX < 0,-1,1), SY is cond(DY < 0,-320,320), I is Y*320+X+1,
    ( AX > AY -> D is AY-AX//2, N is abs(DX), bline(N,I,D,SX,SY,AX,AY,C,FB) ; D is AX-AY//2, N is abs(DY), bline(N,I,D,SY,SX,AY,AX,C,FB) ).
bline(N,I,D,S1,S2,AM,AN,C,FB) :- nb_setarg(I,FB,C), ( N =:= 0 -> true ; ( D >= 0 -> I1 is I+S2+S1, D1 is D-AM+AN ; I1 is I+S1, D1 is D+AN ), N1 is N-1, bline(N1,I1,D1,S1,S2,AM,AN,C,FB) ).

% ---------------------------------------------------------------- title page, intermission, finale
draw_other(demoscreen,_,R) :- FB is R^fb, draw_patch(0,0,'TITLEPIC',FB,R).
draw_other(intermission,G,R) :- wi_draw(G,R).
draw_other(finale,G,R) :- FB is R^fb, S is G^fstage, f_draw(S,G,FB,R).
draw_other(level,_,_).
wnum(D,N) :- atom_concat('WINUM',D,N).
pwh(N,R,W,H) :- ( ui_patch(N,R,P) -> W is P^pw, H is P^ph ; W=0, H=0 ).
wi_draw(G,R) :-
    W is G^wi, FB is R^fb, E is W^wepsd, Co is cond(G^gamemode =:= 2,1,0),
    ( ( Co =:= 1 ; E > 2 ) -> draw_patch(0,0,'INTERPIC',FB,R) ; atom_concat('WIMAP',E,Bg), draw_patch(0,0,Bg,FB,R), wi_anims(W,E,FB,R) ),
    ( W^wstate == stat -> wi_title(W^wlast,0,Co,E,FB,R), ( G^netgame =:= 0 -> wi_stats(W,G,E,FB,R) ; true )
    ; ( Co =:= 0, E =< 2 -> wi_nodes(W,E,FB,R) ; true ),
      ( Co =:= 1, W^wnext =:= 30 -> true ; wi_title(W^wnext,1,Co,E,FB,R) ) ).
wi_title(L,Ent,Co,E,FB,R) :-
    ( Co =:= 1 -> ( L < 10 -> format(atom(N1),"CWILV0~d",[L]) ; format(atom(N1),"CWILV~d",[L]) ) ; format(atom(N1),"WILV~d~d",[E,L]) ),
    pwh(N1,R,LW,LH), LX is (320-LW)//2, Y2 is 2+5*LH//4,
    ( Ent =:= 1 -> pwh('WIENTER',R,EW,_), EX is (320-EW)//2, draw_patch(EX,2,'WIENTER',FB,R), draw_patch(LX,Y2,N1,FB,R)
    ; pwh('WIF',R,FW,_), FX is (320-FW)//2, draw_patch(LX,2,N1,FB,R), draw_patch(FX,Y2,'WIF',FB,R) ).
wi_stats(W,G,E,FB,R) :-
    pwh('WINUM0',R,_,H), LH is 3*H//2, Y1 is 50+LH, Y2 is 50+2*LH,
    draw_patch(50,50,'WIOSTK',FB,R), wi_pct(270,50,W^wk,FB,R), draw_patch(50,Y1,'WIOSTI',FB,R), wi_pct(270,Y1,W^wi_,FB,R), draw_patch(50,Y2,'WISCRT2',FB,R), wi_pct(270,Y2,W^ws,FB,R),
    draw_patch(16,168,'WITIME',FB,R), wi_time(144,168,W^wtime,FB,R),
    ( E < 3 -> draw_patch(176,168,'WIPAR',FB,R), wi_time(304,168,W^wpart,FB,R) ; true ).
wi_pct(X,Y,P,FB,R) :- ( P < 0 -> true ; draw_patch(X,Y,'WIPCNT',FB,R), ( P =:= 0 -> D=1 ; number_codes(P,Cs), length(Cs,D) ), wi_num(D,X,Y,P,FB,R,_) ).
wi_num(D,X,Y,N,FB,R,X1) :- ( D =:= 0 -> X1=X ; pwh('WINUM0',R,W,_), X2 is X-W, Dg is N mod 10, wnum(Dg,Nm), draw_patch(X2,Y,Nm,FB,R), N1 is N//10, D1 is D-1, wi_num(D1,X2,Y,N1,FB,R,X1) ).
wi_time(X,Y,T,FB,R) :- ( T < 0 -> true ; T > 3599 -> pwh('WISUCKS',R,W,_), X1 is X-W, draw_patch(X1,Y,'WISUCKS',FB,R) ; wi_time(1,X,Y,T,FB,R) ).
wi_time(Div,X,Y,T,FB,R) :- N is T//Div mod 60, wi_num(2,X,Y,N,FB,R,X1), pwh('WICOLON',R,W,_), X2 is X1-W, D2 is Div*60,
    ( ( D2 =:= 60 ; T//D2 =\= 0 ) -> draw_patch(X2,Y,'WICOLON',FB,R) ; true ), ( T//D2 =\= 0 -> wi_time(D2,X2,Y,T,FB,R) ; true ).
wi_anims(W,E,FB,R) :- wianims(E,L), T is W^wanims, wi_anl(L,0,E,T,FB,R).
wi_anl([],_,_,_,_,_).
wi_anl([A|As],I,E,T,FB,R) :- X is at(T,I), C is X^wactr,
    ( C < 0 -> true ; ( E =:= 1, I =:= 8 -> J=4 ; J=I ), two(J,J2), two(C,C2), format(atom(N),"WIA~d~w~w",[E,J2,C2]),
      ( A=always(_,_,PX,PY) -> true ; I =:= 7 -> PX=192, PY=144 ; PX=128, PY=136 ), draw_patch(PX,PY,N,FB,R) ),
    I1 is I+1, wi_anl(As,I1,E,T,FB,R).
two(N,A) :- ( N < 10 -> atom_concat('0',N,A) ; atom_number(A,N) ).
lnodes(0,[185/164,148/143,69/122,209/102,116/89,166/55,71/56,135/29,71/24]).
lnodes(1,[254/25,97/50,188/64,128/78,214/92,133/130,208/136,148/140,235/158]).
lnodes(2,[156/168,48/154,174/95,265/75,130/48,279/23,198/48,140/25,281/136]).
wi_nodes(W,E,FB,R) :- lnodes(E,Ns), La is W^wlast, Nx is W^wnext, ( La =:= 8 -> L is Nx-1 ; L=La ),
    forall(between(0,L,I),( nth0(I,Ns,X/Y), wi_node(X,Y,['WISPLAT'],FB,R) )),
    ( W^wdids =\= 0 -> nth0(8,Ns,X8/Y8), wi_node(X8,Y8,['WISPLAT'],FB,R) ; true ),
    ( W^wpointer =:= 1 -> nth0(Nx,Ns,XN/YN), wi_node(XN,YN,['WIURH0','WIURH1'],FB,R) ; true ).
wi_node(_,_,[],_,_).
wi_node(X,Y,[N|T],FB,R) :- ( ui_patch(N,R,P), L is X-P^plo, Tp is Y-P^pto, L >= 0, Tp >= 0, L+P^pw < 320, Tp+P^ph < 200 -> blit_patch(X,Y,P,FB) ; wi_node(X,Y,T,FB,R) ).

f_draw(0,G,FB,R) :- finale_text(G,K,Fl), flat_num(Fl,G,FN), F is at(R^flats,FN), fb_tile(0,200,F,FB), str(K,S), string_codes(S,Cs), N is max(0,(G^fcount-10)//3), f_text(Cs,N,10,10,FB,R).
f_draw(1,G,FB,R) :- E is G^gameepisode, ( E =:= 3 -> bunny(G,FB,R) ; E =:= 1 -> ( G^gamemode =:= 3 -> draw_patch(0,0,'CREDIT',FB,R) ; draw_patch(0,0,'HELP2',FB,R) ) ; E =:= 2 -> draw_patch(0,0,'VICTORY2',FB,R) ; draw_patch(0,0,'ENDPIC',FB,R) ).
f_draw(2,G,FB,R) :- draw_patch(0,0,'BOSSBACK',FB,R), uv(cast,c(N,St,_,_,_,_,_)), cast_order(L), nth0(N,L,K-_), str(K,T), centred(T,180,FB,R),
    S is at(G^states,St), Fs is at(R^sprframes,S^st_sprite), Fr is at(Fs,S^st_frame /\ 0x7FFF), arg(2,Fr,Lu), arg(3,Fr,Fl), arg(1,Lu,LI), arg(1,Fl,Fp), P is at(R^sprlumps,LI),
    ( Fp =:= 0 -> blit_patch(160,170,P,FB) ; Cs is P^pcols, B is P^pbuf, W is P^pw, I is (170-P^pto)*320+160-P^plo+W, blit_mirror(1,W,Cs,B,I,FB) ).
blit_mirror(C,W,Cs,B,I,S) :- ( C > W -> true ; arg(C,Cs,Ps), blit_posts(Ps,B,I,S), C1 is C+1, I1 is I-1, blit_mirror(C1,W,Cs,B,I1,S) ).
f_text([],_,_,_,_,_).
f_text([C0|T],N,X,Y,FB,R) :- ( N =:= 0 -> true ; N1 is N-1,
    ( C0 =:= 10 -> Y1 is Y+11, f_text(T,N1,10,Y1,FB,R)
    ; code_type(C0,to_upper(_)), C1 is cond(( C0 >= 97, C0 =< 122 ),C0-32,C0), C1 > 32, C1 =< 95, font_patch(C1,R,P) -> X1 is X+P^pw, ( X1 > 320 -> true ; blit_patch(X,Y,P,FB), f_text(T,N1,X1,Y,FB,R) )
    ; X1 is X+4, f_text(T,N1,X1,Y,FB,R) ) ).
bunny(G,FB,R) :- C is G^fcount, Sc is max(0,min(320,320-(C-230)//2)), ui_patch('PFUB2',R,P1), ui_patch('PFUB1',R,P2), bun(0,Sc,P1,P2,FB),
    ( C < 1130 -> true ; C < 1180 -> draw_patch(108,68,'END0',FB,R)
    ; St is min((C-1180)//5,6), gget(laststage,L), ( St > L -> start_sound(0,sfx_pistol,G), gput(laststage,St) ; true ), atom_concat('END',St,N), draw_patch(108,68,N,FB,R) ).
bun(X,Sc,P1,P2,FB) :- ( X >= 320 -> true ; S is X+Sc, ( S < 320 -> P=P1, K=S ; P=P2, K is S-320 ), Cs is at(P^pcols,K), B is P^pbuf, I is X+1, blit_posts(Cs,B,I,FB), X1 is X+1, bun(X1,Sc,P1,P2,FB) ).

% Doom II cast call: cast(Number,State,Tics,Frames,Death,OnMelee,Attacking)
cast_order(['CC_ZOMBIE'-mt_possessed,'CC_SHOTGUN'-mt_shotguy,'CC_HEAVY'-mt_chainguy,'CC_IMP'-mt_troop,'CC_DEMON'-mt_sergeant,'CC_LOST'-mt_skull,'CC_CACO'-mt_head,'CC_HELL'-mt_knight,'CC_BARON'-mt_bruiser,
    'CC_ARACH'-mt_baby,'CC_PAIN'-mt_pain,'CC_REVEN'-mt_undead,'CC_MANCU'-mt_fatso,'CC_ARCH'-mt_vile,'CC_SPIDER'-mt_spider,'CC_CYBER'-mt_cyborg,'CC_HERO'-mt_player]).
cast_info(N,G,I) :- cast_order(L), nth0(N,L,_-T), I is at(G^mobjinfo,T).
st_ticks(S,G,T) :- X is at(G^states,S), T is X^st_tics.
start_cast(G) :- G^fstage := 2, cast_info(0,G,I), S is I^seestate, st_ticks(S,G,T), gput(cast,c(0,S,T,0,0,0,0)).
cast_ticker(G) :- gget(cast,c(N,S,T0,F,D,M,A)), T is T0-1, ( T > 0 -> gput(cast,c(N,S,T,F,D,M,A)) ; cast_step(N,S,F,D,M,A,G) ).
cast_step(N,S,F,D,M,A,G) :- X is at(G^states,S), Nx is X^st_next,
    ( ( X^st_tics =:= -1 ; Nx =:= 0 ) -> N1 is (N+1) mod 17, cast_info(N1,G,I), Sn is I^seesound, ( Sn =\= 0 -> start_sound(0,Sn,G) ; true ), S1 is I^seestate, cast_set(N1,S1,0,0,M,A,G)
    ; cast_info(N,G,I), See is I^seestate,
      ( S =:= s_play_atk1 -> cast_set(N,See,0,D,M,0,G)
      ; F1 is F+1,
        ( F1 =:= 12 -> Me is I^meleestate, Mi is I^missilestate, ( M =\= 0 -> S2=Me ; S2=Mi ), M2 is 1-M, ( S2 =:= 0 -> ( M2 =\= 0 -> S3=Me ; S3=Mi ) ; S3=S2 ), A1=1 ; S3=Nx, M2=M, A1=A ),
        ( A1 =:= 1, ( F1 =:= 24 ; S3 =:= See ) -> cast_set(N,See,0,D,M2,0,G) ; cast_set(N,S3,F1,D,M2,A1,G) ) ) ).
cast_die(G) :- gget(cast,c(N,_,_,_,D,M,_)), ( D =:= 1 -> true ; cast_info(N,G,I), S is I^deathstate, st_ticks(S,G,T), gput(cast,c(N,S,T,0,1,M,0)), Sn is I^deathsound, ( Sn =\= 0 -> start_sound(0,Sn,G) ; true ) ).
cast_set(N,S,F,D,M,A,G) :- st_ticks(S,G,T0), ( T0 =:= -1 -> T=15 ; T=T0 ), gput(cast,c(N,S,T,F,D,M,A)).

% ---------------------------------------------------------------- terminal output
% Two pixels per character cell (upper half block), only changed cells are sent.
term_frame(R) :-
    ( catch(tty_size(Rows,Cols),_,fail) -> true ; Rows=50, Cols=160 ),
    ( uv(tsize,Rows/Cols) -> true ; gput(tsize,Rows/Cols), N is Rows*Cols, newarr(N,-1,A), nb_setval(tcells,A), format("\e[0m\e[2J",[]) ),
    W is max(2,min(Cols,Rows*8//3)), H is max(1,min(Rows,W*3//8)), X0 is (Cols-W)//2, Y0 is (Rows-H)//2,
    nb_getval(tcells,Cs), FB is R^fb, Pal is at(R^palettes,R^palnum), PN is R^palnum,
    Out = cur(-1,-1,-1,-1), tf_rows(0,H,W,X0,Y0,Cols,FB,Pal,PN,Cs,Out), flush_output.
tf_rows(Y,H,W,X0,Y0,Cols,FB,Pal,PN,Cs,O) :-
    ( Y >= H -> true ; S1 is ((2*Y)*200//(2*H))*320, S2 is ((2*Y+1)*200//(2*H))*320, Row is Y+Y0, tf_cols(0,W,X0,Row,Cols,S1,S2,FB,Pal,PN,Cs,O), Y1 is Y+1, tf_rows(Y1,H,W,X0,Y0,Cols,FB,Pal,PN,Cs,O) ).
tf_cols(X,W,X0,Row,Cols,S1,S2,FB,Pal,PN,Cs,O) :-
    ( X >= W -> true
    ; PX is X*320//W+1, I1 is S1+PX, I2 is S2+PX, arg(I1,FB,A), arg(I2,FB,B), V is (((PN<<8)\/A)<<8)\/B, Col is X+X0, K is Row*Cols+Col+1,
      ( arg(K,Cs,V) -> true ; nb_setarg(K,Cs,V), put_cell(Row,Col,A,B,Pal,O) ),
      X1 is X+1, tf_cols(X1,W,X0,Row,Cols,S1,S2,FB,Pal,PN,Cs,O) ).
put_cell(Row,Col,A,B,Pal,O) :-
    O=cur(R0,C0,A0,B0),
    ( R0 =:= Row, C0 =:= Col -> true ; R1 is Row+1, C1 is Col+1, format("\e[~d;~dH",[R1,C1]) ),
    ( A =:= A0 -> true ; rgb(A,Pal,X,Y,Z), format("\e[38;2;~d;~d;~dm",[X,Y,Z]) ),
    ( B =:= B0 -> true ; rgb(B,Pal,X2,Y2,Z2), format("\e[48;2;~d;~d;~dm",[X2,Y2,Z2]) ),
    put_byte(0xE2), put_byte(0x96), put_byte(0x80), C2 is Col+1, nb_setarg(1,O,Row), nb_setarg(2,O,C2), nb_setarg(3,O,A), nb_setarg(4,O,B).
rgb(C,Pal,X,Y,Z) :- I is C*3+1, arg(I,Pal,X), I1 is I+1, arg(I1,Pal,Y), I2 is I+2, arg(I2,Pal,Z).
