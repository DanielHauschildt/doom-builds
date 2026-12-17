// One invocation per column of the screen: carries out the list of drawing commands; copies screens; the melt; pictures for files.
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
