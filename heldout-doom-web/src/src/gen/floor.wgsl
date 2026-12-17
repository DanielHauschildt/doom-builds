const ATANT:i32=i32(14464);
const DSC:i32=i32(2349224);
const FB:i32=i32(2024607);
const G_CMAP:i32=i32(58506);
const G_COLS:i32=i32(58509);
const G_CX:i32=i32(58521);
const G_DD:i32=i32(58524);
const G_FIXMAP:i32=i32(58562);
const G_PARDONE:i32=i32(58683);
const G_PC:i32=i32(58685);
const G_VH:i32=i32(58792);
const G_VIEWANG:i32=i32(58795);
const G_VIEWX:i32=i32(58797);
const G_VIEWY:i32=i32(58798);
const G_VIEWZ:i32=i32(58799);
const G_VL:i32=i32(58800);
const G_VT:i32=i32(58803);
const G_VW:i32=i32(58804);
const PLN:i32=i32(2349810);
const PLNSZ:i32=i32(8);
const PMAP:i32=i32(2280607);
const P_WFLOOR:i32=i32(394);
const SINT:i32=i32(4224);
const XVA:i32=i32(2348703);
const YSL:i32=i32(2349024);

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
fn pack2(a:i32,b:i32)->u32{ return (u32(a>>6u)<<16u)+(u32(b>>6u)&0xffffu); }
@compute @workgroup_size(8) fn main(@builtin(global_invocation_id) id:vec3<u32>){
 if(g[G_PC]!=P_WFLOOR){ return; } let y=i32(id.x); if(y==0){ g[G_PARDONE]=1; } if(y>=g[G_VH]){ return; }
 let W=g[G_COLS]; let d=g[G_DD]; let fb=FB+(g[G_VT]+y)*320+g[G_VL]; let pm=PMAP+y*320; let va=g[G_VIEWANG]; let ex=g[G_VIEWX]; let ey=g[G_VIEWY]; let ysl=g[YSL+y]; let fx=g[G_FIXMAP];
 let bc=fdiv(fcos(va-0x40000000),FU*g[G_CX]); let bs=-fdiv(fsin(va-0x40000000),FU*g[G_CX]);
 var prev=0; var N=0u; var st=0u; var src=0; var cb=0;
 for(var x=0;x<W;x++){ let p=g[pm+x]; if(p==0){ prev=0; continue; } g[pm+x]=0;
  if(p!=prev){ prev=p; let q=PLN+(p-1)*PLNSZ; let t=fmul(abs(g[q]-g[G_VIEWZ]),ysl); let a=g[XVA+x]; let l=fmul(t,g[DSC+x]); let px=ex+fmul(fcos(va+a),l); let py=-ey-fmul(fsin(va+a),l);
   N=pack2(px,py); st=pack2(fmul(t,bc),fmul(t,bs)); src=g[q+4]; let j=i32(min(u32(t)>>20u,127u)); var li=clamp(60-4*g[q+5]-80/(j+1),0,31); if(fx!=0){ li=fx; } cb=g[G_CMAP]+li*256; }
  let c=wb(cb+wb(src+i32(((N>>4u)&4032u)+(N>>26u)))); let i=fb+x*d; g[i]=c; if(d==2){ g[i+1]=c; } N+=st; }
}
