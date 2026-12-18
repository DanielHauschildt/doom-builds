// Executes the layered network produced by src/net/compile.py.
// The network is a fixed sequence of layers: sparse matrix products with bias, elementwise products,
// ReLU, step, and rounding (floor of x / 2^k), plus prefix sums (product with a constant triangular matrix).
// No layer looks at values to decide what to run.
#pragma once
#include <cstdint>
#include <string>
#include <vector>

struct NOp {
  int kind;
  int64_t out, n, nnz, src;
  std::vector<int64_t> rowptr, val, bias;
  std::vector<int32_t> val32;      // the coefficients in the narrowest type that holds them all (less memory traffic)
  std::vector<int16_t> val16;
  std::vector<int8_t> val8;
  int vbits = 64;
  std::vector<int64_t> parts;      // row ranges of about equal work for the threads (big layers only)
  bool par = false;
  std::vector<int32_t> ia, ib;
  std::vector<uint8_t> k;
};
struct NBlock {
  std::string name;
  std::vector<NOp> ops;
  std::vector<int64_t> copies;  // triples src,dst,n
  std::vector<int> seg;         // segments of layers run together (see run_block)
  std::vector<char> segpar;     // segment runs on all threads
};
struct Net {
  int64_t mem_size = 0, state_size = 0;
  std::vector<int64_t> mem, stage;
  std::vector<NBlock> blocks;
  std::vector<std::pair<uint32_t, uint32_t>> prog;
  int64_t layers_run = 0;
  int threads = 1;
  bool load(const std::string& path);
  void run_block(int b);
  void prepare();  // thread partitions and compact coefficients (after loading)
  void run_tic();  // the program: each block its fixed number of times
  int64_t* state() { return mem.data(); }
  void stats(FILE* f);
};
