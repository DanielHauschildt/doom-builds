% Small user-interface helpers.
take_screenshot :-
    between(0, 999, N), format(atom(F), "shot~|~`0t~d~3+.ppm", [N]), \+ exists_file(F), !, write_ppm(F).
level_started_ui :- nb_getval(numsectors, NS), N is NS + 1, functor(T, rsv, N), forall(between(1, N, I), nb_setarg(I, T, 0)), nb_setval(rsecvalid, T).
