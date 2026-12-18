% Game flow (chapter 01) and recordings (chapter 12).

% ---------------------------------------------------------------- command line

% args are kept as a list of atoms
parse_args(Raw) :-
    expand_responses(Raw, Args, 0),
    nb_setval(args, Args).

expand_responses([], [], _).
expand_responses([A|As], Out, N) :-
    (   sub_atom(A, 0, 1, _, '@') -> sub_atom(A, 1, _, 0, F), response_words(F, Ws), append(Ws, As, As2)
    ;   downcase_atom(A, '-response'), As = [F|As1] -> response_words(F, Ws), append(Ws, As1, As2)
    ;   fail ), !,
    length(Ws, K), N1 is N + K, ( N1 >= 100 -> format(user_error, "Too many words in response files~n", []), halt(1) ; true ),
    expand_responses(As2, Out, N1).
expand_responses([A|As], [A|Out], N) :- expand_responses(As, Out, N).

response_words(F, Ws) :-
    (   exists_file(F) -> read_file_to_codes(F, Cs, []), split_words(Cs, Ws)
    ;   format(user_error, "No such response file!~n", []), halt(1) ).
split_words(Cs, Ws) :- phrase(words(Ws), Cs).
words(Ws) --> blanks_, ( "\"" -> qword(W), { atom_codes(A, W), Ws = [A|R] }, words(R)
                       ; [C], { \+ code_type(C, space) } -> uword(W), { atom_codes(A, [C|W]), Ws = [A|R] }, words(R)
                       ; { Ws = [] } ).
blanks_ --> [C], { code_type(C, space) }, !, blanks_.
blanks_ --> [].
qword([]) --> "\"", !.
qword([C|R]) --> [C], !, qword(R).
qword(_) --> { format(user_error, "Unclosed quote in response file~n", []), halt(1) }.
uword([C|R]) --> [C], { \+ code_type(C, space) }, !, uword(R).
uword([]) --> [].

arg_present(Name) :- nb_getval(args, As), member(A, As), downcase_atom(A, Name), !.
% value: the word after the first occurrence
arg_value(Name, V) :- nb_getval(args, As), append(_, [A, V|_], As), downcase_atom(A, Name), !.
arg_values(Name, Vs) :-
    nb_getval(args, As), append(_, [A|Rest], As), downcase_atom(A, Name), !,
    take_files(Rest, Vs).
take_files([], []).
take_files([A|_], []) :- sub_atom(A, 0, 1, _, '-'), !.
take_files([A|R], [A|Vs]) :- take_files(R, Vs).

first_digit(A, D) :- sub_atom(A, 0, 1, _, C), char_code(C, Code), D is Code - 0'0.

% a word read as a whole number like C's atoi: leading digits, 0 if none
atoi(A, N) :-
    atom_codes(A, Cs0), phrase((blanks_, sign_(Sg), digits_(Ds)), Cs0, _),
    ( Ds == [] -> N = 0 ; number_codes(N0, Ds), N is Sg * N0 ).
sign_(-1) --> "-", !.
sign_(1) --> "+", !.
sign_(1) --> [].
digits_([D|R]) --> [D], { D >= 0'0, D =< 0'9 }, !, digits_(R).
digits_([]) --> [].

% ---------------------------------------------------------------- start

doom_main :-
    nb_setval(gametic, 0),
    init_defaults,
    find_iwad(Iwad),
    init_wads, add_file(Iwad),
    identify_version(Iwad),
    init_info,
    ( arg_present('-nodeh') -> true ; check_num_for_name('FREEDOOM', _) -> apply_dehacked([]) ; true ),
    init_doomednums,
    ( arg_values('-file', Fs) -> forall(member(F, Fs), add_file(F)) ; true ),
    game_options,
    load_config,
    init_textures, init_flats, init_translations, flat_num('F_SKY1', SkyF), nb_setval(skyflatnum, SkyF),
    init_switch_list, init_animations,
    init_players, init_sound, init_pmap_globals,
    init_ui,
    apply_config(late), ( nb_getval(screenblocks, 9) -> true ; execute_set_view_size ),
    begin.

init_defaults :-
    clear_random,
    forall(member(K-V, [gamestate-demoscreen, gameaction-none, paused-false, usergame-false,
                        demoplayback-false, demorecording-false, netgame-false, netdemo-false,
                        deathmatch-0, consoleplayer-0, displayplayer-0, gameskill-2,
                        gameepisode-1, gamemap-1, respawnmonsters-false, respawnparm-false,
                        fastparm-false, nomonsters-false, leveltime-0, totalkills-0, totalitems-0,
                        totalsecret-0, initial_health-100, initial_bullets-50, automapactive-false,
                        timelimit-0, advancedemo-false, demosequence-(-1), pagetic-0, pagename-'TITLEPIC',
                        singledemo-false, timingdemo-false, nodrawers-false, nosound-false,
                        secretexit-false, wmnext-0, prevskill-0, bodyqueslot-0,
                        skytexture-0, viewactive-true, sendpause-false, sendsave-false, savegameslot-0,
                        demoend-false, turbo-100, maxfrags-0, partime-0, quit-false,
                        statehash-none, wipe-false, mapchanged-false]),
           nb_setval(K, V)),
    functor(PS, ps, 4), forall(between(1, 4, I), nb_setarg(I, PS, none)), nb_setval(playerstarts, PS),
    nb_setval(dmstarts, []),
    functor(BQ, bq, 32), forall(between(1, 32, I), nb_setarg(I, BQ, 0)), nb_setval(bodyque, BQ),
    init_thinkers.

find_iwad(Path) :-
    (   arg_value('-iwad', W) -> true ; W = none ),
    (   W \== none, exists_file(W) -> Path = W
    ;   Names = (W \== none -> [W] ; ['doom2.wad', 'plutonia.wad', 'tnt.wad', 'doom.wad', 'doom1.wad', 'doom2f.wad',
                                     'chex.wad', 'hacx.wad', 'freedoom2.wad', 'freedoom1.wad', 'freedm.wad']),
        ( Names = (C -> T ; E) -> ( call(C) -> NL = T ; NL = E ) ; NL = Names ),
        findall(D, iwad_dir(D), Ds),
        (   member(D, Ds), member(N, NL), atomic_list_concat([D, '/', N], P), exists_file(P) -> Path = P
        ;   fatal('Game mode indeterminate.  No IWAD file was found.') ) ).
iwad_dir('.').
iwad_dir(D) :- source_file(doom_main, F), file_directory_name(F, D).
iwad_dir(D) :- getenv('DOOMWADDIR', D).
iwad_dir(D) :- getenv('DOOMWADPATH', P), atomic_list_concat(L, ':', P), member(D, L).
iwad_dir('/usr/share/games/doom').
iwad_dir('/usr/local/share/games/doom').

identify_version(Iwad) :-
    file_base_name(Iwad, B), downcase_atom(B, LB),
    (   check_num_for_name('MAP01', _) -> GM = commercial
    ;   check_num_for_name('E4M1', _) -> GM = retail
    ;   check_num_for_name('E3M1', _) -> GM = registered
    ;   GM = shareware ),
    ignore(LB = _),
    ( GM == retail -> GV = ultimate ; GV = v19 ),
    nb_setval(gamemode, GM), nb_setval(gameversion, GV),
    (   arg_value('-gameversion', V)
    ->  (   version_name(V, G2, Num) -> nb_setval(gameversion, G2), nb_setval(demoversion, Num)
        ;   findall(N, version_name(N, _, _), Ns), atomic_list_concat(Ns, ', ', NL),
            fatalf("Unknown game version '~w'\nSupported versions: ~w", [V, NL]) )
    ;   nb_setval(demoversion, 109) ).

% -gameversion names (16 §16.1). Only 1.9 and Ultimate Doom are emulated in full;
% the others use the rules of the nearest of these two and their recording number.
version_name('1.2', v19, 109). version_name('1.5', v19, 109). version_name('1.666', v19, 106).
version_name('1.7', v19, 107). version_name('1.8', v19, 108). version_name('1.9', v19, 109).
version_name(hacx, v19, 109). version_name(ultimate, ultimate, 109). version_name(final, ultimate, 109).
version_name(final2, ultimate, 109). version_name(chex, ultimate, 109).

game_options :-
    ( arg_present('-nomonsters') -> sv(nomonsters, true) ; true ),
    ( arg_present('-respawn') -> sv(respawnparm, true) ; true ),
    ( arg_present('-fast') -> sv(fastparm, true) ; true ),
    ( arg_present('-altdeath') -> sv(deathmatch, 2) ; arg_present('-deathmatch') -> sv(deathmatch, 1) ; true ),
    ( arg_present('-nodraw') -> sv(nodrawers, true), sv(nosound, true) ; true ),
    ( ( arg_present('-nosound') ; arg_present('-nosfx') ) -> sv(nosound, true) ; true ),
    ( arg_present('-solo-net') -> sv(netgame, true) ; true ),
    ( arg_value('-skill', S) -> first_digit(S, D), Sk is D - 1, sv(gameskill, Sk), sv(autostart, true) ; true ),
    ( arg_value('-episode', E) -> first_digit(E, ED), sv(gameepisode, ED), sv(gamemap, 1), sv(autostart, true) ; true ),
    ( arg_value('-timer', T) -> atoi(T, TN), sv(timelimit, TN) ; true ),
    ( arg_present('-avg') -> sv(timelimit, 20) ; true ),
    (   arg_value('-warp', W1)
    ->  sv(autostart, true),
        (   gv(gamemode, commercial) -> atoi(W1, M), sv(gamemap, M)
        ;   first_digit(W1, EP), sv(gameepisode, EP),
            ( nb_getval(args, As), append(_, [WA, W1, W2|_], As), downcase_atom(WA, '-warp') -> first_digit(W2, MP) ; MP = 1 ),
            sv(gamemap, MP) )
    ;   true ),
    (   arg_present('-turbo')
    ->  ( arg_value('-turbo', TV) -> atoi(TV, TS0) ; TS0 = 200 ),
        TS is max(10, min(400, TS0)), sv(turbo, TS),
        format(user_error, "turbo scale: ~w%~n", [TS])
    ;   true ),
    gv(turbo, TB),
    FM0 is 25 * TB // 100, FM1 is 50 * TB // 100, SM0 is 24 * TB // 100, SM1 is 40 * TB // 100,
    nb_setval(forwardmove, f(FM0, FM1)), nb_setval(sidemove, f(SM0, SM1)),
    ( arg_value('-dup', DU) -> atoi(DU, DUN), ( DUN < 1 -> fatal('-dup must be at least 1') ; sv(ticdup, DUN) ) ; sv(ticdup, 1) ),
    ( arg_value('-statehash', HF) -> open(HF, write, HS), sv(statehash, HS) ; true ),
    ( arg_value('-framedump', FD) -> nb_setval(framedump, FD) ; nb_setval(framedump, none) ),
    ( arg_value('-soundlog', SL) -> open(SL, write, SS), nb_setval(snd_log, SS) ; true ),
    ( arg_value('-wavout', WF), \+ gv(nosound, true) -> open_wav(WF) ; nb_setval(wav_out, none) ).

init_players :-
    functor(Ps, players, 4),
    forall(between(1, 4, I), ( new_record(pp, P), nb_setarg(I, Ps, P) )),
    nb_setval(players, Ps),
    player(0, P0), set(P0, p_ingame, 1),
    ( gv(netgame, true) -> true ; true ).

begin :-
    (   arg_value('-playdemo', D) -> sv(singledemo, true), nb_setval(playdemo_opt, true), defer_play_demo(D)
    ;   arg_value('-timedemo', D) -> sv(singledemo, true), sv(timingdemo, true), defer_play_demo(D)
    ;   arg_value('-loadgame', LG) -> first_digit(LG, LGS), nb_setval(loadgame_slot, LGS), sv(gameaction, loadgame)
    ;   ( nb_current(autostart, true) ; arg_present('-record') ; gv(netgame, true) )
    ->  gv(gameskill, Sk), gv(gameepisode, E), gv(gamemap, M), init_new(Sk, E, M)
    ;   sv(advancedemo, true) ),
    ( arg_value('-record', R) -> record_demo(R) ; true ),
    ( nb_current(test_harness, G) -> call(G) ; term_wanted -> term_start(main_loop) ; main_loop ).

% ---------------------------------------------------------------- main loop

main_loop :-
    get_time(T0), nb_setval(starttime, T0),
    (   gv(nodrawers, true) -> Draw = false ; Draw = true ),
    (   gv(timingdemo, true) ; Draw == false ; nb_current(fastrun, true) ),
    !,
    repeat,
        run_tic,
        ( Draw == true -> ( display_frame -> true ; fatal(display_frame_failed) ) ; true ),
        fail.
main_loop :-
    % real time: 35 tics per second
    repeat,
        get_time(Now), nb_getval(starttime, T0),
        Step is floor((Now - T0) * 35),
        nb_getval(gametic, GT),
        ( nb_current(term_output, true) -> term_poll ; true ),
        (   Step > GT
        ->  N is min(3, Step - GT), forall(between(1, N, _), run_tic),
            ( Step - GT > 3 -> NT is Now - (GT + 3) / 35, nb_setval(starttime, NT) ; true ),
            display_frame
        ;   Wait is (GT + 1) / 35 - (Now - T0), ( Wait > 0 -> sleep(Wait) ; true ) ),
        fail.

% one tic (01 §3.1)
run_tic :-
    ( gv(advancedemo, true) -> do_advance_demo ; true ),
    forall(( between(0, 3, I), player(I, P), get(P, p_ingame, 1), get(P, p_state, 2) ), do_reborn(I)),
    do_actions,
    read_commands,
    pause_save_buttons,
    gv(gamestate, GS),
    (   GS == level
    ->  ( level_should_run -> p_ticker ; true ),
        st_ticker, am_ticker, hu_ticker
    ;   GS == intermission -> wi_ticker
    ;   GS == finale -> f_ticker
    ;   page_ticker ),
    m_ticker,
    state_hash,
    gv(gametic, GT), GT1 is GT + 1, sv(gametic, GT1).

level_should_run :-
    gv(paused, false),
    (   \+ menu_active -> true
    ;   gv(netgame, true) -> true
    ;   gv(demoplayback, true) -> true
    ;   gv(consoleplayer, CP), player(CP, P), get(P, p_viewz, 1) ).

% the level's tic (01 §3.1 "The level")
p_ticker :-
    forall(( between(0, 3, I), player(I, P), get(P, p_ingame, 1) ), player_think(P)),
    run_thinkers,
    update_specials,
    respawn_specials,
    gv(leveltime, LT), LT1 is LT + 1, sv(leveltime, LT1).

do_actions :-
    gv(gameaction, A),
    (   A == none -> true
    ;   sv(gameaction, none), do_action(A), do_actions ).

do_action(loadlevel) :- do_load_level.
do_action(newgame) :- do_new_game.
do_action(playdemo) :- do_play_demo.
do_action(completed) :- do_completed.
do_action(victory) :- start_finale.
do_action(worlddone) :- do_world_done.
do_action(screenshot) :- take_screenshot, gv(consoleplayer, CP), player(CP, P), set_message(P, 'screen shot').
do_action(savegame) :- do_save_game.
do_action(loadgame) :- sv(gameaction, none), do_load_game.

% ---------------------------------------------------------------- commands

read_commands :-
    gv(gametic, GT), gv(ticdup, TDup),
    (   TDup > 1, GT mod TDup =\= 0, nb_current(lastcmd, cmd(LF, LS, LT, LB0, _))
    ->  ( LB0 /\ 128 =\= 0 -> LB = 0 ; LB = LB0 ), Cmd = cmd(LF, LS, LT, LB, 0)
    ;   build_local_cmd(Cmd) ),
    nb_setval(lastcmd, Cmd),
    gv(consoleplayer, CP),
    forall(between(0, 3, I),
           ( player(I, P),
             (   get(P, p_ingame, 1)
             ->  ( I =:= CP -> set_cmd(P, Cmd) ; true ),
                 ( gv(demoplayback, true) -> read_demo_cmd(P) ; true ),
                 ( gv(demorecording, true), get(P, p_ingame, 1) -> write_demo_cmd(P) ; true ),
                 ( get(P, p_ingame, 1) -> turbo_check(P, I, GT) ; true )
             ;   true ) )).

set_cmd(P, cmd(F, S, T, B, C)) :-
    set(P, p_fwd, F), set(P, p_side, S), set(P, p_turn, T), set(P, p_buttons, B), set(P, p_chat, C).

turbo_check(P, I, GT) :-
    ( get(P, p_fwd, F), F > 50 -> set(P, p_turbomark, 1) ; true ),
    (   GT /\ 31 =:= 0, (GT >> 5) /\ 3 =:= I, get(P, p_turbomark, 1)
    ->  nth0(I, ['Green', 'Indigo', 'Brown', 'Red'], Color),
        txt(turbo, T0), atom_concat(Color, ': ', CN), subst_s(T0, CN, Msg),
        gv(consoleplayer, CP), player(CP, LP), set_message_text(LP, Msg),
        set(P, p_turbomark, 0)
    ;   true ).

pause_save_buttons :-
    forall(( between(0, 3, I), player(I, P), get(P, p_ingame, 1), get(P, p_buttons, B), B /\ 128 =\= 0 ),
           (   B /\ 3 =:= 1 -> ( gv(paused, true) -> sv(paused, false) ; sv(paused, true) )
           ;   B /\ 3 =:= 2 -> Slot is (B /\ 28) >> 2, sv(savegameslot, Slot), sv(gameaction, savegame)
           ;   true )).

% ---------------------------------------------------------------- recordings

defer_play_demo(Name) :- nb_setval(demoname, Name), sv(gameaction, playdemo).

demo_lump(Name, Bytes) :-
    (   gv(singledemo, true),   % only -playdemo/-timedemo look for a file (12 §3.1)
        ( sub_atom(Name, _, 4, 0, Ext), downcase_atom(Ext, '.lmp') -> F = Name ; atom_concat(Name, '.lmp', F) ),
        exists_file(F)
    ->  read_file_bytes(F, Bytes)
    ;   upcase_atom(Name, UN), ( check_num_for_name(UN, L) -> lump_bytes(L, Bytes) ; fatalf("W_GetNumForName: ~w not found!", [UN]) ) ).

read_file_bytes(F, Bytes) :-
    setup_call_cleanup(open(F, read, S, [type(binary)]), read_stream_bytes(S, Bytes), close(S)).
read_stream_bytes(S, Bs) :- get_byte(S, B), ( B =:= -1 -> Bs = [] ; Bs = [B|R], read_stream_bytes(S, R) ).

do_play_demo :-
    nb_getval(demoname, Name), demo_lump(Name, Bytes),
    ( Bytes = [V|_] -> true ; V = -1 ),
    (   nb_getval(demoversion, DV), V =\= DV -> fatalf("Demo is from a different game version!\n(read ~w, should be ~w)", [V, DV])
    ;   true ),
    Bytes = [_, Sk, Ep, Map, DM, Resp, Fast, NoMon, CP, I0, I1, I2, I3|Rest],
    sv(deathmatch, DM),
    ( Resp =\= 0 -> sv(respawnparm, true) ; sv(respawnparm, false) ),
    ( Fast =\= 0 -> sv(fastparm, true) ; sv(fastparm, false) ),
    ( NoMon =\= 0 -> sv(nomonsters, true) ; sv(nomonsters, false) ),
    sv(consoleplayer, CP),
    forall(nth0(I, [I0, I1, I2, I3], G), ( player(I, P), ( G =\= 0 -> set(P, p_ingame, 1) ; set(P, p_ingame, 0) ) )),
    (   ( I1 =\= 0 ; arg_present('-solo-net') ; arg_present('-netdemo') ) -> sv(netgame, true), sv(netdemo, true)
    ;   sv(netgame, false) ),
    compound_name_arguments(DB, demo, Rest), nb_setval(demobuf, DB), nb_setval(demopos, 1),
    length(Rest, Len), nb_setval(demolen, Len),
    init_new(Sk, Ep, Map),
    sv(usergame, false), sv(demoplayback, true),
    get_time(T), nb_setval(demostarttime, T), gv(gametic, GT), nb_setval(demostarttic, GT).

demo_byte(B) :-
    nb_getval(demopos, I), nb_getval(demolen, L),
    ( I > L -> B = -1 ; nb_getval(demobuf, DB), arg(I, DB, B), I1 is I + 1, nb_setval(demopos, I1) ).
peek_demo_byte(B) :- nb_getval(demopos, I), nb_getval(demolen, L), ( I > L -> B = 128 ; nb_getval(demobuf, DB), arg(I, DB, B) ).

read_demo_cmd(P) :-
    peek_demo_byte(B0),
    (   B0 =:= 128 -> check_demo_status
    ;   demo_byte(F), demo_byte(S), demo_byte(T), demo_byte(Bt),
        ( F >= 128 -> F1 is F - 256 ; F1 = F ), ( S >= 128 -> S1 is S - 256 ; S1 = S ),
        ( T >= 128 -> T1 is (T - 256) << 8 ; T1 is T << 8 ),
        ( Bt < 0 -> Bt1 = 0 ; Bt1 = Bt ),
        set(P, p_fwd, F1), set(P, p_side, S1), set(P, p_turn, T1), set(P, p_buttons, Bt1) ).

check_demo_status :-
    (   gv(timingdemo, true)
    ->  get_time(T), nb_getval(demostarttime, T0), RT is floor((T - T0) * 35),
        gv(gametic, GT), nb_getval(demostarttic, GT0), GTs is GT - GT0,
        format("timed ~w gametics in ~w realtics~n", [GTs, RT]),
        finish_and_halt(0)
    ;   sv(demoplayback, false), sv(netdemo, false), sv(netgame, false), sv(deathmatch, 0),
        forall(between(1, 3, I), ( player(I, P), set(P, p_ingame, 0) )),
        sv(respawnparm, false), sv(fastparm, false), sv(nomonsters, false), sv(consoleplayer, 0),
        (   gv(singledemo, true) -> finish_and_halt(0)
        ;   sv(advancedemo, true) ) ).

finish_and_halt(Code) :-
    ( gv(statehash, none) -> true ; gv(statehash, S), close(S) ),
    ( nb_getval(snd_log, none) -> true ; nb_getval(snd_log, S2), close(S2) ),
    ( gv(demorecording, true) -> end_recording ; true ),
    close_wav,
    halt(Code).

record_demo(Name) :-
    atom_concat(Name, '.lmp', F), nb_setval(demofile, F),
    ( arg_value('-maxdemo', MD) -> atoi(MD, MDN), Max is MDN * 1024 ; Max = 131072 ),
    nb_setval(demomax, Max),
    (   gv(gameaction, loadgame) -> Sk = 0, E = 0, M = 0
    ;   gv(gameskill, Sk), gv(gameepisode, E), gv(gamemap, M) ),
    gv(deathmatch, DM),
    ( gv(respawnparm, true) -> R = 1 ; R = 0 ), ( gv(fastparm, true) -> Fa = 1 ; Fa = 0 ),
    ( gv(nomonsters, true) -> NM = 1 ; NM = 0 ), gv(consoleplayer, CP),
    findall(G, ( between(0, 3, I), player(I, P), get(P, p_ingame, G) ), Gs),
    nb_getval(demoversion, DVer), append([DVer, Sk, E, M, DM, R, Fa, NM, CP], Gs, H0),
    maplist([X, Y]>>(Y is X /\ 255), H0, H),
    reverse(H, RH), nb_setval(demoout, RH), length(H, HL), nb_setval(demooutlen, HL),
    sv(demorecording, true), nb_setval(turnrest, 0).

write_demo_cmd(P) :-
    nb_getval(demooutlen, L), nb_getval(demomax, Max),
    get(P, p_fwd, F),
    (   ( key_held(q) ; L + 16 > Max ; F =:= -128 )
    ->  end_recording, close_wav, halt(0)
    ;   get(P, p_side, S), get(P, p_turn, T), get(P, p_buttons, B),
        F1 is F /\ 255, S1 is S /\ 255, T1 is (T >> 8) /\ 255, B1 is B /\ 255,
        nb_getval(demoout, H), H2 = [B1, T1, S1, F1|H],
        nb_setval(demoout, H2), L2 is L + 4, nb_setval(demooutlen, L2) ).

end_recording :-
    nb_getval(demoout, H), reverse([128|H], H2), nb_getval(demofile, F),
    setup_call_cleanup(open(F, write, S, [type(binary)]), forall(member(B, H2), put_byte(S, B)), close(S)),
    sv(demorecording, false),
    format(user_error, "Demo ~w recorded~n", [F]).

% ---------------------------------------------------------------- local command (01 §2.5)

build_local_cmd(cmd(Fwd, Side, Turn, Buttons, Chat)) :-
    nb_getval(forwardmove, f(FW, FR)), nb_getval(sidemove, f(SW, SR)),
    ( ( key_held(speed) ; config_value(joyb_speed, JBS), JBS >= 20 ) -> Run = 1 ; Run = 0 ),
    ( key_held(strafe) -> Strafe = true ; Strafe = false ),
    gv(ticdup, TD),
    (   ( key_held(right) ; key_held(left) )
    ->  ( nb_current(turnheld, TH0) -> true ; TH0 = 0 ), TH is TH0 + TD
    ;   TH = 0 ),
    nb_setval(turnheld, TH),
    ( TH < 6 -> TV = 320 ; Run =:= 1 -> TV = 1280 ; TV = 640 ),
    ( Run =:= 1 -> FMv = FR, SMv = SR ; FMv = FW, SMv = SW ),
    kv(right, KR), kv(left, KL), kv(up, KU), kv(down, KD), kv(straferight, KSR), kv(strafeleft, KSL),
    (   Strafe == true
    ->  S0 is (KR - KL) * SMv, T0 = 0
    ;   S0 = 0, T0 is (KL - KR) * TV ),
    F0 is (KU - KD) * FMv,
    S1 is S0 + (KSR - KSL) * SMv,
    ( key_held(fire) -> B0 = 1 ; B0 = 0 ),
    ( key_held(use) -> B1 is B0 \/ 2 ; B1 = B0 ),
    (   between(1, 8, K), atom_concat(weapon, K, WK), key_held(WK) -> W is K - 1, B2 is B1 \/ 4 \/ (W << 3)
    ;   B2 = B1 ),
    nb_getval(forwardmove, f(_, MaxF)),
    F1 is max(-MaxF, min(MaxF, F0)), S2 is max(-MaxF, min(MaxF, S1)),
    F2 is ((F1 + 128) /\ 255) - 128, S3 is ((S2 + 128) /\ 255) - 128,
    % saving wins over a pause; both requests are used up (01 §2.5 step 13)
    ( gv(sendpause, true) -> sv(sendpause, false), Bp = 129 ; Bp = B2 ),
    ( gv(sendsave, true) -> sv(sendsave, false), gv(savegameslot, SL), Buttons is 130 + SL * 4 ; Buttons = Bp ),
    (   ( gv(demorecording, true) ; arg_present('-shorttics') )
    ->  nb_getval(turnrest, R), TT is T0 + R, TT16 is ((TT + 32768) /\ 65535) - 32768,
        TR is ((TT16 + 128) >> 8) << 8, Rest is TT16 - TR, nb_setval(turnrest, Rest),
        Turn is ((TR + 32768) /\ 65535) - 32768
    ;   Turn = T0 ),
    Fwd = F2, Side = S3, Chat = 0.

key_held(K) :- nb_current(keys_held, L), memberchk(K, L).
kv(K, V) :- ( key_held(K) -> V = 1 ; V = 0 ).

% ---------------------------------------------------------------- new game, levels

init_new(Skill0, Ep0, Map0) :-
    ( gv(paused, true) -> sv(paused, false) ; true ),
    Skill is min(4, Skill0),
    (   gv(gameversion, ultimate) -> ( Ep0 =:= 0 -> Ep1 = 4 ; Ep1 = Ep0 )
    ;   Ep1 is max(1, min(3, Ep0)) ),
    ( gv(gamemode, shareware), Ep1 > 1 -> Ep = 1 ; Ep = Ep1 ),
    Map1 is max(1, Map0),
    ( \+ gv(gamemode, commercial), Map1 > 9 -> Map = 9 ; Map = Map1 ),
    clear_random,
    ( ( Skill =:= 4 ; gv(respawnparm, true) ) -> sv(respawnmonsters, true) ; sv(respawnmonsters, false) ),
    fast_monsters(Skill),
    forall(between(0, 3, I), ( player(I, P), set(P, p_state, 2) )),
    sv(usergame, true), sv(paused, false), sv(demoplayback, false), ( gv(automapactive, true) -> am_stop(newgame) ; true ),
    sv(gameepisode, Ep), sv(gamemap, Map), sv(gameskill, Skill),
    sv(viewactive, true),
    (   gv(gamemode, commercial)
    ->  ( Map < 12 -> Sky = 'SKY1' ; Map < 21 -> Sky = 'SKY2' ; Sky = 'SKY3' )
    ;   ( Ep >= 1, Ep =< 4 -> atom_concat('SKY', Ep, Sky) ; Sky = 'SKY1' ) ),
    texture_num(Sky, SkyT), sv(skytexture, SkyT),
    sv(automaphidesview, false),
    do_load_level.

fast_monsters(Skill) :-
    gv(prevskill, Prev), sv(prevskill, Skill),
    (   ( gv(fastparm, true) ; Skill =:= 4, Prev =\= 4 )
    ->  forall(between(477, 489, S), ( stinfo(S, tics, T), T1 is T >> 1, set_stinfo(S, tics, T1) )),
        set_minfo(16, speed, 1310720), set_minfo(32, speed, 1310720), set_minfo(31, speed, 1310720)
    ;   Skill =\= 4, Prev =:= 4
    ->  forall(between(477, 489, S), ( stinfo(S, tics, T), T1 is T << 1, set_stinfo(S, tics, T1) )),
        set_minfo(16, speed, 983040), set_minfo(32, speed, 655360), set_minfo(31, speed, 655360)
    ;   true ).

do_new_game :-
    sv(demoplayback, false), sv(netdemo, false), sv(netgame, false), sv(deathmatch, 0),
    forall(between(1, 3, I), ( player(I, P), set(P, p_ingame, 0) )),
    player(0, P0), set(P0, p_ingame, 1),
    sv(respawnparm, false), sv(fastparm, false), sv(nomonsters, false), sv(consoleplayer, 0),
    nb_getval(newgame_args, g(S, E, M)),
    init_new(S, E, M), sv(gameaction, none).

do_load_level :-
    sv(gamestate, level), sv(wipe, true),
    forall(between(0, 3, I),
           ( player(I, P),
             ( get(P, p_ingame, 1), get(P, p_state, 1) -> set(P, p_state, 2) ; true ),
             forall(between(0, 3, K), seta(P, p_frags, K, 0)) )),
    setup_level,
    gv(consoleplayer, CP), sv(displayplayer, CP),
    sv(gameaction, none),
    nb_setval(keys_held, []), nb_setval(turnheld, 0),
    sv(sendpause, false), sv(sendsave, false), sv(paused, false),
    forall(between(0, 3, I), ( player(I, P), set(P, p_turbomark, 0) )),
    level_started_ui.

level_name(Name) :-
    gv(gamemap, M),
    (   gv(gamemode, commercial) -> format(atom(Name), "MAP~|~`0t~d~2+", [M])
    ;   gv(gameepisode, E), format(atom(Name), "E~wM~w", [E, M]) ).

setup_level :-
    sv(totalkills, 0), sv(totalitems, 0), sv(totalsecret, 0),
    forall(between(0, 3, I), ( player(I, P), set(P, p_kills, 0), set(P, p_items, 0), set(P, p_secrets, 0) )),
    sv(maxfrags, 0), sv(partime, 6300),
    gv(consoleplayer, CP), player(CP, LP), set(LP, p_viewz, 1),
    stop_all_sounds,
    gv(gameepisode, E), gv(gamemap, M), level_music(E, M, Mus), change_music(Mus, true),
    init_thinkers,
    level_name(Name),
    ( check_num_for_name(Name, _) -> true ; fatalf("W_GetNumForName: ~w not found!", [Name]) ),
    sv(leveltime, 0),
    load_map(Name),
    sv(bodyqueslot, 0), nb_setval(dmstarts, []),
    init_item_queue, init_level_globals,
    forall(between(0, 3, I), ( player(I, P), set(P, p_mo, 0) )),
    spawn_map_things,
    (   gv(deathmatch, 0) -> true
    ;   forall(( between(0, 3, I), player(I, P), get(P, p_ingame, 1) ),
               ( set(P, p_mo, 0), deathmatch_spawn_player(I, true) )) ),
    init_item_queue,
    spawn_specials,
    check_player_starts.

check_player_starts :-
    (   gv(deathmatch, 0)
    ->  forall(( between(0, 3, I), player(I, P), get(P, p_ingame, 1) ),
               ( get(P, p_mo, 0) -> I1 is I + 1, fatalf("P_SetupLevel: missing player ~w start", [I1]) ; true ))
    ;   true ).

init_level_globals :-
    nb_setval(braintargets, []), nb_setval(braintargeton, 0),
    true.

% ---------------------------------------------------------------- reborn (01 §5.1, 04 §7.2)

do_reborn(I) :-
    (   gv(netgame, false)
    ->  sv(gameaction, loadlevel)
    ;   player(I, P), get(P, p_mo, MoId),
        ( MoId =\= 0 -> thinker(MoId, Mo), set(Mo, m_player, 0) ; true ),
        (   \+ gv(deathmatch, 0) -> deathmatch_spawn_player(I, false)
        ;   nb_getval(playerstarts, PS), I1 is I + 1, arg(I1, PS, Own), start_or_zero(Own, I, OwnS),
            (   check_spot(I, OwnS) -> spawn_player(OwnS)
            ;   between(0, 3, J), J1 is J + 1, arg(J1, PS, St0), start_or_zero(St0, J, St),
                check_spot(I, St)
            ->  St = mt(X, Y, A, _, O), T is I + 1, spawn_player(mt(X, Y, A, T, O))
            ;   spawn_player(OwnS) ) ) ).

start_or_zero(none, I, mt(0, 0, 0, T, 0)) :- !, T is I + 1.
start_or_zero(S, _, S).

check_spot(PI, mt(X, Y, A, _, _)) :-
    player(PI, P), get(P, p_mo, MoId),
    FX is X << 16, FY is Y << 16,
    (   MoId =:= 0
    ->  \+ ( between(0, 3, J), J < PI, player(J, PJ), get(PJ, p_ingame, 1), get(PJ, p_mo, JM), JM =\= 0,
             thinker(JM, MJ), get(MJ, m_x, FX), get(MJ, m_y, FY) )
    ;   thinker(MoId, Mo),
        check_position(Mo, FX, FY),
        gv(bodyqueslot, BS), nb_getval(bodyque, BQ),
        Slot is BS mod 32 + 1,
        ( BS >= 32 -> arg(Slot, BQ, Old), ( Old =\= 0, thinker(Old, OM), \+ removed(OM) -> remove_mobj(OM) ; true ) ; true ),
        nb_setarg(Slot, BQ, MoId), BS1 is BS + 1, sv(bodyqueslot, BS1),
        point_in_subsector(FX, FY, SS), subsector(SS, SSt), get(SSt, u_sector, SI), sector(SI, Sec), get(Sec, s_floorh, FZ),
        D0 is (A // 45) mod 8,
        nth0(D0, [1310700-500, 926460-927160, (-500)-1310700, (-927160)-926460,
                  500-876761216, 1311720-(-1309700), 500-500, 927160-1311720], DX-DY),
        TX is FX + DX, TY is FY + DY, w32(TX, TX1), w32(TY, TY1),
        spawn_mobj(TX1, TY1, FZ, 39, Fog),
        ( gv(consoleplayer, CP), player(CP, LP), get(LP, p_viewz, 1) -> true ; sfx_id(telept, TS), start_sound_mo(Fog, TS) )
    ).

deathmatch_spawn_player(I, Loading) :-
    nb_getval(dmstarts, DS), length(DS, N),
    ( N < 4 -> fatalf("Only ~w deathmatch spots, 4 required", [N]) ; true ),
    (   between(1, 20, _), p_random(R), K is R mod N, nth0(K, DS, St), check_spot(I, St)
    ->  St = mt(X, Y, A, _, O), T is I + 1, spawn_player(mt(X, Y, A, T, O))
    ;   nb_getval(playerstarts, PS), I1 is I + 1, arg(I1, PS, Own),
        (   Own \== none -> spawn_player(Own)
        ;   Loading == true -> fatal('No player start for deathmatch')
        ;   true ) ).

% ---------------------------------------------------------------- completing a level (01 §6)

do_completed :-
    forall(( between(0, 3, I), player(I, P), get(P, p_ingame, 1) ), player_finish_level(P)),
    ( gv(automapactive, true) -> am_stop ; true ),
    sv(automaphidesview, true),
    gv(gamemap, Map), gv(gameepisode, Ep),
    (   \+ gv(gamemode, commercial), Map =:= 8
    ->  sv(gameaction, victory)
    ;   ( \+ gv(gamemode, commercial), Map =:= 9 -> forall(between(0, 3, I), ( player(I, P), set(P, p_didsecret, 1) )) ; true ),
        next_map(Ep, Map),
        par_time(Ep, Map, Par), sv(partime, Par),
        sv(gamestate, intermission), sv(viewactive, false), sv(automapactive, false),
        wi_start ).

player_finish_level(P) :-
    forall(between(0, 5, K), ( seta(P, p_powers, K, 0), seta(P, p_cards, K, 0) )),
    get(P, p_mo, Id), ( Id =\= 0, thinker(Id, M) -> clrflag(M, shadow) ; true ),
    set(P, p_extralight, 0), set(P, p_fixedcolormap, 0), set(P, p_damagecount, 0), set(P, p_bonuscount, 0).

next_map(Ep, Map) :-
    gv(secretexit, SE),
    (   gv(gamemode, commercial)
    ->  (   SE == true -> ( Map =:= 15 -> sv(wmnext, 30) ; Map =:= 31 -> sv(wmnext, 31) ; true )
        ;   ( Map =:= 31 ; Map =:= 32 ) -> sv(wmnext, 15)
        ;   sv(wmnext, Map) )
    ;   (   SE == true -> sv(wmnext, 8)
        ;   Map =:= 9 -> ( nth1(Ep, [3, 5, 6, 2], N) -> sv(wmnext, N) ; true )
        ;   sv(wmnext, Map) ) ).

par_time(Ep, Map, Par) :-
    Cpars = [30,90,120,120,90,150,120,120,270,90, 210,150,150,150,210,150,420,150,210,150,
             240,150,180,150,150,300,330,420,300,180, 120,30],
    (   gv(gamemode, commercial)
    ->  ( Map =:= 33 -> Par = -168538955 ; nth1(Map, Cpars, S) -> Par is S * 35 ; Par = 0 )
    ;   Ep =< 3
    ->  nth1(Ep, [[30,75,120,90,165,180,180,30,165], [90,90,90,120,90,360,240,30,170],
                  [90,45,90,150,90,90,165,30,135]], Row), nth1(Map, Row, S), Par is S * 35
    ;   I is Map + 1, ( nth1(I, Cpars, S) -> Par is S * 35 ; Par = 0 ) ).

% called by the intermission when it is over
world_done :-
    sv(gameaction, worlddone),
    ( gv(secretexit, true) -> gv(consoleplayer, CP), player(CP, P), set(P, p_didsecret, 1) ; true ),
    (   gv(gamemode, commercial)
    ->  gv(gamemap, M), gv(secretexit, SE),
        (   ( M =:= 15 ; M =:= 31 ), SE == true -> start_finale
        ;   memberchk(M, [6, 11, 20, 30]) -> start_finale
        ;   true )
    ;   true ).

do_world_done :-
    sv(gamestate, level), gv(wmnext, N), M is N + 1, sv(gamemap, M),
    sv(automaphidesview, false),
    do_load_level, sv(gameaction, none), sv(viewactive, true).

% ---------------------------------------------------------------- title loop (01 §7)

do_advance_demo :-
    gv(consoleplayer, CP), player(CP, P), set(P, p_state, 0),
    sv(advancedemo, false), sv(usergame, false), sv(paused, false), sv(gameaction, none),
    gv(demosequence, S0),
    ( gv(gameversion, ultimate) -> N = 7 ; N = 6 ),
    S is (S0 + 1) mod N, sv(demosequence, S),
    ( gv(gamemode, commercial) -> Doom2 = true ; Doom2 = false ),
    (   S =:= 0
    ->  ( Doom2 == true -> PT = 385, Mus = dm2ttl ; PT = 170, Mus = intro ),
        sv(pagetic, PT), sv(gamestate, demoscreen), sv(pagename, 'TITLEPIC'), change_music(Mus, false)
    ;   S =:= 1 -> defer_play_demo('demo1')
    ;   S =:= 2 -> sv(pagetic, 200), sv(gamestate, demoscreen), sv(pagename, 'CREDIT')
    ;   S =:= 3 -> defer_play_demo('demo2')
    ;   S =:= 4
    ->  sv(gamestate, demoscreen),
        (   Doom2 == true -> sv(pagetic, 385), sv(pagename, 'TITLEPIC'), change_music(dm2ttl, false)
        ;   sv(pagetic, 200), ( gv(gameversion, ultimate) -> sv(pagename, 'CREDIT') ; sv(pagename, 'HELP2') ) )
    ;   S =:= 5 -> defer_play_demo('demo3')
    ;   S =:= 6 -> defer_play_demo('demo4') ).

page_ticker :-
    gv(pagetic, T), T1 is T - 1, sv(pagetic, T1),
    ( T1 < 0 -> sv(advancedemo, true) ; true ).

% ---------------------------------------------------------------- saving (chapter 12 §4): minimal

do_save_game :-
    sv(gameaction, none), gv(savegameslot, Slot), save_file(Slot, F),
    write_savegame(F),
    gv(consoleplayer, CP), player(CP, P), set_message(P, 'game saved').

% ---------------------------------------------------------------- state hash

state_hash :-
    (   gv(statehash, none) -> true
    ;   gv(statehash, S), gv(gametic, GT),
        ( gv(gamestate, level) -> level_hash(H) ; H = 0 ),
        prng_index(R), gv(gamestate, GS),
        format(S, "~w ~w ~w ~w", [GT, GS, R, H]),
        (   gv(gamestate, level), player(0, P), get(P, p_mo, Id), Id =\= 0, thinker(Id, M)
        ->  get(M, m_x, X), get(M, m_y, Y), get(M, m_z, Z), get(M, m_angle, A), get(P, p_health, He),
            gv(gamemap, Map), X1 is X / 65536, Y1 is Y / 65536, Z1 is Z / 65536,
            format(S, " map~w p0 ~1f ~1f ~1f a~w h~w", [Map, X1, Y1, Z1, A, He])
        ;   true ),
        nl(S) ).

prng_index(R) :- nb_getval(prndindex, R).

level_hash(H) :-
    nb_setval(hacc, 0),
    for_each_mobj([M]>>( get(M, m_x, X), get(M, m_y, Y), get(M, m_z, Z), get(M, m_angle, A),
                        get(M, m_state, St), get(M, m_health, He), get(M, m_type, Ty),
                        get(M, m_momx, MX), get(M, m_momy, MY), get(M, m_momz, MZ), get(M, m_flags, F),
                        term_hash(h(X, Y, Z, A, St, He, Ty, MX, MY, MZ, F), V), hmix(V) )),
    nb_getval(numsectors, NS), NS1 is NS - 1,
    forall(between(0, NS1, I), ( sector(I, Sec), get(Sec, s_floorh, FH), get(Sec, s_ceilh, CH), get(Sec, s_light, L),
                                  term_hash(s(FH, CH, L), V), hmix(V) )),
    forall(( between(0, 3, I), player(I, P), get(P, p_ingame, 1) ),
           ( get(P, p_health, PH), get(P, p_armorpoints, AP), get(P, p_ready, W), get(P, p_viewz, VZ),
             term_hash(p(PH, AP, W, VZ), V), hmix(V) )),
    nb_getval(hacc, H).
hmix(V) :- nb_getval(hacc, A), A1 is (A * 31 + V) /\ 0xFFFFFFFF, nb_setval(hacc, A1).

% replace the first %s of a text
subst_s(T, R, Out) :-
    atom_string(T, S),
    ( sub_string(S, B, 2, A, "%s") -> sub_string(S, 0, B, _, Pre), sub_string(S, _, A, 0, Post), atomic_list_concat([Pre, R, Post], Out)
    ; atom_string(Out, S) ).
