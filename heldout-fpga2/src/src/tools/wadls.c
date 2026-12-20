// dev tool: list WAD lumps (inspection only)
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
int main(int c,char**v){FILE*f=fopen(v[1],"rb");fseek(f,0,2);long n=ftell(f);fseek(f,0,0);
unsigned char*b=malloc(n);fread(b,1,n,f);int32_t nl=*(int32_t*)(b+4),off=*(int32_t*)(b+8);
printf("lumps %d diroff %d (mod4=%d)\n",nl,off,off&3);
for(int i=0;i<nl;i++){unsigned char*e=b+off+16*i;char nm[9]={0};memcpy(nm,e+8,8);int32_t o=*(int32_t*)e,l=*(int32_t*)(e+4);
 if(c>2&&!strstr(nm,v[2]))continue;printf("%5d %-8s off %9d len %7d%s",i,nm,o,l,(o&3)?" UNALIGNED":"");
 if(!strncmp(nm,"DEMO",4)){printf(" hdr:");for(int k=0;k<13;k++)printf(" %d",b[o+k]);printf(" tics=%d",(l-14)/4);}
 printf("\n");}}
