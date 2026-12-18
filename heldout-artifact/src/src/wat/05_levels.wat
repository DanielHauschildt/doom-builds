;; ===== 05_levels: the four hand-made levels (32 x 22 grids) and their headers =====
;; legend: walls # (level default) B brick K basalt C crystal T timbered M moss P plate Q rock
;;   D door, r/b/g red/blue/gold gate, X brazier shrine (exit), S secret wall, . floor , planks ~ water = lava : moss % grate $ secret floor
;;   @ start, z gloomling, s spitter, m ash moth, W slag warden
;;   + moss, H heart, e embers, h shards, c core, 1/2/3 keys, a plate, 4 cannon, 5 lance, o oil
;;   L lantern, i stalagmite, u cart, R lit brazier, n bones, y crystals
(data (i32.const 0x8400)
  "################################"
  "#.....#.........L..........#...#"
  "#.@...#....................#.+.#"
  "#.....D.......z.....z......D...#"
  "#..L..#....................#...#"
  "#.....#....i........i......##D##"
  "###D###....................#...#"
  "#.....#######D######D#######.z.#"
  "#..e..#.........#..........#...#"
  "#.....#..z......#....h.....#...#"
  "#..+..#.........#.....z....#.L.#"
  "#.....D....L....#..........D...#"
  "##D####.........#..L.......#...#"
  "#.....#.........###D########...#"
  "#..z..######..........##########"
  "#.....#................#.......#"
  "#..L..#...i.......i....#...L...#"
  "#.....#.......1........r.......#"
  "#.....#................#.......#"
  "#..o..#....L......z....#...R...#"
  "#.....#................#..z....#"
  "#######################BBBXBBBB#"
)
(data (i32.const 0x8800)
  "################################"
  "#~~~~~~~#.......#......#.......#"
  "#~~@~~~~#...s...#..h...S$$$+$$$#"
  "#~~~~~~~D.......D......#$$$$$$$#"
  "#~~~~~~~#.......#..z...#########"
  "#~~L~~~~#...L...#......#.......#"
  "#~~~~~~~####D####..L...D...s...#"
  "####,####.......#......#.......#"
  "#,,,,,,,#.z...z.#......#.......#"
  "#,,4,,,,#.......#####D##.......#"
  "#,,,,,,,D.......#..........#####"
  "#,,,,,,,#...i...#...~~~~...#~~~#"
  "#####D###.......#...~~~~...#~1~#"
  "#.......#...s...#...~~~~...b~~~#"
  "#..z....#.......#...~~~~.s.#~~~#"
  "#.......D..L....D..........#####"
  "#...+...#.......#....L.....#...#"
  "#.......#####2###...i......#.R.#"
  "#.e.....#,,,,,,,#..........r...#"
  "#....z..#,,,s,,,#.....z....#...#"
  "#.......#,,,,,,,#.........e#...#"
  "############################X###"
)
(data (i32.const 0x8C00)
  "CCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC"
  "C.....C........C......C........C"
  "C.@...C...m....D..y...C...==...C"
  "C.....D........C......C..==3=..C"
  "C..L..C..y..y..C..m...C...==...C"
  "C.....C........C......D........C"
  "CCDCCCCCCCDCCCCCCCCDCCC.....m..C"
  "C....C.........C......CCCCDCCCCC"
  "C.5..C..==.....C..z...C........C"
  "C....D..==..m..C......C..c..y..C"
  "C....C.........D......C........C"
  "CCCCCC....i....C..y...CCCCCCCCCC"
  "C.....C........CCCCDCCC........C"
  "C..e..D..=====.........D...m...C"
  "C.....C..=====...L.....C.......C"
  "C..+..C........z.......C..H....C"
  "C.....CCCCCCCCCCCCCgCCCCCCCCCCCC"
  "C.......C.....C....=...C.......C"
  "C..m....S$$$$$C..===...D...R...C"
  "C.......C$$c$$C...=....C.......C"
  "C...H...C$$$$$C.....m..C.......C"
  "CCCCCCCCCCCCCCCCCCCCCCCCCCCXCCCC"
)
(data (i32.const 0x9000)
  "KKKKKKKKKKKKKKKKKXKKKKKKKKKKKKKK"
  "K.......K=====.......=====K....K"
  "K.@.....K=====...W...=====K..H.K"
  "K.......K==.............==K....K"
  "K...L...K==..R.......R..==K.c..K"
  "K.......K==.............==KKbKKK"
  "KKKDKKKKK======KKgKK======K....K"
  "K.....K.KKKKKKK.....KKKKKKK..s.K"
  "K..s..K........c...c....m..D...K"
  "K..1..D..L.......i.........K...K"
  "K.....K.......z..H..z......KKKKK"
  "KKKKKKK..........L.........K...K"
  "K..h..K.KKKKKKKKKKKKKKKK...D.2.K"
  "K.....D.K..........W..K....K...K"
  "K.c...KaK.............K..m.KKKKK"
  "K.....K.K..===...===..K.......=K"
  "K..m..K.K..===...===..K..z...==K"
  "K.....K.r.............K..e...==K"
  "K..H..K.K.....3.......Kz.....==K"
  "K.....K.KKKKKKKKKKKKKKK..i...==K"
  "K.......................z....==K"
  "KKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKK"
  ""
)
;; level headers at 0x8000, 48 bytes each (level 1..4 at 0x8000 + (n-1)*48):
;; +0 rows ptr, +4 w, +8 h, +12 name ptr, +16 base light (0 bright..31 dark), +20 default wall texture,
;; +24 default floor flat, +28 default ceiling flat, +32 music track, +36 start direction (0 E, 1 S, 2 W, 3 N), +40 intro text ptr
(data (i32.const 0x8000)
  "\00\84\00\00" "\20\00\00\00" "\16\00\00\00" "\00\94\00\00" "\0d\00\00\00" "\00\00\00\00" "\10\00\00\00" "\11\00\00\00" "\01\00\00\00" "\00\00\00\00" "\00\96\00\00" "\00\00\00\00"
  "\00\88\00\00" "\20\00\00\00" "\16\00\00\00" "\20\94\00\00" "\0e\00\00\00" "\0a\00\00\00" "\10\00\00\00" "\1a\00\00\00" "\01\00\00\00" "\01\00\00\00" "\00\97\00\00" "\00\00\00\00"
  "\00\8c\00\00" "\20\00\00\00" "\16\00\00\00" "\40\94\00\00" "\0f\00\00\00" "\03\00\00\00" "\18\00\00\00" "\11\00\00\00" "\02\00\00\00" "\00\00\00\00" "\00\98\00\00" "\00\00\00\00"
  "\00\90\00\00" "\20\00\00\00" "\16\00\00\00" "\60\94\00\00" "\0e\00\00\00" "\02\00\00\00" "\10\00\00\00" "\11\00\00\00" "\02\00\00\00" "\00\00\00\00" "\00\99\00\00" "\00\00\00\00")
(data (i32.const 0x9400) "THE LAMP GALLERY\00")
(data (i32.const 0x9420) "THE FLOODED DRIFTS\00")
(data (i32.const 0x9440) "THE CRYSTAL THROAT\00")
(data (i32.const 0x9460) "THE SLAG HEART\00")
(data (i32.const 0x9600) "THE FIRST BRAZIER BURNS IN THE\nOLD LAMP GALLERY. FIND THE RED\nEMBER KEY AND RELIGHT IT.\00")
(data (i32.const 0x9700) "THE LOWER DRIFTS HAVE FLOODED.\nSPITTERS ROOT IN THE DAMP.\nTWO KEYS GUARD THE SECOND FIRE.\00")
(data (i32.const 0x9800) "CRYSTAL VEINS HUM WITH HEAT.\nASH MOTHS NEST IN THE THROAT.\nMIND THE LAVA.\00")
(data (i32.const 0x9900) "THE HEART OF THE MOUNTAIN.\nTHE SLAG WARDENS KEEP THE LAST\nBRAZIER. RELIGHT IT AND SEAL\nTHE DEEP FOREVER.\00")
