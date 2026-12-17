# Possession test recordings

Made by `tools/possess_bot.py` (closed-loop bot) on test rooms made by `tools/mkmap.py`, for freedoom2.wad, skill 0.

- `poss_<types>.lmp`: room `python3 tools/mkmap.py room.wad MAP01 <types>` (doomednums, comma separated, e.g. `66,3004`).
- `poss_mixed.lmp`, `poss_save.lmp`: room `python3 tools/mkmap.py room.wad` (default monster set). `poss_save` saves a game
  while possessing (slot 0); then `-loadgame 0` continues the possession.

Play: `doom-rs -iwad freedoom2.wad -file room.wad -playdemo tests/variant/poss_mixed.lmp -statehash out.txt`
