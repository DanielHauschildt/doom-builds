#include "../src/runtime/nnet.h"
#include <cstdio>
#include <vector>
#include <chrono>
int main(int argc,char**argv){ Net n; if(!n.load(argv[1])){printf("load fail\n");return 1;}
 FILE*f=fopen(argv[2],"rb"); fread(n.mem.data(),8,n.state_size,f); fclose(f);
 auto t0=std::chrono::steady_clock::now(); n.run_tic(); auto t1=std::chrono::steady_clock::now();
 f=fopen(argv[3],"wb"); fwrite(n.mem.data(),8,n.state_size,f); fclose(f);
 printf("%.3f ms\n", std::chrono::duration<double>(t1-t0).count()*1e3); n.stats(stdout);}
