// Textures: one invocation per texture.  First pass counts the columns that must be put together, second pass makes them
// (chapter 03 section 4.2, chapter 09 section 7).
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
