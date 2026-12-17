var<private> hs:u32; const FNV0=0x811C9DC5u;
fn hv(v:i32){ let u=u32(v); hs=(hs^(u&255u))*0x01000193u; hs=(hs^((u>>8u)&255u))*0x01000193u; hs=(hs^((u>>16u)&255u))*0x01000193u; hs=(hs^(u>>24u))*0x01000193u;
 if(g[G_DUMPING]!=0){ let n=g[G_DUMPN]; if(n<DUMPMAX){ g[DUMPQ+n]=v; } g[G_DUMPN]=n+1; } }
fn onum(o:i32)->i32{ if(o==0||g[o]!=K_OBJ){ return -1; } return g[o+O_NUM]; }
fn mark(k:i32){ g[DUMPIX+k]=g[G_DUMPN]; }
