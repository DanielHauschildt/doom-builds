// The text of a message, with the parts that are put in.
fn ap(c:i32){ let n=g[G_MSGLEN]; if(n<80){ gbset(HMSG*4+n,c); g[G_MSGLEN]=n+1; } }
fn aptext(t:i32){ for(var i=0;i<tn(t);i++){ ap(gb(ta(t)+i)); } }
fn aphex(v:i32){ var on=false; for(var s=28;s>=0;s-=4){ let d=(v>>u32(s))&15; if(d!=0||on||s==0){ on=true; ap(d+select(48,87,d>9)); } } }
fn putmsg(t:i32){ g[G_MSGLEN]=0; if(t==TX_marked_spot){ aptext(t); ap(32); ap(48+g[G_AMLASTMARK]); return; } let p=PLR+g[G_CONSOLE]*PLSZ; let m=g[p+PL_MO]; var k=0;
 for(var i=0;i<tn(t);i++){ let c=gb(ta(t)+i); if(c==37&&i+1<tn(t)&&(t==TX_turbo||t==TX_cheat_position)){ i+=1; if(t==TX_turbo){ let w=g[G_TURBOWHO]; for(var j=0;j<8;j++){ let q=g[T_TURBON+w*8+j]; if(q!=0){ ap(q); } } } else { aphex(g[m+select(select(O_Y,O_X,k==1),O_ANG,k==0)]); k+=1; } } else { ap(c); } } }
