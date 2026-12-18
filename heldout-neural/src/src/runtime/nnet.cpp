#include "nnet.h"

static int64_t PAR_MIN = 1024;  // layers smaller than this run on one thread (env NNET_PAR_MIN)
#include <omp.h>
#include <cstdio>
#include <cstring>
#include <cstdlib>

template <class T> static void rd(FILE* f, T* p, size_t n) {
  if (n && fread(p, sizeof(T), n, f) != n) { fprintf(stderr, "network file truncated\n"); exit(1); }
}
template <class T> static T rd1(FILE* f) { T v; rd(f, &v, 1); return v; }

bool Net::load(const std::string& path) {
  FILE* f = fopen(path.c_str(), "rb");
  if (!f) return false;
  char magic[4]; rd(f, magic, 4);
  if (memcmp(magic, "NNET", 4)) { fclose(f); return false; }
  rd1<uint32_t>(f);
  mem_size = rd1<int64_t>(f); state_size = rd1<int64_t>(f);
  mem.assign(mem_size, 0);
  uint32_t nc = rd1<uint32_t>(f);
  for (uint32_t i = 0; i < nc; i++) {
    int64_t off = rd1<int64_t>(f), n = rd1<int64_t>(f);
    rd(f, &mem[off], n);
  }
  uint32_t nb = rd1<uint32_t>(f);
  blocks.resize(nb);
  for (auto& b : blocks) {
    uint32_t l = rd1<uint32_t>(f); b.name.resize(l); rd(f, &b.name[0], l);
    uint32_t no = rd1<uint32_t>(f); b.ops.resize(no);
    for (auto& o : b.ops) {
      o.kind = rd1<uint32_t>(f);
      o.out = rd1<int64_t>(f); o.n = rd1<int64_t>(f);
      switch (o.kind) {
        case 1:
          o.nnz = rd1<int64_t>(f);
          o.rowptr.resize(o.n + 1); rd(f, o.rowptr.data(), o.n + 1);
          o.ia.resize(o.nnz); rd(f, o.ia.data(), o.nnz);
          o.val.resize(o.nnz); rd(f, o.val.data(), o.nnz);
          o.bias.resize(o.n); rd(f, o.bias.data(), o.n);
          break;
        case 2:
          o.ia.resize(o.n); rd(f, o.ia.data(), o.n);
          o.ib.resize(o.n); rd(f, o.ib.data(), o.n);
          break;
        case 3: case 4:
          o.ia.resize(o.n); rd(f, o.ia.data(), o.n);
          break;
        case 5:
          o.ia.resize(o.n); rd(f, o.ia.data(), o.n);
          o.k.resize(o.n); rd(f, o.k.data(), o.n);
          break;
        case 6:
          o.src = rd1<int64_t>(f);
          break;
        default: fprintf(stderr, "bad op %d\n", o.kind); exit(1);
      }
    }
    uint32_t ncp = rd1<uint32_t>(f);
    b.copies.resize(ncp * 3); rd(f, b.copies.data(), ncp * 3);
  }
  prepare();
  uint32_t np = rd1<uint32_t>(f);
  prog.resize(np);
  for (auto& p : prog) { p.first = rd1<uint32_t>(f); p.second = rd1<uint32_t>(f); }
  fclose(f);
  return true;
}

void Net::prepare() {
  threads = omp_get_max_threads();
  if (getenv("NNET_PAR_MIN")) PAR_MIN = atoll(getenv("NNET_PAR_MIN"));
  for (auto& b : blocks) {
    for (auto& o : b.ops) {
      int64_t work = o.n + (o.kind == 1 ? o.nnz : 0);
      o.par = work > PAR_MIN && threads > 1 && o.kind != 6;
      if (o.kind == 1) {
        int64_t lo = 0, hi = 0;
        for (int64_t v : o.val) { lo = v < lo ? v : lo; hi = v > hi ? v : hi; }
        if (lo >= INT8_MIN && hi <= INT8_MAX) { o.vbits = 8; o.val8.assign(o.val.begin(), o.val.end()); }
        else if (lo >= INT16_MIN && hi <= INT16_MAX) { o.vbits = 16; o.val16.assign(o.val.begin(), o.val.end()); }
        else if (lo >= INT32_MIN && hi <= INT32_MAX) { o.vbits = 32; o.val32.assign(o.val.begin(), o.val.end()); }
        if (o.vbits != 64) { o.val.clear(); o.val.shrink_to_fit(); }
      }
      if (o.par) {
        // row ranges of about equal work (rows + nonzeros), one per thread
        o.parts.assign(threads + 1, o.n);
        o.parts[0] = 0;
        int64_t acc = 0, t = 1;
        for (int64_t i = 0; i < o.n && t < threads; i++) {
          acc += 1 + (o.kind == 1 ? o.rowptr[i + 1] - o.rowptr[i] : 0);
          while (t < threads && acc * threads >= work * t) o.parts[t++] = i + 1;
        }
      }
    }
    // level of each layer: one more than the latest layer whose output it reads (the file lists layers by level)
    std::vector<int> wl(mem_size, 0);
    std::vector<int> lvl(b.ops.size());
    for (size_t k = 0; k < b.ops.size(); k++) {
      const NOp& o = b.ops[k];
      int l = 0;
      auto see = [&](int64_t a) { if (wl[a] > l) l = wl[a]; };
      switch (o.kind) {
        case 1: for (int32_t a : o.ia) see(a); break;
        case 2: for (int64_t i = 0; i < o.n; i++) { see(o.ia[i]); see(o.ib[i]); } break;
        case 3: case 4: case 5: for (int32_t a : o.ia) see(a); break;
        case 6: for (int64_t i = 0; i < o.n; i++) see(o.src + i); break;
      }
      lvl[k] = l + 1;
      for (int64_t i = 0; i < o.n; i++) wl[o.out + i] = l + 1;
    }
    // segments: all layers of a level with a big layer (run in parallel, one barrier), or a run of levels
    // with small layers only (one thread)
    b.seg.clear();
    b.segpar.clear();
    size_t k = 0;
    while (k < b.ops.size()) {
      size_t e = k;
      bool par = false;
      while (e < b.ops.size() && lvl[e] == lvl[k]) { par = par || b.ops[e].par; e++; }
      if (!par && !b.seg.empty() && !b.segpar.back()) { k = e; continue; }  // extend the serial run
      b.seg.push_back((int)k);
      b.segpar.push_back(par);
      k = e;
    }
    b.seg.push_back((int)b.ops.size());
    // (a serial run is closed by the next parallel level automatically)
  }
}

template <class TV>
static inline void lin_rows(int64_t* __restrict m, int64_t* __restrict out, const int64_t* rp, const int32_t* col,
                            const TV* val, const int64_t* bias, int64_t a, int64_t b) {
  for (int64_t i = a; i < b; i++) {
    int64_t s = bias[i];
    for (int64_t j = rp[i]; j < rp[i + 1]; j++) s += (int64_t)val[j] * m[col[j]];
    out[i] = s;
  }
}

// rows [a, b) of one layer
static void exec_range(int64_t* __restrict m, const NOp& o, int64_t a, int64_t b) {
  int64_t* __restrict out = m + o.out;
  switch (o.kind) {
    case 1: {
      const int64_t* rp = o.rowptr.data();
      const int32_t* col = o.ia.data();
      const int64_t* bias = o.bias.data();
      switch (o.vbits) {
        case 8: lin_rows(m, out, rp, col, o.val8.data(), bias, a, b); break;
        case 16: lin_rows(m, out, rp, col, o.val16.data(), bias, a, b); break;
        case 32: lin_rows(m, out, rp, col, o.val32.data(), bias, a, b); break;
        default: lin_rows(m, out, rp, col, o.val.data(), bias, a, b);
      }
      break;
    }
    case 2: {
      const int32_t* x = o.ia.data(); const int32_t* y = o.ib.data();
      for (int64_t i = a; i < b; i++) out[i] = m[x[i]] * m[y[i]];
      break;
    }
    case 3: {
      const int32_t* x = o.ia.data();
      for (int64_t i = a; i < b; i++) { int64_t v = m[x[i]]; out[i] = v > 0 ? v : 0; }
      break;
    }
    case 4: {
      const int32_t* x = o.ia.data();
      for (int64_t i = a; i < b; i++) out[i] = m[x[i]] >= 0;
      break;
    }
    case 5: {
      const int32_t* x = o.ia.data(); const uint8_t* k = o.k.data();
      for (int64_t i = a; i < b; i++) out[i] = m[x[i]] >> k[i];
      break;
    }
    case 6: {  // prefix sum (one thread)
      int64_t s = 0; const int64_t* src = m + o.src;
      for (int64_t i = 0; i < o.n; i++) { s += src[i]; out[i] = s; }
      break;
    }
  }
}

void Net::run_block(int bi) {
  NBlock& b = blocks[bi];
  int64_t* __restrict m = mem.data();
  const int nseg = (int)b.seg.size() - 1;
  if (threads <= 1 || nseg <= 0) {
    for (const NOp& o : b.ops) exec_range(m, o, 0, o.n);
  } else {
    // one team for the whole block: runs of small layers on one thread, big layers split over all threads
#pragma omp parallel num_threads(threads)
    {
      const int t = omp_get_thread_num();
      for (int sgi = 0; sgi < nseg; sgi++) {
        const int k0 = b.seg[sgi], k1 = b.seg[sgi + 1];
        if (!b.segpar[sgi]) {
          if (t == 0)
            for (int k = k0; k < k1; k++) exec_range(m, b.ops[k], 0, b.ops[k].n);
        } else {
          // one level: big layers split over the threads, small ones handed out round robin
          int rr = 0;
          for (int k = k0; k < k1; k++) {
            const NOp& o = b.ops[k];
            if (o.par) exec_range(m, o, o.parts[t], o.parts[t + 1]);
            else if ((rr++ % threads) == t) exec_range(m, o, 0, o.n);
          }
        }
#pragma omp barrier
      }
    }
  }
  layers_run += b.ops.size();
  // recurrent connection: block outputs become the next state
  size_t nc = b.copies.size() / 3;
  size_t tot = 0;
  for (size_t i = 0; i < nc; i++) tot += b.copies[3 * i + 2];
  if (stage.size() < tot) stage.resize(tot);
  size_t p = 0;
  for (size_t i = 0; i < nc; i++) {
    memcpy(&stage[p], m + b.copies[3 * i], b.copies[3 * i + 2] * 8);
    p += b.copies[3 * i + 2];
  }
  p = 0;
  for (size_t i = 0; i < nc; i++) {
    memcpy(m + b.copies[3 * i + 1], &stage[p], b.copies[3 * i + 2] * 8);
    p += b.copies[3 * i + 2];
  }
}

void Net::run_tic() {
  for (auto& p : prog)
    for (uint32_t r = 0; r < p.second; r++) run_block(p.first);
}

void Net::stats(FILE* f) {
  for (auto& b : blocks) {
    int64_t nnz = 0, units = 0;
    for (auto& o : b.ops) { nnz += o.kind == 1 ? o.nnz : 0; units += o.n; }
    fprintf(f, "block %s: %zu layer ops, %lld units, %lld matrix weights\n", b.name.c_str(), b.ops.size(),
            (long long)units, (long long)nnz);
  }
}
