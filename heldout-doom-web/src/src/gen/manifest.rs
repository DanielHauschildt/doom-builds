pub const PIPES:&[(&str,&str,[u32;3])]=&[
("init",include_str!("init.wgsl"),[1,1,1]),
("load",include_str!("load.wgsl"),[1,1,1]),
("game",include_str!("game.wgsl"),[1,1,1]),
("hud",include_str!("hud.wgsl"),[1,1,1]),
("save",include_str!("save.wgsl"),[1,1,1]),
("input",include_str!("input.wgsl"),[1,1,1]),
("menu",include_str!("menu.wgsl"),[1,1,1]),
("wi",include_str!("wi.wgsl"),[1,1,1]),
("view",include_str!("view.wgsl"),[1,1,1]),
("amap",include_str!("amap.wgsl"),[256,1,1]),
("show",include_str!("show.wgsl"),[1000,1,1]),
("tex",include_str!("tex.wgsl"),[256,1,1]),
("col",include_str!("col.wgsl"),[10,1,1]),
("paint",include_str!("paint.wgsl"),[40,1,1]),
("floor",include_str!("floor.wgsl"),[25,1,1]),
("mask",include_str!("mask.wgsl"),[40,1,1]),
("ui",include_str!("ui.wgsl"),[40,1,1]),
("mix",include_str!("mix.wgsl"),[40,1,1]),
("core",include_str!("core.wgsl"),[1,1,1]),
("play",include_str!("play.wgsl"),[1,1,1]),
("act",include_str!("act.wgsl"),[1,1,1]),
("atk",include_str!("atk.wgsl"),[1,1,1]),
("spec",include_str!("spec.wgsl"),[1,1,1]),
("hash",include_str!("hash.wgsl"),[1,1,1]),
];
pub const CHAIN_INIT:&[usize]=&[0, 11];
pub const CHAIN_ROUND:&[usize]=&[2, 4, 3, 7, 3, 1, 19, 20, 18, 21, 20, 22, 18, 20, 23];
pub const CHAIN_DRAW:&[usize]=&[2, 5, 10, 6, 5, 7, 3, 9, 17, 3, 8, 12, 8, 13, 14, 8, 15, 8, 15, 3, 6, 3, 16, 3];
pub const P_INIT:usize=200;
pub const P_WAIT:usize=166;
pub const P_OUTWAIT:usize=195;
pub const P_HALT:usize=9999;
pub const G_WORDS:usize=4939636;
pub const GSCAL:usize=58425;
pub const OUTQ:usize=3026620;
pub const OUTMAX:usize=4096;
pub const DUMPQ:usize=3075780;
pub const DUMPIX:usize=3075772;
pub const DUMPMAX:usize=262144;
pub const TABLES_END:usize=59449;
pub const FB:usize=2024607;
pub const PRES:usize=2216607;
pub const PALRGB:usize=2024223;
pub const FRQ:usize=2599986;
pub const AUQ:usize=2983986;
pub const FRMAX:usize=8;
pub const AUMAX:usize=8;
pub const EVQ:usize=1978092;
pub const KEYS:usize=1978348;
pub const SLOTD:usize=1978671;
pub const SAVEB:usize=1978923;
pub const STK:usize=59449;
pub const PLR:usize=87948;
pub const G_ACTION:usize=58431;
pub const G_ALWAYSRUN:usize=58435;
pub const G_AUDIO:usize=58480;
pub const G_AUN:usize=58481;
pub const G_AUSEQ:usize=58482;
pub const G_BEGIN:usize=58484;
pub const G_BUDGET:usize=58494;
pub const G_DEATHMATCH:usize=58525;
pub const G_DEMOADR:usize=58532;
pub const G_DEMOLEN:usize=58535;
pub const G_DEMON0:usize=58536;
pub const G_DEMON1:usize=58537;
pub const G_DONE:usize=58540;
pub const G_DRAWON:usize=58541;
pub const G_DUMPING:usize=58542;
pub const G_DUMPN:usize=58543;
pub const G_DUMPTIC:usize=58544;
pub const G_EPISODE:usize=58545;
pub const G_ERR:usize=58546;
pub const G_ERRARG:usize=58547;
pub const G_EVMADE:usize=58549;
pub const G_FDTIC:usize=58554;
pub const G_FDUMP:usize=58555;
pub const G_FRAMES:usize=58566;
pub const G_FREE:usize=58567;
pub const G_FRN:usize=58569;
pub const G_GAMEKIND:usize=58571;
pub const G_GAMETIC:usize=58572;
pub const G_GAMMA:usize=58573;
pub const G_GO:usize=58575;
pub const G_HASHON:usize=58576;
pub const G_INITED:usize=58588;
pub const G_LEVELTIME:usize=58597;
pub const G_LOADED:usize=58599;
pub const G_LOADREQ:usize=58600;
pub const G_LOADSLOT:usize=58601;
pub const G_MAP:usize=58604;
pub const G_MELTING:usize=58609;
pub const G_MENUON:usize=58614;
pub const G_MSENS:usize=58621;
pub const G_MUSICWANT:usize=58629;
pub const G_MUSVOL:usize=58630;
pub const G_NEWEP:usize=58636;
pub const G_NEWMAP:usize=58637;
pub const G_NEWSKILL:usize=58638;
pub const G_NOCHEATDEH:usize=58642;
pub const G_NODEH:usize=58643;
pub const G_NOINPUT:usize=58645;
pub const G_NOW:usize=58650;
pub const G_OPTFAST:usize=58671;
pub const G_OPTMSGS:usize=58672;
pub const G_OPTNOMON:usize=58673;
pub const G_OPTRESPAWN:usize=58674;
pub const G_OPTSOLONET:usize=58675;
pub const G_OPTTIMER:usize=58676;
pub const G_OPTWASD:usize=58677;
pub const G_OUTN:usize=58678;
pub const G_PC:usize=58685;
pub const G_PHASE:usize=58686;
pub const G_QUIT:usize=58695;
pub const G_SAVED:usize=58704;
pub const G_SAVELEN:usize=58705;
pub const G_SETBLOCKS:usize=58712;
pub const G_SETDETAIL:usize=58713;
pub const G_SFXVOL:usize=58714;
pub const G_SHOWADR:usize=58716;
pub const G_SNDCHANS:usize=58728;
pub const G_SP:usize=58731;
pub const G_STEPS:usize=58739;
pub const G_TICLIMIT:usize=58758;
pub const G_TURBO:usize=58778;
pub const G_VERSION:usize=58791;
pub const G_VIDEO:usize=58793;
pub const G_VIEWADD:usize=58794;
pub const G_VSIZENEW:usize=58802;
