\ sound.fs - sound effects (chapter 11); music is not synthesized
0 value soundon          \ sound logic active (off with -nodraw)
64 value snd_SfxVolume   \ internal scale: menu value * 8
3 value numChannels
0 fld ch.sfx fld ch.origin fld ch.vol fld ch.sep fld ch.data fld ch.pos fld ch.end fld ch.step constant ch-size
8 constant MAXCH
create channels MAXCH ch-size * allot channels MAXCH ch-size * erase
: chan> ( i -- ch ) ch-size * channels + ;
0 value svol 0 value ssep
1200 FRACUNIT * constant CLIPDIST 200 FRACUNIT * constant CLOSEDIST
: AdjustSoundParams { lm origin -- audible? } \ sets svol, ssep
  lm mo.x @ lm mo.y @ origin @ origin cell+ @ { lx ly sx sy }
  lx sx -w abs32 ly sy -w abs32 { adx ady }
  adx ady + adx ady min 1 sra - s32 { dist }
  gamemap 8 <> dist CLIPDIST > and if false exit then
  lx ly sx sy PointToAngle2 { an }
  an lm mo.angle @ > if an lm mo.angle @ -a else an $ffffffff lm mo.angle @ - +a then to an
  128 96 FRACUNIT * an finesin fmul 16 sra - to ssep
  dist CLOSEDIST < if snd_SfxVolume else
    gamemap 8 = if 15 snd_SfxVolume 15 - CLIPDIST dist CLIPDIST min - 16 sra * 1000 c/ +
    else snd_SfxVolume CLIPDIST dist - 16 sra * 1000 c/ then then to svol
  svol 0> ;
\ sample data: address, length in samples and 16.16 step for 11025 Hz output
NUMSFX 1+ cell-array sfxcache
create sfxlumpname 16 allot
: load-sfx { id -- rec } \ rec: addr len step
  sfxcache id th @ ?dup if exit then
  3 cells xalloc { rec } rec sfxcache id th !
  s" DS" sfxlumpname swap move
  sfxnames id 8 * + dup name8len { nm nl } nm sfxlumpname 2 + nl move
  sfxlumpname nl 2 + 8 min CheckNumForName { l }
  l 0>= if l lumplen l lumpdata { len p }
    len 8 >= if
      p uw@ 3 = p 4 + ul@ { cnt } cnt len 8 - <= and cnt 48 > and if
        p 24 + rec ! cnt 32 - rec cell+ ! p 2 + uw@ 16 lshift 11025 / rec 2 cells + ! then then then rec ;
: StopChannel ( ch -- ) 0 swap ch.sfx ! ;
: (S_StopSound) { origin -- }
  numChannels 0 do i chan> { c } c ch.sfx @ 0<> c ch.origin @ origin = and if c StopChannel leave then loop ;
: GetChannel { origin sfx -- ch|0 }
  0 begin dup numChannels < while
    dup chan> { c }
    c ch.sfx @ 0= if drop c exit then
    origin 0<> c ch.origin @ origin = and if drop c StopChannel c exit then
    1+ repeat drop
  numChannels 0 do i chan> { c }
    sfxprio c ch.sfx @ th @ sfxprio sfx th @ >= if c StopChannel c unloop exit then loop 0 ;
: singleton? ( sfx -- f ) dup sfx_sawup >= over sfx_sawhit <= and over sfx_stnmov = or swap sfx_pistol = or ;
: start-voice { c sfx vol sep -- }
  sfx singleton? if numChannels 0 do i chan> { o } o c <> o ch.sfx @ sfx = and if o ch.end @ o ch.pos ! then loop then
  sfx load-sfx { r }
  r @ c ch.data ! 0 c ch.pos ! r cell+ @ 16 lshift c ch.end ! r 2 cells + @ c ch.step ! vol c ch.vol ! sep c ch.sep ! ;
: (S_StartSound) { origin sfx -- }
  soundon 0= if exit then
  sfx 1 < sfx NUMSFX > or if s" Bad sfx #" fatal then
  consoleplr pl.mo @ { lm }
  snd_SfxVolume to svol 128 to ssep
  origin 0<> if lm 0<> if origin lm mo.x <> if
    lm origin AdjustSoundParams { ok }
    origin @ lm mo.x @ = origin cell+ @ lm mo.y @ = and if 128 to ssep then
    ok 0= if exit then then then then
  svol ssep { vol sep }
  \ pitch variation is computed by the original but has no audible effect; the M_Random calls remain
  sfx sfx_itemup <> sfx sfx_tink <> and if M_Random drop then
  origin (S_StopSound)
  origin sfx GetChannel { c } c 0= if exit then
  sfx c ch.sfx ! origin c ch.origin ! c sfx vol sep start-voice ;
' (S_StartSound) is S_StartSound
' (S_StopSound) is S_StopSound
: stop-sounds numChannels 0 do i chan> StopChannel loop ;
defer music-start ( -- ) ' noop is music-start
: (S_Start) soundon if stop-sounds music-start then ;
' (S_Start) is S_Start
: S_UpdateSounds
  consoleplr pl.mo @ { lm }
  numChannels 0 do i chan> { c } c ch.sfx @ if
    c ch.pos @ c ch.end @ < if
      snd_SfxVolume to svol 128 to ssep
      c ch.origin @ 0<> lm 0<> and if c ch.origin @ lm mo.x <> if
        lm c ch.origin @ AdjustSoundParams 0= if c StopChannel then then then
      svol c ch.vol ! ssep c ch.sep !
    else c StopChannel then then loop ;

\ ---- mixer: 11025 Hz stereo s16 ----
315 constant MIXFRAMES
create mixl MIXFRAMES cells allot create mixr MIXFRAMES cells allot
create mixout MIXFRAMES 4 * allot
: mix-channel { c -- }
  c ch.sep @ 1+ { s } c ch.vol @ { vol }
  vol vol s * s * 16 rshift -  vol vol s 257 - dup * * 16 rshift - { lv rv }
  c ch.data @ c ch.end @ c ch.step @ { data end step }
  c ch.pos @ MIXFRAMES 0 do
    dup end < if
      dup 16 rshift data + c@ 128 - 256 * { smp }
      smp lv * 127 c/ mixl i th +! smp rv * 127 c/ mixr i th +! step + then loop c ch.pos ! ;
: clip16 ( n -- n ) -32768 max 32767 min ;
: mix-tic ( -- addr len )
  mixl MIXFRAMES cells erase mixr MIXFRAMES cells erase
  numChannels 0 do i chan> dup ch.sfx @ if mix-channel else drop then loop
  MIXFRAMES 0 do mixl i th @ clip16 mixout i 4 * + w! mixr i th @ clip16 mixout i 4 * + 2 + w! loop
  mixout MIXFRAMES 4 * ;
0 value wavfile 0 value wavbytes
create wavhdr 44 allot
: wav-header
  s" RIFF" wavhdr swap move wavbytes 36 + wavhdr 4 + l! s" WAVEfmt " wavhdr 8 + swap move 16 wavhdr 16 + l!
  1 wavhdr 20 + w! 2 wavhdr 22 + w! 11025 wavhdr 24 + l! 44100 wavhdr 28 + l! 4 wavhdr 32 + w! 16 wavhdr 34 + w!
  s" data" wavhdr 36 + swap move wavbytes wavhdr 40 + l!
  wavhdr 44 wavfile write-file throw ;
: open-wav ( a u -- ) w/o bin create-file throw to wavfile wav-header ;
: wav-tic wavfile if mix-tic dup +to wavbytes wavfile write-file throw then ;
: close-wav wavfile if 0. wavfile reposition-file throw wav-header wavfile close-file drop 0 to wavfile then ;
