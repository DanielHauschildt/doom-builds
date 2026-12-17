// The sequential part: an explicit program counter and stack, because WGSL has no recursion.
// A rule that another rule calls gets its arguments in a0..a5 and answers in rv.
var<private> pc:i32; var<private> sp:i32; var<private> rv:i32;
var<private> a0:i32; var<private> a1:i32; var<private> a2:i32; var<private> a3:i32; var<private> a4:i32; var<private> a5:i32;
var<private> snd_id:i32; var<private> snd_o:i32; var<private> cost:i32;
fn push(v:i32){ g[STK+sp]=v; sp+=1; }
fn pop()->i32{ sp-=1; return g[STK+sp]; }
fn call(t:i32,r:i32){ g[STK+sp]=r; sp+=1; pc=t; }
fn ret(){ sp-=1; pc=g[STK+sp]; }
fn rnd()->i32{ let p=(g[G_RNDPOS]+1)&255; g[G_RNDPOS]=p; return g[RNDT+p]; }
fn mrnd()->i32{ let p=(g[G_MRNDPOS]+1)&255; g[G_MRNDPOS]=p; return g[RNDT+p]; }
fn spread(s:u32)->i32{ let a=rnd(); return (a-rnd())<<s; }
fn snd(o:i32,id:i32){ snd_o=o; snd_id=id; }
fn fatal(n:i32){ if(g[G_ERR]==0){ g[G_ERR]=n; } pc=P_HALT; }
fn info(o:i32,f:i32)->i32{ return g[g[o+O_TI]+f]; }
@compute @workgroup_size(1) fn main(){
 pc=g[G_PC];
 sp=g[G_SP]; rv=g[G_RV]; a0=g[G_A0]; a1=g[G_A1]; a2=g[G_A2]; a3=g[G_A3]; a4=g[G_A4]; a5=g[G_A5];
 let budget=g[G_BUDGET]; var run=true; var steps=0;
 loop{
  if(!run||cost>=budget){ break; }
  steps+=1; cost+=1;
  switch(pc){
   /*CASES*/
   default:{ run=false; }
  }
  if(snd_id!=0){ // one place for all sounds: remember source and listener as they are now
   let n=g[G_SNDN]; if(n<SNDQMAX){ g[G_SNDN]=n+1; let q=SNDQ+n*8; let o=snd_o; g[q]=snd_id; g[q+1]=o;
    if(o>=THK){ g[q+2]=g[o+O_X]; g[q+3]=g[o+O_Y]; } else if(o>=SEC&&o<SEC_END){ g[q+2]=g[o+S_SOX]; g[q+3]=g[o+S_SOY]; }
    else if(o>=BTN&&o<BTN_END){ g[q+2]=select(g[o+BTNSZ+B_TIMER],0,o+BTNSZ>=BTN_END); g[q+3]=0; }
    let m=g[PLR+g[G_CONSOLE]*PLSZ+PL_MO]; if(m!=0){ g[q+4]=g[m+O_X]; g[q+5]=g[m+O_Y]; g[q+6]=g[m+O_ANG]; }
    g[q+7]=m; }
   snd_id=0; }
 }
 g[G_PC]=pc; g[G_SP]=sp; g[G_RV]=rv; g[G_A0]=a0; g[G_A1]=a1; g[G_A2]=a2; g[G_A3]=a3; g[G_A4]=a4; g[G_A5]=a5;
 g[G_STEPS]+=steps;
}
