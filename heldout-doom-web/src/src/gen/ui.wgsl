const ATANT:i32=i32(14464);
const FB:i32=i32(2024607);
const FRQ:i32=i32(2599986);
const G_FRN:i32=i32(58569);
const G_NCMD:i32=i32(58632);
const G_PARDONE:i32=i32(58683);
const G_PC:i32=i32(58685);
const G_UIDST:i32=i32(58785);
const MELT:i32=i32(2024063);
const OLD:i32=i32(2088607);
const PALRGB:i32=i32(2024223);
const P_WMELT:i32=i32(232);
const P_WOLD:i32=i32(153);
const P_WPACK:i32=i32(164);
const P_WUI:i32=i32(149);
const SHOWB:i32=i32(2152607);
const SINT:i32=i32(4224);
const UCMD:i32=i32(2575410);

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
fn column(a:i32,c:i32,x:i32,py:i32,y0:i32,y1:i32,dst:i32){ var s=a+wi(a+8+c*4); var k=0; loop{ let top=wb(s); if(top==255||k>128){ break; } k+=1; let n=wb(s+1); for(var i=max(0,y0-py-top);i<n;i++){ let y=py+top+i; if(y>y1){ break; } g[dst+y*320+x]=wb(s+3+i); } s+=n+4; } }
@compute @workgroup_size(8) fn main(@builtin(global_invocation_id) id:vec3<u32>){
 let st=g[G_PC]; if(st!=P_WUI&&st!=P_WOLD&&st!=P_WMELT&&st!=P_WPACK){ return; } let x=i32(id.x); if(x==0){ g[G_PARDONE]=1; }
 if(st==P_WUI){ let n=g[G_NCMD]; let dst=g[G_UIDST]; for(var i=0;i<n;i++){ let q=UCMD+i*8; let cx=g[q]; if(x<(cx&0xffff)||x>(cx>>16u)){ continue; } let y0=g[q+1]&0xffff; let y1=g[q+1]>>16u; let src=g[q+3];
   switch(g[q+2]){ case 0:{ column(src,x-g[q+4],x,g[q+5],y0,y1,dst); } case 1:{ for(var y=y0;y<=y1;y++){ g[dst+y*320+x]=src; } } case 2:{ for(var y=y0;y<=y1;y++){ g[dst+y*320+x]=wb(src+(y&63)*64+(x&63)); } }
    case 3:{ column(src,g[q+6]-1-(x-g[q+4]),x,g[q+5],y0,y1,dst); } default:{ } } } }
 else if(st==P_WOLD){ for(var y=0;y<200;y++){ g[OLD+y*320+x]=g[FB+y*320+x]; } }
 else if(st==P_WMELT){ let v=max(0,g[MELT+(x>>1u)]); for(var y=0;y<200;y++){ if(y<v){ g[SHOWB+y*320+x]=g[FB+y*320+x]; } else { g[SHOWB+y*320+x]=g[OLD+(y-v)*320+x]; } } }
 else { let o=FRQ+g[G_FRN]*48000; for(var i=x;i<48000;i+=320){ var w=0; for(var k=0;k<4;k++){ let b=i*4+k; w|=((g[PALRGB+g[FB+b/3]]>>(u32(b%3)*8u))&255)<<(u32(k)*8u); } g[o+i]=w; } }
}
