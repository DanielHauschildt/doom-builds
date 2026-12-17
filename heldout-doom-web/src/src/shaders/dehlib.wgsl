fn upc(c:i32)->i32{ return select(c,c-32,c>=97&&c<=122); }
fn lhash(a:i32,b:i32)->i32{ var h=0x811C9DC5u; for(var i=a;i<b;i++){ h=(h^u32(g[LBUF+i]))*0x01000193u; } return i32(h); }
fn uhash(a:i32,b:i32)->i32{ var h=0x811C9DC5u; for(var i=a;i<b;i++){ h=(h^u32(upc(g[LBUF+i])))*0x01000193u; } return i32(h); }
fn lnum(a:i32,b:i32)->i32{ var i=a; var n=false; if(i<b&&(g[LBUF+i]==45||g[LBUF+i]==43)){ n=g[LBUF+i]==45; i+=1; } var v=0; loop{ if(i>=b){ break; } let c=g[LBUF+i]; if(c<48||c>57){ break; } v=v*10+c-48; i+=1; } return select(v,-v,n); }
