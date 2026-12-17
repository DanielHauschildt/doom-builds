// One invocation per view column: walls and sky; floors and ceilings are noted in PMAP (chapter 09 sections 5.4, 5.5, 6.3).
fn put(i:i32,c:i32,d:i32){ g[i]=c; if(d==2){ g[i+1]=c; } }
fn wall(t:i32,tcol:i32,T:i32,y0:i32,y1:i32,v:i32,light:i32,fb:i32,d:i32){ let q=TEXD+t*TEXSZ; let c=TCOL+(g[q+6]+(tcol&g[q+7]))*2; let a=g[c]; let comp=a<0; let p=a&MAXI; let e=g[c+1]; let cb=g[G_CMAP]+light*256;
 var f=T+(y0-g[G_CYM])*v; for(var y=y0;y<=y1;y++){ put(fb+y*320,wb(cb+colb(p+((f>>16u)&127),comp,e)),d); f+=v; } }
fn plane(pn:i32,y0:i32,y1:i32,x:i32,fb:i32,d:i32){ if(y0>y1){ return; } if(g[PLN+pn*PLNSZ+3]!=0){ let W=g[G_COLS]; wall(g[TEXANIM+g[G_SKYTEX]],(g[G_VIEWANG]+g[XVA+x])>>22u,100*FU,y0,y1,(20971520/W)/d,0,fb,d); return; }
 for(var y=y0;y<=y1;y++){ g[PMAP+y*320+x]=pn+1; } }
@compute @workgroup_size(8) fn main(@builtin(global_invocation_id) id:vec3<u32>){
 if(g[G_PC]!=P_WPAINT){ return; } let x=i32(id.x); if(x==0){ g[G_PARDONE]=1; } if(x>=g[G_COLS]){ return; }
 let d=g[G_DD]; let H=g[G_VH]; let fb=FB+g[G_VT]*320+g[G_VL]+x*d; let eye=g[G_VIEWZ]; let xa=g[XVA+x]; var U=-1; var L=H; let n=g[COLN+x];
 for(var k=0;k<n;k++){ let r=RST+g[COLL+x*512+k*2]*RSTSZ; let dx=x-(g[r]&0xffff); let o=rows(r,dx,U,L); U=o.u2; L=o.l2; let f=g[r+3];
  let pc0=g[r+12]; let pf=g[r+13]; let same=pc0==pf&&o.f0<=o.f1; if(!same){ plane(pc0,o.c0,o.c1,x,fb,d); } plane(pf,o.f0,o.f1,x,fb,d);
  if((f&(16|32|64))!=0){ let S=g[r+1]+dx*g[r+2]; let v=i32(0xffffffffu/u32(S)); let tc=(g[r+15]-fmul(g[TANT+i32(u32(g[r+17]+xa)>>19u)],g[r+16]))>>16u; let li=wall_light(S,g[r+18]);
   if((f&16)!=0){ wall(g[r+19],tc,g[r+20],o.a,o.z,v,li,fb,d); }
   if(o.uy!=-9999){ wall(g[r+19],tc,g[r+20],o.a,o.uy,v,li,fb,d); }
   if(o.ly!=9999){ wall(g[r+21],tc,g[r+22],o.ly,o.z,v,li,fb,d); } } }
}
