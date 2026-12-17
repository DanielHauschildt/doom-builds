fn sndpos(x:i32,y:i32,lx:i32,ly:i32,la:i32,V:i32)->vec2<i32>{ let d=adist(lx-x,ly-y); let m8=g[G_MAP]==8; if(!m8&&d>1200*FU){ return vec2<i32>(0,0); } let a=p2a(x-lx,y-ly); var s=a-la; if(u32(a)<=u32(la)){ s-=1; }
 let sep=128-(fmul(96*FU,fsin(s))>>16u); var v=V; if(d>=200*FU){ let n=(1200*FU-min(d,1200*FU))>>16u; if(m8){ v=15+((V-15)*n)/1000; } else { v=V*n/1000; } } return vec2<i32>(v,sep); }
