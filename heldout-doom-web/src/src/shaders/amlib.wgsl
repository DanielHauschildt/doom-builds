// Arithmetic of the automap (chapter 10 sections 3.1 to 3.4).
fn pixels(d:i32)->i32{ return fmul(d,g[G_AMSCALE])>>16u; }
fn units(n:i32)->i32{ return fmul(n<<16u,g[G_AMINV]); }
fn ammo_p()->i32{ let c=PLR+g[G_CONSOLE]*PLSZ; if(g[c+PL_IN]!=0){ return c; } for(var i=0;i<4;i++){ if(g[PLR+i*PLSZ+PL_IN]!=0){ return PLR+i*PLSZ; } } return c; }
fn rescale(s:i32){ g[G_AMSCALE]=s; g[G_AMINV]=fdiv(FU,s); g[G_AMX]+=g[G_AMW]/2; g[G_AMY]+=g[G_AMH]/2; g[G_AMW]=units(320); g[G_AMH]=units(168); g[G_AMX]-=g[G_AMW]/2; g[G_AMY]-=g[G_AMH]/2; }
fn limitwin(){ let hw=g[G_AMW]/2; let hh=g[G_AMH]/2; if(g[G_AMX]+hw>g[G_AMX1]){ g[G_AMX]=g[G_AMX1]-hw; } else if(g[G_AMX]+hw<g[G_AMX0]){ g[G_AMX]=g[G_AMX0]-hw; } if(g[G_AMY]+hh>g[G_AMY1]){ g[G_AMY]=g[G_AMY1]-hh; } else if(g[G_AMY]+hh<g[G_AMY0]){ g[G_AMY]=g[G_AMY0]-hh; } }
fn remember(){ g[G_AMOX]=g[G_AMX]; g[G_AMOY]=g[G_AMY]; g[G_AMOW]=g[G_AMW]; g[G_AMOH]=g[G_AMH]; }
