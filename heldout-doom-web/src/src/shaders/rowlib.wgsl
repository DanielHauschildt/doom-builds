// the rows of one wall column: free rows before (U, L), afterwards (u2, l2)
struct Rows { a:i32, z:i32, c0:i32, c1:i32, f0:i32, f1:i32, uy:i32, ly:i32, u2:i32, l2:i32 }
fn rows(r:i32,k:i32,U:i32,L:i32)->Rows{ var o:Rows; let f=g[r+3];
 o.a=max((g[r+4]-k*g[r+5]+4095)>>12u,U+1); o.c0=1; o.c1=0; if((f&4)!=0){ o.c0=U+1; o.c1=min(o.a-1,L-1); }
 o.z=min((g[r+6]-k*g[r+7])>>12u,L-1); o.f0=1; o.f1=0; if((f&8)!=0){ o.f0=max(o.z+1,U+1); o.f1=L-1; }
 o.u2=U; o.l2=L; o.uy=-9999; o.ly=9999; if((f&1)!=0){ return o; }
 if((f&32)!=0){ let y=min((g[r+8]-k*g[r+9])>>12u,L-1); if(y>=o.a){ o.uy=y; o.u2=y; } else { o.u2=o.a-1; } } else if((f&4)!=0){ o.u2=o.a-1; }
 if((f&64)!=0){ let y=max((g[r+10]-k*g[r+11]+4095)>>12u,o.u2+1); if(y<=o.z){ o.ly=y; o.l2=y; } else { o.l2=o.z+1; } } else if((f&8)!=0){ o.l2=o.z+1; }
 return o; }
