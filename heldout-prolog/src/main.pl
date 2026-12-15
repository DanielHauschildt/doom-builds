:- set_prolog_flag(optimise,true).
:- set_prolog_flag(gc,false).
:- style_check(-singleton).
:- style_check(-discontiguous).
:- dynamic opt/2, hash_stream/1.
:- ensure_loaded(macros).
:- ensure_loaded(tables).
:- ensure_loaded(strings).
:- ensure_loaded(defs).
:- assertz(macros_on).
:- ensure_loaded([util,wad,res,setup,map,mobj,inter,pspr,enemy,spec,sound,mixer,hash,gfx,render,ui,output,game,play]).

optdef('-iwad',iwad,1). optdef('-playdemo',playdemo,1). optdef('-nodraw',nodraw,0). optdef('-statehash',statehash,1).
optdef('-statedump',statedump,1). optdef('-maxtics',maxtics,1). optdef('-framedump',framedump,2). optdef('-videoout',videoout,1).
optdef('-audioout',audioout,1). optdef('-screenblocks',screenblocks,1). optdef('-detail',detail,1). optdef('-nodeh',nodeh,0).
optdef('-gameversion',gameversion,1). optdef('-warp',warp,n). optdef('-skill',skill,1). optdef('-profile',profile,0). optdef('-trace',trace,0). optdef('-script',script,1).
parse([]).
parse([A|T]) :- ( optdef(A,O,N) -> ( N == 0 -> assertz(opt(O,true)), parse(T) ; N == 1, T=[V|R] -> assertz(opt(O,V)), parse(R)
    ; N == 2, T=[V,W|R] -> assertz(opt(O,V/W)), parse(R)
    ; N == n, T=[V|R] -> ( R=[W|R2], atom_number(W,_) -> assertz(opt(O,V/W)), parse(R2) ; assertz(opt(O,V)), parse(R) )
    ; usage("missing argument for ~w",[A]) ) ; usage("unknown option ~w",[A]) ).
usage(F,A) :- format(user_error,F,A), nl(user_error), halt(2).
intopt(O,D,V) :- ( opt(O,A) -> ( atom_number(A,V), integer(V) -> true ; usage("bad number for -~w",[O]) ) ; V=D ).

main :- current_prolog_flag(argv,Av), parse(Av),
    catch(main1,E,( E=doom_error(S) -> format(user_error,"Error: ~s~n",[S]), closeall, halt(1) ; print_message(error,E), closeall, halt(3) )), closeall, halt(0).
closeall :- ignore(( hash_stream(S), close(S) )), ignore(catch(close_outputs,_,true)).
main1 :-
    ( opt(iwad,W) -> true ; usage("usage: doom-prolog -iwad <file> [-playdemo <lump-or-file>] [options]",[]) ),
    wad_open(W), new_game_state(G), identify(W,G), load_tables(G), load_deh(G), load_textures(G),
    ( opt(nodraw,_) -> ND=1 ; opt(playdemo,_), \+ opt(framedump,_), \+ opt(videoout,_), \+ opt(audioout,_) -> ND=1 ; ND=0 ),
    intopt(maxtics,-1,MT), intopt(statedump,-1,SD), set_opts(G,ND,MT,SD),
    ( opt(statehash,HF) -> open(HF,write,HS,[encoding(octet),buffer(full)]), assertz(hash_stream(HS)) ; HF=statehash ),
    set_hash(G,HF),
    ( opt(playdemo,D) -> load_demo(D,G), ( ND =:= 0 -> init_outputs(G) ; true ), run_demo(G) ; interactive(G) ).
set_opts(G,ND,MT,SD) :- G^nodraw := ND, G^maxtics := MT, G^dumptic := SD.
set_hash(G,HF) :- G^hashname := HF, ( opt(statehash,_) -> G^hashfile := 1 ; true ).
load_demo(D,G) :-
    ( check_lump(D,I) -> lump_codes(I,Cs)
    ; ( exists_file(D) -> F=D ; atom_concat(D,'.lmp',F), exists_file(F) -> true ; fatal("demo ~w not found",[D]) ),
      open(F,read,S,[type(binary)]), read_string(S,_,Str), close(S), string_codes(Str,Cs) ),
    T=..[a|Cs], functor(T,_,N), glink(G,demodata,T), G^demoend := N, G^singledemo := 1, G^gameaction := playdemo.
run_demo(G) :- ( opt(profile,_) -> profile(run_loop(G),[top(60),cumulative(false)]) ; run_loop(G) ).
