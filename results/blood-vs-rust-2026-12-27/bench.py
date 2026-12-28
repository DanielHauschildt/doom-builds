#!/usr/bin/env python3
"""CPU time of all 8 recordings with every picture drawn: bench.py <IWAD folder> <output folder of build.sh> <4 idle CPU numbers>

Four lanes run side by side, each on its own CPU with two recordings. In a lane the programs take turns, in changing order, 6 rounds.
Prints the sum over the 8 recordings of the best and of the median run (user + system seconds)."""
import collections, os, statistics, subprocess, sys, threading

iwads, out = map(os.path.abspath, sys.argv[1:3])
cpus = [int(c) for c in sys.argv[3:]]
assert len(cpus) == 4, __doc__
programs = ["blood", "rust", "rust-avx2", "rust-checks", "rust-both"]
lanes = [[(1, 1), (2, 3)], [(1, 2), (2, 1)], [(1, 3), (2, 4)], [(1, 4), (2, 2)]]
times, failed = collections.defaultdict(list), []


def run(program, wad, demo, cpu):
    process = subprocess.Popen(["taskset", "-c", str(cpu), f"{out}/{program}", "-iwad", f"{iwads}/freedoom{wad}.wad", "-timedemo", f"demo{demo}"],
                               cwd=f"{out}/run", stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    _, status, usage = os.wait4(process.pid, 0)
    process.returncode = status
    if status:
        failed.append((program, wad, demo, status))
    times[program, wad, demo].append(usage.ru_utime + usage.ru_stime)


def lane(recordings, cpu):
    for turn in range(6):
        for wad, demo in recordings:
            k = (turn + demo) % len(programs)
            order = programs[k:] + programs[:k]
            for program in order if turn % 2 else order[::-1]:
                run(program, wad, demo, cpu)


threads = [threading.Thread(target=lane, args=a) for a in zip(lanes, cpus)]
for t in threads: t.start()
for t in threads: t.join()
total = lambda f, p: sum(f(v) for (q, _, _), v in times.items() if q == p)
blood = total(min, "blood")
for p in programs:
    print(f"{p:12} best {total(min, p):.2f} s   median {total(statistics.median, p):.2f} s   Blood needs {100 * (blood / total(min, p) - 1):+.0f} %")
if failed:
    sys.exit(f"failed runs: {failed}")
