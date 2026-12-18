% Loader for the engine.
:- set_prolog_flag(optimise, true).
:- set_prolog_flag(verbose_load, silent).
:- style_check(-singleton).
:- initialization(main, main).
:- use_module(library(prolog_stack)).

:- ensure_loaded(macros).
:- ensure_loaded(data).
:- ensure_loaded(fixed).
:- ensure_loaded(wad).
:- ensure_loaded(info).
:- ensure_loaded(rdata).
:- ensure_loaded(level).
:- ensure_loaded(mobj).
:- ensure_loaded(pmap).
:- ensure_loaded(inter).
:- ensure_loaded(enemy).
:- ensure_loaded(player).
:- ensure_loaded(spec).
:- ensure_loaded(sound).
:- ensure_loaded(game).
:- ensure_loaded(gfx).
:- ensure_loaded(rdata2).
:- ensure_loaded(render).
:- ensure_loaded(ui).
:- ensure_loaded(wi).
:- ensure_loaded(menu).
:- ensure_loaded(term).
:- ensure_loaded(cheat).
:- ensure_loaded(automap).
:- ensure_loaded(config).
:- ensure_loaded(save).
:- ensure_loaded(uimisc).

main :- getenv('DOOM_NOMAIN', _), !.
main :-
    current_prolog_flag(argv, Argv),
    catch_with_backtrace(( parse_args(Argv), doom_main ),
          E,
          ( E = doom_fatal(Msg) -> format(user_error, "~w~n", [Msg]),
                                   ( catch(gv(demorecording, true), _, fail) -> catch(end_recording, _, true) ; true ), halt(1)
          ; E = unwind(halt(C)) -> halt(C)
          ; print_message(error, E), halt(2) )).
