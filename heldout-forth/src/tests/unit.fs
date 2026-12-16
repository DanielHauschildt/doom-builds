\ unit.fs - reference values from the spec:  gforth tests/unit.fs <freedoom2.wad>
s" ../src/load.fs" required
: at cells + ;
: stt state> ;
variable fails variable checks
: =? ( got want "name" -- ) 1 checks +! 2dup = if 2drop 0 parse 2drop else swap ." FAIL got " . ." want " . 0 parse type cr 1 fails +! then ;
: fm fmul ; : fd fdiv ;
load-tables
3 16 lshift 5 16 lshift fm 15 16 lshift =? FixedMul 3*5
-1 1 fm -1 =? FixedMul -1*1
$7fffffff dup fm -65536 =? FixedMul wrap
65536 0 fd $7fffffff =? FixedDiv 1/0
-1 0 fd -$80000000 =? FixedDiv -1/0
65536 3 16 lshift fd 21845 =? FixedDiv 1/3
-65536 3 16 lshift fd -21845 =? FixedDiv -1/3
$7fffffff $20000 fd 1073741823 =? FixedDiv big
$7fffffff $1ffff fd $7fffffff =? FixedDiv guard
0 100 SlopeDiv 2048 =? SlopeDiv small
$20000000 $40000000 SlopeDiv 0 =? SlopeDiv wrap
: pa 2>r 0 0 2r> PointToAngle2 ;
65536 0 pa 0 =? angle E
0 65536 pa $3fffffff =? angle N
-65536 0 pa $7fffffff =? angle W
0 -65536 pa $c0000000 =? angle S
100 0 pa $20000000 =? angle tiny
M_ClearRandom
P_Random 8 =? rnd1
P_Random 109 =? rnd2
P_Random 220 =? rnd3
P_Random 222 =? rnd4
P_Random 241 =? rnd5
: skip-rnd 250 0 do P_Random drop loop ; skip-rnd
P_Random 0 =? rnd256
P_Random 8 =? rnd257
3 16 lshift 4 16 lshift AproxDistance 360448 =? AproxDistance
finecosine @ finesine 2048 at @ =? cosine table
finetangent 3072 at @ 65586 =? finetangent[3072]
next-arg 2dup AddFile identify-iwad init-version
gameversion exe_doom_1_9 =? game version
47 stt st.tics @ 5 =? frame 47 before DEH
LoadDehacked
47 stt st.tics @ 4 =? frame 47
48 stt st.tics @ 3 =? frame 48
185 stt st.frame @ 32773 =? frame 185
init-video init-render
: lvl ( table row col n -- level ) >r swap r> * + at @ colormaps - 8 rshift ;
: geom ( blocks detail -- ) SetViewSize ExecuteSetViewSize ;
10 0 geom
clipangle $20080000 =? clipangle 320
xtoviewangle @ $20080000 =? xtoviewangle[0] 320
xtoviewangle 320 at @ $DFF80000 =? xtoviewangle[320]
xtoviewangle 160 at @ 0 =? xtoviewangle[center] 320
scalelight 10 0 48 lvl 20 =? scalelight[10][0]
scalelight 10 47 48 lvl 0 =? scalelight[10][47]
zlight 15 0 128 lvl 0 =? zlight[15][0]
zlight 0 127 128 lvl 31 =? zlight[0][127]
zlight 8 9 128 lvl 20 =? zlight[8][9]
zlight 10 0 128 lvl 0 =? zlight[10][0]
zlight 10 4 128 lvl 4 =? zlight[10][4]
zlight 10 9 128 lvl 12 =? zlight[10][9]
zlight 10 19 128 lvl 16 =? zlight[10][19]
zlight 10 39 128 lvl 18 =? zlight[10][39]
zlight 10 127 128 lvl 20 =? zlight[10][127]
9 0 geom
pspriteiscale 72817 =? pspriteiscale blocks 9
clipangle $20080000 =? clipangle 288
xtoviewangle 288 at @ $DFF80000 =? xtoviewangle[288]
xtoviewangle 144 at @ 0 =? xtoviewangle[center] 288
viewwindowx 16 =? viewwindowx
viewwindowy 12 =? viewwindowy
10 1 geom
clipangle $20080000 =? clipangle 160
xtoviewangle 160 at @ $DFF80000 =? xtoviewangle[160]
checks @ . ." checks, " fails @ . ." failures" cr bye
