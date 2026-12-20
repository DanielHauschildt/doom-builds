// dev tool: PPM (P6) -> PNG (uncompressed deflate, stored blocks).  No external libraries.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
static uint32_t crct[256];
static void mkcrc(void){for(uint32_t n=0;n<256;n++){uint32_t c=n;for(int k=0;k<8;k++)c=c&1?0xedb88320u^(c>>1):c>>1;crct[n]=c;}}
static uint32_t crc(uint32_t c,const uint8_t*b,size_t n){c^=~0u;while(n--)c=crct[(c^*b++)&255]^(c>>8);return c^~0u;}
static void be32(uint8_t*p,uint32_t v){p[0]=v>>24;p[1]=v>>16;p[2]=v>>8;p[3]=v;}
static void chunk(FILE*o,const char*t,const uint8_t*d,uint32_t n){uint8_t h[8];be32(h,n);memcpy(h+4,t,4);fwrite(h,1,8,o);fwrite(d,1,n,o);
 uint32_t c=crc(0,(const uint8_t*)t,4);c=crc(c,d,n);uint8_t cc[4];be32(cc,c);fwrite(cc,1,4,o);}
int main(int c,char**v){mkcrc();FILE*f=fopen(v[1],"rb");int w,h,mx;if(fscanf(f,"P6 %d %d %d",&w,&h,&mx)!=3)return 1;fgetc(f);
 int sc=c>3?atoi(v[3]):1;int W=w*sc,H=h*sc;uint8_t*img=malloc(w*h*3);if(fread(img,1,w*h*3,f)!=(size_t)(w*h*3))return 1;
 size_t raw=(size_t)H*(W*3+1);uint8_t*r=malloc(raw);for(int y=0;y<H;y++){r[y*(W*3+1)]=0;for(int x=0;x<W;x++)memcpy(r+y*(W*3+1)+1+x*3,img+((y/sc)*w+x/sc)*3,3);}
 size_t nb=(raw+65534)/65535;size_t zn=2+raw+nb*5+4;uint8_t*z=malloc(zn);size_t p=0;z[p++]=0x78;z[p++]=1;
 uint32_t a=1,b=0;for(size_t i=0;i<raw;i++){a=(a+r[i])%65521;b=(b+a)%65521;}
 for(size_t i=0;i<nb;i++){size_t len=raw-i*65535;if(len>65535)len=65535;z[p++]=(i==nb-1);z[p++]=len;z[p++]=len>>8;z[p++]=~len;z[p++]=(~len)>>8;memcpy(z+p,r+i*65535,len);p+=len;}
 be32(z+p,(b<<16)|a);p+=4;FILE*o=fopen(v[2],"wb");fwrite("\x89PNG\r\n\x1a\n",1,8,o);uint8_t ih[13];be32(ih,W);be32(ih+4,H);ih[8]=8;ih[9]=2;ih[10]=0;ih[11]=0;ih[12]=0;
 chunk(o,"IHDR",ih,13);chunk(o,"IDAT",z,p);chunk(o,"IEND",0,0);fclose(o);return 0;}
