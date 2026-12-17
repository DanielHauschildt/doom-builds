const ATANT:i32=i32(14464);
const COLL:i32=i32(2367730);
const COLN:i32=i32(2531570);
const G_COLS:i32=i32(58509);
const G_NST:i32=i32(58658);
const G_NVIS:i32=i32(58665);
const G_PARDONE:i32=i32(58683);
const G_PC:i32=i32(58685);
const G_VH:i32=i32(58792);
const P_WCOL:i32=i32(391);
const RST:i32=i32(2352114);
const RSTSZ:i32=i32(32);
const SINT:i32=i32(4224);
const SMSK:i32=i32(2360306);
const VIS:i32=i32(2365426);
const VISSZ:i32=i32(16);
const VORD:i32=i32(2367602);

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
struct Rows { a:i32, z:i32, c0:i32, c1:i32, f0:i32, f1:i32, uy:i32, ly:i32, u2:i32, l2:i32 }
fn rows(r:i32,k:i32,U:i32,L:i32)->Rows{ var o:Rows; let f=g[r+3];
 o.a=max((g[r+4]-k*g[r+5]+4095)>>12u,U+1); o.c0=1; o.c1=0; if((f&4)!=0){ o.c0=U+1; o.c1=min(o.a-1,L-1); }
 o.z=min((g[r+6]-k*g[r+7])>>12u,L-1); o.f0=1; o.f1=0; if((f&8)!=0){ o.f0=max(o.z+1,U+1); o.f1=L-1; }
 o.u2=U; o.l2=L; o.uy=-9999; o.ly=9999; if((f&1)!=0){ return o; }
 if((f&32)!=0){ let y=min((g[r+8]-k*g[r+9])>>12u,L-1); if(y>=o.a){ o.uy=y; o.u2=y; } else { o.u2=o.a-1; } } else if((f&4)!=0){ o.u2=o.a-1; }
 if((f&64)!=0){ let y=max((g[r+10]-k*g[r+11]+4095)>>12u,o.u2+1); if(y<=o.z){ o.ly=y; o.l2=y; } else { o.l2=o.z+1; } } else if((f&8)!=0){ o.l2=o.z+1; }
 return o; }
var<workgroup> m:array<atomic<u32>,512>;
@compute @workgroup_size(32) fn main(@builtin(global_invocation_id) id:vec3<u32>,@builtin(local_invocation_id) li:vec3<u32>,@builtin(workgroup_id) wg:vec3<u32>){
 let on=g[G_PC]==P_WCOL; let x=i32(id.x); if(on&&x==0){ g[G_PARDONE]=1; } let n=select(0,g[G_NST],on);
 if(on&&x<g[G_COLS]){ var U=-1; let H=g[G_VH]; var L=H; var c=0;
  for(var s=0;s<n;s++){ let r=RST+s*RSTSZ; let xx=g[r]; let x1=xx&0xffff; if(x<x1||x>(xx>>16u)){ continue; } let o=rows(r,x-x1,U,L); U=o.u2; L=o.l2; let f=g[r+3];
   if(o.c0<=o.c1){ atomicOr(&m[s*2],1u<<li.x); } if(o.f0<=o.f1){ atomicOr(&m[s*2+1],1u<<li.x); }
   let q=COLL+x*512+c*2; g[q]=s; g[q+1]=(select(U,H,(f&2048)!=0)&0xffff)|(select(L,-1,(f&1024)!=0)<<16u); c+=1; }
  g[COLN+x]=c; }
 if(on&&x<g[G_NVIS]){ let me=g[VIS+x*VISSZ+2]; var k=0; for(var i=0;i<g[G_NVIS];i++){ let o=g[VIS+i*VISSZ+2]; if(o<me||(o==me&&i<x)){ k+=1; } } g[VORD+k]=x; }
 workgroupBarrier();
 for(var s=i32(li.x);s<n;s+=32){ g[SMSK+s*20+i32(wg.x)]=i32(atomicLoad(&m[s*2])); g[SMSK+s*20+10+i32(wg.x)]=i32(atomicLoad(&m[s*2+1])); }
}
