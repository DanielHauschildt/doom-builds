const ATANT:i32=i32(14464);
const G_NTEX:i32=i32(58661);
const G_PARDONE:i32=i32(58683);
const G_PC:i32=i32(58685);
const LDIR:i32=i32(88460);
const PNL:i32=i32(141708);
const PNMAX:i32=i32(8192);
const P_TEXA:i32=i32(208);
const P_TEXB:i32=i32(209);
const SINT:i32=i32(4224);
const TCOL:i32=i32(158092);
const TCOMP:i32=i32(478092);
const TEXD:i32=i32(117132);
const TEXSZ:i32=i32(12);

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
fn pl(p:i32)->i32{ return g[LDIR+g[PNL+clamp(ws(p+4),0,PNMAX-1)]*4]; }
@compute @workgroup_size(8) fn main(@builtin(global_invocation_id) id:vec3<u32>){
 let mode=g[G_PC]; if(mode!=P_TEXA&&mode!=P_TEXB){ return; } let t=i32(id.x); if(t==0){ g[G_PARDONE]=1; } if(t>=g[G_NTEX]){ return; }
 let d=TEXD+t*TEXSZ; let w=g[d+2]; let h=g[d+3]; let m=g[d+4]; let pp=g[d+5]; let tc=TCOL+g[d+6]*2; let base=TCOMP+g[d+8]; var ofs=0; var stopped=false; let sec=mode==P_TEXB;
 for(var x=0;x<w;x++){ var c=0; var last=0; var lx=0; for(var j=0;j<m;j++){ let q=pp+j*10; let ox=ws(q); if(ox>x){ continue; } let a=pl(q); if(x<ox+ws(a)){ c+=1; last=a; lx=x-ox; } }
  c&=255; if(c==0){ stopped=true; if(sec){ g[tc+x*2]=(base<<2u)|MINI; g[tc+x*2+1]=(base<<2u)+g[d+9]; } continue; }
  if(c>1&&!stopped){ if(sec){ g[tc+x*2]=((base<<2u)+(ofs&0xffff))|MINI; g[tc+x*2+1]=(base<<2u)+g[d+9];
     for(var j=0;j<m;j++){ let q=pp+j*10; let ox=ws(q); if(ox>x){ continue; } let a=pl(q); if(x>=ox+ws(a)){ continue; } let oy=ws(q+2); var s=a+wi(a+8+(x-ox)*4); var guard=0;
      loop{ let top=wb(s); if(top==255||guard>200){ break; } guard+=1; let n=wb(s+1); var y=oy+top; var cnt=n; if(y<0){ cnt+=y; y=0; } cnt=min(cnt,h-y); for(var k=0;k<cnt;k++){ gbset((base<<2u)+ofs+y+k,wb(s+3+k)); } s+=n+4; } } }
   ofs+=h; }
  else if(sec){ g[tc+x*2]=last+((wi(last+8+lx*4)+3)&0xffff); g[tc+x*2+1]=g[d+10]; var e=0; for(var j=0;j<m;j++){ let q=pp+j*10; if(pl(q)==last){ let l=LDIR+g[PNL+clamp(ws(q+4),0,PNMAX-1)]*4; e=g[l]+g[l+1]; } } g[tc+x*2+1]=e; } }
 if(sec){ let n8=base+(((g[d+9]+7)>>3u)<<1u); g[n8]=((g[d+9]+7)&~7)+40; g[n8+4]=1; g[n8+5]=0x1D4A11; } else { g[d+9]=ofs; }
}
