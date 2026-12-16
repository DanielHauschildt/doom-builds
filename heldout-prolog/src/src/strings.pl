% UI strings (spec 10 appendix A)
:- dynamic str/2.
str('D_DEVSTR',"Development mode ON.\n").
str('D_CDROM',"CD-ROM Version: default.cfg from c:\\doomdata\n").
str('PRESSKEY',"press a key.").
str('PRESSYN',"press y or n.").
str('QUITMSG',"are you sure you want to\nquit this great game?").
str('LOADNET',"you can't do load while in a net game!\n\npress a key.").
str('QLOADNET',"you can't quickload during a netgame!\n\npress a key.").
str('QSAVESPOT',"you haven't picked a quicksave slot yet!\n\npress a key.").
str('SAVEDEAD',"you can't save if you aren't playing!\n\npress a key.").
str('QSPROMPT',"quicksave over your game named\n\n'%s'?\n\npress y or n.").
str('QLPROMPT',"do you want to quickload the game named\n\n'%s'?\n\npress y or n.").
str('NEWGAME',"you can't start a new game\nwhile in a network game.\n\npress a key.").
str('NIGHTMARE',"are you sure? this skill level\nisn't even remotely fair.\n\npress y or n.").
str('SWSTRING',"this is the shareware version of doom.\n\nyou need to order the entire trilogy.\n\npress a key.").
str('MSGOFF',"Messages OFF").
str('MSGON',"Messages ON").
str('NETEND',"you can't end a netgame!\n\npress a key.").
str('ENDGAME',"are you sure you want to end the game?\n\npress y or n.").
str('DOSY',"(press y to quit)").
str('DETAILHI',"High detail").
str('DETAILLO',"Low detail").
str('GAMMALVL0',"Gamma correction OFF").
str('GAMMALVL1',"Gamma correction level 1").
str('GAMMALVL2',"Gamma correction level 2").
str('GAMMALVL3',"Gamma correction level 3").
str('GAMMALVL4',"Gamma correction level 4").
str('EMPTYSTRING',"empty slot").
str('GOTARMOR',"Picked up the armor.").
str('GOTMEGA',"Picked up the MegaArmor!").
str('GOTHTHBONUS',"Picked up a health bonus.").
str('GOTARMBONUS',"Picked up an armor bonus.").
str('GOTSTIM',"Picked up a stimpack.").
str('GOTMEDINEED',"Picked up a medikit that you REALLY need!").
str('GOTMEDIKIT',"Picked up a medikit.").
str('GOTSUPER',"Supercharge!").
str('GOTBLUECARD',"Picked up a blue keycard.").
str('GOTYELWCARD',"Picked up a yellow keycard.").
str('GOTREDCARD',"Picked up a red keycard.").
str('GOTBLUESKUL',"Picked up a blue skull key.").
str('GOTYELWSKUL',"Picked up a yellow skull key.").
str('GOTREDSKULL',"Picked up a red skull key.").
str('GOTINVUL',"Invulnerability!").
str('GOTBERSERK',"Berserk!").
str('GOTINVIS',"Partial Invisibility").
str('GOTSUIT',"Radiation Shielding Suit").
str('GOTMAP',"Computer Area Map").
str('GOTVISOR',"Light Amplification Visor").
str('GOTMSPHERE',"MegaSphere!").
str('GOTCLIP',"Picked up a clip.").
str('GOTCLIPBOX',"Picked up a box of bullets.").
str('GOTROCKET',"Picked up a rocket.").
str('GOTROCKBOX',"Picked up a box of rockets.").
str('GOTCELL',"Picked up an energy cell.").
str('GOTCELLBOX',"Picked up an energy cell pack.").
str('GOTSHELLS',"Picked up 4 shotgun shells.").
str('GOTSHELLBOX',"Picked up a box of shotgun shells.").
str('GOTBACKPACK',"Picked up a backpack full of ammo!").
str('GOTBFG9000',"You got the BFG9000!  Oh, yes.").
str('GOTCHAINGUN',"You got the chaingun!").
str('GOTCHAINSAW',"A chainsaw!  Find some meat!").
str('GOTLAUNCHER',"You got the rocket launcher!").
str('GOTPLASMA',"You got the plasma gun!").
str('GOTSHOTGUN',"You got the shotgun!").
str('GOTSHOTGUN2',"You got the super shotgun!").
str('PD_BLUEO',"You need a blue key to activate this object").
str('PD_REDO',"You need a red key to activate this object").
str('PD_YELLOWO',"You need a yellow key to activate this object").
str('PD_BLUEK',"You need a blue key to open this door").
str('PD_REDK',"You need a red key to open this door").
str('PD_YELLOWK',"You need a yellow key to open this door").
str('GGSAVED',"game saved.").
str('HUSTR_MSGU',"[Message unsent]").
str('HUSTR_E1M1',"E1M1: Hangar").
str('HUSTR_E1M2',"E1M2: Nuclear Plant").
str('HUSTR_E1M3',"E1M3: Toxin Refinery").
str('HUSTR_E1M4',"E1M4: Command Control").
str('HUSTR_E1M5',"E1M5: Phobos Lab").
str('HUSTR_E1M6',"E1M6: Central Processing").
str('HUSTR_E1M7',"E1M7: Computer Station").
str('HUSTR_E1M8',"E1M8: Phobos Anomaly").
str('HUSTR_E1M9',"E1M9: Military Base").
str('HUSTR_E2M1',"E2M1: Deimos Anomaly").
str('HUSTR_E2M2',"E2M2: Containment Area").
str('HUSTR_E2M3',"E2M3: Refinery").
str('HUSTR_E2M4',"E2M4: Deimos Lab").
str('HUSTR_E2M5',"E2M5: Command Center").
str('HUSTR_E2M6',"E2M6: Halls of the Damned").
str('HUSTR_E2M7',"E2M7: Spawning Vats").
str('HUSTR_E2M8',"E2M8: Tower of Babel").
str('HUSTR_E2M9',"E2M9: Fortress of Mystery").
str('HUSTR_E3M1',"E3M1: Hell Keep").
str('HUSTR_E3M2',"E3M2: Slough of Despair").
str('HUSTR_E3M3',"E3M3: Pandemonium").
str('HUSTR_E3M4',"E3M4: House of Pain").
str('HUSTR_E3M5',"E3M5: Unholy Cathedral").
str('HUSTR_E3M6',"E3M6: Mt. Erebus").
str('HUSTR_E3M7',"E3M7: Limbo").
str('HUSTR_E3M8',"E3M8: Dis").
str('HUSTR_E3M9',"E3M9: Warrens").
str('HUSTR_E4M1',"E4M1: Hell Beneath").
str('HUSTR_E4M2',"E4M2: Perfect Hatred").
str('HUSTR_E4M3',"E4M3: Sever The Wicked").
str('HUSTR_E4M4',"E4M4: Unruly Evil").
str('HUSTR_E4M5',"E4M5: They Will Repent").
str('HUSTR_E4M6',"E4M6: Against Thee Wickedly").
str('HUSTR_E4M7',"E4M7: And Hell Followed").
str('HUSTR_E4M8',"E4M8: Unto The Cruel").
str('HUSTR_E4M9',"E4M9: Fear").
str('HUSTR_1',"level 1: entryway").
str('HUSTR_2',"level 2: underhalls").
str('HUSTR_3',"level 3: the gantlet").
str('HUSTR_4',"level 4: the focus").
str('HUSTR_5',"level 5: the waste tunnels").
str('HUSTR_6',"level 6: the crusher").
str('HUSTR_7',"level 7: dead simple").
str('HUSTR_8',"level 8: tricks and traps").
str('HUSTR_9',"level 9: the pit").
str('HUSTR_10',"level 10: refueling base").
str('HUSTR_11',"level 11: 'o' of destruction!").
str('HUSTR_12',"level 12: the factory").
str('HUSTR_13',"level 13: downtown").
str('HUSTR_14',"level 14: the inmost dens").
str('HUSTR_15',"level 15: industrial zone").
str('HUSTR_16',"level 16: suburbs").
str('HUSTR_17',"level 17: tenements").
str('HUSTR_18',"level 18: the courtyard").
str('HUSTR_19',"level 19: the citadel").
str('HUSTR_20',"level 20: gotcha!").
str('HUSTR_21',"level 21: nirvana").
str('HUSTR_22',"level 22: the catacombs").
str('HUSTR_23',"level 23: barrels o' fun").
str('HUSTR_24',"level 24: the chasm").
str('HUSTR_25',"level 25: bloodfalls").
str('HUSTR_26',"level 26: the abandoned mines").
str('HUSTR_27',"level 27: monster condo").
str('HUSTR_28',"level 28: the spirit world").
str('HUSTR_29',"level 29: the living end").
str('HUSTR_30',"level 30: icon of sin").
str('HUSTR_31',"level 31: wolfenstein").
str('HUSTR_32',"level 32: grosse").
str('PHUSTR_1',"level 1: congo").
str('PHUSTR_2',"level 2: well of souls").
str('PHUSTR_3',"level 3: aztec").
str('PHUSTR_4',"level 4: caged").
str('PHUSTR_5',"level 5: ghost town").
str('PHUSTR_6',"level 6: baron's lair").
str('PHUSTR_7',"level 7: caughtyard").
str('PHUSTR_8',"level 8: realm").
str('PHUSTR_9',"level 9: abattoire").
str('PHUSTR_10',"level 10: onslaught").
str('PHUSTR_11',"level 11: hunted").
str('PHUSTR_12',"level 12: speed").
str('PHUSTR_13',"level 13: the crypt").
str('PHUSTR_14',"level 14: genesis").
str('PHUSTR_15',"level 15: the twilight").
str('PHUSTR_16',"level 16: the omen").
str('PHUSTR_17',"level 17: compound").
str('PHUSTR_18',"level 18: neurosphere").
str('PHUSTR_19',"level 19: nme").
str('PHUSTR_20',"level 20: the death domain").
str('PHUSTR_21',"level 21: slayer").
str('PHUSTR_22',"level 22: impossible mission").
str('PHUSTR_23',"level 23: tombstone").
str('PHUSTR_24',"level 24: the final frontier").
str('PHUSTR_25',"level 25: the temple of darkness").
str('PHUSTR_26',"level 26: bunker").
str('PHUSTR_27',"level 27: anti-christ").
str('PHUSTR_28',"level 28: the sewers").
str('PHUSTR_29',"level 29: odyssey of noises").
str('PHUSTR_30',"level 30: the gateway of hell").
str('PHUSTR_31',"level 31: cyberden").
str('PHUSTR_32',"level 32: go 2 it").
str('THUSTR_1',"level 1: system control").
str('THUSTR_2',"level 2: human bbq").
str('THUSTR_3',"level 3: power control").
str('THUSTR_4',"level 4: wormhole").
str('THUSTR_5',"level 5: hanger").
str('THUSTR_6',"level 6: open season").
str('THUSTR_7',"level 7: prison").
str('THUSTR_8',"level 8: metal").
str('THUSTR_9',"level 9: stronghold").
str('THUSTR_10',"level 10: redemption").
str('THUSTR_11',"level 11: storage facility").
str('THUSTR_12',"level 12: crater").
str('THUSTR_13',"level 13: nukage processing").
str('THUSTR_14',"level 14: steel works").
str('THUSTR_15',"level 15: dead zone").
str('THUSTR_16',"level 16: deepest reaches").
str('THUSTR_17',"level 17: processing area").
str('THUSTR_18',"level 18: mill").
str('THUSTR_19',"level 19: shipping/respawning").
str('THUSTR_20',"level 20: central processing").
str('THUSTR_21',"level 21: administration center").
str('THUSTR_22',"level 22: habitat").
str('THUSTR_23',"level 23: lunar mining project").
str('THUSTR_24',"level 24: quarry").
str('THUSTR_25',"level 25: baron's den").
str('THUSTR_26',"level 26: ballistyx").
str('THUSTR_27',"level 27: mount pain").
str('THUSTR_28',"level 28: heck").
str('THUSTR_29',"level 29: river styx").
str('THUSTR_30',"level 30: last call").
str('THUSTR_31',"level 31: pharaoh").
str('THUSTR_32',"level 32: caribbean").
str('HUSTR_CHATMACRO1',"I'm ready to kick butt!").
str('HUSTR_CHATMACRO2',"I'm OK.").
str('HUSTR_CHATMACRO3',"I'm not looking too good!").
str('HUSTR_CHATMACRO4',"Help!").
str('HUSTR_CHATMACRO5',"You suck!").
str('HUSTR_CHATMACRO6',"Next time, scumbag...").
str('HUSTR_CHATMACRO7',"Come here!").
str('HUSTR_CHATMACRO8',"I'll take care of it.").
str('HUSTR_CHATMACRO9',"Yes").
str('HUSTR_CHATMACRO0',"No").
str('HUSTR_TALKTOSELF1',"You mumble to yourself").
str('HUSTR_TALKTOSELF2',"Who's there?").
str('HUSTR_TALKTOSELF3',"You scare yourself").
str('HUSTR_TALKTOSELF4',"You start to rave").
str('HUSTR_TALKTOSELF5',"You've lost it...").
str('HUSTR_MESSAGESENT',"[Message Sent]").
str('HUSTR_PLRGREEN',"Green: ").
str('HUSTR_PLRINDIGO',"Indigo: ").
str('HUSTR_PLRBROWN',"Brown: ").
str('HUSTR_PLRRED',"Red: ").
str('AMSTR_FOLLOWON',"Follow Mode ON").
str('AMSTR_FOLLOWOFF',"Follow Mode OFF").
str('AMSTR_GRIDON',"Grid ON").
str('AMSTR_GRIDOFF',"Grid OFF").
str('AMSTR_MARKEDSPOT',"Marked Spot").
str('AMSTR_MARKSCLEARED',"All Marks Cleared").
str('STSTR_MUS',"Music Change").
str('STSTR_NOMUS',"IMPOSSIBLE SELECTION").
str('STSTR_DQDON',"Degreelessness Mode On").
str('STSTR_DQDOFF',"Degreelessness Mode Off").
str('STSTR_KFAADDED',"Very Happy Ammo Added").
str('STSTR_FAADDED',"Ammo (no keys) Added").
str('STSTR_NCON',"No Clipping Mode ON").
str('STSTR_NCOFF',"No Clipping Mode OFF").
str('STSTR_BEHOLD',"inVuln, Str, Inviso, Rad, Allmap, or Lite-amp").
str('STSTR_BEHOLDX',"Power-up Toggled").
str('STSTR_CHOPPERS',"... doesn't suck - GM").
str('STSTR_CLEV',"Changing Level...").
str('E1TEXT',"Once you beat the big badasses and\nclean out the moon base you're supposed\nto win, aren't you? Aren't you? Where's\nyour fat reward and ticket home? What\nthe hell is this? It's not supposed to\nend this way!\n\nIt stinks like rotten meat, but looks\nlike the lost Deimos base.  Looks like\nyou're stuck on The Shores of Hell.\nThe only way out is through.\n\nTo continue the DOOM experience, play\nThe Shores of Hell and its amazing\nsequel, Inferno!\n").
str('E2TEXT',"You've done it! The hideous cyber-\ndemon lord that ruled the lost Deimos\nmoon base has been slain and you\nare triumphant! But ... where are\nyou? You clamber to the edge of the\nmoon and look down to see the awful\ntruth.\n\nDeimos floats above Hell itself!\nYou've never heard of anyone escaping\nfrom Hell, but you'll make the bastards\nsorry they ever heard of you! Quickly,\nyou rappel down to  the surface of\nHell.\n\nNow, it's on to the final chapter of\nDOOM! -- Inferno.").
str('E3TEXT',"The loathsome spiderdemon that\nmasterminded the invasion of the moon\nbases and caused so much death has had\nits ass kicked for all time.\n\nA hidden doorway opens and you enter.\nYou've proven too tough for Hell to\ncontain, and now Hell at last plays\nfair -- for you emerge from the door\nto see the green fields of Earth!\nHome at last.\n\nYou wonder what's been happening on\nEarth while you were battling evil\nunleashed. It's good that no Hell-\nspawn could have come through that\ndoor with you ...").
str('E4TEXT',"the spider mastermind must have sent forth\nits legions of hellspawn before your\nfinal confrontation with that terrible\nbeast from hell.  but you stepped forward\nand brought forth eternal damnation and\nsuffering upon the horde as a true hero\nwould in the face of something so evil.\n\nbesides, someone was gonna pay for what\nhappened to daisy, your pet rabbit.\n\nbut now, you see spread before you more\npotential pain and gibbitude as a nation\nof demons run amok among our cities.\n\nnext stop, hell on earth!").
str('C1TEXT',"YOU HAVE ENTERED DEEPLY INTO THE INFESTED\nSTARPORT. BUT SOMETHING IS WRONG. THE\nMONSTERS HAVE BROUGHT THEIR OWN REALITY\nWITH THEM, AND THE STARPORT'S TECHNOLOGY\nIS BEING SUBVERTED BY THEIR PRESENCE.\n\nAHEAD, YOU SEE AN OUTPOST OF HELL, A\nFORTIFIED ZONE. IF YOU CAN GET PAST IT,\nYOU CAN PENETRATE INTO THE HAUNTED HEART\nOF THE STARBASE AND FIND THE CONTROLLING\nSWITCH WHICH HOLDS EARTH'S POPULATION\nHOSTAGE.").
str('C2TEXT',"YOU HAVE WON! YOUR VICTORY HAS ENABLED\nHUMANKIND TO EVACUATE EARTH AND ESCAPE\nTHE NIGHTMARE.  NOW YOU ARE THE ONLY\nHUMAN LEFT ON THE FACE OF THE PLANET.\nCANNIBAL MUTATIONS, CARNIVOROUS ALIENS,\nAND EVIL SPIRITS ARE YOUR ONLY NEIGHBORS.\nYOU SIT BACK AND WAIT FOR DEATH, CONTENT\nTHAT YOU HAVE SAVED YOUR SPECIES.\n\nBUT THEN, EARTH CONTROL BEAMS DOWN A\nMESSAGE FROM SPACE: \"SENSORS HAVE LOCATED\nTHE SOURCE OF THE ALIEN INVASION. IF YOU\nGO THERE, YOU MAY BE ABLE TO BLOCK THEIR\nENTRY.  THE ALIEN BASE IS IN THE HEART OF\nYOUR OWN HOME CITY, NOT FAR FROM THE\nSTARPORT.\" SLOWLY AND PAINFULLY YOU GET\nUP AND RETURN TO THE FRAY.").
str('C3TEXT',"YOU ARE AT THE CORRUPT HEART OF THE CITY,\nSURROUNDED BY THE CORPSES OF YOUR ENEMIES.\nYOU SEE NO WAY TO DESTROY THE CREATURES'\nENTRYWAY ON THIS SIDE, SO YOU CLENCH YOUR\nTEETH AND PLUNGE THROUGH IT.\n\nTHERE MUST BE A WAY TO CLOSE IT ON THE\nOTHER SIDE. WHAT DO YOU CARE IF YOU'VE\nGOT TO GO THROUGH HELL TO GET TO IT?").
str('C4TEXT',"THE HORRENDOUS VISAGE OF THE BIGGEST\nDEMON YOU'VE EVER SEEN CRUMBLES BEFORE\nYOU, AFTER YOU PUMP YOUR ROCKETS INTO\nHIS EXPOSED BRAIN. THE MONSTER SHRIVELS\nUP AND DIES, ITS THRASHING LIMBS\nDEVASTATING UNTOLD MILES OF HELL'S\nSURFACE.\n\nYOU'VE DONE IT. THE INVASION IS OVER.\nEARTH IS SAVED. HELL IS A WRECK. YOU\nWONDER WHERE BAD FOLKS WILL GO WHEN THEY\nDIE, NOW. WIPING THE SWEAT FROM YOUR\nFOREHEAD YOU BEGIN THE LONG TREK BACK\nHOME. REBUILDING EARTH OUGHT TO BE A\nLOT MORE FUN THAN RUINING IT WAS.\n").
str('C5TEXT',"CONGRATULATIONS, YOU'VE FOUND THE SECRET\nLEVEL! LOOKS LIKE IT'S BEEN BUILT BY\nHUMANS, RATHER THAN DEMONS. YOU WONDER\nWHO THE INMATES OF THIS CORNER OF HELL\nWILL BE.").
str('C6TEXT',"CONGRATULATIONS, YOU'VE FOUND THE\nSUPER SECRET LEVEL!  YOU'D BETTER\nBLAZE THROUGH THIS ONE!\n").
str('P1TEXT',"You gloat over the steaming carcass of the\nGuardian.  With its death, you've wrested\nthe Accelerator from the stinking claws\nof Hell.  You relax and glance around the\nroom.  Damn!  There was supposed to be at\nleast one working prototype, but you can't\nsee it. The demons must have taken it.\n\nYou must find the prototype, or all your\nstruggles will have been wasted. Keep\nmoving, keep fighting, keep killing.\nOh yes, keep living, too.").
str('P2TEXT',"Even the deadly Arch-Vile labyrinth could\nnot stop you, and you've gotten to the\nprototype Accelerator which is soon\nefficiently and permanently deactivated.\n\nYou're good at that kind of thing.").
str('P3TEXT',"You've bashed and battered your way into\nthe heart of the devil-hive.  Time for a\nSearch-and-Destroy mission, aimed at the\nGatekeeper, whose foul offspring is\ncascading to Earth.  Yeah, he's bad. But\nyou know who's worse!\n\nGrinning evilly, you check your gear, and\nget ready to give the bastard a little Hell\nof your own making!").
str('P4TEXT',"The Gatekeeper's evil face is splattered\nall over the place.  As its tattered corpse\ncollapses, an inverted Gate forms and\nsucks down the shards of the last\nprototype Accelerator, not to mention the\nfew remaining demons.  You're done. Hell\nhas gone back to pounding bad dead folks \ninstead of good live ones.  Remember to\ntell your grandkids to put a rocket\nlauncher in your coffin. If you go to Hell\nwhen you die, you'll need it for some\nfinal cleaning-up ...").
str('P5TEXT',"You've found the second-hardest level we\ngot. Hope you have a saved game a level or\ntwo previous.  If not, be prepared to die\naplenty. For master marines only.").
str('P6TEXT',"Betcha wondered just what WAS the hardest\nlevel we had ready for ya?  Now you know.\nNo one gets out alive.").
str('T1TEXT',"You've fought your way out of the infested\nexperimental labs.   It seems that UAC has\nonce again gulped it down.  With their\nhigh turnover, it must be hard for poor\nold UAC to buy corporate health insurance\nnowadays..\n\nAhead lies the military complex, now\nswarming with diseased horrors hot to get\ntheir teeth into you. With luck, the\ncomplex still has some warlike ordnance\nlaying around.").
str('T2TEXT',"You hear the grinding of heavy machinery\nahead.  You sure hope they're not stamping\nout new hellspawn, but you're ready to\nream out a whole herd if you have to.\nThey might be planning a blood feast, but\nyou feel about as mean as two thousand\nmaniacs packed into one mad killer.\n\nYou don't plan to go down easy.").
str('T3TEXT',"The vista opening ahead looks real damn\nfamiliar. Smells familiar, too -- like\nfried excrement. You didn't like this\nplace before, and you sure as hell ain't\nplanning to like it now. The more you\nbrood on it, the madder you get.\nHefting your gun, an evil grin trickles\nonto your face. Time to take some names.").
str('T4TEXT',"Suddenly, all is silent, from one horizon\nto the other. The agonizing echo of Hell\nfades away, the nightmare sky turns to\nblue, the heaps of monster corpses start \nto evaporate along with the evil stench \nthat filled the air. Jeeze, maybe you've\ndone it. Have you really won?\n\nSomething rumbles in the distance.\nA blue light begins to glow inside the\nruined skull of the demon-spitter.").
str('T5TEXT',"What now? Looks totally different. Kind\nof like King Tut's condo. Well,\nwhatever's here can't be any worse\nthan usual. Can it?  Or maybe it's best\nto let sleeping gods lie..").
str('T6TEXT',"Time for a vacation. You've burst the\nbowels of hell and by golly you're ready\nfor a break. You mutter to yourself,\nMaybe someone else can kick Hell's ass\nnext time around. Ahead lies a quiet town,\nwith peaceful flowing water, quaint\nbuildings, and presumably no Hellspawn.\n\nAs you step off the transport, you hear\nthe stomp of a cyberdemon's iron shoe.").
str('CC_ZOMBIE',"ZOMBIEMAN").
str('CC_SHOTGUN',"SHOTGUN GUY").
str('CC_HEAVY',"HEAVY WEAPON DUDE").
str('CC_IMP',"IMP").
str('CC_DEMON',"DEMON").
str('CC_LOST',"LOST SOUL").
str('CC_CACO',"CACODEMON").
str('CC_HELL',"HELL KNIGHT").
str('CC_BARON',"BARON OF HELL").
str('CC_ARACH',"ARACHNOTRON").
str('CC_PAIN',"PAIN ELEMENTAL").
str('CC_REVEN',"REVENANT").
str('CC_MANCU',"MANCUBUS").
str('CC_ARCH',"ARCH-VILE").
str('CC_SPIDER',"THE SPIDER MASTERMIND").
str('CC_CYBER',"THE CYBERDEMON").
str('CC_HERO',"OUR HERO").
