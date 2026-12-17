const ATANT:i32=i32(14464);
const COLL:i32=i32(2367730);
const COLN:i32=i32(2531570);
const FB:i32=i32(2024607);
const G_CMAP:i32=i32(58506);
const G_COLS:i32=i32(58509);
const G_CYM:i32=i32(58522);
const G_DD:i32=i32(58524);
const G_PARDONE:i32=i32(58683);
const G_PC:i32=i32(58685);
const G_SKYTEX:i32=i32(58722);
const G_VH:i32=i32(58792);
const G_VIEWANG:i32=i32(58795);
const G_VIEWZ:i32=i32(58799);
const G_VL:i32=i32(58800);
const G_VT:i32=i32(58803);
const G_VW:i32=i32(58804);
const PLN:i32=i32(2349810);
const PLNSZ:i32=i32(8);
const PMAP:i32=i32(2280607);
const P_WPAINT:i32=i32(393);
const RST:i32=i32(2352114);
const RSTSZ:i32=i32(32);
const SINT:i32=i32(4224);
const TANT:i32=i32(128);
const TCOL:i32=i32(158092);
const TEXANIM:i32=i32(2988554);
const TEXD:i32=i32(117132);
const TEXSZ:i32=i32(12);
const XVA:i32=i32(2348703);

@group(0) @binding(0) var<storage,read_write> g:array<i32>;
@group(0) @binding(1) var<storage,read> wad:array<u32>;
const FU=65536; const MAXI=2147483647; const MINI=i32(-2147483648);
fn fmul(a:i32,b:i32)->i32{
 let ah=a>>16u; let bh=b>>16u; let al=a&0xffff; let bl=b&0xffff;
 return ((ah*bh)<<16u)+ah*bl+bh*al+i32((u32(al)*u32(bl))>>16u); }
fn fdiv(a:i32,b:i32)->i32{
 if((abs(a)>>14u)>=abs(b)){ return select(MAXI,MINI,(a^b)<0); }
 let ua=u32(abs(a)); let ub=u32(abs(b));
 let q1=ua/ub; let s=countLeadingZeros(ub); let d=ub<<s; let n=(ua-q1*ub)<<s;
 let d1=d>>16u; let d0=d&0xffffu; var q=n/d1; var r=n-q*d1;
 if(q>=65536u||q*d0>(r<<16u)){ q-=1u; r+=d1; if(r<65536u&&(q>=65536u||q*d0>(r<<16u))){ q-=1u; } }
 let v=i32((q1<<16u)+q); return select(v,-v,(a^b)<0); }
fn wb(p:i32)->i32{ return i32((wad[u32(p)>>2u]>>((u32(p)&3u)*8u))&255u); }
fn ws(p:i32)->i32{ return wb(p)|((wb(p+1)<<24u)>>16u); }
fn wi(p:i32)->i32{ let s=(u32(p)&3u)*8u; let a=wad[u32(p)>>2u]; if(s==0u){return i32(a);} return i32((a>>s)|(wad[(u32(p)>>2u)+1u]<<(32u-s))); }
fn gb(p:i32)->i32{ return (g[p>>2u]>>(u32(p&3)*8u))&255; }
fn gbset(p:i32,v:i32){ let s=u32(p&3)*8u; g[p>>2u]=(g[p>>2u]&~(255<<s))|((v&255)<<s); }
fn fsin(a:i32)->i32{ return g[SINT+i32(u32(a)>>19u)]; }
fn fcos(a:i32)->i32{ return g[SINT+2048+i32(u32(a)>>19u)]; }
fn adist(dx:i32,dy:i32)->i32{ let a=abs(dx); let b=abs(dy); return a+b-(min(a,b)>>1u); }
fn p2a(dx:i32,dy:i32)->i32{
 if(dx==0&&dy==0){return 0;}
 let ax=abs(dx); let ay=abs(dy); let xl=ax>ay;
 let num=u32(select(ax,ay,xl)); let den=u32(select(ay,ax,xl));
 var i=2048u; if(den>=512u){ i=min((num<<3u)/(den>>8u),2048u); }
 let p=g[ATANT+i32(i)];
 if(dx>=0){ if(dy>=0){ return select(0x3fffffff-p,p,xl); } return select(i32(0xc0000000u)+p,-p,xl); }
 if(dy>=0){ return select(0x40000000+p,0x7fffffff-p,xl); }
 return select(i32(0xbfffffffu)-p,MINI+p,xl); }
fn bi(c:bool)->i32{ return select(0,1,c); }
fn swapcase2(a:i32)->i32{ var r=0; for(var i=0u;i<32u;i+=8u){ var c=(a>>i)&255; if(c>=97&&c<=122){c-=32;} r|=c<<i; } return r; }
fn cm(light:i32,c:i32)->i32{ return wb(g[G_CMAP]+light*256+c); }
fn colb(p:i32,comp:bool,e:i32)->i32{ if(comp){ return gb(p); } if(p>=e){ return 0; } return wb(p); }
fn wall_light(s:i32,q:i32)->i32{ if(q<0){ return -1-q; } let j=min(i32(u32(s)>>12u),47); return clamp(60-4*q-(160*j)/g[G_VW],0,31); }
struct Rows { a:i32, z:i32, c0:i32, c1:i32, f0:i32, f1:i32, uy:i32, ly:i32, u2:i32, l2:i32 }
fn rows(r:i32,k:i32,U:i32,L:i32)->Rows{ var o:Rows; let f=g[r+3];
 o.a=max((g[r+4]-k*g[r+5]+4095)>>12u,U+1); o.c0=1; o.c1=0; if((f&4)!=0){ o.c0=U+1; o.c1=min(o.a-1,L-1); }
 o.z=min((g[r+6]-k*g[r+7])>>12u,L-1); o.f0=1; o.f1=0; if((f&8)!=0){ o.f0=max(o.z+1,U+1); o.f1=L-1; }
 o.u2=U; o.l2=L; o.uy=-9999; o.ly=9999; if((f&1)!=0){ return o; }
 if((f&32)!=0){ let y=min((g[r+8]-k*g[r+9])>>12u,L-1); if(y>=o.a){ o.uy=y; o.u2=y; } else { o.u2=o.a-1; } } else if((f&4)!=0){ o.u2=o.a-1; }
 if((f&64)!=0){ let y=max((g[r+10]-k*g[r+11]+4095)>>12u,o.u2+1); if(y<=o.z){ o.ly=y; o.l2=y; } else { o.l2=o.z+1; } } else if((f&8)!=0){ o.l2=o.z+1; }
 return o; }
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
