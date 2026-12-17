// Eye height (chapter 04 section 9.4) and starting values (7.4).
fn eye(p:i32){ let m=g[p+PL_MO]; var b=(fmul(g[m+O_MX],g[m+O_MX])+fmul(g[m+O_MY],g[m+O_MY]))>>2u; b=min(b,16*FU); g[p+PL_BOB]=b;
 if(g[G_ONGROUND]==0||(g[p+PL_CHEATS]&4)!=0){ g[p+PL_VIEWZ]=g[m+O_Z]+g[p+PL_VHEIGHT]; return; }
 if(g[p+PL_LIFE]==0){ var h=g[p+PL_VHEIGHT]+g[p+PL_DVH]; var d=g[p+PL_DVH]; if(h>41*FU){ h=41*FU; d=0; } if(h<1343488){ h=1343488; if(d<=0){ d=1; } } if(d!=0){ d+=FU/4; if(d==0){ d=1; } } g[p+PL_VHEIGHT]=h; g[p+PL_DVH]=d; }
 let z=g[m+O_Z]+g[p+PL_VHEIGHT]+fmul(b/2,g[SINT+((409*g[G_LEVELTIME])&8191)]); g[p+PL_VIEWZ]=min(z,g[m+O_CEILZ]-4*FU); }
fn push_body(m:i32,a:i32,v:i32){ g[m+O_MX]+=fmul(v,fcos(a)); g[m+O_MY]+=fmul(v,fsin(a)); }
fn start_values(p:i32){ for(var i=0;i<PLSZ;i++){ let keep=i==PL_IN||(i>=PL_FRAGS&&i<PL_FRAGS+4)||i==PL_KILLS||i==PL_ITEMS||i==PL_SECRETS; if(!keep){ g[p+i]=0; } }
 g[p+PL_USEDOWN]=1; g[p+PL_ATKDOWN]=1; g[p+PL_HEALTH]=100; g[p+PL_READY]=1; g[p+PL_PENDING]=1; g[p+PL_OWNED]=1; g[p+PL_OWNED+1]=1; g[p+PL_AMMO]=50;
 g[p+PL_MAXAMMO]=200; g[p+PL_MAXAMMO+1]=50; g[p+PL_MAXAMMO+2]=300; g[p+PL_MAXAMMO+3]=50; }
