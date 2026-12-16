% development driver: swipl -O src/dbg.pl -- args
:- use_module(library(prolog_stack)).
:- ensure_loaded(main).
dbg :- current_prolog_flag(argv,Av), parse(Av), catch_with_backtrace(main1,E,(print_message(error,E))), closeall, halt.
:- dbg.
