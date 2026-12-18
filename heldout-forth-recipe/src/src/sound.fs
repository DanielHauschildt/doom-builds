\ sound.fs -- sound channels, display draws of sounds, mixing to a WAV file (spec 11)

8 value numchannels
variable sfxvolume 8 sfxvolume !     \ menu setting 0..15
variable musicvolume 8 musicvolume !
: snd-vol ( -- v ) sfxvolume @ 8 * ;
: sfx-rec ( n -- addr ) 6 * cells sfx-tab + ;
: sfx-name ( n -- a u ) sfx-rec 2@str ;
: sfx-priority ( n -- p ) sfx-rec 2 cells + @ ;
: sfx-link ( n -- l ) sfx-rec 3 cells + @ ;
: sfx-pitch ( n -- p ) sfx-rec 4 cells + @ ;
: sfx-volume ( n -- v ) sfx-rec 5 cells + @ ;

\ channel: sfx origin vol sep pos(samples) len data
0 fld ch.sfx fld ch.origin fld ch.vol fld ch.sep fld ch.pos fld ch.len fld ch.data constant CH-SIZE
create channels 16 CH-SIZE * allot  channels 16 CH-SIZE * erase
: channel# ( n -- a ) CH-SIZE * channels + ;
: S_StopChannel ( n -- ) channel# 0 swap ch.sfx ! ;

\ sound lumps: data address and sample count, or 0 0 if invalid
create sfx-lumps 110 2* cells allot sfx-lumps 110 2* cells erase
variable soundon  true soundon !
: sfx-data ( n -- data len )
  dup sfx-link ?dup if nip then { n }
  n 2* cells sfx-lumps + dup @ if 2@ exit then drop
  s" DS" n sfx-name s+ W_CheckNumForName { l }
  l 0< if s" S_StartSound: missing sound lump " n sfx-name s+ fatal then
  l lump-data { a } l lump-size { size }
  0 0 { d c }
  size 8 >= if a sw@ 3 = if a 4 + sl@ to c
      c size 8 - <= c 48 > and if a 8 + 16 + to d c 32 - to c else 0 to c then then then
  d c n 2* cells sfx-lumps + 2! d c ;

: listener ( -- mo ) consoleplayer @ player# p.mo @ ;
\ volume and direction of a source; returns vol sep audible
: S_AdjustSoundParams { lis src -- vol sep f }
  lis m.x @ src m.x @ - w32 abs32 { adx } lis m.y @ src m.y @ - w32 abs32 { ady }
  adx ady + adx ady min 2/ - w32 { dist }
  gamemap @ 8 <> dist 1200 units > and if 0 128 false exit then
  lis m.x @ lis m.y @ src m.x @ src m.y @ R_PointToAngle2 { ang }
  ang lis m.angle @ u> if ang lis m.angle @ - else ang $FFFFFFFF lis m.angle @ - + then u32
  >fine fsin 96 FRACUNIT * swap fixmul 16 sar 128 swap - { sep }
  0 { vol }
  dist 200 units < if snd-vol to vol
  else gamemap @ 8 = if
      dist 1200 units min to dist
      snd-vol 15 - 1200 units dist - 16 sar * 1000 s/ 15 + to vol
    else snd-vol 1200 units dist - 16 sar * 1000 s/ to vol then
  then vol sep vol 0> ;

: (S_StopSound) ( origin -- )
  numchannels 0 ?do i channel# dup ch.sfx @ swap ch.origin @ 2 pick = and if i S_StopChannel leave then loop drop ;
: S_getChannel { origin sfx -- cnum }
  numchannels { cnum }
  numchannels 0 ?do
    i channel# ch.sfx @ 0= if i to cnum leave then
    origin if i channel# ch.origin @ origin = if i S_StopChannel i to cnum leave then then
  loop
  cnum numchannels = if
    numchannels 0 ?do i channel# ch.sfx @ sfx-priority sfx sfx-priority >= if i to cnum leave then loop
    cnum numchannels = if -1 exit then
    cnum S_StopChannel
  then cnum ;
: S_StartSoundAtVolume { origin sfx volume -- }
  sfx 1 < sfx NUMSFX > or if s" Bad sfx #" sfx fatal-n then
  sfx sfx-link if volume sfx sfx-volume + to volume volume 1 < if exit then
    volume snd-vol min to volume then
  128 { sep }
  origin listener <> origin 0<> and if
    listener ?dup if origin S_AdjustSoundParams { f } to sep to volume
      origin m.x @ listener m.x @ = origin m.y @ listener m.y @ = and if 128 to sep then
      f 0= if exit then then
  then
  sfx sfx_itemup <> sfx sfx_tink <> and if M_Random drop then
  origin (S_StopSound)
  origin sfx S_getChannel { cnum }
  cnum 0< if exit then
  cnum channel# { ch }
  sfx ch ch.sfx ! origin ch ch.origin ! volume ch ch.vol ! sep ch ch.sep ! 0 ch ch.pos !
  soundon @ if sfx sfx-data ch ch.len ! ch ch.data ! else 0 ch ch.len ! then ;
: (S_StartSound) ( origin sfx -- ) snd-vol S_StartSoundAtVolume ;
' (S_StartSound) is S_StartSound
' (S_StopSound) is S_StopSound

\ ---------- mixing: 315 samples of 11025 Hz per tic ----------
variable wavfile 0 wavfile !
variable wavsamples 0 wavsamples !
create mixbuf 2048 4 * allot
variable mix-pending 0 mix-pending !
: S_UpdateSounds
  numchannels 0 ?do
    i channel# { ch }
    ch ch.sfx @ if
      ch ch.pos @ ch ch.len @ >= if i S_StopChannel else
        ch ch.origin @ ?dup if dup listener <> listener 0<> and if
            listener swap S_AdjustSoundParams if ch ch.sep ! ch ch.vol ! else 2drop i S_StopChannel then
          else drop then then
      then
    then
  loop ;
: clip16 ( n -- n ) -32768 max 32767 min ;
: mix-tic ( nsamples -- )
  { n }
  mixbuf n 4 * erase
  numchannels 16 min 0 ?do
    i channel# { ch }
    ch ch.sfx @ if
      wavfile @ if
        254 ch ch.sep @ - ch ch.vol @ * 127 / { lv } ch ch.sep @ ch ch.vol @ * 127 / { rv }
        n ch ch.len @ ch ch.pos @ - min 0 max 0 ?do
          ch ch.data @ ch ch.pos @ + i + c@ 128 - 256 * { s }
          mixbuf i 4 * + dup sw@ s lv * 255 / + clip16 over w!
          2 + dup sw@ s rv * 255 / + clip16 swap w!
        loop
      then
      n ch ch.pos +!
    then
  loop
  wavfile @ if mixbuf n 4 * wavfile @ write-file throw n wavsamples +! then ;
create wavhdr 44 allot
: le16 ( n addr -- ) 2dup c! swap 8 rshift swap 1+ c! ;
: wav-header ( -- )
  s" RIFF" wavhdr swap move wavsamples @ 4 * 36 + wavhdr 4 + put32 s" WAVEfmt " wavhdr 8 + swap move
  16 wavhdr 16 + put32 1 wavhdr 20 + le16 2 wavhdr 22 + le16 11025 wavhdr 24 + put32
  11025 4 * wavhdr 28 + put32 4 wavhdr 32 + le16 16 wavhdr 34 + le16
  s" data" wavhdr 36 + swap move wavsamples @ 4 * wavhdr 40 + put32 ;
: wav-open ( a u -- ) w/o bin create-file throw wavfile ! wav-header wavhdr 44 wavfile @ write-file throw ;
: wav-close
  wavfile @ 0= if exit then
  0. wavfile @ reposition-file throw wav-header wavhdr 44 wavfile @ write-file throw
  wavfile @ close-file throw 0 wavfile ! ;
' wav-close is I_Quit

\ ---------- music state (no synthesis; spec 11 §5) ----------
variable mus-playing 0 mus-playing !
variable mus-looping
: music-name ( n -- a u ) 2* cells music-tab + 2@str ;
: (S_ChangeMusic) { m lp -- }
  m 1 < m 67 > or if s" Bad music number" m fatal-n then
  m mus-playing @ = if exit then
  s" D_" m music-name s+ W_CheckNumForName 0< if s" Music lump missing" m fatal-n then
  m mus-playing ! lp mus-looping ! ;
' (S_ChangeMusic) is S_ChangeMusic
create e4music mus_e3m4 , mus_e3m2 , mus_e3m3 , mus_e1m5 , mus_e2m7 , mus_e2m4 , mus_e2m6 , mus_e2m5 , mus_e1m9 ,
: (S_Start)
  16 0 do i S_StopChannel loop
  commercial? if mus_runnin gamemap @ + 1-
  else gameepisode @ 4 < if mus_e1m1 gameepisode @ 1- 9 * + gamemap @ + 1-
    else e4music gamemap @ 1- 0 max 8 min cells + @ then then
  1 S_ChangeMusic ;
' (S_Start) is S_Start
: sound-tic 315 mix-tic ;
' sound-tic is tic-hook
