# python3 lmp.py <out.lmp> <skill 0-4> <episode> <map> "<n>:<forward>,<side>,<turn>,<buttons> ..."   (turn is the high byte)
import sys
o = bytearray([109, int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), 0, 0, 0, 0, 0, 1, 0, 0, 0])
for part in sys.argv[5].split():
    n, c = part.split(':'); f, s, t, b = [int(x) & 255 for x in c.split(',')]; o += bytes([f, s, t, b]) * int(n)
open(sys.argv[1], 'wb').write(bytes(o) + b'\x80')
