% Sound mixer (spec 11.5): 11025 Hz, 16-bit signed stereo WAV, 315 sample frames per video frame.
% Every game channel owns one voice: chpos/chlen (position and length in output samples),
% chleft/chright (volumes 0..127).  Sample data is a compound of bytes, already at 11025 Hz.
:- dynamic astream/1.

init_audio(File,G) :-
    findall(N,sfx_def(_,N,_,_),Ns), sfx_bufs(Ns,Bs), T=..[a|Bs], glink(G,sndout,T),
    open(File,write,S,[encoding(octet),type(binary),buffer(full)]), assertz(astream(S)), wav_header(S,0).
% Chunk sizes are filled in on close; a pipe that cannot seek keeps the zero sizes.
close_audio :- forall(retract(astream(S)),( byte_count(S,N), D is N-44, ignore(catch(( seek(S,0,bof,_), wav_header(S,D) ),_,true)), close(S) )).
wav_header(S,D) :-
    R is D+36, format(S,"RIFF",[]), put_le(4,R,S), format(S,"WAVEfmt ",[]), put_le(4,16,S), put_le(2,1,S), put_le(2,2,S),
    put_le(4,11025,S), put_le(4,44100,S), put_le(2,4,S), put_le(2,16,S), format(S,"data",[]), put_le(4,D,S).
put_le(N,V,S) :- ( N =:= 0 -> true ; B is V/\255, put_byte(S,B), V1 is V>>8, N1 is N-1, put_le(N1,V1,S) ).

sfx_bufs([],[]).
sfx_bufs([N|Ns],[B|Bs]) :- atom_concat('DS',N,L), ( check_lump(L,I), lump_codes(I,Cs), dmx(Cs,B) -> true ; B=a ), sfx_bufs(Ns,Bs).
% DMX lump: skip 16 bytes at both ends, resample to 11025 Hz (mean of the source samples an output sample covers)
dmx(Cs,B) :-
    length(Cs,Len), Len >= 8, Cs=[F0,F1,R0,R1,N0,N1,N2,N3|D], F0+256*F1 =:= 3,
    Rate is R0+256*R1, Rate > 0, N is N0+(N1<<8)+(N2<<16)+(N3<<24), N =< Len-8, N > 48,
    T=..[s|D], M is N-32, O is M*11025//Rate, resamp(0,O,Rate,M,T,L), B=..[a|L].
resamp(I,O,Rate,M,T,L) :-
    ( I >= O -> L=[]
    ; A is I*Rate//11025, E0 is (I+1)*Rate//11025, E is min(M,max(A+1,E0)), sumb(A,E,T,0,Sum), V is Sum//(E-A),
      L=[V|L1], I1 is I+1, resamp(I1,O,Rate,M,T,L1) ).
sumb(A,E,T,S0,S) :- ( A >= E -> S=S0 ; K is A+17, arg(K,T,V), S1 is S0+V, A1 is A+1, sumb(A1,E,T,S1,S) ).

voice_start(C,S,V,Sep,G) :-
    ( astream(_) ->
        ( singleton_sfx(S) -> Cs is G^channels, mute_same(1,3,Cs,S,C) ; true ),
        B is at(G^sndout,S), functor(B,_,N), C^chpos := 0, C^chlen := N, voice_params(C,V,Sep)
    ; true ).
% saw sounds, stnmov and pistol never overlap themselves
singleton_sfx(S) :- ( S =:= sfx_pistol ; S =:= sfx_stnmov ; S >= sfx_sawup, S =< sfx_sawhit ), !.
mute_same(I,N,Cs,S,C) :- ( I > N -> true ; arg(I,Cs,D), ( D^chsfx =:= S, \+ same_term(D,C) -> D^chpos := D^chlen ; true ), I1 is I+1, mute_same(I1,N,Cs,S,C) ).
voice_params(C,V,Sep) :- S is Sep+1, C^chleft := V-((V*S*S)>>16), C^chright := V-((V*(S-257)*(S-257))>>16).
voice_stop(_,_).

% S_UpdateSounds: free finished channels, re-pan and re-attenuate positional sounds, cut inaudible ones
update_sounds(I,L,LM,G) :-
    ( I >= 3 -> true
    ; C is at(G^channels,I), K is C^chorigin,
      ( C^chsfx =:= 0 -> true
      ; C^chpos >= C^chlen -> stop_channel(C,G)
      ; ( K =:= 0 ; K =:= LM ) -> V0 is G^sfxvol, voice_params(C,V0,128)
      ; ( K > 0 -> M is mobj(K,G), X is M^x, Y is M^y ; X is C^chox, Y is C^choy ),
        ( adjust_sound(L,X,Y,G,V,Sep), V > 0 -> voice_params(C,V,Sep) ; stop_channel(C,G) ) ),
      I1 is I+1, update_sounds(I1,L,LM,G) ).

audio_frame(S,G) :-
    P is at(G^players,G^consoleplayer), LM is P^mo, L is mobj(LM,G), update_sounds(0,L,LM,G),
    zeros(630,Z), mix_chans(0,G,Z,A), out_samples(A,Bs), format(S,"~s",[Bs]).
zeros(N,L) :- ( N =:= 0 -> L=[] ; L=[0|T], N1 is N-1, zeros(N1,T) ).
mix_chans(I,G,A0,A) :-
    ( I >= 3 -> A=A0
    ; C is at(G^channels,I), Pos is C^chpos, Len is C^chlen,
      ( C^chsfx =\= 0, Pos < Len -> B is at(G^sndout,C^chsfx), VL is C^chleft, VR is C^chright,
          mix(A0,Pos,Len,B,VL,VR,A1), C^chpos := min(Len,Pos+315)
      ; A1=A0 ),
      I1 is I+1, mix_chans(I1,G,A1,A) ).
mix([],_,_,_,_,_,[]).
mix([L0,R0|T],P,Len,B,VL,VR,Out) :-
    ( P >= Len -> Out=[L0,R0|T]
    ; P1 is P+1, arg(P1,B,S), D is (S-128)*256, L is L0+(VL*D)//127, R is R0+(VR*D)//127, Out=[L,R|O1], mix(T,P1,Len,B,VL,VR,O1) ).
out_samples([],[]).
out_samples([V|T],[A,B|R]) :- V1 is max(-32768,min(32767,V)), A is V1/\255, B is (V1>>8)/\255, out_samples(T,R).
