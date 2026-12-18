\ random numbers
variable prndindex  variable rndindex
: P_Random ( -- n ) prndindex @ 1+ 255 and dup prndindex ! cells rndtable + @ ;
: M_Random ( -- n ) rndindex @ 1+ 255 and dup rndindex ! cells rndtable + @ ;
: M_ClearRandom 0 prndindex ! 0 rndindex ! ;
: P_SubRandom ( -- n ) P_Random P_Random - ;

\ trig tables (trigtab: 4096 tangent entries, then 10240 sine entries)
trigtab constant finetangent
trigtab 4096 cells + constant finesine
finesine 2048 cells + constant finecosine
: fsin ( fineidx -- v ) cells finesine + @ ;
: fcos ( fineidx -- v ) cells finecosine + @ ;
: ftan ( fineidx -- v ) cells finetangent + @ ;
: >fine ( angle -- idx ) u32 ANGLETOFINESHIFT rshift ;
: angsin ( angle -- v ) >fine fsin ;
: angcos ( angle -- v ) >fine fcos ;

\ angle from a point to another (R_PointToAngle2)
2048 constant SLOPERANGE
: SlopeDiv ( num den -- n )
  u32 dup 512 < if 2drop SLOPERANGE exit then
  8 rshift swap 3 lshift u32 swap / SLOPERANGE min ;
: tantoangle@ ( i -- a ) cells tantoangle + @ ;
: R_PointToAngle2 { x1 y1 x2 y2 -- angle }
  x2 x1 - w32 y2 y1 - w32 { x y }
  x 0= y 0= and if 0 exit then
  x 0>= if
    y 0>= if
      x y > if y x SlopeDiv tantoangle@ else ANG90 1- x y SlopeDiv tantoangle@ - u32 then
    else
      y negate w32 to y
      x y > if y x SlopeDiv tantoangle@ negate u32 else ANG270 x y SlopeDiv tantoangle@ + u32 then
    then
  else
    x negate w32 to x
    y 0>= if
      x y > if ANG180 1- y x SlopeDiv tantoangle@ - u32 else ANG90 x y SlopeDiv tantoangle@ + u32 then
    else
      y negate w32 to y
      x y > if ANG180 y x SlopeDiv tantoangle@ + u32 else ANG270 1- x y SlopeDiv tantoangle@ - u32 then
    then
  then ;
