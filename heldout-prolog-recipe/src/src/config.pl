% Settings file (01 §8). Read at the start; values the engine uses are
% applied before the subsystems are set up (and once more after the UI).

load_config :-
    ( arg_value('-config', F) -> true ; F = 'default.cfg' ),
    nb_setval(config_values, []),
    (   exists_file(F)
    ->  read_file_to_string(F, S, []), split_string(S, "\n", "", Lines),
        forall(member(L, Lines), ignore(config_line(L)))
    ;   true ),
    apply_config(early).

config_line(L0) :-
    string_codes(L0, Cs0), strip_unprintable_end(Cs0, Cs), string_codes(L, Cs),
    split_string(L, " \t", " \t", [Name|Rest]), Name \== "",
    exclude(==(""), Rest, Parts), Parts \== [],
    atomic_list_concat(Parts, ' ', V0), atom_string(V0, VS),
    (   sub_string(VS, 0, 1, _, "\"") -> split_string(VS, "", "\"", [Str]), Val = text(Str)
    ;   config_number(VS, N) -> Val = N
    ;   Val = text(VS) ),
    atom_string(NA, Name), nb_getval(config_values, Old), nb_setval(config_values, [NA-Val|Old]).

strip_unprintable_end(Cs0, Cs) :-
    reverse(Cs0, R0), drop_unprintable(R0, R), reverse(R, Cs).
drop_unprintable([C|T], R) :- ( C < 32 ; C > 126 ), !, drop_unprintable(T, R).
drop_unprintable(L, L).

config_number(S, N) :-
    string_lower(S, L),
    (   sub_string(L, 0, 2, _, "0x") -> sub_string(L, 2, _, 0, H), string_codes(H, HC), HC \== [], number_codes(N, [0'0, 0'x|HC])
    ;   sub_string(L, 0, 1, _, "0"), string_length(L, Len), Len > 1 -> sub_string(L, 1, _, 0, O), string_codes(O, OC), number_codes(N, [0'0, 0'o|OC])
    ;   number_string(N, L), integer(N) ).

config_value(Name, V) :- nb_getval(config_values, L), memberchk(Name-V, L), integer(V).

apply_config(_) :-
    forall(member(Cfg-G, [sfx_volume-sfx_volume, music_volume-music_volume, mouse_sensitivity-mouse_sens,
                          screenblocks-screenblocks, detaillevel-detaillevel, snd_channels-snd_channels,
                          usegamma-usegamma, show_messages-showmessages]),
           ( config_value(Cfg, V) -> nb_setval(G, V) ; true )).
