% Frame dump / raw video output (spec 14) and audio mixer output
:- dynamic vstream/1.
init_outputs(G) :-
    load_gfx(G), init_ui(G), intopt(screenblocks,9,SB0), SB is max(3,min(11,SB0)), intopt(detail,0,Det), set_view_size(SB,Det,G),
    ( opt(framedump,T/F) -> atom_number(T,TN), G^framedump := TN, G^framefile := F ; true ),
    ( opt(videoout,V) -> open(V,write,S,[encoding(octet),type(binary),buffer(full)]), assertz(vstream(S)) ; true ),
    ( opt(audioout,A) -> init_audio(A,G) ; true ).
close_outputs :- forall(retract(vstream(S)),close(S)), close_audio.
output_tic(G,R) :-
    ( G^gamestate == level, G^gametic > 0 ->
        ( vstream(S) -> rgb_frame(R,L), format(S,"~s",[L]) ; true ),
        ( astream(A) -> audio_frame(A,G) ; true ),
        ( G^gametic =:= G^framedump -> F is G^framefile, dump_frame(F,R) ; true ) ; true ).
rgb_frame(R,L) :- FB is R^fb, Pal is at(R^palettes,R^palnum), rgbl(64000,FB,Pal,[],L).
rgbl(I,FB,P,A,L) :- ( I =:= 0 -> L=A ; arg(I,FB,V), O is V*3+1, arg(O,P,Rd), O1 is O+1, arg(O1,P,Gr), O2 is O+2, arg(O2,P,Bl), I1 is I-1, rgbl(I1,FB,P,[Rd,Gr,Bl|A],L) ).
dump_frame(F,R) :- open(F,write,S,[encoding(octet),type(binary)]), FB is R^fb, FB=..[_|L], format(S,"~s",[L]), Pal is at(R^palettes,R^palnum), Pal=..[_|PL], format(S,"~s",[PL]), close(S).
