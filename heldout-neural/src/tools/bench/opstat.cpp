#include "../../src/runtime/nnet.h"
#include <cstdio>
int main(int argc, char** argv) {
  Net net; net.load(argv[1]);
  NBlock& b = net.blocks[2];
  int64_t nnz = 0, ones = 0, onesops = 0, gath = 0, unitsl = 0, smallc = 0;
  for (auto& o : b.ops) if (o.kind == 1) {
    nnz += o.nnz; unitsl += o.n;
    bool allone = true, isg = true;
    for (int64_t j = 0; j < o.nnz; j++) { int64_t v = 0; if (v != 1) allone = false; if (v >= -128 && v < 128) smallc++; }
    for (int64_t i = 0; i < o.n; i++) if (o.rowptr[i+1] - o.rowptr[i] != 1 || o.bias[i] != 0) { isg = false; break; }
    if (allone) { ones += o.nnz; onesops++; if (isg) gath += o.nnz; }
  }
  printf("lin nnz %lld, in all-ones ops %lld (%lld ops), pure gathers %lld, coef in int8 %lld, lin rows %lld\n",
         (long long)nnz, (long long)ones, (long long)onesops, (long long)gath, (long long)smallc, (long long)unitsl);
}
