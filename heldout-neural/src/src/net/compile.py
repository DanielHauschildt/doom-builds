"""Compiler back end: turns traced blocks into a layered network file, and a numpy evaluator for tests.

Network file layout (little endian):
  b'NNET' u32 version
  i64 mem_size, i64 state_size
  u32 nconst ; each: i64 off, i64 n, n*i64 values
  u32 nblocks; each block:
      name(u32 len + bytes), u32 nops, ops..., u32 ncopies, copies (i64 src, i64 dst, i64 n)
  u32 nprog; each: u32 block, u32 repeat
Op encodings:
  1 LIN  : i64 out, i64 nrows, i64 nnz, rowptr[(nrows+1)] i64, col[nnz] i32, val[nnz] i64, bias[nrows] i64
  2 MUL  : i64 out, i64 n, ia[n] i32, ib[n] i32
  3 RELU : i64 out, i64 n, ia[n] i32
  4 STEP : i64 out, i64 n, ia[n] i32
  5 SHR  : i64 out, i64 n, ia[n] i32, k[n] u8
  6 CSUM : i64 out, i64 n, i64 src
"""
import struct
import json
import numpy as np
from . import dsl


class State:
    """Registry of state variables shared by all blocks."""

    def __init__(self):
        self.vars = {}  # name -> (off, n, lo, hi)
        self.size = 0
        self.order = []

    def add(self, name, n, lo=dsl.I32MIN, hi=dsl.I32MAX):
        assert name not in self.vars, name
        self.vars[name] = (self.size, n, lo, hi)
        self.order.append(name)
        self.size += n
        return name

    def bounds(self, name):
        return self.vars[name][2], self.vars[name][3]


class Block:
    def __init__(self, state, name):
        self.state = state
        self.name = name
        self.inputs = {}
        self.outputs = {}
        self.g = dsl.reset_graph()

    def get(self, name):
        if name not in self.inputs:
            off, n, lo, hi = self.state.vars[name]
            nd = dsl.Node('in', n, lo, hi, (name,), name=name)
            self.inputs[name] = dsl.V.of_node(nd)
        return self.inputs[name]

    def set(self, name, v):
        v = dsl.cv(v)
        off, n, lo, hi = self.state.vars[name]
        if v.n != n:
            assert v.n == 1
            v = dsl.bcast(v, n)
        self.outputs[name] = v


def _levels(nodes, live):
    lvl = {}
    for nd in nodes:
        if not live[nd.id]:
            continue
        if nd.op in ('in', 'const'):
            lvl[nd.id] = 0
        elif nd.op == 'lin':
            m = 0
            for t in nd.args[1]:
                m = max(m, lvl[t[0].id])
            lvl[nd.id] = m + 1
        elif nd.op == 'mul':
            lvl[nd.id] = max(lvl[nd.args[0].id], lvl[nd.args[2].id]) + 1
        elif nd.op == 'act':
            lvl[nd.id] = lvl[nd.args[1].id] + 1
        elif nd.op == 'cumsum':
            lvl[nd.id] = lvl[nd.args[0].id] + 1
    return lvl


def _deps(nd):
    if nd.op == 'lin':
        return [t[0] for t in nd.args[1]]
    if nd.op == 'mul':
        return [nd.args[0], nd.args[2]]
    if nd.op == 'act':
        return [nd.args[1]]
    if nd.op == 'cumsum':
        return [nd.args[0]]
    return []


class Compiled:
    pass


def compile_block(blk, const_alloc):
    """Returns ops list (python structures) with absolute addresses; const_alloc(node)->offset."""
    dsl.use_graph(blk.g)
    outs = {}
    for name, v in blk.outputs.items():
        outs[name] = v.nd()
    nodes = blk.g.nodes
    live = np.zeros(len(nodes), bool)
    stack = list(outs.values())
    while stack:
        nd = stack.pop()
        if live[nd.id]:
            continue
        live[nd.id] = True
        stack.extend(_deps(nd))
    lvl = _levels(nodes, live)
    st = blk.state
    addr = {}
    for nd in nodes:
        if not live[nd.id]:
            continue
        if nd.op == 'in':
            addr[nd.id] = st.vars[nd.args[0]][0]
        elif nd.op == 'const':
            addr[nd.id] = const_alloc(nd)
    groups = {}
    for nd in nodes:
        if not live[nd.id] or nd.op in ('in', 'const'):
            continue
        key = (lvl[nd.id], nd.op, nd.args[0] if nd.op == 'act' and nd.args[0] != 'shr' else
               ('shr' if nd.op == 'act' else ''))
        groups.setdefault(key, []).append(nd)
    return nodes, live, lvl, addr, groups, outs


class Program:
    def __init__(self, state, reuse=True):
        self.state = state
        self.reuse = reuse    # reuse the memory of values after their last use (off: every value keeps its place)
        self.blocks = []
        self.prog = []
        self.const_nodes = []
        self.const_size = 0

    def add_block(self, blk):
        self.blocks.append(blk)
        return len(self.blocks) - 1

    def build(self):
        st = self.state
        consts = {}
        const_list = []
        self.cbase = st.size
        cptr = [st.size]

        def const_alloc(nd):
            key = nd.args[0].tobytes()
            if key not in consts:
                consts[key] = cptr[0]
                const_list.append((cptr[0], nd.args[0]))
                cptr[0] += nd.n
            return consts[key]

        cblocks = []
        for blk in self.blocks:
            cblocks.append(compile_block(blk, const_alloc))
        mem = cptr[0]
        scratch = mem
        top_all = mem
        self.const_list = const_list
        out_blocks = []
        self.stats = []
        self.addrs = []
        for blk, (nodes, live, lvl, addr, groups, outs) in zip(self.blocks, cblocks):
            ops = []
            if self.reuse:
                # level of the last use of every value; block outputs live to the end
                last = {}
                for nd in nodes:
                    if not live[nd.id] or nd.op in ('in', 'const'):
                        continue
                    for dnd in _deps(nd):
                        last[dnd.id] = max(last.get(dnd.id, 0), lvl[nd.id])
                for nd in outs.values():
                    last[nd.id] = 1 << 40
                free = []          # (start, size), sorted, merged
                mem = scratch
                pending = []       # (death level, start, size)

                def release(level):
                    nonlocal pending, free
                    keep = []
                    for dl, a0, sz in pending:
                        if dl < level:
                            free.append((a0, sz))
                        else:
                            keep.append((dl, a0, sz))
                    pending = keep
                    free.sort()
                    merged = []
                    for a0, sz in free:
                        if merged and merged[-1][0] + merged[-1][1] == a0:
                            merged[-1] = (merged[-1][0], merged[-1][1] + sz)
                        else:
                            merged.append((a0, sz))
                    free = merged

                def alloc(n):
                    nonlocal mem
                    for i, (a0, sz) in enumerate(free):
                        if sz >= n:
                            if sz == n:
                                free.pop(i)
                            else:
                                free[i] = (a0 + n, sz - n)
                            return a0
                    a0 = mem
                    mem += n
                    return a0
                cur_level = -1
            nlev = max([k[0] for k in groups] + [0])
            stats = {'levels': nlev, 'lin_nnz': 0, 'mul': 0, 'act': 0, 'units': 0, 'ops': 0}
            for key in sorted(groups, key=lambda k: (k[0], k[1], str(k[2]))):
                grp = groups[key]
                n = sum(nd.n for nd in grp)
                if self.reuse:
                    if key[0] != cur_level:
                        release(key[0])
                        cur_level = key[0]
                    base = alloc(n)
                    pending.append((max(last.get(nd.id, 0) for nd in grp), base, n))
                else:
                    base = mem
                    mem += n
                p_ = base
                for nd in grp:
                    addr[nd.id] = p_
                    p_ += nd.n
                stats['units'] += n
                op = key[1]
                if op == 'lin':
                    rowptr = [0]
                    cols = []
                    vals = []
                    biases = []
                    for nd in grp:
                        bias, terms = nd.args
                        # build per-row lists
                        rr = []
                        cc = []
                        vv = []
                        for t in terms:
                            src = t[0]
                            a0 = addr[src.id]
                            if isinstance(t[1], tuple):
                                _, rows, tc, tv = t[1]
                                rr.append(rows)
                                cc.append(tc + a0)
                                vv.append(tv)
                            else:
                                idx, coef = t[1], t[2]
                                m = coef != 0
                                rr.append(np.arange(nd.n)[m])
                                cc.append(idx[m] + a0)
                                vv.append(coef[m])
                        if rr:
                            rr = np.concatenate(rr)
                            cc = np.concatenate(cc)
                            vv = np.concatenate(vv)
                            o = np.argsort(rr, kind='stable')
                            rr, cc, vv = rr[o], cc[o], vv[o]
                            cnt = np.bincount(rr, minlength=nd.n)
                        else:
                            cc = np.zeros(0, np.int64)
                            vv = np.zeros(0, np.int64)
                            cnt = np.zeros(nd.n, np.int64)
                        rowptr.append(np.cumsum(cnt) + (rowptr[-1] if np.isscalar(rowptr[-1]) else rowptr[-1][-1]))
                        cols.append(cc)
                        vals.append(vv)
                        biases.append(bias)
                    rp = np.concatenate([np.zeros(1, np.int64)] + [np.asarray(r, np.int64).reshape(-1) for r in rowptr[1:]])
                    cols = np.concatenate(cols) if cols else np.zeros(0, np.int64)
                    vals = np.concatenate(vals) if vals else np.zeros(0, np.int64)
                    ops.append(('lin', base, n, rp, cols, vals, np.concatenate(biases)))
                    stats['lin_nnz'] += len(cols)
                elif op == 'mul':
                    ia = np.concatenate([nd.args[1] + addr[nd.args[0].id] for nd in grp])
                    ib = np.concatenate([nd.args[3] + addr[nd.args[2].id] for nd in grp])
                    ops.append(('mul', base, n, ia, ib))
                    stats['mul'] += n
                elif op == 'act':
                    fn = key[2]
                    ia = np.concatenate([np.arange(nd.n) + addr[nd.args[1].id] for nd in grp])
                    if fn == 'shr':
                        k = np.concatenate([np.full(nd.n, nd.args[2]) for nd in grp])
                        ops.append(('shr', base, n, ia, k))
                    else:
                        ops.append((fn, base, n, ia))
                    stats['act'] += n
                elif op == 'cumsum':
                    for nd in grp:
                        ops.append(('cumsum', addr[nd.id], nd.n, addr[nd.args[0].id]))
                stats['ops'] += 1
            copies = []
            for name, nd in outs.items():
                off = st.vars[name][0]
                if nd.op == 'in' and nd.args[0] == name:
                    continue
                copies.append((addr[nd.id], off, nd.n))
                # bounds check of declared state range
                lo, hi = st.vars[name][2], st.vars[name][3]
                if nd.lo < lo or nd.hi > hi:
                    print('warning: state %s bounds [%d,%d] exceed declared [%d,%d]' % (name, nd.lo, nd.hi, lo, hi))
            out_blocks.append((blk.name, ops, copies))
            self.addrs.append(addr)
            stats['mem'] = mem - scratch if self.reuse else None
            self.stats.append((blk.name, stats))
            top_all = max(top_all, mem)
        self.mem = top_all
        self.out_blocks = out_blocks

    def write(self, path, prog):
        """prog: list of (block index, repeat)"""
        f = open(path, 'wb')
        w = f.write
        w(b'NNET')
        w(struct.pack('<I', 1))
        w(struct.pack('<qq', self.mem, self.state.size))
        w(struct.pack('<I', len(self.const_list)))
        for off, arr in self.const_list:
            w(struct.pack('<qq', off, len(arr)))
            w(np.asarray(arr, '<i8').tobytes())
        w(struct.pack('<I', len(self.out_blocks)))
        for name, ops, copies in self.out_blocks:
            nb = name.encode()
            w(struct.pack('<I', len(nb)))
            w(nb)
            w(struct.pack('<I', len(ops)))
            for op in ops:
                kind = op[0]
                if kind == 'lin':
                    _, out, n, rp, cols, vals, bias = op
                    w(struct.pack('<Iqqq', 1, out, n, len(cols)))
                    w(np.asarray(rp, '<i8').tobytes())
                    w(np.asarray(cols, '<i4').tobytes())
                    w(np.asarray(vals, '<i8').tobytes())
                    w(np.asarray(bias, '<i8').tobytes())
                elif kind == 'mul':
                    _, out, n, ia, ib = op
                    w(struct.pack('<Iqq', 2, out, n))
                    w(np.asarray(ia, '<i4').tobytes())
                    w(np.asarray(ib, '<i4').tobytes())
                elif kind in ('relu', 'step'):
                    _, out, n, ia = op
                    w(struct.pack('<Iqq', 3 if kind == 'relu' else 4, out, n))
                    w(np.asarray(ia, '<i4').tobytes())
                elif kind == 'shr':
                    _, out, n, ia, k = op
                    w(struct.pack('<Iqq', 5, out, n))
                    w(np.asarray(ia, '<i4').tobytes())
                    w(np.asarray(k, '<u1').tobytes())
                elif kind == 'cumsum':
                    _, out, n, src = op
                    w(struct.pack('<Iqqq', 6, out, n, src))
            w(struct.pack('<I', len(copies)))
            for c in copies:
                w(struct.pack('<qqq', *c))
        w(struct.pack('<I', len(prog)))
        for b, r in prog:
            w(struct.pack('<II', b, r))
        f.close()
        layout = {name: {'off': self.state.vars[name][0], 'n': self.state.vars[name][1]} for name in self.state.order}
        json.dump({'state': layout, 'state_size': self.state.size, 'mem': self.mem,
                   'stats': self.stats, 'prog': prog}, open(path + '.json', 'w'), indent=0)


def run_python(program, statevec, block_index, repeat=1):
    """Reference numpy execution of compiled ops (for testing the runtime)."""
    mem = np.zeros(program.mem, np.int64)
    mem[:len(statevec)] = statevec
    for off, arr in program.const_list:
        mem[off:off + len(arr)] = arr
    name, ops, copies = program.out_blocks[block_index]
    for _ in range(repeat):
        for op in ops:
            k = op[0]
            if k == 'lin':
                _, out, n, rp, cols, vals, bias = op
                prod = vals * mem[cols]
                cs = np.concatenate([[0], np.cumsum(prod)])
                mem[out:out + n] = bias + cs[rp[1:]] - cs[rp[:-1]]
            elif k == 'mul':
                _, out, n, ia, ib = op
                mem[out:out + n] = mem[ia] * mem[ib]
            elif k == 'relu':
                _, out, n, ia = op
                mem[out:out + n] = np.maximum(mem[ia], 0)
            elif k == 'step':
                _, out, n, ia = op
                mem[out:out + n] = (mem[ia] >= 0)
            elif k == 'shr':
                _, out, n, ia, kk = op
                mem[out:out + n] = mem[ia] >> kk
            elif k == 'cumsum':
                _, out, n, src = op
                mem[out:out + n] = np.cumsum(mem[src:src + n])
        LAST_MEM[0] = mem.copy()
        staged = [(dst, mem[src:src + n].copy()) for src, dst, n in copies]
        for dst, vals in staged:
            mem[dst:dst + len(vals)] = vals
    return mem[:len(statevec)].copy()


LAST_MEM = [None]
