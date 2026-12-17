fn sb(v:i32){ let p=g[G_SAVEP]; if(p<180224){ gbset(SAVEB*4+p,v); } g[G_SAVEP]=p+1; }
fn sw(v:i32){ sb(v); sb(v>>8u); }
fn sal(){ loop{ if((g[G_SAVEP]&3)==0){ break; } sb(0); } }
fn si(v:i32){ if((g[G_SAVEP]&3)==0){ let p=g[G_SAVEP]; if(p<180224){ g[SAVEB+(p>>2u)]=v; } g[G_SAVEP]=p+4; } else { sw(v); sw(v>>16u); } }
fn sn(a:i32,n:i32){ for(var i=0;i<n;i++){ si(g[a+i]); } }
fn sec(s:i32){ si((s-SEC)/SSZ); }
fn hd(k:i32,runs:bool){ sb(k); sal(); si(0); si(0); si(bi(runs)); }
fn lb()->i32{ let p=g[G_SAVEP]; g[G_SAVEP]=p+1; return gb(SAVEB*4+p); }
fn lw2()->i32{ let a=lb(); return a|((lb()<<24u)>>16u); }
fn li()->i32{ let a=lw2()&0xffff; return a|(lw2()<<16u); }
fn ln(a:i32,n:i32){ for(var i=0;i<n;i++){ g[a+i]=li(); } }
fn lal()->i32{ g[G_SAVEP]=(g[G_SAVEP]+3)&~3; return 0; }
fn ta(t:i32)->i32{ return g[TXTT+t*4]; }
fn tn(t:i32)->i32{ return g[TXTT+t*4+1]; }
