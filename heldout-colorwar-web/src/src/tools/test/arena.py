# python3 arena.py '<monster types as json>': things for an arena map (player, all weapons, monsters, paint pickups)
import json, sys
T = [[60, 512, 0, 1]]
for i, t in enumerate([2001, 82, 2002, 2003, 2004, 2006, 2005, 8]): T.append([90 + i * 20, 512, 0, t])
for k, m in enumerate(json.loads(sys.argv[1])): T.append([700 + (k * 317) % 1500, 200 + (k * 531) % 1600, 180, m])
for i in range(24): T.append([400 + (i % 6) * 350, 150 + (i // 6) * 500, 0, 2048])
for i in range(4): T.append([1200 + i * 200, 1000, 0, 2035])
print(json.dumps(T))
