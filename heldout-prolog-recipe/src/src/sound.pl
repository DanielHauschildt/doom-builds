% Sound effects (chapter 11). Channel bookkeeping and the display draws.
% Sources: nowhere | mo(Id) | sec(SI) | btn(I)
% A channel is ch(Sfx, Source, Priority, Vol, Sep, EndTime, StartTime) or free.

sfx_id(Name, N) :- sfxinfo(N, Name, _, _, _, _).

init_sound :-
    ( nb_current(snd_channels, _) -> true ; nb_setval(snd_channels, 8) ),
    ( nb_current(sfx_volume, _) -> true ; nb_setval(sfx_volume, 8) ),
    nb_getval(snd_channels, N), functor(C, chans, N),
    forall(between(1, N, I), nb_setarg(I, C, free)),
    nb_setval(channels, C),
    nb_setval(snd_clock, 0),
    nb_setval(sfx_lengths, []),
    ( nb_current(snd_log, _) -> true ; nb_setval(snd_log, none) ).

snd_vol(V) :- nb_getval(sfx_volume, S), V is S * 8, ( V >= 0, V =< 127 -> true ; fatalf("Attempt to set volume at ~w", [V]) ).

start_sound_mo(0, S) :- !, start_sound(nowhere, S).
start_sound_mo(M, S) :- get(M, k_id, Id), start_sound(mo(Id), S).
start_sound_sector(SI, S) :- start_sound(sec(SI), S).
start_sound_button(I, S) :- start_sound(btn(I), S).

source_pos(mo(Id), X, Y) :- thinker(Id, M), get(M, m_x, X), get(M, m_y, Y).
source_pos(sec(SI), X, Y) :- sector(SI, Sec), get(Sec, s_sox, X), get(Sec, s_soy, Y).
source_pos(btn(I), X, Y) :- button_origin(I, X, Y).

listener(L) :- gv(consoleplayer, CP), player(CP, P), get(P, p_mo, Id), Id =\= 0, thinker(Id, L).

% is_listener(+Source)
is_listener(mo(Id)) :- gv(consoleplayer, CP), player(CP, P), get(P, p_mo, Id).

% adjust(+Source, +V, -Vol, -Sep, +Starting): fails if not audible
adjust(Src, V, V, 128, _) :- ( Src == nowhere ; is_listener(Src) ; \+ listener(_) ), !.
adjust(Src, V, Vol, Sep, Starting) :-
    listener(L), source_pos(Src, SX, SY),
    get(L, m_x, LX), get(L, m_y, LY),
    AdX0 is abs(LX - SX), AdY0 is abs(LY - SY), w32(AdX0, AdX), w32(AdY0, AdY),
    Mn is min(AdX, AdY), D0 is AdX + AdY - (Mn >> 1), w32(D0, D),
    gv(gamemap, Map),
    (   Map =\= 8, D > 1200 * 65536 -> fail
    ;   true ),
    (   Starting == true, SX =:= LX, SY =:= LY -> Sep = 128
    ;   point_to_angle2(LX, LY, SX, SY, A), get(L, m_angle, LA),
        A1 is (A - LA) /\ 0xFFFFFFFF,
        ( A =< LA -> A2 is (A1 - 1) /\ 0xFFFFFFFF ; A2 = A1 ),
        FI is A2 >> 19, finesine(FI, Sn),
        Sep is 128 - ((96 * Sn) >> 16) ),
    (   D < 200 * 65536 -> Vol = V
    ;   Map =:= 8 -> D1 is min(D, 1200 * 65536), N is (1200 * 65536 - D1) >> 16, Vol is 15 + ((V - 15) * N) // 1000
    ;   N is (1200 * 65536 - D) >> 16, Vol is (V * N) // 1000 ),
    Vol > 0.

start_sound(Src, S) :-
    ( S < 1 ; S > 109 ), !, Src = _, fatalf("Bad sfx #: ~w", [S]).
start_sound(Src, S) :-
    sfxinfo(S, _, Pri0, Link, _, VolChg),
    snd_vol(V0),
    (   Link =\= 0 -> V1 is V0 + VolChg, ( V1 < 1 -> fail ; true ), V2 is min(V1, V0) ; V2 = V0 ),
    !,
    ( ( Src == nowhere ; is_listener(Src) ) -> VA = V2 ; VA = V0 ),   % 11 §3 step 2: §2.2 uses the setting
    (   adjust(Src, VA, Vol, Sep, true)
    ->  ( S =\= 32, S =\= 87 -> m_random(_) ; true ),
        stop_source(Src),
        nb_getval(channels, C), functor(C, _, NC),
        (   between(1, NC, I), arg(I, C, free) -> true
        ;   between(1, NC, I), arg(I, C, ch(_, _, P, _, _, _, _)), P >= Pri0 -> true
        ;   I = 0 ),
        (   I > 0
        ->  ( Link =\= 0 -> Snd = Link ; Snd = S ),
            sfx_duration(Snd, Dur), gv(gametic, T0), TE is T0 + Dur,
            nb_setarg(I, C, ch(Snd, Src, Pri0, Vol, Sep, TE, T0)),
            snd_log(I, Snd, Vol, Sep)
        ;   true )
    ;   true ).
start_sound(_, _).

stop_source(Src) :-
    nb_getval(channels, C), functor(C, _, NC),
    (   between(1, NC, I), arg(I, C, ch(_, Src2, _, _, _, _, _)), Src2 == Src -> nb_setarg(I, C, free)
    ;   true ).

stop_sound(Id) :- stop_source(mo(Id)).

stop_all_sounds :-
    nb_getval(channels, C), functor(C, _, NC),
    forall(between(1, NC, I), nb_setarg(I, C, free)).

% duration of a sound in 1/35 seconds (for channel freeing only)
sfx_duration(S, D) :-
    nb_getval(sfx_lengths, L),
    (   memberchk(S-D, L) -> true
    ;   sfxinfo(S, Name, _, _, _, _), upcase_atom(Name, UN), atom_concat('DS', UN, LN),
        (   check_num_for_name(LN, Lump), lump_length(Lump, Len), Len >= 8
        ->  lump_term(Lump, B), u16(B, 0, Fmt), u16(B, 2, Rate), s32(B, 4, Cnt),
            (   Fmt =:= 3, Cnt =< Len - 8, Cnt > 48, Rate > 0 -> D is ((Cnt - 32) * 35) // Rate ; D = 0 )
        ;   gv(nosound, true) -> D = 0
        ;   check_num_for_name(LN, _) -> D = 0
        ;   fatalf("W_GetNumForName: ~w not found!", [LN]) ),
        nb_setval(sfx_lengths, [S-D|L]) ).

% once per displayed picture (11 §4)
update_sounds :-
    gv(gametic, T1),
    ( nb_current(wav_out, W), W \== none -> mix_until(T1) ; true ),
    nb_getval(channels, C), functor(C, _, NC), snd_vol(V),
    forall(between(1, NC, I), update_channel(C, I, T1, V)).
update_channel(C, I, T, V) :-
    arg(I, C, Ch),
    (   Ch = ch(S, Src, P, _, _, TE, T0)
    ->  (   T >= TE -> nb_setarg(I, C, free)
        ;   ( Src == nowhere ; is_listener(Src) ) -> true
        ;   catch(adjust(Src, V, Vol, Sep, false), _, fail) -> nb_setarg(I, C, ch(S, Src, P, Vol, Sep, TE, T0))
        ;   nb_setarg(I, C, free) )
    ;   true ).

% ---------------------------------------------------------------- output (11 §6): -wavout <file>
% Mixes the channels into a 16-bit stereo WAV file at 11025 samples per second (315 per tic).

open_wav(File) :-
    open(File, write, S, [type(binary)]), forall(between(1, 44, _), put_byte(S, 0)),
    nb_setval(wav_out, S), nb_setval(wav_samples, 0), nb_setval(wav_tic, 0), nb_setval(sfx_samples, []).

close_wav :-
    (   nb_current(wav_out, S), S \== none
    ->  nb_getval(wav_samples, N), DL is N * 4,
        set_stream_position_bytes(S, DL),
        close(S), nb_setval(wav_out, none)
    ;   true ).
set_stream_position_bytes(S, DL) :-
    seek(S, 0, bof, _), RL is DL + 36,
    put_ascii(S, "RIFF"), put_le(S, RL, 4), put_ascii(S, "WAVEfmt "), put_le(S, 16, 4), put_le(S, 1, 2), put_le(S, 2, 2),
    put_le(S, 11025, 4), put_le(S, 44100, 4), put_le(S, 4, 2), put_le(S, 16, 2), put_ascii(S, "data"), put_le(S, DL, 4).
put_ascii(S, Str) :- string_codes(Str, Cs), forall(member(C, Cs), put_byte(S, C)).
put_le(S, V, N) :- forall(between(0, N, K), ( K < N -> B is (V >> (8 * K)) /\ 255, put_byte(S, B) ; true )).

% samples of a sound: s(Rate, Count, Bytes, Offset) or none
sfx_samples(S, R) :-
    nb_getval(sfx_samples, L),
    (   memberchk(S-R, L) -> true
    ;   sfxinfo(S, Name, _, _, _, _), upcase_atom(Name, UN), atom_concat('DS', UN, LN),
        (   check_num_for_name(LN, Lump), lump_length(Lump, Len), Len >= 8, lump_term(Lump, B),
            u16(B, 0, 3), u16(B, 2, Rate), s32(B, 4, Cnt), Cnt =< Len - 8, Cnt > 48, Rate > 0
        ->  R = s(Rate, Cnt, B)
        ;   R = none ),
        nb_setval(sfx_samples, [S-R|L]) ).

mix_until(T) :-
    nb_getval(wav_tic, T0),
    (   T0 >= T -> true
    ;   mix_tic(T0), T1 is T0 + 1, nb_setval(wav_tic, T1), mix_until(T) ).

mix_tic(T) :-
    nb_getval(channels, C), nb_getval(wav_out, Out),
    findall(m(B, Rate, 24, Last, L, R)-TS,
            ( arg(I, C, ch(S, _, _, Vol, Sep, _, TS)), I =< 16, sfx_samples(S, s(Rate, Cnt, B)),
              L is (254 - Sep) * Vol // 127, R is Sep * Vol // 127, Last is 8 + Cnt - 16 ), Ms),
    nb_getval(wav_samples, N0), N is N0 + 315, nb_setval(wav_samples, N),
    forall(between(0, 314, K),
           ( mix_sample(Ms, T, K, 0, 0, SL, SR), put_s16(Out, SL), put_s16(Out, SR) )).

mix_sample([], _, _, AL, AR, SL, SR) :- SL is max(-32768, min(32767, AL)), SR is max(-32768, min(32767, AR)).
mix_sample([m(B, Rate, First, Last, L, R)-TS|Ms], T, K, AL, AR, SL, SR) :-
    P is First + ((T - TS) * 315 + K) * Rate // 11025,
    (   P < Last -> I is P + 1, arg(I, B, V), D is V - 128, AL1 is AL + D * L * 256 // 255, AR1 is AR + D * R * 256 // 255
    ;   AL1 = AL, AR1 = AR ),
    mix_sample(Ms, T, K, AL1, AR1, SL, SR).

put_s16(S, V) :- U is V /\ 0xFFFF, B0 is U /\ 255, B1 is U >> 8, put_byte(S, B0), put_byte(S, B1).
% optional event log for -soundlog
snd_log(I, S, Vol, Sep) :-
    nb_getval(snd_log, St),
    (   St == none -> true
    ;   gv(gametic, GT), sfxinfo(S, Name, _, _, _, _),
        format(St, "~w ~w ch~w vol~w sep~w~n", [GT, Name, I, Vol, Sep]) ).


% ---------------------------------------------------------------- music (11 §5)

change_music(Name, Loop) :-
    (   nb_current(cur_music, m(Name, _)) -> true
    ;   upcase_atom(Name, UN), atom_concat('D_', UN, LN),
        ( check_num_for_name(LN, _) -> true ; fatalf("W_GetNumForName: ~w not found!", [LN]) ),
        nb_setval(cur_music, m(Name, Loop)) ).

level_music(Ep, Map, Name) :-
    (   gv(gamemode, commercial)
    ->  I is 32 + Map, ( musicinfo(I, Name) -> true ; fatalf("Bad music number ~w", [I]) )
    ;   Ep =:= 4
    ->  nth1(Map, [e3m4, e3m2, e3m3, e1m5, e2m7, e2m4, e2m6, e2m5, e1m9], Name)
    ;   format(atom(Name), "e~wm~w", [Ep, Map]) ).
