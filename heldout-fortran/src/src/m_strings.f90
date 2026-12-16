! English UI strings (spec chapter 10, appendix A)
module m_strings
  implicit none
  character, parameter :: nl = achar(10)
  integer, parameter :: NUMSTRINGS = 281
  integer, parameter :: str_D_DEVSTR = 1
  integer, parameter :: str_D_CDROM = 2
  integer, parameter :: str_PRESSKEY = 3
  integer, parameter :: str_PRESSYN = 4
  integer, parameter :: str_QUITMSG = 5
  integer, parameter :: str_LOADNET = 6
  integer, parameter :: str_QLOADNET = 7
  integer, parameter :: str_QSAVESPOT = 8
  integer, parameter :: str_SAVEDEAD = 9
  integer, parameter :: str_QSPROMPT = 10
  integer, parameter :: str_QLPROMPT = 11
  integer, parameter :: str_NEWGAME = 12
  integer, parameter :: str_NIGHTMARE = 13
  integer, parameter :: str_SWSTRING = 14
  integer, parameter :: str_MSGOFF = 15
  integer, parameter :: str_MSGON = 16
  integer, parameter :: str_NETEND = 17
  integer, parameter :: str_ENDGAME = 18
  integer, parameter :: str_DOSY = 19
  integer, parameter :: str_DETAILHI = 20
  integer, parameter :: str_DETAILLO = 21
  integer, parameter :: str_GAMMALVL0 = 22
  integer, parameter :: str_GAMMALVL1 = 23
  integer, parameter :: str_GAMMALVL2 = 24
  integer, parameter :: str_GAMMALVL3 = 25
  integer, parameter :: str_GAMMALVL4 = 26
  integer, parameter :: str_EMPTYSTRING = 27
  integer, parameter :: str_GOTARMOR = 28
  integer, parameter :: str_GOTMEGA = 29
  integer, parameter :: str_GOTHTHBONUS = 30
  integer, parameter :: str_GOTARMBONUS = 31
  integer, parameter :: str_GOTSTIM = 32
  integer, parameter :: str_GOTMEDINEED = 33
  integer, parameter :: str_GOTMEDIKIT = 34
  integer, parameter :: str_GOTSUPER = 35
  integer, parameter :: str_GOTBLUECARD = 36
  integer, parameter :: str_GOTYELWCARD = 37
  integer, parameter :: str_GOTREDCARD = 38
  integer, parameter :: str_GOTBLUESKUL = 39
  integer, parameter :: str_GOTYELWSKUL = 40
  integer, parameter :: str_GOTREDSKULL = 41
  integer, parameter :: str_GOTINVUL = 42
  integer, parameter :: str_GOTBERSERK = 43
  integer, parameter :: str_GOTINVIS = 44
  integer, parameter :: str_GOTSUIT = 45
  integer, parameter :: str_GOTMAP = 46
  integer, parameter :: str_GOTVISOR = 47
  integer, parameter :: str_GOTMSPHERE = 48
  integer, parameter :: str_GOTCLIP = 49
  integer, parameter :: str_GOTCLIPBOX = 50
  integer, parameter :: str_GOTROCKET = 51
  integer, parameter :: str_GOTROCKBOX = 52
  integer, parameter :: str_GOTCELL = 53
  integer, parameter :: str_GOTCELLBOX = 54
  integer, parameter :: str_GOTSHELLS = 55
  integer, parameter :: str_GOTSHELLBOX = 56
  integer, parameter :: str_GOTBACKPACK = 57
  integer, parameter :: str_GOTBFG9000 = 58
  integer, parameter :: str_GOTCHAINGUN = 59
  integer, parameter :: str_GOTCHAINSAW = 60
  integer, parameter :: str_GOTLAUNCHER = 61
  integer, parameter :: str_GOTPLASMA = 62
  integer, parameter :: str_GOTSHOTGUN = 63
  integer, parameter :: str_GOTSHOTGUN2 = 64
  integer, parameter :: str_PD_BLUEO = 65
  integer, parameter :: str_PD_REDO = 66
  integer, parameter :: str_PD_YELLOWO = 67
  integer, parameter :: str_PD_BLUEK = 68
  integer, parameter :: str_PD_REDK = 69
  integer, parameter :: str_PD_YELLOWK = 70
  integer, parameter :: str_GGSAVED = 71
  integer, parameter :: str_HUSTR_MSGU = 72
  integer, parameter :: str_HUSTR_E1M1 = 73
  integer, parameter :: str_HUSTR_E1M2 = 74
  integer, parameter :: str_HUSTR_E1M3 = 75
  integer, parameter :: str_HUSTR_E1M4 = 76
  integer, parameter :: str_HUSTR_E1M5 = 77
  integer, parameter :: str_HUSTR_E1M6 = 78
  integer, parameter :: str_HUSTR_E1M7 = 79
  integer, parameter :: str_HUSTR_E1M8 = 80
  integer, parameter :: str_HUSTR_E1M9 = 81
  integer, parameter :: str_HUSTR_E2M1 = 82
  integer, parameter :: str_HUSTR_E2M2 = 83
  integer, parameter :: str_HUSTR_E2M3 = 84
  integer, parameter :: str_HUSTR_E2M4 = 85
  integer, parameter :: str_HUSTR_E2M5 = 86
  integer, parameter :: str_HUSTR_E2M6 = 87
  integer, parameter :: str_HUSTR_E2M7 = 88
  integer, parameter :: str_HUSTR_E2M8 = 89
  integer, parameter :: str_HUSTR_E2M9 = 90
  integer, parameter :: str_HUSTR_E3M1 = 91
  integer, parameter :: str_HUSTR_E3M2 = 92
  integer, parameter :: str_HUSTR_E3M3 = 93
  integer, parameter :: str_HUSTR_E3M4 = 94
  integer, parameter :: str_HUSTR_E3M5 = 95
  integer, parameter :: str_HUSTR_E3M6 = 96
  integer, parameter :: str_HUSTR_E3M7 = 97
  integer, parameter :: str_HUSTR_E3M8 = 98
  integer, parameter :: str_HUSTR_E3M9 = 99
  integer, parameter :: str_HUSTR_E4M1 = 100
  integer, parameter :: str_HUSTR_E4M2 = 101
  integer, parameter :: str_HUSTR_E4M3 = 102
  integer, parameter :: str_HUSTR_E4M4 = 103
  integer, parameter :: str_HUSTR_E4M5 = 104
  integer, parameter :: str_HUSTR_E4M6 = 105
  integer, parameter :: str_HUSTR_E4M7 = 106
  integer, parameter :: str_HUSTR_E4M8 = 107
  integer, parameter :: str_HUSTR_E4M9 = 108
  integer, parameter :: str_HUSTR_1 = 109
  integer, parameter :: str_HUSTR_2 = 110
  integer, parameter :: str_HUSTR_3 = 111
  integer, parameter :: str_HUSTR_4 = 112
  integer, parameter :: str_HUSTR_5 = 113
  integer, parameter :: str_HUSTR_6 = 114
  integer, parameter :: str_HUSTR_7 = 115
  integer, parameter :: str_HUSTR_8 = 116
  integer, parameter :: str_HUSTR_9 = 117
  integer, parameter :: str_HUSTR_10 = 118
  integer, parameter :: str_HUSTR_11 = 119
  integer, parameter :: str_HUSTR_12 = 120
  integer, parameter :: str_HUSTR_13 = 121
  integer, parameter :: str_HUSTR_14 = 122
  integer, parameter :: str_HUSTR_15 = 123
  integer, parameter :: str_HUSTR_16 = 124
  integer, parameter :: str_HUSTR_17 = 125
  integer, parameter :: str_HUSTR_18 = 126
  integer, parameter :: str_HUSTR_19 = 127
  integer, parameter :: str_HUSTR_20 = 128
  integer, parameter :: str_HUSTR_21 = 129
  integer, parameter :: str_HUSTR_22 = 130
  integer, parameter :: str_HUSTR_23 = 131
  integer, parameter :: str_HUSTR_24 = 132
  integer, parameter :: str_HUSTR_25 = 133
  integer, parameter :: str_HUSTR_26 = 134
  integer, parameter :: str_HUSTR_27 = 135
  integer, parameter :: str_HUSTR_28 = 136
  integer, parameter :: str_HUSTR_29 = 137
  integer, parameter :: str_HUSTR_30 = 138
  integer, parameter :: str_HUSTR_31 = 139
  integer, parameter :: str_HUSTR_32 = 140
  integer, parameter :: str_PHUSTR_1 = 141
  integer, parameter :: str_PHUSTR_2 = 142
  integer, parameter :: str_PHUSTR_3 = 143
  integer, parameter :: str_PHUSTR_4 = 144
  integer, parameter :: str_PHUSTR_5 = 145
  integer, parameter :: str_PHUSTR_6 = 146
  integer, parameter :: str_PHUSTR_7 = 147
  integer, parameter :: str_PHUSTR_8 = 148
  integer, parameter :: str_PHUSTR_9 = 149
  integer, parameter :: str_PHUSTR_10 = 150
  integer, parameter :: str_PHUSTR_11 = 151
  integer, parameter :: str_PHUSTR_12 = 152
  integer, parameter :: str_PHUSTR_13 = 153
  integer, parameter :: str_PHUSTR_14 = 154
  integer, parameter :: str_PHUSTR_15 = 155
  integer, parameter :: str_PHUSTR_16 = 156
  integer, parameter :: str_PHUSTR_17 = 157
  integer, parameter :: str_PHUSTR_18 = 158
  integer, parameter :: str_PHUSTR_19 = 159
  integer, parameter :: str_PHUSTR_20 = 160
  integer, parameter :: str_PHUSTR_21 = 161
  integer, parameter :: str_PHUSTR_22 = 162
  integer, parameter :: str_PHUSTR_23 = 163
  integer, parameter :: str_PHUSTR_24 = 164
  integer, parameter :: str_PHUSTR_25 = 165
  integer, parameter :: str_PHUSTR_26 = 166
  integer, parameter :: str_PHUSTR_27 = 167
  integer, parameter :: str_PHUSTR_28 = 168
  integer, parameter :: str_PHUSTR_29 = 169
  integer, parameter :: str_PHUSTR_30 = 170
  integer, parameter :: str_PHUSTR_31 = 171
  integer, parameter :: str_PHUSTR_32 = 172
  integer, parameter :: str_THUSTR_1 = 173
  integer, parameter :: str_THUSTR_2 = 174
  integer, parameter :: str_THUSTR_3 = 175
  integer, parameter :: str_THUSTR_4 = 176
  integer, parameter :: str_THUSTR_5 = 177
  integer, parameter :: str_THUSTR_6 = 178
  integer, parameter :: str_THUSTR_7 = 179
  integer, parameter :: str_THUSTR_8 = 180
  integer, parameter :: str_THUSTR_9 = 181
  integer, parameter :: str_THUSTR_10 = 182
  integer, parameter :: str_THUSTR_11 = 183
  integer, parameter :: str_THUSTR_12 = 184
  integer, parameter :: str_THUSTR_13 = 185
  integer, parameter :: str_THUSTR_14 = 186
  integer, parameter :: str_THUSTR_15 = 187
  integer, parameter :: str_THUSTR_16 = 188
  integer, parameter :: str_THUSTR_17 = 189
  integer, parameter :: str_THUSTR_18 = 190
  integer, parameter :: str_THUSTR_19 = 191
  integer, parameter :: str_THUSTR_20 = 192
  integer, parameter :: str_THUSTR_21 = 193
  integer, parameter :: str_THUSTR_22 = 194
  integer, parameter :: str_THUSTR_23 = 195
  integer, parameter :: str_THUSTR_24 = 196
  integer, parameter :: str_THUSTR_25 = 197
  integer, parameter :: str_THUSTR_26 = 198
  integer, parameter :: str_THUSTR_27 = 199
  integer, parameter :: str_THUSTR_28 = 200
  integer, parameter :: str_THUSTR_29 = 201
  integer, parameter :: str_THUSTR_30 = 202
  integer, parameter :: str_THUSTR_31 = 203
  integer, parameter :: str_THUSTR_32 = 204
  integer, parameter :: str_HUSTR_CHATMACRO1 = 205
  integer, parameter :: str_HUSTR_CHATMACRO2 = 206
  integer, parameter :: str_HUSTR_CHATMACRO3 = 207
  integer, parameter :: str_HUSTR_CHATMACRO4 = 208
  integer, parameter :: str_HUSTR_CHATMACRO5 = 209
  integer, parameter :: str_HUSTR_CHATMACRO6 = 210
  integer, parameter :: str_HUSTR_CHATMACRO7 = 211
  integer, parameter :: str_HUSTR_CHATMACRO8 = 212
  integer, parameter :: str_HUSTR_CHATMACRO9 = 213
  integer, parameter :: str_HUSTR_CHATMACRO0 = 214
  integer, parameter :: str_HUSTR_TALKTOSELF1 = 215
  integer, parameter :: str_HUSTR_TALKTOSELF2 = 216
  integer, parameter :: str_HUSTR_TALKTOSELF3 = 217
  integer, parameter :: str_HUSTR_TALKTOSELF4 = 218
  integer, parameter :: str_HUSTR_TALKTOSELF5 = 219
  integer, parameter :: str_HUSTR_MESSAGESENT = 220
  integer, parameter :: str_HUSTR_PLRGREEN = 221
  integer, parameter :: str_HUSTR_PLRINDIGO = 222
  integer, parameter :: str_HUSTR_PLRBROWN = 223
  integer, parameter :: str_HUSTR_PLRRED = 224
  integer, parameter :: str_AMSTR_FOLLOWON = 225
  integer, parameter :: str_AMSTR_FOLLOWOFF = 226
  integer, parameter :: str_AMSTR_GRIDON = 227
  integer, parameter :: str_AMSTR_GRIDOFF = 228
  integer, parameter :: str_AMSTR_MARKEDSPOT = 229
  integer, parameter :: str_AMSTR_MARKSCLEARED = 230
  integer, parameter :: str_STSTR_MUS = 231
  integer, parameter :: str_STSTR_NOMUS = 232
  integer, parameter :: str_STSTR_DQDON = 233
  integer, parameter :: str_STSTR_DQDOFF = 234
  integer, parameter :: str_STSTR_KFAADDED = 235
  integer, parameter :: str_STSTR_FAADDED = 236
  integer, parameter :: str_STSTR_NCON = 237
  integer, parameter :: str_STSTR_NCOFF = 238
  integer, parameter :: str_STSTR_BEHOLD = 239
  integer, parameter :: str_STSTR_BEHOLDX = 240
  integer, parameter :: str_STSTR_CHOPPERS = 241
  integer, parameter :: str_STSTR_CLEV = 242
  integer, parameter :: str_E1TEXT = 243
  integer, parameter :: str_E2TEXT = 244
  integer, parameter :: str_E3TEXT = 245
  integer, parameter :: str_E4TEXT = 246
  integer, parameter :: str_C1TEXT = 247
  integer, parameter :: str_C2TEXT = 248
  integer, parameter :: str_C3TEXT = 249
  integer, parameter :: str_C4TEXT = 250
  integer, parameter :: str_C5TEXT = 251
  integer, parameter :: str_C6TEXT = 252
  integer, parameter :: str_P1TEXT = 253
  integer, parameter :: str_P2TEXT = 254
  integer, parameter :: str_P3TEXT = 255
  integer, parameter :: str_P4TEXT = 256
  integer, parameter :: str_P5TEXT = 257
  integer, parameter :: str_P6TEXT = 258
  integer, parameter :: str_T1TEXT = 259
  integer, parameter :: str_T2TEXT = 260
  integer, parameter :: str_T3TEXT = 261
  integer, parameter :: str_T4TEXT = 262
  integer, parameter :: str_T5TEXT = 263
  integer, parameter :: str_T6TEXT = 264
  integer, parameter :: str_CC_ZOMBIE = 265
  integer, parameter :: str_CC_SHOTGUN = 266
  integer, parameter :: str_CC_HEAVY = 267
  integer, parameter :: str_CC_IMP = 268
  integer, parameter :: str_CC_DEMON = 269
  integer, parameter :: str_CC_LOST = 270
  integer, parameter :: str_CC_CACO = 271
  integer, parameter :: str_CC_HELL = 272
  integer, parameter :: str_CC_BARON = 273
  integer, parameter :: str_CC_ARACH = 274
  integer, parameter :: str_CC_PAIN = 275
  integer, parameter :: str_CC_REVEN = 276
  integer, parameter :: str_CC_MANCU = 277
  integer, parameter :: str_CC_ARCH = 278
  integer, parameter :: str_CC_SPIDER = 279
  integer, parameter :: str_CC_CYBER = 280
  integer, parameter :: str_CC_HERO = 281
  character(len=24), save :: strname(NUMSTRINGS)
  character(len=1000), save :: strtab(NUMSTRINGS)
contains
  subroutine strings_init()
    strname(1) = 'D_DEVSTR'
    strtab(1) = 'Development mode ON.'//nl//&
      ''
    strname(2) = 'D_CDROM'
    strtab(2) = 'CD-ROM Version: default.cfg from c:\doomdata'//nl//&
      ''
    strname(3) = 'PRESSKEY'
    strtab(3) = 'press a key.'
    strname(4) = 'PRESSYN'
    strtab(4) = 'press y or n.'
    strname(5) = 'QUITMSG'
    strtab(5) = 'are you sure you want to'//nl//&
      'quit this great game?'
    strname(6) = 'LOADNET'
    strtab(6) = 'you can''t do load while in a net game!'//nl//&
      ''//nl//&
      'press a key.'
    strname(7) = 'QLOADNET'
    strtab(7) = 'you can''t quickload during a netgame!'//nl//&
      ''//nl//&
      'press a key.'
    strname(8) = 'QSAVESPOT'
    strtab(8) = 'you haven''t picked a quicksave slot yet!'//nl//&
      ''//nl//&
      'press a key.'
    strname(9) = 'SAVEDEAD'
    strtab(9) = 'you can''t save if you aren''t playing!'//nl//&
      ''//nl//&
      'press a key.'
    strname(10) = 'QSPROMPT'
    strtab(10) = 'quicksave over your game named'//nl//&
      ''//nl//&
      '''%s''?'//nl//&
      ''//nl//&
      'press y or n.'
    strname(11) = 'QLPROMPT'
    strtab(11) = 'do you want to quickload the game named'//nl//&
      ''//nl//&
      '''%s''?'//nl//&
      ''//nl//&
      'press y or n.'
    strname(12) = 'NEWGAME'
    strtab(12) = 'you can''t start a new game'//nl//&
      'while in a network game.'//nl//&
      ''//nl//&
      'press a key.'
    strname(13) = 'NIGHTMARE'
    strtab(13) = 'are you sure? this skill level'//nl//&
      'isn''t even remotely fair.'//nl//&
      ''//nl//&
      'press y or n.'
    strname(14) = 'SWSTRING'
    strtab(14) = 'this is the shareware version of doom.'//nl//&
      ''//nl//&
      'you need to order the entire trilogy.'//nl//&
      ''//nl//&
      'press a key.'
    strname(15) = 'MSGOFF'
    strtab(15) = 'Messages OFF'
    strname(16) = 'MSGON'
    strtab(16) = 'Messages ON'
    strname(17) = 'NETEND'
    strtab(17) = 'you can''t end a netgame!'//nl//&
      ''//nl//&
      'press a key.'
    strname(18) = 'ENDGAME'
    strtab(18) = 'are you sure you want to end the game?'//nl//&
      ''//nl//&
      'press y or n.'
    strname(19) = 'DOSY'
    strtab(19) = '(press y to quit)'
    strname(20) = 'DETAILHI'
    strtab(20) = 'High detail'
    strname(21) = 'DETAILLO'
    strtab(21) = 'Low detail'
    strname(22) = 'GAMMALVL0'
    strtab(22) = 'Gamma correction OFF'
    strname(23) = 'GAMMALVL1'
    strtab(23) = 'Gamma correction level 1'
    strname(24) = 'GAMMALVL2'
    strtab(24) = 'Gamma correction level 2'
    strname(25) = 'GAMMALVL3'
    strtab(25) = 'Gamma correction level 3'
    strname(26) = 'GAMMALVL4'
    strtab(26) = 'Gamma correction level 4'
    strname(27) = 'EMPTYSTRING'
    strtab(27) = 'empty slot'
    strname(28) = 'GOTARMOR'
    strtab(28) = 'Picked up the armor.'
    strname(29) = 'GOTMEGA'
    strtab(29) = 'Picked up the MegaArmor!'
    strname(30) = 'GOTHTHBONUS'
    strtab(30) = 'Picked up a health bonus.'
    strname(31) = 'GOTARMBONUS'
    strtab(31) = 'Picked up an armor bonus.'
    strname(32) = 'GOTSTIM'
    strtab(32) = 'Picked up a stimpack.'
    strname(33) = 'GOTMEDINEED'
    strtab(33) = 'Picked up a medikit that you REALLY need!'
    strname(34) = 'GOTMEDIKIT'
    strtab(34) = 'Picked up a medikit.'
    strname(35) = 'GOTSUPER'
    strtab(35) = 'Supercharge!'
    strname(36) = 'GOTBLUECARD'
    strtab(36) = 'Picked up a blue keycard.'
    strname(37) = 'GOTYELWCARD'
    strtab(37) = 'Picked up a yellow keycard.'
    strname(38) = 'GOTREDCARD'
    strtab(38) = 'Picked up a red keycard.'
    strname(39) = 'GOTBLUESKUL'
    strtab(39) = 'Picked up a blue skull key.'
    strname(40) = 'GOTYELWSKUL'
    strtab(40) = 'Picked up a yellow skull key.'
    strname(41) = 'GOTREDSKULL'
    strtab(41) = 'Picked up a red skull key.'
    strname(42) = 'GOTINVUL'
    strtab(42) = 'Invulnerability!'
    strname(43) = 'GOTBERSERK'
    strtab(43) = 'Berserk!'
    strname(44) = 'GOTINVIS'
    strtab(44) = 'Partial Invisibility'
    strname(45) = 'GOTSUIT'
    strtab(45) = 'Radiation Shielding Suit'
    strname(46) = 'GOTMAP'
    strtab(46) = 'Computer Area Map'
    strname(47) = 'GOTVISOR'
    strtab(47) = 'Light Amplification Visor'
    strname(48) = 'GOTMSPHERE'
    strtab(48) = 'MegaSphere!'
    strname(49) = 'GOTCLIP'
    strtab(49) = 'Picked up a clip.'
    strname(50) = 'GOTCLIPBOX'
    strtab(50) = 'Picked up a box of bullets.'
    strname(51) = 'GOTROCKET'
    strtab(51) = 'Picked up a rocket.'
    strname(52) = 'GOTROCKBOX'
    strtab(52) = 'Picked up a box of rockets.'
    strname(53) = 'GOTCELL'
    strtab(53) = 'Picked up an energy cell.'
    strname(54) = 'GOTCELLBOX'
    strtab(54) = 'Picked up an energy cell pack.'
    strname(55) = 'GOTSHELLS'
    strtab(55) = 'Picked up 4 shotgun shells.'
    strname(56) = 'GOTSHELLBOX'
    strtab(56) = 'Picked up a box of shotgun shells.'
    strname(57) = 'GOTBACKPACK'
    strtab(57) = 'Picked up a backpack full of ammo!'
    strname(58) = 'GOTBFG9000'
    strtab(58) = 'You got the BFG9000!  Oh, yes.'
    strname(59) = 'GOTCHAINGUN'
    strtab(59) = 'You got the chaingun!'
    strname(60) = 'GOTCHAINSAW'
    strtab(60) = 'A chainsaw!  Find some meat!'
    strname(61) = 'GOTLAUNCHER'
    strtab(61) = 'You got the rocket launcher!'
    strname(62) = 'GOTPLASMA'
    strtab(62) = 'You got the plasma gun!'
    strname(63) = 'GOTSHOTGUN'
    strtab(63) = 'You got the shotgun!'
    strname(64) = 'GOTSHOTGUN2'
    strtab(64) = 'You got the super shotgun!'
    strname(65) = 'PD_BLUEO'
    strtab(65) = 'You need a blue key to activate this object'
    strname(66) = 'PD_REDO'
    strtab(66) = 'You need a red key to activate this object'
    strname(67) = 'PD_YELLOWO'
    strtab(67) = 'You need a yellow key to activate this object'
    strname(68) = 'PD_BLUEK'
    strtab(68) = 'You need a blue key to open this door'
    strname(69) = 'PD_REDK'
    strtab(69) = 'You need a red key to open this door'
    strname(70) = 'PD_YELLOWK'
    strtab(70) = 'You need a yellow key to open this door'
    strname(71) = 'GGSAVED'
    strtab(71) = 'game saved.'
    strname(72) = 'HUSTR_MSGU'
    strtab(72) = '[Message unsent]'
    strname(73) = 'HUSTR_E1M1'
    strtab(73) = 'E1M1: Hangar'
    strname(74) = 'HUSTR_E1M2'
    strtab(74) = 'E1M2: Nuclear Plant'
    strname(75) = 'HUSTR_E1M3'
    strtab(75) = 'E1M3: Toxin Refinery'
    strname(76) = 'HUSTR_E1M4'
    strtab(76) = 'E1M4: Command Control'
    strname(77) = 'HUSTR_E1M5'
    strtab(77) = 'E1M5: Phobos Lab'
    strname(78) = 'HUSTR_E1M6'
    strtab(78) = 'E1M6: Central Processing'
    strname(79) = 'HUSTR_E1M7'
    strtab(79) = 'E1M7: Computer Station'
    strname(80) = 'HUSTR_E1M8'
    strtab(80) = 'E1M8: Phobos Anomaly'
    strname(81) = 'HUSTR_E1M9'
    strtab(81) = 'E1M9: Military Base'
    strname(82) = 'HUSTR_E2M1'
    strtab(82) = 'E2M1: Deimos Anomaly'
    strname(83) = 'HUSTR_E2M2'
    strtab(83) = 'E2M2: Containment Area'
    strname(84) = 'HUSTR_E2M3'
    strtab(84) = 'E2M3: Refinery'
    strname(85) = 'HUSTR_E2M4'
    strtab(85) = 'E2M4: Deimos Lab'
    strname(86) = 'HUSTR_E2M5'
    strtab(86) = 'E2M5: Command Center'
    strname(87) = 'HUSTR_E2M6'
    strtab(87) = 'E2M6: Halls of the Damned'
    strname(88) = 'HUSTR_E2M7'
    strtab(88) = 'E2M7: Spawning Vats'
    strname(89) = 'HUSTR_E2M8'
    strtab(89) = 'E2M8: Tower of Babel'
    strname(90) = 'HUSTR_E2M9'
    strtab(90) = 'E2M9: Fortress of Mystery'
    strname(91) = 'HUSTR_E3M1'
    strtab(91) = 'E3M1: Hell Keep'
    strname(92) = 'HUSTR_E3M2'
    strtab(92) = 'E3M2: Slough of Despair'
    strname(93) = 'HUSTR_E3M3'
    strtab(93) = 'E3M3: Pandemonium'
    strname(94) = 'HUSTR_E3M4'
    strtab(94) = 'E3M4: House of Pain'
    strname(95) = 'HUSTR_E3M5'
    strtab(95) = 'E3M5: Unholy Cathedral'
    strname(96) = 'HUSTR_E3M6'
    strtab(96) = 'E3M6: Mt. Erebus'
    strname(97) = 'HUSTR_E3M7'
    strtab(97) = 'E3M7: Limbo'
    strname(98) = 'HUSTR_E3M8'
    strtab(98) = 'E3M8: Dis'
    strname(99) = 'HUSTR_E3M9'
    strtab(99) = 'E3M9: Warrens'
    strname(100) = 'HUSTR_E4M1'
    strtab(100) = 'E4M1: Hell Beneath'
    strname(101) = 'HUSTR_E4M2'
    strtab(101) = 'E4M2: Perfect Hatred'
    strname(102) = 'HUSTR_E4M3'
    strtab(102) = 'E4M3: Sever The Wicked'
    strname(103) = 'HUSTR_E4M4'
    strtab(103) = 'E4M4: Unruly Evil'
    strname(104) = 'HUSTR_E4M5'
    strtab(104) = 'E4M5: They Will Repent'
    strname(105) = 'HUSTR_E4M6'
    strtab(105) = 'E4M6: Against Thee Wickedly'
    strname(106) = 'HUSTR_E4M7'
    strtab(106) = 'E4M7: And Hell Followed'
    strname(107) = 'HUSTR_E4M8'
    strtab(107) = 'E4M8: Unto The Cruel'
    strname(108) = 'HUSTR_E4M9'
    strtab(108) = 'E4M9: Fear'
    strname(109) = 'HUSTR_1'
    strtab(109) = 'level 1: entryway'
    strname(110) = 'HUSTR_2'
    strtab(110) = 'level 2: underhalls'
    strname(111) = 'HUSTR_3'
    strtab(111) = 'level 3: the gantlet'
    strname(112) = 'HUSTR_4'
    strtab(112) = 'level 4: the focus'
    strname(113) = 'HUSTR_5'
    strtab(113) = 'level 5: the waste tunnels'
    strname(114) = 'HUSTR_6'
    strtab(114) = 'level 6: the crusher'
    strname(115) = 'HUSTR_7'
    strtab(115) = 'level 7: dead simple'
    strname(116) = 'HUSTR_8'
    strtab(116) = 'level 8: tricks and traps'
    strname(117) = 'HUSTR_9'
    strtab(117) = 'level 9: the pit'
    strname(118) = 'HUSTR_10'
    strtab(118) = 'level 10: refueling base'
    strname(119) = 'HUSTR_11'
    strtab(119) = 'level 11: ''o'' of destruction!'
    strname(120) = 'HUSTR_12'
    strtab(120) = 'level 12: the factory'
    strname(121) = 'HUSTR_13'
    strtab(121) = 'level 13: downtown'
    strname(122) = 'HUSTR_14'
    strtab(122) = 'level 14: the inmost dens'
    strname(123) = 'HUSTR_15'
    strtab(123) = 'level 15: industrial zone'
    strname(124) = 'HUSTR_16'
    strtab(124) = 'level 16: suburbs'
    strname(125) = 'HUSTR_17'
    strtab(125) = 'level 17: tenements'
    strname(126) = 'HUSTR_18'
    strtab(126) = 'level 18: the courtyard'
    strname(127) = 'HUSTR_19'
    strtab(127) = 'level 19: the citadel'
    strname(128) = 'HUSTR_20'
    strtab(128) = 'level 20: gotcha!'
    strname(129) = 'HUSTR_21'
    strtab(129) = 'level 21: nirvana'
    strname(130) = 'HUSTR_22'
    strtab(130) = 'level 22: the catacombs'
    strname(131) = 'HUSTR_23'
    strtab(131) = 'level 23: barrels o'' fun'
    strname(132) = 'HUSTR_24'
    strtab(132) = 'level 24: the chasm'
    strname(133) = 'HUSTR_25'
    strtab(133) = 'level 25: bloodfalls'
    strname(134) = 'HUSTR_26'
    strtab(134) = 'level 26: the abandoned mines'
    strname(135) = 'HUSTR_27'
    strtab(135) = 'level 27: monster condo'
    strname(136) = 'HUSTR_28'
    strtab(136) = 'level 28: the spirit world'
    strname(137) = 'HUSTR_29'
    strtab(137) = 'level 29: the living end'
    strname(138) = 'HUSTR_30'
    strtab(138) = 'level 30: icon of sin'
    strname(139) = 'HUSTR_31'
    strtab(139) = 'level 31: wolfenstein'
    strname(140) = 'HUSTR_32'
    strtab(140) = 'level 32: grosse'
    strname(141) = 'PHUSTR_1'
    strtab(141) = 'level 1: congo'
    strname(142) = 'PHUSTR_2'
    strtab(142) = 'level 2: well of souls'
    strname(143) = 'PHUSTR_3'
    strtab(143) = 'level 3: aztec'
    strname(144) = 'PHUSTR_4'
    strtab(144) = 'level 4: caged'
    strname(145) = 'PHUSTR_5'
    strtab(145) = 'level 5: ghost town'
    strname(146) = 'PHUSTR_6'
    strtab(146) = 'level 6: baron''s lair'
    strname(147) = 'PHUSTR_7'
    strtab(147) = 'level 7: caughtyard'
    strname(148) = 'PHUSTR_8'
    strtab(148) = 'level 8: realm'
    strname(149) = 'PHUSTR_9'
    strtab(149) = 'level 9: abattoire'
    strname(150) = 'PHUSTR_10'
    strtab(150) = 'level 10: onslaught'
    strname(151) = 'PHUSTR_11'
    strtab(151) = 'level 11: hunted'
    strname(152) = 'PHUSTR_12'
    strtab(152) = 'level 12: speed'
    strname(153) = 'PHUSTR_13'
    strtab(153) = 'level 13: the crypt'
    strname(154) = 'PHUSTR_14'
    strtab(154) = 'level 14: genesis'
    strname(155) = 'PHUSTR_15'
    strtab(155) = 'level 15: the twilight'
    strname(156) = 'PHUSTR_16'
    strtab(156) = 'level 16: the omen'
    strname(157) = 'PHUSTR_17'
    strtab(157) = 'level 17: compound'
    strname(158) = 'PHUSTR_18'
    strtab(158) = 'level 18: neurosphere'
    strname(159) = 'PHUSTR_19'
    strtab(159) = 'level 19: nme'
    strname(160) = 'PHUSTR_20'
    strtab(160) = 'level 20: the death domain'
    strname(161) = 'PHUSTR_21'
    strtab(161) = 'level 21: slayer'
    strname(162) = 'PHUSTR_22'
    strtab(162) = 'level 22: impossible mission'
    strname(163) = 'PHUSTR_23'
    strtab(163) = 'level 23: tombstone'
    strname(164) = 'PHUSTR_24'
    strtab(164) = 'level 24: the final frontier'
    strname(165) = 'PHUSTR_25'
    strtab(165) = 'level 25: the temple of darkness'
    strname(166) = 'PHUSTR_26'
    strtab(166) = 'level 26: bunker'
    strname(167) = 'PHUSTR_27'
    strtab(167) = 'level 27: anti-christ'
    strname(168) = 'PHUSTR_28'
    strtab(168) = 'level 28: the sewers'
    strname(169) = 'PHUSTR_29'
    strtab(169) = 'level 29: odyssey of noises'
    strname(170) = 'PHUSTR_30'
    strtab(170) = 'level 30: the gateway of hell'
    strname(171) = 'PHUSTR_31'
    strtab(171) = 'level 31: cyberden'
    strname(172) = 'PHUSTR_32'
    strtab(172) = 'level 32: go 2 it'
    strname(173) = 'THUSTR_1'
    strtab(173) = 'level 1: system control'
    strname(174) = 'THUSTR_2'
    strtab(174) = 'level 2: human bbq'
    strname(175) = 'THUSTR_3'
    strtab(175) = 'level 3: power control'
    strname(176) = 'THUSTR_4'
    strtab(176) = 'level 4: wormhole'
    strname(177) = 'THUSTR_5'
    strtab(177) = 'level 5: hanger'
    strname(178) = 'THUSTR_6'
    strtab(178) = 'level 6: open season'
    strname(179) = 'THUSTR_7'
    strtab(179) = 'level 7: prison'
    strname(180) = 'THUSTR_8'
    strtab(180) = 'level 8: metal'
    strname(181) = 'THUSTR_9'
    strtab(181) = 'level 9: stronghold'
    strname(182) = 'THUSTR_10'
    strtab(182) = 'level 10: redemption'
    strname(183) = 'THUSTR_11'
    strtab(183) = 'level 11: storage facility'
    strname(184) = 'THUSTR_12'
    strtab(184) = 'level 12: crater'
    strname(185) = 'THUSTR_13'
    strtab(185) = 'level 13: nukage processing'
    strname(186) = 'THUSTR_14'
    strtab(186) = 'level 14: steel works'
    strname(187) = 'THUSTR_15'
    strtab(187) = 'level 15: dead zone'
    strname(188) = 'THUSTR_16'
    strtab(188) = 'level 16: deepest reaches'
    strname(189) = 'THUSTR_17'
    strtab(189) = 'level 17: processing area'
    strname(190) = 'THUSTR_18'
    strtab(190) = 'level 18: mill'
    strname(191) = 'THUSTR_19'
    strtab(191) = 'level 19: shipping/respawning'
    strname(192) = 'THUSTR_20'
    strtab(192) = 'level 20: central processing'
    strname(193) = 'THUSTR_21'
    strtab(193) = 'level 21: administration center'
    strname(194) = 'THUSTR_22'
    strtab(194) = 'level 22: habitat'
    strname(195) = 'THUSTR_23'
    strtab(195) = 'level 23: lunar mining project'
    strname(196) = 'THUSTR_24'
    strtab(196) = 'level 24: quarry'
    strname(197) = 'THUSTR_25'
    strtab(197) = 'level 25: baron''s den'
    strname(198) = 'THUSTR_26'
    strtab(198) = 'level 26: ballistyx'
    strname(199) = 'THUSTR_27'
    strtab(199) = 'level 27: mount pain'
    strname(200) = 'THUSTR_28'
    strtab(200) = 'level 28: heck'
    strname(201) = 'THUSTR_29'
    strtab(201) = 'level 29: river styx'
    strname(202) = 'THUSTR_30'
    strtab(202) = 'level 30: last call'
    strname(203) = 'THUSTR_31'
    strtab(203) = 'level 31: pharaoh'
    strname(204) = 'THUSTR_32'
    strtab(204) = 'level 32: caribbean'
    strname(205) = 'HUSTR_CHATMACRO1'
    strtab(205) = 'I''m ready to kick butt!'
    strname(206) = 'HUSTR_CHATMACRO2'
    strtab(206) = 'I''m OK.'
    strname(207) = 'HUSTR_CHATMACRO3'
    strtab(207) = 'I''m not looking too good!'
    strname(208) = 'HUSTR_CHATMACRO4'
    strtab(208) = 'Help!'
    strname(209) = 'HUSTR_CHATMACRO5'
    strtab(209) = 'You suck!'
    strname(210) = 'HUSTR_CHATMACRO6'
    strtab(210) = 'Next time, scumbag...'
    strname(211) = 'HUSTR_CHATMACRO7'
    strtab(211) = 'Come here!'
    strname(212) = 'HUSTR_CHATMACRO8'
    strtab(212) = 'I''ll take care of it.'
    strname(213) = 'HUSTR_CHATMACRO9'
    strtab(213) = 'Yes'
    strname(214) = 'HUSTR_CHATMACRO0'
    strtab(214) = 'No'
    strname(215) = 'HUSTR_TALKTOSELF1'
    strtab(215) = 'You mumble to yourself'
    strname(216) = 'HUSTR_TALKTOSELF2'
    strtab(216) = 'Who''s there?'
    strname(217) = 'HUSTR_TALKTOSELF3'
    strtab(217) = 'You scare yourself'
    strname(218) = 'HUSTR_TALKTOSELF4'
    strtab(218) = 'You start to rave'
    strname(219) = 'HUSTR_TALKTOSELF5'
    strtab(219) = 'You''ve lost it...'
    strname(220) = 'HUSTR_MESSAGESENT'
    strtab(220) = '[Message Sent]'
    strname(221) = 'HUSTR_PLRGREEN'
    strtab(221) = 'Green: '
    strname(222) = 'HUSTR_PLRINDIGO'
    strtab(222) = 'Indigo: '
    strname(223) = 'HUSTR_PLRBROWN'
    strtab(223) = 'Brown: '
    strname(224) = 'HUSTR_PLRRED'
    strtab(224) = 'Red: '
    strname(225) = 'AMSTR_FOLLOWON'
    strtab(225) = 'Follow Mode ON'
    strname(226) = 'AMSTR_FOLLOWOFF'
    strtab(226) = 'Follow Mode OFF'
    strname(227) = 'AMSTR_GRIDON'
    strtab(227) = 'Grid ON'
    strname(228) = 'AMSTR_GRIDOFF'
    strtab(228) = 'Grid OFF'
    strname(229) = 'AMSTR_MARKEDSPOT'
    strtab(229) = 'Marked Spot'
    strname(230) = 'AMSTR_MARKSCLEARED'
    strtab(230) = 'All Marks Cleared'
    strname(231) = 'STSTR_MUS'
    strtab(231) = 'Music Change'
    strname(232) = 'STSTR_NOMUS'
    strtab(232) = 'IMPOSSIBLE SELECTION'
    strname(233) = 'STSTR_DQDON'
    strtab(233) = 'Degreelessness Mode On'
    strname(234) = 'STSTR_DQDOFF'
    strtab(234) = 'Degreelessness Mode Off'
    strname(235) = 'STSTR_KFAADDED'
    strtab(235) = 'Very Happy Ammo Added'
    strname(236) = 'STSTR_FAADDED'
    strtab(236) = 'Ammo (no keys) Added'
    strname(237) = 'STSTR_NCON'
    strtab(237) = 'No Clipping Mode ON'
    strname(238) = 'STSTR_NCOFF'
    strtab(238) = 'No Clipping Mode OFF'
    strname(239) = 'STSTR_BEHOLD'
    strtab(239) = 'inVuln, Str, Inviso, Rad, Allmap, or Lite-amp'
    strname(240) = 'STSTR_BEHOLDX'
    strtab(240) = 'Power-up Toggled'
    strname(241) = 'STSTR_CHOPPERS'
    strtab(241) = '... doesn''t suck - GM'
    strname(242) = 'STSTR_CLEV'
    strtab(242) = 'Changing Level...'
    strname(243) = 'E1TEXT'
    strtab(243) = 'Once you beat the big badasses and'//nl//&
      'clean out the moon base you''re supposed'//nl//&
      'to win, aren''t you? Aren''t you? Where''s'//nl//&
      'your fat reward and ticket home? What'//nl//&
      'the hell is this? It''s not supposed to'//nl//&
      'end this way!'//nl//&
      ''//nl//&
      'It stinks like rotten meat, but looks'//nl//&
      'like the lost Deimos base.  Looks like'//nl//&
      'you''re stuck on The Shores of Hell.'//nl//&
      'The only way out is through.'//nl//&
      ''//nl//&
      'To continue the DOOM experience, play'//nl//&
      'The Shores of Hell and its amazing'//nl//&
      'sequel, Inferno!'//nl//&
      ''
    strname(244) = 'E2TEXT'
    strtab(244) = 'You''ve done it! The hideous cyber-'//nl//&
      'demon lord that ruled the lost Deimos'//nl//&
      'moon base has been slain and you'//nl//&
      'are triumphant! But ... where are'//nl//&
      'you? You clamber to the edge of the'//nl//&
      'moon and look down to see the awful'//nl//&
      'truth.'//nl//&
      ''//nl//&
      'Deimos floats above Hell itself!'//nl//&
      'You''ve never heard of anyone escaping'//nl//&
      'from Hell, but you''ll make the bastards'//nl//&
      'sorry they ever heard of you! Quickly,'//nl//&
      'you rappel down to  the surface of'//nl//&
      'Hell.'//nl//&
      ''//nl//&
      'Now, it''s on to the final chapter of'//nl//&
      'DOOM! -- Inferno.'
    strname(245) = 'E3TEXT'
    strtab(245) = 'The loathsome spiderdemon that'//nl//&
      'masterminded the invasion of the moon'//nl//&
      'bases and caused so much death has had'//nl//&
      'its ass kicked for all time.'//nl//&
      ''//nl//&
      'A hidden doorway opens and you enter.'//nl//&
      'You''ve proven too tough for Hell to'//nl//&
      'contain, and now Hell at last plays'//nl//&
      'fair -- for you emerge from the door'//nl//&
      'to see the green fields of Earth!'//nl//&
      'Home at last.'//nl//&
      ''//nl//&
      'You wonder what''s been happening on'//nl//&
      'Earth while you were battling evil'//nl//&
      'unleashed. It''s good that no Hell-'//nl//&
      'spawn could have come through that'//nl//&
      'door with you ...'
    strname(246) = 'E4TEXT'
    strtab(246) = 'the spider mastermind must have sent forth'//nl//&
      'its legions of hellspawn before your'//nl//&
      'final confrontation with that terrible'//nl//&
      'beast from hell.  but you stepped forward'//nl//&
      'and brought forth eternal damnation and'//nl//&
      'suffering upon the horde as a true hero'//nl//&
      'would in the face of something so evil.'//nl//&
      ''//nl//&
      'besides, someone was gonna pay for what'//nl//&
      'happened to daisy, your pet rabbit.'//nl//&
      ''//nl//&
      'but now, you see spread before you more'//nl//&
      'potential pain and gibbitude as a nation'//nl//&
      'of demons run amok among our cities.'//nl//&
      ''//nl//&
      'next stop, hell on earth!'
    strname(247) = 'C1TEXT'
    strtab(247) = 'YOU HAVE ENTERED DEEPLY INTO THE INFESTED'//nl//&
      'STARPORT. BUT SOMETHING IS WRONG. THE'//nl//&
      'MONSTERS HAVE BROUGHT THEIR OWN REALITY'//nl//&
      'WITH THEM, AND THE STARPORT''S TECHNOLOGY'//nl//&
      'IS BEING SUBVERTED BY THEIR PRESENCE.'//nl//&
      ''//nl//&
      'AHEAD, YOU SEE AN OUTPOST OF HELL, A'//nl//&
      'FORTIFIED ZONE. IF YOU CAN GET PAST IT,'//nl//&
      'YOU CAN PENETRATE INTO THE HAUNTED HEART'//nl//&
      'OF THE STARBASE AND FIND THE CONTROLLING'//nl//&
      'SWITCH WHICH HOLDS EARTH''S POPULATION'//nl//&
      'HOSTAGE.'
    strname(248) = 'C2TEXT'
    strtab(248) = 'YOU HAVE WON! YOUR VICTORY HAS ENABLED'//nl//&
      'HUMANKIND TO EVACUATE EARTH AND ESCAPE'//nl//&
      'THE NIGHTMARE.  NOW YOU ARE THE ONLY'//nl//&
      'HUMAN LEFT ON THE FACE OF THE PLANET.'//nl//&
      'CANNIBAL MUTATIONS, CARNIVOROUS ALIENS,'//nl//&
      'AND EVIL SPIRITS ARE YOUR ONLY NEIGHBORS.'//nl//&
      'YOU SIT BACK AND WAIT FOR DEATH, CONTENT'//nl//&
      'THAT YOU HAVE SAVED YOUR SPECIES.'//nl//&
      ''//nl//&
      'BUT THEN, EARTH CONTROL BEAMS DOWN A'//nl//&
      'MESSAGE FROM SPACE: "SENSORS HAVE LOCATED'//nl//&
      'THE SOURCE OF THE ALIEN INVASION. IF YOU'//nl//&
      'GO THERE, YOU MAY BE ABLE TO BLOCK THEIR'//nl//&
      'ENTRY.  THE ALIEN BASE IS IN THE HEART OF'//nl//&
      'YOUR OWN HOME CITY, NOT FAR FROM THE'//nl//&
      'STARPORT." SLOWLY AND PAINFULLY YOU GET'//nl//&
      'UP AND RETURN TO THE FRAY.'
    strname(249) = 'C3TEXT'
    strtab(249) = 'YOU ARE AT THE CORRUPT HEART OF THE CITY,'//nl//&
      'SURROUNDED BY THE CORPSES OF YOUR ENEMIES.'//nl//&
      'YOU SEE NO WAY TO DESTROY THE CREATURES'''//nl//&
      'ENTRYWAY ON THIS SIDE, SO YOU CLENCH YOUR'//nl//&
      'TEETH AND PLUNGE THROUGH IT.'//nl//&
      ''//nl//&
      'THERE MUST BE A WAY TO CLOSE IT ON THE'//nl//&
      'OTHER SIDE. WHAT DO YOU CARE IF YOU''VE'//nl//&
      'GOT TO GO THROUGH HELL TO GET TO IT?'
    strname(250) = 'C4TEXT'
    strtab(250) = 'THE HORRENDOUS VISAGE OF THE BIGGEST'//nl//&
      'DEMON YOU''VE EVER SEEN CRUMBLES BEFORE'//nl//&
      'YOU, AFTER YOU PUMP YOUR ROCKETS INTO'//nl//&
      'HIS EXPOSED BRAIN. THE MONSTER SHRIVELS'//nl//&
      'UP AND DIES, ITS THRASHING LIMBS'//nl//&
      'DEVASTATING UNTOLD MILES OF HELL''S'//nl//&
      'SURFACE.'//nl//&
      ''//nl//&
      'YOU''VE DONE IT. THE INVASION IS OVER.'//nl//&
      'EARTH IS SAVED. HELL IS A WRECK. YOU'//nl//&
      'WONDER WHERE BAD FOLKS WILL GO WHEN THEY'//nl//&
      'DIE, NOW. WIPING THE SWEAT FROM YOUR'//nl//&
      'FOREHEAD YOU BEGIN THE LONG TREK BACK'//nl//&
      'HOME. REBUILDING EARTH OUGHT TO BE A'//nl//&
      'LOT MORE FUN THAN RUINING IT WAS.'//nl//&
      ''
    strname(251) = 'C5TEXT'
    strtab(251) = 'CONGRATULATIONS, YOU''VE FOUND THE SECRET'//nl//&
      'LEVEL! LOOKS LIKE IT''S BEEN BUILT BY'//nl//&
      'HUMANS, RATHER THAN DEMONS. YOU WONDER'//nl//&
      'WHO THE INMATES OF THIS CORNER OF HELL'//nl//&
      'WILL BE.'
    strname(252) = 'C6TEXT'
    strtab(252) = 'CONGRATULATIONS, YOU''VE FOUND THE'//nl//&
      'SUPER SECRET LEVEL!  YOU''D BETTER'//nl//&
      'BLAZE THROUGH THIS ONE!'//nl//&
      ''
    strname(253) = 'P1TEXT'
    strtab(253) = 'You gloat over the steaming carcass of the'//nl//&
      'Guardian.  With its death, you''ve wrested'//nl//&
      'the Accelerator from the stinking claws'//nl//&
      'of Hell.  You relax and glance around the'//nl//&
      'room.  Damn!  There was supposed to be at'//nl//&
      'least one working prototype, but you can''t'//nl//&
      'see it. The demons must have taken it.'//nl//&
      ''//nl//&
      'You must find the prototype, or all your'//nl//&
      'struggles will have been wasted. Keep'//nl//&
      'moving, keep fighting, keep killing.'//nl//&
      'Oh yes, keep living, too.'
    strname(254) = 'P2TEXT'
    strtab(254) = 'Even the deadly Arch-Vile labyrinth could'//nl//&
      'not stop you, and you''ve gotten to the'//nl//&
      'prototype Accelerator which is soon'//nl//&
      'efficiently and permanently deactivated.'//nl//&
      ''//nl//&
      'You''re good at that kind of thing.'
    strname(255) = 'P3TEXT'
    strtab(255) = 'You''ve bashed and battered your way into'//nl//&
      'the heart of the devil-hive.  Time for a'//nl//&
      'Search-and-Destroy mission, aimed at the'//nl//&
      'Gatekeeper, whose foul offspring is'//nl//&
      'cascading to Earth.  Yeah, he''s bad. But'//nl//&
      'you know who''s worse!'//nl//&
      ''//nl//&
      'Grinning evilly, you check your gear, and'//nl//&
      'get ready to give the bastard a little Hell'//nl//&
      'of your own making!'
    strname(256) = 'P4TEXT'
    strtab(256) = 'The Gatekeeper''s evil face is splattered'//nl//&
      'all over the place.  As its tattered corpse'//nl//&
      'collapses, an inverted Gate forms and'//nl//&
      'sucks down the shards of the last'//nl//&
      'prototype Accelerator, not to mention the'//nl//&
      'few remaining demons.  You''re done. Hell'//nl//&
      'has gone back to pounding bad dead folks '//nl//&
      'instead of good live ones.  Remember to'//nl//&
      'tell your grandkids to put a rocket'//nl//&
      'launcher in your coffin. If you go to Hell'//nl//&
      'when you die, you''ll need it for some'//nl//&
      'final cleaning-up ...'
    strname(257) = 'P5TEXT'
    strtab(257) = 'You''ve found the second-hardest level we'//nl//&
      'got. Hope you have a saved game a level or'//nl//&
      'two previous.  If not, be prepared to die'//nl//&
      'aplenty. For master marines only.'
    strname(258) = 'P6TEXT'
    strtab(258) = 'Betcha wondered just what WAS the hardest'//nl//&
      'level we had ready for ya?  Now you know.'//nl//&
      'No one gets out alive.'
    strname(259) = 'T1TEXT'
    strtab(259) = 'You''ve fought your way out of the infested'//nl//&
      'experimental labs.   It seems that UAC has'//nl//&
      'once again gulped it down.  With their'//nl//&
      'high turnover, it must be hard for poor'//nl//&
      'old UAC to buy corporate health insurance'//nl//&
      'nowadays..'//nl//&
      ''//nl//&
      'Ahead lies the military complex, now'//nl//&
      'swarming with diseased horrors hot to get'//nl//&
      'their teeth into you. With luck, the'//nl//&
      'complex still has some warlike ordnance'//nl//&
      'laying around.'
    strname(260) = 'T2TEXT'
    strtab(260) = 'You hear the grinding of heavy machinery'//nl//&
      'ahead.  You sure hope they''re not stamping'//nl//&
      'out new hellspawn, but you''re ready to'//nl//&
      'ream out a whole herd if you have to.'//nl//&
      'They might be planning a blood feast, but'//nl//&
      'you feel about as mean as two thousand'//nl//&
      'maniacs packed into one mad killer.'//nl//&
      ''//nl//&
      'You don''t plan to go down easy.'
    strname(261) = 'T3TEXT'
    strtab(261) = 'The vista opening ahead looks real damn'//nl//&
      'familiar. Smells familiar, too -- like'//nl//&
      'fried excrement. You didn''t like this'//nl//&
      'place before, and you sure as hell ain''t'//nl//&
      'planning to like it now. The more you'//nl//&
      'brood on it, the madder you get.'//nl//&
      'Hefting your gun, an evil grin trickles'//nl//&
      'onto your face. Time to take some names.'
    strname(262) = 'T4TEXT'
    strtab(262) = 'Suddenly, all is silent, from one horizon'//nl//&
      'to the other. The agonizing echo of Hell'//nl//&
      'fades away, the nightmare sky turns to'//nl//&
      'blue, the heaps of monster corpses start '//nl//&
      'to evaporate along with the evil stench '//nl//&
      'that filled the air. Jeeze, maybe you''ve'//nl//&
      'done it. Have you really won?'//nl//&
      ''//nl//&
      'Something rumbles in the distance.'//nl//&
      'A blue light begins to glow inside the'//nl//&
      'ruined skull of the demon-spitter.'
    strname(263) = 'T5TEXT'
    strtab(263) = 'What now? Looks totally different. Kind'//nl//&
      'of like King Tut''s condo. Well,'//nl//&
      'whatever''s here can''t be any worse'//nl//&
      'than usual. Can it?  Or maybe it''s best'//nl//&
      'to let sleeping gods lie..'
    strname(264) = 'T6TEXT'
    strtab(264) = 'Time for a vacation. You''ve burst the'//nl//&
      'bowels of hell and by golly you''re ready'//nl//&
      'for a break. You mutter to yourself,'//nl//&
      'Maybe someone else can kick Hell''s ass'//nl//&
      'next time around. Ahead lies a quiet town,'//nl//&
      'with peaceful flowing water, quaint'//nl//&
      'buildings, and presumably no Hellspawn.'//nl//&
      ''//nl//&
      'As you step off the transport, you hear'//nl//&
      'the stomp of a cyberdemon''s iron shoe.'
    strname(265) = 'CC_ZOMBIE'
    strtab(265) = 'ZOMBIEMAN'
    strname(266) = 'CC_SHOTGUN'
    strtab(266) = 'SHOTGUN GUY'
    strname(267) = 'CC_HEAVY'
    strtab(267) = 'HEAVY WEAPON DUDE'
    strname(268) = 'CC_IMP'
    strtab(268) = 'IMP'
    strname(269) = 'CC_DEMON'
    strtab(269) = 'DEMON'
    strname(270) = 'CC_LOST'
    strtab(270) = 'LOST SOUL'
    strname(271) = 'CC_CACO'
    strtab(271) = 'CACODEMON'
    strname(272) = 'CC_HELL'
    strtab(272) = 'HELL KNIGHT'
    strname(273) = 'CC_BARON'
    strtab(273) = 'BARON OF HELL'
    strname(274) = 'CC_ARACH'
    strtab(274) = 'ARACHNOTRON'
    strname(275) = 'CC_PAIN'
    strtab(275) = 'PAIN ELEMENTAL'
    strname(276) = 'CC_REVEN'
    strtab(276) = 'REVENANT'
    strname(277) = 'CC_MANCU'
    strtab(277) = 'MANCUBUS'
    strname(278) = 'CC_ARCH'
    strtab(278) = 'ARCH-VILE'
    strname(279) = 'CC_SPIDER'
    strtab(279) = 'THE SPIDER MASTERMIND'
    strname(280) = 'CC_CYBER'
    strtab(280) = 'THE CYBERDEMON'
    strname(281) = 'CC_HERO'
    strtab(281) = 'OUR HERO'
  end subroutine
end module m_strings
