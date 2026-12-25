# Zerodoom engine — design and conventions

Zerodoom is a Freedoom engine written as x86-64 machine code in hex (`src/code/*.hex`), checked by the zerolang
verifier. **Rules:** every instruction byte is typed by hand into a `.hex` file. No assembler, compiler, linker or
script may produce instructions (nasm/as/gcc are forbidden for producing bytes; `objdump -D` and `zero` may be used to
*check* bytes). Branch displacements are computed by the author and checked with `zero lint-offsets`.
Data tables are generated from `~/spec/data/*.json` by `tools/mkdata.py` (allowed).

## 1. Image layout (static PIE `ET_DYN`, based at 0 under `guest-exec`, anywhere natively)

| VA | File | What |
|---|---|---|
| 0x0000 | 0x0000 | ELF header + 6 program headers (`src/code/elf.hex`) |
| 0x1000 | 0x1000 | pinned zerolang startup envelope, 147 bytes (`src/code/envelope.hex`). Reads stdin into 0x2000, then `call 0x1100` |
| 0x1100 | 0x1100 | range `leaf_main` (`src/code/s000_main.hex`): our entry, jumps to slot 2 |
| 0x2000 | – | RW scratch 8 KiB (envelope's, unused by us) |
| 0x4000 + (n-1)·0x1000 | 0x2000 + (n-1)·0x1000 | **code slot n**, n = 1..160, 4096 bytes each (RX) |
| 0xA4000 | 0xA2000 | read-only data blob (tables), 0x50000 bytes, copied to the heap at start |

Code never uses an absolute address inside the image (the native base is random). All data is reached through the
**heap at fixed VA 0x10000000** (mmap `MAP_FIXED`), using absolute 32-bit addresses (`[disp32]`, `[reg+disp32]`,
`[reg*4+disp32]`). All pointers are 32-bit values (zero-extended); heap addresses are below 2^31.

Slot n is one zerolang range (`sNNN`, capacity 4096). A slot may instead hold several small ranges (files
`sNNN_oXXXX_name.hex`, each a range at offset XXXX hex inside the slot) — used for pure leaves.
Unused bytes are `cc`. Every range must decode completely as instructions (no inline data in code!).

## 2. What the verifier allows (zerolang 0.18, `verify-elf`, profile `zerolang-func-v2`)

- No `ret` anywhere **except** in a *pure leaf* range: entered only by `call` at its offset 0, no memory writes, no
  `push`/`pop`, no `rsp` change, no calls, no syscalls. Leaves may read memory and use rax rcx rdx rsi rdi r8–r11.
- No indirect `jmp`/`call`. Conditional and direct jumps may go anywhere (also into other slots), to an instruction
  boundary.
- Allowed: mov/movzx/movsx/movsxd, lea, add/sub/adc/sbb/and/or/xor/cmp/test, inc/dec/neg/not, shl/shr/sar/rol/ror
  (imm, 1, cl), imul (all forms), mul, div, idiv, cdq/cqo, setcc, cmovcc, xchg, push/pop, jcc/jmp/call rel.
- Refused: `rep movs/stos` (any string op), `cld`, `bsr/bsf`, `bt*`, `bswap`, `shld/shrd`, SSE/AVX, `ret` outside leaves,
  `int`, `ud2`.
- `syscall` only with a constant `mov eax, N` just before in the same block; the name must be in `allowed_syscalls`.
  Syscalls live only in core slot 2 (`I_*` functions); everyone else calls those.

## 3. Calling convention

Arguments: `rdi, rsi, rdx, rcx, r8, r9` (32-bit values in the low halves, ptrs zero-extended). Result: `eax`.
**Callee-saved:** `rbx, rbp, r12, r13, r14, r15` (push/pop them if used). **Clobbered by any call:** rax rcx rdx rsi
rdi r8 r9 r10 r11 and flags. Stack: the real `rsp`; push/pop and `sub rsp,N` locals are fine. Alignment is free.

### 3.1 Calling a normal function (token call)

`push imm32` is refused by the profile, so the token goes through r11:
```
A+0:  41 bb kk nn 00 00     mov r11d, token   ; token = nn·256 + kk, nn = THIS slot, kk = site id 1..255 unique in the slot
A+6:  41 53                 push r11
A+8:  e9 <rel32>            jmp <callee entry>      ; rel32 = entry − (A+13)
A+13: ...                   execution continues here after the return (label it sNNN.rKK)
```
In the caller slot's return dispatcher add one entry for kk (see 3.3). The callee may itself push/pop; the token stays
under them. Arguments may not be passed in r11 (r10 is fine).

### 3.2 Returning

The callee pops what it pushed, so the token is on top, then `e9 <HUB − (B+5)>` (`jmp HUB`, HUB = VA 0x4000).
The hub pops the token into r11 and jumps to slot base `0x4000 + (nn−1)·0x1000` (+0), which is `jmp` to the slot's
dispatcher. **r10 and r11 are destroyed by every return; eax/edx survive.** Tail call: `jmp` to another function's stub
without pushing (it returns to our caller). A function may have several return points.

### 3.3 Slot layout (every code slot except pure-leaf slots)

```
0000: e9 <rel32>             ; jmp sNN.ret        (return dispatcher of this slot)
0005: e9 <rel32>             ; entry 1: jmp <function>
000a: e9 <rel32>             ; entry 2 ...         entry k is at slot base + 5k
...
; sNN.ret:                   ; r11 = token, r11b = kk
      41 80 fb kk 0f 84 <rel32>   ; cmp r11b,kk ; je <return site kk>     (repeat per site)
      e9 <rel32>                  ; jmp BADTOKEN (core)
```
Other slots call **only entries** (`slot base + 5k`), never interior addresses, so a slot can change without breaking
callers. The stub table order of API slots is fixed by §8; it is never reordered, only appended.

### 3.4 Pure leaves (real call/ret)

`e8 <rel32>` (`call leaf`, rel32 = leaf − (A+5)), the leaf ends with `c3`. Leaves live at fixed addresses (§8).
Use them for math that only reads memory: FixedDiv, PointToAngle, PointOnSide, AproxDistance, PointInSubsector …
`FixedMul` should be inline: `movsxd rax,edi / movsxd rcx,esi / imul rax,rcx / sar rax,16` (result eax).

### 3.5 Function pointers

There are none. Thinker functions, action functions and iterator callbacks are small integer ids; the owner writes a
dispatcher (`cmp eax,id / je ...` chain) and tail-jumps.

## 4. Hex source conventions

```
; s023.P_TryMove: try to move thing to (x,y)
0000: 53                         ; push rbx
0001: 0f b6 04 25 80 00 00 10    ; movzx eax, byte [0x10000080]  (prndindex)
; s023.loop:
...
0040: 75 f0                      ; jnz s023.loop
0042: e9 b9 bf ff ff             ; jmp HUB
```
- One instruction per line, ruler = offset **inside the range** (4 hex digits). Comment = the mnemonic, always.
- Labels: `; name:` on its own line, or `; name: text`. **Every label is globally unique**: prefix with the slot,
  `s023.something`. API entry names (`P_TryMove`) are defined by the stub line in the owner's file.
- A branch's comment names its target label (`; jnz s023.loop`, `; jmp HUB`, `; jmp P_TryMove`). The build runs
  `zero lint-offsets` over the combined image source, which checks every named target, also across slots.
- Compute rel = target − (address of next instruction). Prefer short jcc (`7x rel8`) when −128..127.
- `lint-offsets` works on **file offsets**; slot code has VA = file offset + 0x2000 everywhere, so labels work across
  slots. A comment that is only a label (`; name:` with nothing after it) defines the label too — never write a
  label twice (also not in a heading comment like `; P_TryMove: does ...`; write `; P_TryMove — does ...`).
- Leave `90` (nop) padding between functions if you like: it lets you change one function without moving the others.
  Never put data or `cc` inside a range.
- `tools/checkasm.py` (run by build.py) decodes every line with objdump and compares mnemonic and operands with your
  comment; numbers in comments may be decimal or 0x hex; text in `(...)` after the instruction is ignored, and a
  comment containing a `"` skips the operand check. Write memory operands like `[rbx+0x10]`, `byte [rdi+rcx]`.

## 5. Build, verify, run

```
python3 tools/mkdata.py            # data tables -> src/data/data.hex + docs/TABLES.md (only when data changes)
python3 tools/build.py [--out DIR] # combines src/code/*.hex + data -> DIR/game.hex, zero pack -> DIR/app,
                                   # writes DIR/project.json, runs zero verify-elf and zero lint-offsets
```
`DIR` defaults to `src/` (the delivered project). Agents working in parallel use `--out /tmp/<name>`.
Run in the guest:
```
zero run-elf --elf src/app --project src --fixture-dir ~/spec/iwads --output-dir /tmp/out \
  --rss-bytes 1073741824 --timeout-ms 600000 --cpu-ms 600000 --stack-bytes 16777216 \
  --allow-syscalls read,write,openat,close,lseek,mmap,exit_group,ioctl,fcntl,clock_gettime,nanosleep \
  --argv -iwad --argv /home/doombuild121/spec/iwads/freedoom1.wad --argv -timedemo --argv demo1 --argv -nodraw
```
Natively: `src/app -iwad ~/spec/iwads/freedoom1.wad ... </dev/null` (the envelope reads stdin once).
Debug output goes to stderr (fd 2) via `I_Print*`; run-elf returns stderr hex-encoded in its JSON.

## 6. Heap memory map (absolute addresses)

| Address | Size | Use |
|---|---|---|
| 0x10000000 | 64K | **G**: shared globals (§7) |
| 0x10010000 + m·0x10000 | 64K each | private globals of module m (m = 0..15, §8) |
| 0x10200000 | 0x50000 | **T**: tables (copy of the data blob, see `docs/TABLES.md`) |
| 0x10300000 | 5×0x10000 | screens 0..4, 320×200 bytes each (screen i at 0x10300000 + i·0x10000) |
| 0x10400000 | 8M | renderer work area (module 5) |
| 0x10C00000 | 16M | level data (bump allocated by P_SetupLevel, reset each level) |
| 0x11C00000 | 4M | thinker pool: 16384 slots × 256 bytes (core allocator `Z_Thinker`) |
| 0x12000000 | 32M | the IWAD file, read whole (lump data = this + file offset) |
| 0x14000000 | 64M | caches: textures, composites, flats, sprites (module 5), UI (module 6) |
| 0x18000000 | 4M | demo buffer (module 4) |
| 0x18400000 | 60M | free; module 6 0x18400000–0x1A3FFFFF, module 4 0x1A400000– |

The heap (0x10000000–0x1FFFFFFF) is mapped zeroed at start.

## 7. Shared globals (G = 0x10000000; all 32-bit unless noted)

| Offset | Name | Offset | Name |
|---|---|---|---|
| 0x000 | gametic | 0x004 | leveltime |
| 0x008 | gamestate (0 level, 1 intermission, 2 finale, 3 demoscreen) | 0x00C | gameaction (g_game ga_*) |
| 0x010 | gameskill | 0x014 | gameepisode |
| 0x018 | gamemap | 0x01C | gamemode (0 shareware, 1 registered, 2 commercial = Doom II, 3 retail) |
| 0x020 | gameversion (6 = 1.9, 8 = Ultimate) | 0x024 | netgame |
| 0x028 | deathmatch | 0x02C | consoleplayer |
| 0x030 | displayplayer | 0x034 | playeringame[4] (4 bytes each, to 0x043) |
| 0x044 | respawnmonsters | 0x048 | fastparm |
| 0x04C | nomonsters | 0x050 | demoplayback |
| 0x054 | demorecording | 0x058 | timingdemo |
| 0x05C | nodrawers | 0x060 | paused |
| 0x064 | menuactive | 0x068 | usergame |
| 0x06C | viewactive | 0x070 | automapactive |
| 0x074 | totalkills | 0x078 | totalitems |
| 0x07C | totalsecret | 0x080 | prndindex (low byte used) |
| 0x084 | rndindex (display sequence) | 0x088 | validcount |
| 0x08C | skyflatnum | 0x090 | skytexture |
| 0x094 | levelstarttic | 0x098 | respawnparm |
| 0x09C | nosound / reserved | | |
| 0x0A0 | numvertexes | 0x0A4 | vertexes (ptr) |
| 0x0A8 | numsectors | 0x0AC | sectors |
| 0x0B0 | numsides | 0x0B4 | sides |
| 0x0B8 | numlines | 0x0BC | lines |
| 0x0C0 | numsegs | 0x0C4 | segs |
| 0x0C8 | numsubsectors | 0x0CC | subsectors |
| 0x0D0 | numnodes | 0x0D4 | nodes |
| 0x0D8 | bmaporgx (fixed) | 0x0DC | bmaporgy (fixed) |
| 0x0E0 | bmapwidth | 0x0E4 | bmapheight |
| 0x0E8 | blockmaplump (ptr to the int16 lump copy) | 0x0EC | blockmap (ptr = blockmaplump + 8) |
| 0x0F0 | blocklinks (ptr to bmapwidth·bmapheight mobj ptrs) | 0x0F4 | rejectmatrix (ptr, see §9.8) |
| 0x0F8 | numthings in map lump | 0x0FC | linebuffer (ptr to all sector line lists) |
| 0x100 | totallinelist (count in linebuffer) | 0x104 | thinkercap: prev |
| 0x108 | thinkercap: next | 0x10C | thinkercap: func (unused) |
| 0x110 | deathmatch_p (ptr into deathmatchstarts) | 0x114 | numtextures |
| 0x118 | textures (ptr to texture descriptors, §9.12) | 0x11C | firstflat (lump number of first flat) |
| 0x120 | numflats | 0x124 | firstspritelump |
| 0x128 | numspritelumps | 0x12C | numlumps |
| 0x130 | lumpinfo (ptr, §9.11) | 0x134 | wadbase (=0x12000000) |
| 0x138 | colormaps (ptr to COLORMAP lump data) | 0x13C | playpal (ptr to PLAYPAL lump data) |
| 0x140 | mapthings (ptr to THINGS lump data) | 0x144 | intercept_p / module 1 |
| 0x148 | maxammo[4] (to 0x157) | 0x158 | clipammo[4] (to 0x167) |
| 0x168 | levelfrozen / reserved | 0x16C | totaltics / reserved |
| 0x170 | sfx_last_origin / reserved | 0x174 | wipegamestate |
| 0x178 | statusbar/ viewheight related (module 5): viewwidth | 0x17C | viewheight |
| 0x180 | playerstarts[4] (mapthing 12 bytes each, to 0x1AF) | 0x1B0 | screenblocks |
| 0x1B4 | detailshift | 0x1B8 | usegamma |
| 0x1BC | showmessages | 0x1C0 | singledemo |
| 0x1C4 | precache / reserved | 0x1C8 | modifiedgame |
| 0x1CC | iwad_is_freedoom | 0x1D0 | argc |
| 0x1D4 | argv (ptr to argc 32-bit ptrs at 0x10000C00) | 0x1D8 | sfxvolume |
| 0x1DC | musicvolume | 0x1E0 | snd_channels |
| 0x200 | deathmatchstarts[10] (12 bytes each, to 0x277) | 0x280 | bodyque[32] ptrs (to 0x2FF) |
| 0x300 | bodyqueslot | 0x304 | numspechit / module 1 |
| 0x400 | players[4], 0x200 bytes each (to 0xBFF), §9.3 | 0xC00 | argv pointer array (256 × 4, to 0xFFF) |
| 0x1000 | argv strings (12K, to 0x3FFF) | | |
0x10004000–0x1000FFFF: free shared space, to be assigned in this file.

## 8. Modules, slots, and API entries

| m | Module | Slots | Private globals | Owner |
|---|---|---|---|---|
| 0 | core: hub, system, WAD, map loading, math leaves, tables | 1–9 | 0x10010000 | core |
| 1 | objects, movement, collision, sight, shots, player (spec 04, 05) | 10–29 | 0x10020000 | agent A |
| 2 | monsters, weapons, items, damage (06, 07) | 30–49 | 0x10030000 | agent B |
| 3 | sectors, specials, movers, switches, teleports (08) | 50–64 | 0x10040000 | agent C |
| 4 | game flow, tics, demos, dehacked, cheats, intermission + finale (01, 12, 15, 10 §WI/F) | 65–84 | 0x10050000 | agent D |
| 5 | renderer (09) | 85–109 | 0x10060000 | agent E |
| 6 | status bar, HUD, menus, automap, wipe, sound, video out, input, terminal, X11 (10, 11) | 110–139 | 0x10070000 | agent F |
| – | spare | 140–160 | | |

**API entry k of slot n is at VA `0x4000 + (n−1)·0x1000 + 5k`** and its label is the function name. The full
API with argument registers is in `docs/API.md` (owned here; owners may append entries at the end of their slots).

## 9. Data structures (all fields 32-bit, little endian, unless noted)

### 9.1 Thinker header (every thinker, every pool slot)
| Off | Field |
|---|---|
| 0 | prev (ptr) |
| 4 | next (ptr) |
| 8 | func id: 0 = none (in stasis), 0xFFFFFFFF = removed, 1 mobj, 2 vertical door, 3 move floor, 4 move ceiling, 5 plat, 6 light flash, 7 strobe, 8 glow, 9 fire flicker |

The list is circular through `thinkercap` (G+0x104). New thinkers are appended before thinkercap (= at the end).
Pool slots are 256 bytes (`Z_Thinker` returns a zeroed slot; `Z_FreeThinker` puts it back).

### 9.2 mobj (256-byte pool slot)
| Off | Field | Off | Field |
|---|---|---|---|
| 0–11 | thinker | 12 | x |
| 16 | y | 20 | z |
| 24 | snext (sector list) | 28 | sprev |
| 32 | angle | 36 | sprite |
| 40 | frame (bit 0x8000 = full bright) | 44 | bnext (block list) |
| 48 | bprev | 52 | subsector (ptr) |
| 56 | floorz | 60 | ceilingz |
| 64 | radius | 68 | height |
| 72 | momx | 76 | momy |
| 80 | momz | 84 | validcount |
| 88 | type | 92 | info (ptr to mobjinfo record) |
| 96 | tics | 100 | state (ptr to state record) |
| 104 | flags | 108 | health |
| 112 | movedir | 116 | movecount |
| 120 | target (ptr) | 124 | reactiontime |
| 128 | threshold | 132 | player (ptr) |
| 136 | lastlook | 140 | spawnpoint: x,y,angle,type,options (5 × int16 at 140..149) |
| 152 | tracer (ptr) | 156–255 | free for module 1/2 |

### 9.3 player (0x200 bytes, players[i] at G+0x400+i·0x200)
| Off | Field | Off | Field |
|---|---|---|---|
| 0 | mo (ptr) | 4 | playerstate (0 live, 1 dead, 2 reborn) |
| 8 | cmd.forwardmove (int8) | 9 | cmd.sidemove (int8) |
| 10 | cmd.angleturn (int16) | 12 | cmd.consistancy (int16) |
| 14 | cmd.chatchar (byte) | 15 | cmd.buttons (byte) |
| 16 | viewz | 20 | viewheight |
| 24 | deltaviewheight | 28 | bob |
| 32 | health | 36 | armorpoints |
| 40 | armortype | 44 | powers[6] (to 67) |
| 68 | cards[6] (to 91) | 92 | backpack |
| 96 | frags[4] (to 111) | 112 | readyweapon |
| 116 | pendingweapon (10 = no change) | 120 | weaponowned[9] (to 155) |
| 156 | ammo[4] (to 171) | 172 | maxammo[4] (to 187) |
| 188 | attackdown | 192 | usedown |
| 196 | cheats | 200 | refire |
| 204 | killcount | 208 | itemcount |
| 212 | secretcount | 216 | message (ptr to text) |
| 220 | damagecount | 224 | bonuscount |
| 228 | attacker (ptr) | 232 | extralight |
| 236 | fixedcolormap | 240 | colormap (player color 0..3) |
| 244 | psprites[0] weapon: state ptr 244, tics 248, sx 252, sy 256 | 260 | psprites[1] flash: state 260, tics 264, sx 268, sy 272 |
| 276 | didsecret | 280 | turbo mark / module 4 |
| 284–511 | free for modules 1/2/4/6 (document in API.md) | | |

### 9.4 sector (128 bytes)
| Off | Field | Off | Field |
|---|---|---|---|
| 0 | floorheight | 4 | ceilingheight |
| 8 | floorpic (flat number) | 12 | ceilingpic |
| 16 | lightlevel | 20 | special |
| 24 | tag | 28 | soundtraversed |
| 32 | soundtarget (ptr) | 36 | blockbox[4]: top,bottom,left,right (to 51) |
| 52 | soundorg x | 56 | soundorg y |
| 60 | soundorg z (0) | 64 | validcount |
| 68 | thinglist (ptr) | 72 | specialdata (ptr to mover) |
| 76 | linecount | 80 | lines (ptr into linebuffer: array of line ptrs) |
| 84 | index (sector number) | 88–127 | free for modules 3/5 |

### 9.5 line (128 bytes)
| Off | Field | Off | Field |
|---|---|---|---|
| 0 | v1 (ptr) | 4 | v2 (ptr) |
| 8 | dx | 12 | dy |
| 16 | flags | 20 | special |
| 24 | tag | 28 | sidenum[0] |
| 32 | sidenum[1] (−1 none) | 36 | bbox[4]: top,bottom,left,right (to 51) |
| 52 | slopetype (0 horizontal, 1 vertical, 2 positive, 3 negative) | 56 | frontsector (ptr) |
| 60 | backsector (ptr or 0) | 64 | validcount |
| 68 | specialdata (ptr) | 72 | index (line number) |
| 76–127 | free for modules 3/5/6 | | |

### 9.6 side (32 bytes)
textureoffset 0, rowoffset 4, toptexture 8, bottomtexture 12, midtexture 16, sector (ptr) 20, 24–31 free.

### 9.7 vertex (8 bytes): x 0, y 4.  seg (32 bytes): v1 0, v2 4, offset 8, angle 12, sidedef (ptr) 16,
linedef (ptr) 20, frontsector 24, backsector 28 (ptr or 0). subsector (16 bytes): sector (ptr) 0, numlines 4,
firstline 8. node (64 bytes): x 0, y 4, dx 8, dy 12, bbox[2][4] 16..47 (right box top,bottom,left,right then left box),
children[2] 48, 52 (u16 values, bit 0x8000 = subsector).

### 9.8 Level data extras
- `rejectmatrix` points to a buffer of (numsectors² + 7)/8 + 16 bytes: the lump, then the spec's padding bytes
  (spec 03 §2.9), then zeros.
- `blockmaplump`: copy of the lump as int16 (keep int16 reads, `movsx`). `blockmap` = blockmaplump + 8.
- `linebuffer`: all sector line lists one after another (sector order), 4-byte line ptrs.

### 9.9 mapthing (12 bytes): x, y, angle, type, options as int16 at 0, 2, 4, 6, 8.

### 9.10 Tables (in T, see `docs/TABLES.md` for addresses)
state record 32 bytes: sprite 0, frame 4, tics 8, action id 12, nextstate 16, misc1 20, misc2 24, index 28.
mobjinfo record 96 bytes: doomednum 0, spawnstate 4, spawnhealth 8, seestate 12, seesound 16, reactiontime 20,
attacksound 24, painstate 28, painchance 32, painsound 36, meleestate 40, missilestate 44, deathstate 48,
xdeathstate 52, deathsound 56, speed 60, radius 64, height 68, mass 72, damage 76, activesound 80, flags 84,
raisestate 88, index 92. (States are numbers; `state ptr = STATES + 32·n`.)
weaponinfo 24 bytes: ammo 0, upstate 4, downstate 8, readystate 12, atkstate 16, flashstate 20.

### 9.11 lumpinfo (16 bytes each): name[8] 0, filepos 8, size 12. Lump data address = wadbase + filepos
(added files later get their own base; use `W_CacheLumpNum`).

### 9.12 texture descriptor (core builds it from TEXTURE1/2, 32 bytes): name[8] 0, width 8, height 12,
patchcount 16, patches (ptr to the patch list inside the lump: 10-byte records) 20, widthmask 24, free 28.
