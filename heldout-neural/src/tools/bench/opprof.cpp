// times each op of the step block over repeated runs on a dumped state
#include "../../src/runtime/nnet.h"
#include <chrono>
#include <cstdio>
#include <algorithm>
#include <omp.h>
int main(int argc, char** argv) {
  Net net; net.load(argv[1]);
  int bi = atoi(argv[2]);
  FILE* f = fopen(argv[3], "rb"); fread(net.state(), 8, net.state_size, f); fclose(f);
  int reps = 20;
  auto t0 = std::chrono::steady_clock::now();
  for (int r = 0; r < reps; r++) net.run_block(bi);
  double tot = std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count() / reps;
  printf("block %d: %.3f ms per run, %zu ops, threads %d\n", bi, tot * 1e3, net.blocks[bi].ops.size(), omp_get_max_threads());
  // time per op: run single ops repeatedly
  net.blocks.reserve(net.blocks.size() + 2); NBlock& b = net.blocks[bi];
  std::vector<std::pair<double, int>> t;
  double sum = 0; int64_t small = 0; double tsmall = 0;
  for (size_t i = 0; i < b.ops.size(); i++) {
    NBlock one; one.ops = {b.ops[i]};
    net.blocks.push_back(one);
    auto a = std::chrono::steady_clock::now();
    for (int r = 0; r < 5; r++) net.run_block(net.blocks.size() - 1);
    double dt = std::chrono::duration<double>(std::chrono::steady_clock::now() - a).count() / 5;
    net.blocks.pop_back();
    t.push_back({dt, (int)i}); sum += dt;
    if (b.ops[i].n + b.ops[i].nnz < 65536) { small++; tsmall += dt; }
  }
  std::sort(t.rbegin(), t.rend());
  printf("sum of op times %.3f ms; %lld small ops take %.3f ms\n", sum * 1e3, (long long)small, tsmall * 1e3);
  for (int i = 0; i < 25; i++) { auto& o = b.ops[t[i].second];
    printf("op %5d kind %d n %9lld nnz %9lld  %.3f ms\n", t[i].second, o.kind, (long long)o.n, (long long)o.nnz, t[i].first * 1e3); }
}
