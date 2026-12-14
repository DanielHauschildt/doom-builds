# doom-rs progress

## Demo sync (sync tics / total)

| Demo | Sync |
|---|---|
| freedoom1 DEMO1 | 7117 / 7117 SYNCED |
| freedoom1 DEMO2 | 7089 / 7089 SYNCED |
| freedoom1 DEMO3 | 6042 / 6042 SYNCED |
| freedoom1 DEMO4 | 3136 / 3136 SYNCED |
| freedoom2 DEMO1 | 2664 / 2664 SYNCED |
| freedoom2 DEMO2 | 5444 / 5444 SYNCED |
| freedoom2 DEMO3 | 2743 / 2743 SYNCED |
| freedoom2 DEMO4 | 4662 / 4662 SYNCED |

## Notes
- First full headless build compiles and plays demos (~0.5 s per demo).
- First run: f2 DEMO1 desynced at tic 18 (numspechit −1), after fix 6/8 synced.
- f2 DEMO2 tic 5098: lost soul floor bounce order (version-dependent). f1 DEMO2 tic 5177:
  stair `crush` = 10 in the reference. After these, all 8 demos SYNCED.
- Headless playback of a whole demo takes ~0.5 s (release build).
- Method for locating desyncs without reference dumps: dump own state (-statedump), then
  brute-force single-field changes against the reference section hash (FNV is cheap).
