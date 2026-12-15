% Unit checks from the spec's verification sections: swipl -O src/unit.pl -- -iwad <wad>
:- ensure_loaded(main).
cmi(R,C,I) :- CMs is R^cmaps, arg(J,CMs,X), X==C, !, I is J-1.
chk(N,A,B) :- ( A =:= B -> format("ok   ~w~n",[N]) ; format("FAIL ~w: ~w, expected ~w~n",[N,A,B]) ).
zl(R,I,J,V) :- L is at(R^zlight,I), C is at(L,J), cmi(R,C,V).
sl(R,I,J,V) :- L is at(R^scalelight,I), C is at(L,J), cmi(R,C,V).
unit :- current_prolog_flag(argv,Av), parse(Av), opt(iwad,W), wad_open(W), new_game_state(G), identify(W,G), load_tables(G), load_deh(G), load_textures(G),
    S47 is at(G^states,47), chk('deh states[47].tics',S47^st_tics,4), S185 is at(G^states,185), chk('deh states[185].frame',S185^st_frame,32773),
    Sn is G^finesine, chk('finesine[2048]',at(Sn,2048),65535), Rt is G^rndtable, chk('rndtable[3]',at(Rt,3),220),
    tex_num('-',T0), chk('texture "-"',T0,0), flat_num('F_SKY1',G,Sk), chk('sky flat',Sk,G^skyflat),
    load_gfx(G), R is G^rend,
    chk('finetangent[3072]',at(R^ft,3072),65586),
    forall(member(B-D-VW,[11-0-320,9-0-288,11-1-160]),( set_view_size(B,D,G), XV is R^xtova, chk(clipangle(VW),R^clipangle,0x20080000), chk(xtoviewangle_right(VW),at(XV,VW),0xDFF80000), CX is VW//2, chk(xtoviewangle_mid(VW),at(XV,CX),0) )),
    set_view_size(11,0,G),
    forall(member(z(I,J,V),[z(15,0,0),z(0,127,31),z(8,9,20),z(10,0,0),z(10,4,4),z(10,9,12),z(10,19,16),z(10,39,18),z(10,127,20)]),( zl(R,I,J,Z), chk(zlight(I,J),Z,V) )),
    sl(R,10,0,S1), chk('scalelight[10][0]',S1,20), sl(R,10,47,S2), chk('scalelight[10][47]',S2,0), sl(R,10,10,S3), chk('scalelight[10][10]',S3,15).
:- ( catch_with_backtrace(unit,E,(print_message(error,E),fail)) -> true ; writeln('FAIL: unit aborted') ), halt.
