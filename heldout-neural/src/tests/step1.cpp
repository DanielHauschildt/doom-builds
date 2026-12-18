// runs one block of a network once on a state file and writes the resulting state
#include "../src/runtime/nnet.h"
#include <cstdio>
#include <cstdlib>
int main(int argc, char** argv) {
  if (argc < 5) { fprintf(stderr, "usage: step1 net.nnet block in.state out.state\n"); return 2; }
  Net n;
  if (!n.load(argv[1])) { fprintf(stderr, "load failed\n"); return 1; }
  FILE* f = fopen(argv[3], "rb");
  if (!f || fread(n.state(), 8, n.state_size, f) != (size_t)n.state_size) { fprintf(stderr, "bad state\n"); return 1; }
  fclose(f);
  n.run_block(atoi(argv[2]));
  f = fopen(argv[4], "wb"); fwrite(n.state(), 8, n.state_size, f); fclose(f);
  return 0;
}
