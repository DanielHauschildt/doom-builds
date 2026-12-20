// e_sectors_states.vh -- states of the sectors area (chapter 08): p_spec.c p_doors.c p_floor.c
// p_ceilng.c p_plats.c p_lights.c p_switch.c p_telept.c, translated statement by statement.
// Non-leaf functions push one frame at entry (CONVENTIONS §5).  Arguments are copied into the
// function's own local registers in the entry state (the frame holds the previous activation's
// locals), and only the locals are read after a call.  GPLv2.

            // =====================================================================================
            // p_spec.c -- neighbors (ch08 §0.1, §0.2)
            // =====================================================================================
            // ---- P_SectorLine (leaf) ----
            S_P_SECTORLINE:   `MRD(P_SectorLine_sec + SEC_LINES, S_PSL_1)
            S_PSL_1:          `MRD(mrd + P_SectorLine_i, S_PSL_2)
            S_PSL_2:          begin rv0 <= mrd; `RET_LEAF; end
            // ---- getNextSector (leaf): §0.1 the two-sided flag alone decides ----
            S_GETNEXTSECTOR:  `MRD(getNextSector_line + LN_FLAGS, S_GNS_1)
            S_GNS_1: begin
                if ((mrd & SX_ML_TWOSIDED) == 0) begin rv0 <= 0; `RET_LEAF; end
                else `MRD(getNextSector_line + LN_FRONTSEC, S_GNS_2)
            end
            S_GNS_2: begin
                if (mrd == getNextSector_sec) `MRD(getNextSector_line + LN_BACKSEC, S_GNS_3)
                else begin rv0 <= mrd; `RET_LEAF; end
            end
            S_GNS_3:          begin rv0 <= mrd; `RET_LEAF; end
            // ---- P_FindSectorFromTag (leaf): §0.1 tagged sectors in map order ----
            S_P_FINDSECTORFROMTAG: begin fst_i <= P_FindSectorFromTag_start + 1; st <= S_FST_1; end
            S_FST_1: begin
                if ($signed(fst_i) >= $signed(numsectors)) begin rv0 <= 32'hFFFFFFFF; `RET_LEAF; end
                else `MRD(SECTORS_BASE + (fst_i << SEC_SHIFT) + SEC_TAG, S_FST_2)
            end
            S_FST_2: begin
                if (mrd == P_FindSectorFromTag_tag) begin rv0 <= fst_i; `RET_LEAF; end
                else begin fst_i <= fst_i + 1; st <= S_FST_1; end
            end
            // ---- §0.2 neighbor scan (one leaf, 7 modes): P_FindLowestFloorSurrounding (0),
            //      P_FindHighestFloorSurrounding (1), P_FindNextHighestFloor (2),
            //      P_FindLowestCeilingSurrounding (3), P_FindHighestCeilingSurrounding (4),
            //      P_FindMinSurroundingLight (5), brightest neighbor of EV_LightTurnOn (6) ----
            S_P_FINDLOWESTFLOORSURROUNDING: begin
                nb_sec <= P_FindLowestFloorSurrounding_sec; nb_mode <= 0;
                `MRD(P_FindLowestFloorSurrounding_sec + SEC_FLOORH, S_NB_INIT)
            end
            S_NB_INIT: begin nb_val <= mrd; st <= S_NB_START; end      // own floor
            S_P_FINDHIGHESTFLOORSURROUNDING: begin
                nb_sec <= P_FindHighestFloorSurrounding_sec; nb_mode <= 1; nb_val <= 32'hFE0C0000;  // -500*FRACUNIT
                st <= S_NB_START;
            end
            S_P_FINDNEXTHIGHESTFLOOR: begin
                nb_sec <= P_FindNextHighestFloor_sec; nb_mode <= 2; nb_val <= 0; nb_h <= 0;
                nb_lim <= P_FindNextHighestFloor_currentheight; nb_cur <= P_FindNextHighestFloor_currentheight;
                st <= S_NB_START;
            end
            S_P_FINDLOWESTCEILINGSURROUNDING: begin
                nb_sec <= P_FindLowestCeilingSurrounding_sec; nb_mode <= 3; nb_val <= 32'h7FFFFFFF; st <= S_NB_START;
            end
            S_P_FINDHIGHESTCEILINGSURROUNDING: begin
                nb_sec <= P_FindHighestCeilingSurrounding_sec; nb_mode <= 4; nb_val <= 0; st <= S_NB_START;
            end
            S_P_FINDMINSURROUNDINGLIGHT: begin
                nb_sec <= P_FindMinSurroundingLight_sec; nb_mode <= 5; nb_val <= P_FindMinSurroundingLight_max; st <= S_NB_START;
            end
            S_NB_MAXLIGHT: begin nb_mode <= 6; st <= S_NB_START; end    // caller sets nb_sec, nb_val
            S_NB_START: `MRD(nb_sec + SEC_LINECOUNT, S_NB_1)
            S_NB_1: begin nb_n <= mrd; nb_i <= 0; `MRD(nb_sec + SEC_LINES, S_NB_2) end
            S_NB_2: begin nb_lines <= mrd; st <= S_NB_LOOP; end
            S_NB_LOOP: begin
                if ($signed(nb_i) < $signed(nb_n)) `MRD(nb_lines + nb_i, S_NB_3)
                else begin rv0 <= (nb_mode == 2) ? ((nb_h != 0) ? nb_val : nb_cur) : nb_val; `RET_LEAF; end
            end
            S_NB_3: begin nb_line <= mrd; `MRD(mrd + LN_FLAGS, S_NB_4) end
            S_NB_4: begin
                if ((mrd & SX_ML_TWOSIDED) != 0) `MRD(nb_line + LN_FRONTSEC, S_NB_5)
                else begin nb_i <= nb_i + 1; st <= S_NB_LOOP; end
            end
            S_NB_5: begin
                if (mrd == nb_sec) `MRD(nb_line + LN_BACKSEC, S_NB_6)
                else begin nb_oth <= mrd; st <= S_NB_7; end
            end
            S_NB_6: begin nb_oth <= mrd; st <= S_NB_7; end
            S_NB_7: begin
                if (nb_oth == 0) begin nb_i <= nb_i + 1; st <= S_NB_LOOP; end
                else `MRD(nb_oth + ((nb_mode <= 2) ? SEC_FLOORH : (nb_mode <= 4) ? SEC_CEILH : SEC_LIGHT), S_NB_8)
            end
            S_NB_8: begin
                nb_i <= nb_i + 1; st <= S_NB_LOOP;
                case (nb_mode)
                    0, 3, 5: if ($signed(mrd) < $signed(nb_val)) nb_val <= mrd;
                    1, 4, 6: if ($signed(mrd) > $signed(nb_val)) nb_val <= mrd;
                    default: begin    // 2: next highest floor with the overflow rule (decision #9)
                        if ($signed(mrd) > $signed(nb_lim)) begin
                            if (nb_h == 22) begin err_code <= 8'hA1; st <= S_HALT; end   // 23rd
                            else begin
                                if (nb_h == 0 || $signed(mrd) < $signed(nb_val)) nb_val <= mrd;
                                nb_h <= nb_h + 1;
                                if (nb_h == 21) nb_lim <= mrd;                           // 22nd
                            end
                        end
                    end
                endcase
            end

            // ---- P_NewMover (p_spec.c): TH_Alloc + kind + P_AddThinker + MV_SECTOR (00 §5) ----
            S_P_NEWMOVER: begin
                `PUSHF({nm_kind, nm_sec, nm_th, 384'd0})
                nm_kind <= P_NewMover_kind; nm_sec <= P_NewMover_sec;
                `CALL(S_THALLOC, S_NM_1)
            end
            S_NM_1:   begin nm_th <= rv0; `MWR(rv0 + TH_KIND, nm_kind, S_NM_2) end
            S_NM_2:   begin at_th <= nm_th; `CALL(S_ADDTH, S_NM_3) end
            S_NM_3:   `MWR(nm_th + MV_SECTOR, nm_sec, S_NM_4)
            S_NM_4:   begin rv0 <= nm_th; `POPF(S_NM_RST) end
            S_NM_RST: begin {nm_kind, nm_sec, nm_th} <= `FRAME >> 384; st <= `FRAME_RET; end

            // ---- T_RunMover (p_spec.c): dispatch on TH_KIND (tail jumps keep call_ret) ----
            S_T_RUNMOVER: `MRD(T_RunMover_th + TH_KIND, S_RM_1)
            S_RM_1: begin
                case (mrd)
                    TK_DOOR:    begin T_VerticalDoor_door <= T_RunMover_th; st <= S_T_VERTICALDOOR; end
                    TK_FLOOR:   begin T_MoveFloor_fl      <= T_RunMover_th; st <= S_T_MOVEFLOOR; end
                    TK_CEILING: begin T_MoveCeiling_c     <= T_RunMover_th; st <= S_T_MOVECEILING; end
                    TK_PLAT:    begin T_PlatRaise_plat    <= T_RunMover_th; st <= S_T_PLATRAISE; end
                    TK_FLASH:   begin T_LightFlash_f      <= T_RunMover_th; st <= S_T_LIGHTFLASH; end
                    TK_STROBE:  begin T_StrobeFlash_f     <= T_RunMover_th; st <= S_T_STROBEFLASH; end
                    TK_GLOW:    begin T_Glow_g            <= T_RunMover_th; st <= S_T_GLOW; end
                    TK_FIRE:    begin T_FireFlicker_f     <= T_RunMover_th; st <= S_T_FIREFLICKER; end
                    default:    `RET_LEAF;
                endcase
            end

            // =====================================================================================
            // p_spec.c -- P_CrossSpecialLine (ch08 §1.1, §2)
            // =====================================================================================
            S_P_CROSSSPECIALLINE: begin
                `PUSHF({cx_line, cx_side, cx_thing, cx_pl, 352'd0})
                cx_line <= P_CrossSpecialLine_line; cx_side <= P_CrossSpecialLine_side; cx_thing <= P_CrossSpecialLine_thing;
                `MRD(P_CrossSpecialLine_thing + MO_PLAYER, S_CX_1)
            end
            S_CX_1: begin
                cx_pl <= mrd;
                if (mrd != 0) `MRD(cx_line + LN_SPECIAL, S_CX_GO)
                else `MRD(cx_thing + MO_TYPE, S_CX_2)
            end
            S_CX_2: begin   // §1.1 rule 1: these missiles trigger nothing
                if (mrd == MT_ROCKET || mrd == MT_PLASMA_SHOT || mrd == MT_BFG_SHOT ||
                    mrd == MT_IMP_SHOT || mrd == MT_CACODEMON_SHOT || mrd == MT_BARON_SHOT) st <= S_CX_EXIT;
                else `MRD(cx_line + LN_SPECIAL, S_CX_3)
            end
            S_CX_3: begin   // §1.1 rule 2
                if (mrd == 39 || mrd == 97 || mrd == 125 || mrd == 126 || mrd == 4 || mrd == 10 || mrd == 88)
                    `MRD(cx_line + LN_SPECIAL, S_CX_GO)
                else st <= S_CX_EXIT;
            end
            S_CX_GO: begin
                case (mrd)
                    // ---- once ----
                    2:   `SX_DOOR(cx_line, 3, S_CX_ONCE)
                    3:   `SX_DOOR(cx_line, 2, S_CX_ONCE)
                    4:   `SX_DOOR(cx_line, 0, S_CX_ONCE)
                    5:   `SX_FLOOR(cx_line, 3, S_CX_ONCE)
                    6:   `SX_CEIL(cx_line, 4, S_CX_ONCE)
                    8:   `SX_STAIRS(cx_line, 0, S_CX_ONCE)
                    10:  `SX_PLAT(cx_line, 1, 0, S_CX_ONCE)
                    12:  `SX_LIGHT(cx_line, 0, S_CX_ONCE)
                    13:  `SX_LIGHT(cx_line, 255, S_CX_ONCE)
                    16:  `SX_DOOR(cx_line, 1, S_CX_ONCE)
                    17:  begin EV_StartLightStrobing_line <= cx_line; `CALL(S_EV_STARTLIGHTSTROBING, S_CX_ONCE) end
                    19:  `SX_FLOOR(cx_line, 0, S_CX_ONCE)
                    22:  `SX_PLAT(cx_line, 3, 0, S_CX_ONCE)
                    25:  `SX_CEIL(cx_line, 3, S_CX_ONCE)
                    30:  `SX_FLOOR(cx_line, 5, S_CX_ONCE)
                    35:  `SX_LIGHT(cx_line, 35, S_CX_ONCE)
                    36:  `SX_FLOOR(cx_line, 2, S_CX_ONCE)
                    37:  `SX_FLOOR(cx_line, 6, S_CX_ONCE)
                    38:  `SX_FLOOR(cx_line, 1, S_CX_ONCE)
                    39:  `SX_TELE(cx_line, cx_side, cx_thing, S_CX_ONCE)
                    40:  `SX_CEIL(cx_line, 1, S_CX_40)          // §2.3 then the floor part (kept)
                    44:  `SX_CEIL(cx_line, 2, S_CX_ONCE)
                    52:  `CALL(S_G_EXITLEVEL, S_CX_EXIT)          // §2.5 "again"
                    53:  `SX_PLAT(cx_line, 0, 0, S_CX_ONCE)
                    54:  begin EV_StopPlat_line <= cx_line; `CALL(S_EV_STOPPLAT, S_CX_ONCE) end
                    56:  `SX_FLOOR(cx_line, 9, S_CX_ONCE)
                    57:  begin EV_CeilingCrushStop_line <= cx_line; `CALL(S_EV_CEILINGCRUSHSTOP, S_CX_ONCE) end
                    58:  `SX_FLOOR(cx_line, 7, S_CX_ONCE)
                    59:  `SX_FLOOR(cx_line, 8, S_CX_ONCE)
                    100: `SX_STAIRS(cx_line, 1, S_CX_ONCE)
                    104: begin EV_TurnTagLightsOff_line <= cx_line; `CALL(S_EV_TURNTAGLIGHTSOFF, S_CX_ONCE) end
                    108: `SX_DOOR(cx_line, 5, S_CX_ONCE)
                    109: `SX_DOOR(cx_line, 6, S_CX_ONCE)
                    110: `SX_DOOR(cx_line, 7, S_CX_ONCE)
                    119: `SX_FLOOR(cx_line, 4, S_CX_ONCE)
                    121: `SX_PLAT(cx_line, 4, 0, S_CX_ONCE)
                    124: `CALL(S_G_SECRETEXITLEVEL, S_CX_EXIT)    // §2.5 "again"
                    125: begin   // §2.5 not for players; a player's body doesn't use it up
                        if (cx_pl == 0) `SX_TELE(cx_line, cx_side, cx_thing, S_CX_ONCE)
                        else st <= S_CX_EXIT;
                    end
                    130: `SX_FLOOR(cx_line, 10, S_CX_ONCE)
                    141: `SX_CEIL(cx_line, 5, S_CX_ONCE)
                    // ---- again ----
                    72:  `SX_CEIL(cx_line, 2, S_CX_EXIT)
                    73:  `SX_CEIL(cx_line, 3, S_CX_EXIT)
                    74:  begin EV_CeilingCrushStop_line <= cx_line; `CALL(S_EV_CEILINGCRUSHSTOP, S_CX_EXIT) end
                    75:  `SX_DOOR(cx_line, 2, S_CX_EXIT)
                    76:  `SX_DOOR(cx_line, 1, S_CX_EXIT)
                    77:  `SX_CEIL(cx_line, 4, S_CX_EXIT)
                    79:  `SX_LIGHT(cx_line, 35, S_CX_EXIT)
                    80:  `SX_LIGHT(cx_line, 0, S_CX_EXIT)
                    81:  `SX_LIGHT(cx_line, 255, S_CX_EXIT)
                    82:  `SX_FLOOR(cx_line, 1, S_CX_EXIT)
                    83:  `SX_FLOOR(cx_line, 0, S_CX_EXIT)
                    84:  `SX_FLOOR(cx_line, 6, S_CX_EXIT)
                    86:  `SX_DOOR(cx_line, 3, S_CX_EXIT)
                    87:  `SX_PLAT(cx_line, 0, 0, S_CX_EXIT)
                    88:  `SX_PLAT(cx_line, 1, 0, S_CX_EXIT)
                    89:  begin EV_StopPlat_line <= cx_line; `CALL(S_EV_STOPPLAT, S_CX_EXIT) end
                    90:  `SX_DOOR(cx_line, 0, S_CX_EXIT)
                    91:  `SX_FLOOR(cx_line, 3, S_CX_EXIT)
                    92:  `SX_FLOOR(cx_line, 7, S_CX_EXIT)
                    93:  `SX_FLOOR(cx_line, 8, S_CX_EXIT)
                    94:  `SX_FLOOR(cx_line, 9, S_CX_EXIT)
                    95:  `SX_PLAT(cx_line, 3, 0, S_CX_EXIT)
                    96:  `SX_FLOOR(cx_line, 5, S_CX_EXIT)
                    97:  `SX_TELE(cx_line, cx_side, cx_thing, S_CX_EXIT)
                    98:  `SX_FLOOR(cx_line, 2, S_CX_EXIT)
                    105: `SX_DOOR(cx_line, 5, S_CX_EXIT)
                    106: `SX_DOOR(cx_line, 6, S_CX_EXIT)
                    107: `SX_DOOR(cx_line, 7, S_CX_EXIT)
                    120: `SX_PLAT(cx_line, 4, 0, S_CX_EXIT)
                    126: begin
                        if (cx_pl == 0) `SX_TELE(cx_line, cx_side, cx_thing, S_CX_EXIT)
                        else st <= S_CX_EXIT;
                    end
                    128: `SX_FLOOR(cx_line, 4, S_CX_EXIT)
                    129: `SX_FLOOR(cx_line, 10, S_CX_EXIT)
                    default: st <= S_CX_EXIT;
                endcase
            end
            S_CX_40:   `SX_FLOOR(cx_line, 1, S_CX_ONCE)
            S_CX_ONCE: `MWR(cx_line + LN_SPECIAL, 0, S_CX_EXIT)
            S_CX_EXIT: `POPF(S_CX_RST)
            S_CX_RST:  begin {cx_line, cx_side, cx_thing, cx_pl} <= `FRAME >> 352; st <= `FRAME_RET; end

            // =====================================================================================
            // p_spec.c -- P_ShootSpecialLine (ch08 §1.3)
            // =====================================================================================
            S_P_SHOOTSPECIALLINE: begin
                `PUSHF({sh_line, 448'd0})
                sh_line <= P_ShootSpecialLine_line;
                `MRD(P_ShootSpecialLine_thing + MO_PLAYER, S_SH_1)
            end
            S_SH_1: begin sh_pl <= mrd; `MRD(sh_line + LN_SPECIAL, S_SH_2) end
            S_SH_2: begin
                if (sh_pl == 0 && mrd != 46) st <= S_SH_EXIT;
                else case (mrd)
                    24: `SX_FLOOR(sh_line, 3, S_SH_3)
                    46: `SX_DOOR(sh_line, 3, S_SH_4)
                    47: `SX_PLAT(sh_line, 3, 0, S_SH_3)
                    default: st <= S_SH_EXIT;
                endcase
            end
            S_SH_3:    `SX_CST(sh_line, 0, S_SH_EXIT)
            S_SH_4:    `SX_CST(sh_line, 1, S_SH_EXIT)
            S_SH_EXIT: `POPF(S_SH_RST)
            S_SH_RST:  begin sh_line <= `FRAME >> 448; st <= `FRAME_RET; end

            // =====================================================================================
            // p_spec.c -- P_UseSpecialLine (ch08 §1.2) -> rv0
            // =====================================================================================
            S_P_USESPECIALLINE: begin
                `PUSHF({ul_line, ul_again, 416'd0})
                ul_line <= P_UseSpecialLine_line; ul_thing <= P_UseSpecialLine_thing; ul_side <= P_UseSpecialLine_side;
                `MRD(P_UseSpecialLine_line + LN_SPECIAL, S_UL_1)
            end
            S_UL_1: begin   // step 1: from the back nothing happens; 124 counts as a success
                ul_sp <= mrd;
                if (ul_side != 0 && mrd != 124) begin rv0 <= 0; st <= S_UL_EXIT; end
                else `MRD(ul_thing + MO_PLAYER, S_UL_2)
            end
            S_UL_2: begin   // step 2: other objects
                if (mrd != 0) st <= S_UL_GO;
                else `MRD(ul_line + LN_FLAGS, S_UL_3)
            end
            S_UL_3: begin
                if ((mrd & SX_ML_SECRET) != 0) begin rv0 <= 0; st <= S_UL_EXIT; end
                else if (!(ul_sp == 1 || ul_sp == 32 || ul_sp == 33 || ul_sp == 34)) begin rv0 <= 0; st <= S_UL_EXIT; end
                else st <= S_UL_GO;
            end
            S_UL_GO: begin  // step 3 / §2
                case (ul_sp)
                    1, 26, 27, 28, 31, 32, 33, 34, 117, 118:
                         begin EV_VerticalDoor_line <= ul_line; EV_VerticalDoor_thing <= ul_thing; `CALL(S_EV_VERTICALDOOR, S_UL_RET1) end
                    // switches, once
                    7:   begin ul_again <= 0; `SX_STAIRS(ul_line, 0, S_UL_SW) end
                    9:   begin ul_again <= 0; EV_DoDonut_line <= ul_line; `CALL(S_EV_DODONUT, S_UL_SW) end
                    11:  `SX_CST(ul_line, 0, S_UL_11)
                    14:  begin ul_again <= 0; `SX_PLAT(ul_line, 2, 32, S_UL_SW) end
                    15:  begin ul_again <= 0; `SX_PLAT(ul_line, 2, 24, S_UL_SW) end
                    18:  begin ul_again <= 0; `SX_FLOOR(ul_line, 4, S_UL_SW) end
                    20:  begin ul_again <= 0; `SX_PLAT(ul_line, 3, 0, S_UL_SW) end
                    21:  begin ul_again <= 0; `SX_PLAT(ul_line, 1, 0, S_UL_SW) end
                    23:  begin ul_again <= 0; `SX_FLOOR(ul_line, 1, S_UL_SW) end
                    29:  begin ul_again <= 0; `SX_DOOR(ul_line, 0, S_UL_SW) end
                    41:  begin ul_again <= 0; `SX_CEIL(ul_line, 0, S_UL_SW) end
                    71:  begin ul_again <= 0; `SX_FLOOR(ul_line, 2, S_UL_SW) end
                    49:  begin ul_again <= 0; `SX_CEIL(ul_line, 3, S_UL_SW) end
                    50:  begin ul_again <= 0; `SX_DOOR(ul_line, 2, S_UL_SW) end
                    51:  `SX_CST(ul_line, 0, S_UL_51)
                    55:  begin ul_again <= 0; `SX_FLOOR(ul_line, 9, S_UL_SW) end
                    101: begin ul_again <= 0; `SX_FLOOR(ul_line, 3, S_UL_SW) end
                    102: begin ul_again <= 0; `SX_FLOOR(ul_line, 0, S_UL_SW) end
                    103: begin ul_again <= 0; `SX_DOOR(ul_line, 3, S_UL_SW) end
                    111: begin ul_again <= 0; `SX_DOOR(ul_line, 5, S_UL_SW) end
                    112: begin ul_again <= 0; `SX_DOOR(ul_line, 6, S_UL_SW) end
                    113: begin ul_again <= 0; `SX_DOOR(ul_line, 7, S_UL_SW) end
                    122: begin ul_again <= 0; `SX_PLAT(ul_line, 4, 0, S_UL_SW) end
                    127: begin ul_again <= 0; `SX_STAIRS(ul_line, 1, S_UL_SW) end
                    131: begin ul_again <= 0; `SX_FLOOR(ul_line, 10, S_UL_SW) end
                    133, 135, 137: begin ul_again <= 0; `SX_LOCKED(ul_line, 6, ul_thing, S_UL_SW) end
                    140: begin ul_again <= 0; `SX_FLOOR(ul_line, 12, S_UL_SW) end
                    // buttons, again
                    42:  begin ul_again <= 1; `SX_DOOR(ul_line, 2, S_UL_SW) end
                    43:  begin ul_again <= 1; `SX_CEIL(ul_line, 0, S_UL_SW) end
                    45:  begin ul_again <= 1; `SX_FLOOR(ul_line, 0, S_UL_SW) end
                    60:  begin ul_again <= 1; `SX_FLOOR(ul_line, 1, S_UL_SW) end
                    61:  begin ul_again <= 1; `SX_DOOR(ul_line, 3, S_UL_SW) end
                    62:  begin ul_again <= 1; `SX_PLAT(ul_line, 1, 1, S_UL_SW) end
                    63:  begin ul_again <= 1; `SX_DOOR(ul_line, 0, S_UL_SW) end
                    64:  begin ul_again <= 1; `SX_FLOOR(ul_line, 3, S_UL_SW) end
                    65:  begin ul_again <= 1; `SX_FLOOR(ul_line, 9, S_UL_SW) end
                    66:  begin ul_again <= 1; `SX_PLAT(ul_line, 2, 24, S_UL_SW) end
                    67:  begin ul_again <= 1; `SX_PLAT(ul_line, 2, 32, S_UL_SW) end
                    68:  begin ul_again <= 1; `SX_PLAT(ul_line, 3, 0, S_UL_SW) end
                    69:  begin ul_again <= 1; `SX_FLOOR(ul_line, 4, S_UL_SW) end
                    70:  begin ul_again <= 1; `SX_FLOOR(ul_line, 2, S_UL_SW) end
                    114: begin ul_again <= 1; `SX_DOOR(ul_line, 5, S_UL_SW) end
                    115: begin ul_again <= 1; `SX_DOOR(ul_line, 6, S_UL_SW) end
                    116: begin ul_again <= 1; `SX_DOOR(ul_line, 7, S_UL_SW) end
                    123: begin ul_again <= 1; `SX_PLAT(ul_line, 4, 0, S_UL_SW) end
                    132: begin ul_again <= 1; `SX_FLOOR(ul_line, 10, S_UL_SW) end
                    99, 134, 136: begin ul_again <= 1; `SX_LOCKED(ul_line, 6, ul_thing, S_UL_SW) end
                    // §1.2: 138, 139 always change the texture
                    138: `SX_LIGHT(ul_line, 255, S_UL_L)
                    139: `SX_LIGHT(ul_line, 35, S_UL_L)
                    default: st <= S_UL_RET1;
                endcase
            end
            S_UL_SW: begin   // switch changes only if something started
                if (rv0 != 0) `SX_CST(ul_line, ul_again, S_UL_RET1)
                else st <= S_UL_RET1;
            end
            S_UL_11:   `CALL(S_G_EXITLEVEL, S_UL_RET1)
            S_UL_51:   `CALL(S_G_SECRETEXITLEVEL, S_UL_RET1)
            S_UL_L:    `SX_CST(ul_line, 1, S_UL_RET1)
            S_UL_RET1: begin rv0 <= 1; st <= S_UL_EXIT; end
            S_UL_EXIT: `POPF(S_UL_RST)
            S_UL_RST:  begin {ul_line, ul_again} <= `FRAME >> 416; st <= `FRAME_RET; end

            // =====================================================================================
            // p_spec.c -- P_PlayerInSpecialSector (ch08 §3.2)
            // =====================================================================================
            S_P_PLAYERINSPECIALSECTOR: begin
                `PUSHF({ps_player, ps_mo, ps_sec, 384'd0})
                ps_player <= P_PlayerInSpecialSector_player;
                `MRD(P_PlayerInSpecialSector_player + P_MO, S_PS_1)
            end
            S_PS_1: begin ps_mo <= mrd; `MRD(mrd + MO_SUBSEC, S_PS_2) end
            S_PS_2: `MRD(mrd + SS_SECTOR, S_PS_3)
            S_PS_3: begin ps_sec <= mrd; `MRD(mrd + SEC_SPECIAL, S_PS_4) end
            S_PS_4: begin
                ps_sp <= mrd;
                if (mrd == 0) st <= S_PS_EXIT;
                else `MRD(ps_mo + MO_Z, S_PS_5)
            end
            S_PS_5: begin ps_z <= mrd; `MRD(ps_sec + SEC_FLOORH, S_PS_6) end
            S_PS_6: begin   // only if the body's z equals the floor exactly
                if (ps_z != mrd) st <= S_PS_EXIT;
                else `MRD(ps_player + P_POWERS + 3, S_PS_7)
            end
            S_PS_7: begin   // mrd = ironfeet
                case (ps_sp)
                    5: begin
                        if (mrd == 0 && leveltime[4:0] == 0) `SX_DMG(ps_mo, 10, S_PS_EXIT)
                        else st <= S_PS_EXIT;
                    end
                    7: begin
                        if (mrd == 0 && leveltime[4:0] == 0) `SX_DMG(ps_mo, 5, S_PS_EXIT)
                        else st <= S_PS_EXIT;
                    end
                    4, 16: begin   // with a suit one draw every tic, suit fails below 5
                        if (mrd == 0) begin
                            if (leveltime[4:0] == 0) `SX_DMG(ps_mo, 20, S_PS_EXIT)
                            else st <= S_PS_EXIT;
                        end else begin
                            `P_RANDOM_STEP;
                            if (`P_RANDOM_NEXT < 5 && leveltime[4:0] == 0) `SX_DMG(ps_mo, 20, S_PS_EXIT)
                            else st <= S_PS_EXIT;
                        end
                    end
                    9:  `MRD(ps_player + P_SECRETCOUNT, S_PS_9)
                    11: `MRD(ps_player + P_CHEATS, S_PS_11)
                    default: begin err_code <= 8'hAB; st <= S_HALT; end   // unknown special
                endcase
            end
            S_PS_9:   `MWR(ps_player + P_SECRETCOUNT, mrd + 1, S_PS_9B)
            S_PS_9B:  `MWR(ps_sec + SEC_SPECIAL, 0, S_PS_EXIT)
            S_PS_11:  `MWR(ps_player + P_CHEATS, mrd & 32'hFFFFFFFD, S_PS_11B)
            S_PS_11B: begin
                if (leveltime[4:0] == 0) `SX_DMG(ps_mo, 20, S_PS_11C)
                else st <= S_PS_11C;
            end
            S_PS_11C: `MRD(ps_player + P_HEALTH, S_PS_11D)
            S_PS_11D: begin
                if ($signed(mrd) <= 10) `CALL(S_G_EXITLEVEL, S_PS_EXIT)
                else st <= S_PS_EXIT;
            end
            S_PS_EXIT: `POPF(S_PS_RST)
            S_PS_RST:  begin {ps_player, ps_mo, ps_sec} <= `FRAME >> 384; st <= `FRAME_RET; end

            // =====================================================================================
            // p_spec.c -- P_UpdateSpecials (ch08 §1 step 3, §11.1, §11.2, §10)
            // =====================================================================================
            S_P_UPDATESPECIALS: begin
                `PUSHF(480'd0)
                if (levelTimer != 0) begin   // §12 step 1 level timer
                    levelTimeCount <= levelTimeCount - 1;
                    if (levelTimeCount - 1 == 0) `CALL(S_G_EXITLEVEL, S_US_1)
                    else st <= S_US_1;
                end else st <= S_US_1;
            end
            S_US_1: begin us_a <= 0; st <= S_US_2; end
            // §11.1 animated textures and flats: f + (leveltime/8 + p) mod n
            S_US_2: begin
                if ($signed(us_a) >= $signed(numanims)) begin us_i <= 0; st <= S_US_S1; end
                else `MRD(ANIMDEF_BASE + (us_a << 2) + SX_AN_BASEPIC, S_US_3)
            end
            S_US_3: begin us_base <= mrd; us_i <= mrd; `MRD(ANIMDEF_BASE + (us_a << 2) + SX_AN_NUMPICS, S_US_4) end
            S_US_4: begin us_n <= mrd; `MRD(ANIMDEF_BASE + (us_a << 2) + SX_AN_ISTEX, S_US_5) end
            S_US_5: begin us_istex <= mrd; st <= S_US_6; end
            S_US_6: begin
                if (!($signed(us_i) < $signed(us_base + us_n))) begin us_a <= us_a + 1; st <= S_US_2; end
                else `DIVS({{32{us_x[31]}}, us_x}, us_n, S_US_7)
            end
            S_US_7: begin
                us_i <= us_i + 1;
                `MWR(((us_istex != 0) ? TEXTRANS_BASE : FLATTRANS_BASE) + us_i, us_base + div_r, S_US_6)
            end
            // §11.2 scrolling walls
            S_US_S1: begin
                if ($signed(us_i) >= $signed(numscrolls)) `CALL(S_P_UPDATEBUTTONS, S_US_EXIT)    // §10
                else `MRD(SCROLL_BASE + us_i, S_US_S2)
            end
            S_US_S2: begin us_line <= mrd; `MRD(mrd + LN_SPECIAL, S_US_S3) end
            S_US_S3: begin
                if (mrd == 48) `MRD(us_line + LN_SIDE0, S_US_S4)
                else begin us_i <= us_i + 1; st <= S_US_S1; end
            end
            S_US_S4: begin us_side <= mrd; `MRD(mrd + SD_TEXOFS, S_US_S5) end
            S_US_S5: begin us_i <= us_i + 1; `MWR(us_side + SD_TEXOFS, mrd + 32'h10000, S_US_S1) end
            S_US_EXIT: `POPF(S_US_RST)
            S_US_RST:  st <= `FRAME_RET;

            // =====================================================================================
            // p_spec.c -- P_SpawnSpecials (ch08 §12)
            // =====================================================================================
            S_P_SPAWNSPECIALS: begin
                `PUSHF({ss_i, ss_sec, 416'd0})
                if ($signed(timelimit) > 0 && deathmatch != 0) begin   // step 1
                    levelTimer <= 1; levelTimeCount <= timelimit * 32'd2100;
                end else levelTimer <= 0;
                ss_i <= 0; st <= S_SS_1;
            end
            S_SS_1: begin   // step 2: sectors in map order
                if ($signed(ss_i) >= $signed(numsectors)) begin numscrolls <= 0; ss_i <= 0; st <= S_SS_L1; end
                else begin
                    ss_sec <= SECTORS_BASE + (ss_i << SEC_SHIFT);
                    `MRD(SECTORS_BASE + (ss_i << SEC_SHIFT) + SEC_SPECIAL, S_SS_2)
                end
            end
            S_SS_2: begin
                ss_i <= ss_i + 1;
                case (mrd)
                    1:  begin P_SpawnLightFlash_sec <= ss_sec; `CALL(S_P_SPAWNLIGHTFLASH, S_SS_1) end
                    2:  `SX_STROBE(ss_sec, 15, 0, S_SS_1)
                    3:  `SX_STROBE(ss_sec, 35, 0, S_SS_1)
                    4:  `SX_STROBE(ss_sec, 15, 0, S_SS_4)
                    8:  begin P_SpawnGlowingLight_sec <= ss_sec; `CALL(S_P_SPAWNGLOWINGLIGHT, S_SS_1) end
                    9:  begin totalsecret <= totalsecret + 1; st <= S_SS_1; end
                    10: begin P_SpawnDoorCloseIn30_sec <= ss_sec; `CALL(S_P_SPAWNDOORCLOSEIN30, S_SS_1) end
                    12: `SX_STROBE(ss_sec, 35, 1, S_SS_1)
                    13: `SX_STROBE(ss_sec, 15, 1, S_SS_1)
                    14: begin P_SpawnDoorRaiseIn5Mins_sec <= ss_sec; `CALL(S_P_SPAWNDOORRAISEIN5MINS, S_SS_1) end
                    17: begin P_SpawnFireFlicker_sec <= ss_sec; `CALL(S_P_SPAWNFIREFLICKER, S_SS_1) end
                    default: st <= S_SS_1;
                endcase
            end
            S_SS_4: `MWR(ss_sec + SEC_SPECIAL, 4, S_SS_1)
            S_SS_L1: begin  // step 3: lines with special 48
                if ($signed(ss_i) >= $signed(numlines)) `CALL(S_P_CLEARACTIVECEILINGS, S_SS_C2)
                else `MRD(LINES_BASE + (ss_i << LINE_SHIFT) + LN_SPECIAL, S_SS_L2)
            end
            S_SS_L2: begin
                ss_i <= ss_i + 1;
                if (mrd == 48) begin
                    if ($signed(numscrolls) >= SX_MAXLINEANIMS) begin err_code <= 8'hAA; st <= S_HALT; end
                    else begin
                        numscrolls <= numscrolls + 1;
                        `MWR(SCROLL_BASE + numscrolls, LINES_BASE + (ss_i << LINE_SHIFT), S_SS_L1)
                    end
                end else st <= S_SS_L1;
            end
            S_SS_C2: `CALL(S_P_CLEARACTIVEPLATS, S_SS_C3)      // step 4
            S_SS_C3: `CALL(S_P_CLEARBUTTONS, S_SS_EXIT)
            S_SS_EXIT: `POPF(S_SS_RST)
            S_SS_RST:  begin {ss_i, ss_sec} <= `FRAME >> 416; st <= `FRAME_RET; end

            // =====================================================================================
            // p_spec.c -- P_InitPicAnims (ch08 §11.1, boot)
            // =====================================================================================
            S_P_INITPICANIMS: begin
                `PUSHF({pa_a, pa_istex, pa_pic, pa_base, 352'd0})
                pa_i <= 0; st <= S_PA_1;
            end
            S_PA_1: begin
                if ($signed(pa_i) >= $signed(numtextures)) begin pa_i <= 0; st <= S_PA_2; end
                else begin pa_i <= pa_i + 1; `MWR(TEXTRANS_BASE + pa_i, pa_i, S_PA_1) end
            end
            S_PA_2: begin
                if ($signed(pa_i) >= $signed(numflats)) begin numanims <= 0; pa_a <= 0; st <= S_PA_3; end
                else begin pa_i <= pa_i + 1; `MWR(FLATTRANS_BASE + pa_i, pa_i, S_PA_2) end
            end
            S_PA_3: begin
                if (pa_a == NUMANIMS) st <= S_PA_EXIT;
                else begin
                    pa_istex <= anim_rom[{pa_a[7:0], 3'd0}];
                    if (anim_rom[{pa_a[7:0], 3'd0}] != 0) begin
                        R_CheckTextureNumForName_n0 <= anim_rom[{pa_a[7:0], 3'd2}];
                        R_CheckTextureNumForName_n1 <= anim_rom[{pa_a[7:0], 3'd3}];
                        `CALL(S_R_CHECKTEXTURENUMFORNAME, S_PA_T1)
                    end else begin
                        wl_n0 <= upc4(anim_rom[{pa_a[7:0], 3'd2}]);
                        wl_n1 <= upc4(anim_rom[{pa_a[7:0], 3'd3}]);
                        `CALL(S_WCHECK, S_PA_F1)
                    end
                end
            end
            S_PA_T1: begin
                if (rv0 == 32'hFFFFFFFF) begin pa_a <= pa_a + 1; st <= S_PA_3; end    // cycle left out
                else begin
                    R_CheckTextureNumForName_n0 <= anim_rom[{pa_a[7:0], 3'd4}];
                    R_CheckTextureNumForName_n1 <= anim_rom[{pa_a[7:0], 3'd5}];
                    `CALL(S_R_CHECKTEXTURENUMFORNAME, S_PA_T2)
                end
            end
            S_PA_T2: begin
                pa_pic <= rv0;
                R_CheckTextureNumForName_n0 <= anim_rom[{pa_a[7:0], 3'd2}];
                R_CheckTextureNumForName_n1 <= anim_rom[{pa_a[7:0], 3'd3}];
                `CALL(S_R_CHECKTEXTURENUMFORNAME, S_PA_T3)
            end
            S_PA_T3: begin
                pa_base <= rv0;
                if (pa_pic == 32'hFFFFFFFF) begin err_code <= 8'hA2; st <= S_HALT; end
                else st <= S_PA_4;
            end
            S_PA_F1: begin
                if (rv0 == 32'hFFFFFFFF) begin pa_a <= pa_a + 1; st <= S_PA_3; end    // no lump of this name
                else begin
                    R_CheckFlatNumForName_n0 <= anim_rom[{pa_a[7:0], 3'd4}];
                    R_CheckFlatNumForName_n1 <= anim_rom[{pa_a[7:0], 3'd5}];
                    `CALL(S_R_CHECKFLATNUMFORNAME, S_PA_F2)
                end
            end
            S_PA_F2: begin
                pa_pic <= rv0;
                R_CheckFlatNumForName_n0 <= anim_rom[{pa_a[7:0], 3'd2}];
                R_CheckFlatNumForName_n1 <= anim_rom[{pa_a[7:0], 3'd3}];
                `CALL(S_R_CHECKFLATNUMFORNAME, S_PA_F3)
            end
            S_PA_F3: begin
                pa_base <= rv0;
                if (pa_pic == 32'hFFFFFFFF || rv0 == 32'hFFFFFFFF) begin err_code <= 8'hA3; st <= S_HALT; end
                else st <= S_PA_4;
            end
            S_PA_4: begin
                if ($signed(pa_pic - pa_base + 1) < 2) begin err_code <= 8'hA4; st <= S_HALT; end       // bad cycle
                else if ($signed(numanims) >= SX_MAXANIMS) begin err_code <= 8'hA5; st <= S_HALT; end  // too many
                else `MWR(ANIMDEF_BASE + (numanims << 2) + SX_AN_ISTEX, pa_istex, S_PA_5)
            end
            S_PA_5: `MWR(ANIMDEF_BASE + (numanims << 2) + SX_AN_PICNUM, pa_pic, S_PA_6)
            S_PA_6: `MWR(ANIMDEF_BASE + (numanims << 2) + SX_AN_BASEPIC, pa_base, S_PA_7)
            S_PA_7: `MWR(ANIMDEF_BASE + (numanims << 2) + SX_AN_NUMPICS, pa_pic - pa_base + 1, S_PA_8)
            S_PA_8: begin numanims <= numanims + 1; pa_a <= pa_a + 1; st <= S_PA_3; end
            S_PA_EXIT: `POPF(S_PA_RST)
            S_PA_RST:  begin {pa_a, pa_istex, pa_pic, pa_base} <= `FRAME >> 352; st <= `FRAME_RET; end

            // =====================================================================================
            // p_floor.c -- T_MovePlane (ch08 §5.1) -> rv0 = 0 moved, 1 crushed/blocked, 2 arrived
            // =====================================================================================
            S_T_MOVEPLANE: begin
                `PUSHF({mp_s, mp_a, mp_crush, mp_foc, mp_dir, mp_last, mp_dest, mp_speed, 224'd0})
                mp_s <= T_MovePlane_sector;
                mp_a <= T_MovePlane_sector + ((T_MovePlane_floorOrCeiling != 0) ? SEC_CEILH : SEC_FLOORH);
                mp_speed <= T_MovePlane_speed; mp_dest <= T_MovePlane_dest; mp_crush <= T_MovePlane_crush;
                mp_foc <= T_MovePlane_floorOrCeiling; mp_dir <= T_MovePlane_direction;
                st <= S_MP_1;
            end
            S_MP_1: `MRD(mp_a, S_MP_2)
            S_MP_2: begin
                mp_last <= mrd;
                if (mp_dir == 32'hFFFFFFFF) begin
                    if ($signed(mrd - mp_speed) < $signed(mp_dest)) `MWR(mp_a, mp_dest, S_MP_P1)   // last step
                    else `MWR(mp_a, mrd - mp_speed, S_MP_D1)                                       // normal step
                end else if (mp_dir == 1) begin
                    if ($signed(mrd + mp_speed) > $signed(mp_dest)) `MWR(mp_a, mp_dest, S_MP_P1)
                    else `MWR(mp_a, mrd + mp_speed, S_MP_U1)
                end else begin rv0 <= SX_MP_OK; st <= S_MP_EXIT; end
            end
            // arrived: doesn't fit -> back, second check
            S_MP_P1: `SX_CHANGESEC(mp_s, mp_crush, S_MP_P2)
            S_MP_P2: begin
                if (rv0 != 0) `MWR(mp_a, mp_last, S_MP_P3)
                else begin rv0 <= SX_MP_PASTDEST; st <= S_MP_EXIT; end
            end
            S_MP_P3: `SX_CHANGESEC(mp_s, mp_crush, S_MP_P4)
            S_MP_P4: begin rv0 <= SX_MP_PASTDEST; st <= S_MP_EXIT; end
            // down, normal step
            S_MP_D1: `SX_CHANGESEC(mp_s, mp_crush, S_MP_D2)
            S_MP_D2: begin
                if (rv0 != 0) begin
                    if (mp_foc != 0 && mp_crush == 1) begin rv0 <= SX_MP_CRUSHED; st <= S_MP_EXIT; end   // stays
                    else `MWR(mp_a, mp_last, S_MP_D3)
                end else begin rv0 <= SX_MP_OK; st <= S_MP_EXIT; end
            end
            S_MP_D3: `SX_CHANGESEC(mp_s, mp_crush, S_MP_D4)
            S_MP_D4: begin rv0 <= SX_MP_CRUSHED; st <= S_MP_EXIT; end
            // up, normal step
            S_MP_U1: `SX_CHANGESEC(mp_s, mp_crush, S_MP_U2)
            S_MP_U2: begin
                if (rv0 != 0 && mp_foc == 0) begin             // floor going up
                    if (mp_crush == 1) begin rv0 <= SX_MP_CRUSHED; st <= S_MP_EXIT; end
                    else `MWR(mp_a, mp_last, S_MP_D3)
                end else begin rv0 <= SX_MP_OK; st <= S_MP_EXIT; end   // ceiling up: new height stays
            end
            S_MP_EXIT: `POPF(S_MP_RST)
            S_MP_RST:  begin {mp_s, mp_a, mp_crush, mp_foc, mp_dir, mp_last, mp_dest, mp_speed} <= `FRAME >> 224; st <= `FRAME_RET; end

            // =====================================================================================
            // p_floor.c -- T_MoveFloor (ch08 §6.1)
            // =====================================================================================
            S_T_MOVEFLOOR: begin
                `PUSHF({mf_fl, mf_sec, mf_dir, mf_res, 352'd0})
                mf_fl <= T_MoveFloor_fl;
                `MRD(T_MoveFloor_fl + MV_SECTOR, S_MF_1)
            end
            S_MF_1: begin mf_sec <= mrd; T_MovePlane_sector <= mrd; `MRD(mf_fl + MV_DIR, S_MF_2) end
            S_MF_2: begin mf_dir <= mrd; T_MovePlane_direction <= mrd; `MRD(mf_fl + MV_SPEED, S_MF_3) end
            S_MF_3: begin T_MovePlane_speed <= mrd; `MRD(mf_fl + FL_DEST, S_MF_4) end
            S_MF_4: begin T_MovePlane_dest <= mrd; `MRD(mf_fl + FL_CRUSH, S_MF_5) end
            S_MF_5: begin T_MovePlane_crush <= mrd; T_MovePlane_floorOrCeiling <= 0; `CALL(S_T_MOVEPLANE, S_MF_6) end  // step 1
            S_MF_6: begin
                mf_res <= rv0;
                if (leveltime[2:0] == 0) `SX_SND(mf_sec, SFX_STNMOV, S_MF_7)                     // step 2
                else st <= S_MF_7;
            end
            S_MF_7: begin
                if (mf_res == SX_MP_PASTDEST) `MWR(mf_sec + SEC_SPECDATA, 0, S_MF_8)             // step 3
                else st <= S_MF_EXIT;
            end
            S_MF_8: begin
                if (mf_dir == 1 || mf_dir == 32'hFFFFFFFF) `MRD(mf_fl + MV_TYPE, S_MF_9)
                else st <= S_MF_REM;
            end
            S_MF_9: begin
                if ((mf_dir == 1 && mrd == SX_FLOOR_DONUT_RAISE) || (mf_dir == 32'hFFFFFFFF && mrd == SX_FLOOR_LOWER_AND_CHANGE))
                    `MRD(mf_fl + FL_NEWSPECIAL, S_MF_10)
                else st <= S_MF_REM;
            end
            S_MF_10: `MWR(mf_sec + SEC_SPECIAL, mrd, S_MF_11)
            S_MF_11: `MRD(mf_fl + FL_TEXTURE, S_MF_12)
            S_MF_12: `MWR(mf_sec + SEC_FLOORPIC, mrd, S_MF_REM)
            S_MF_REM: `MWR(mf_fl + TH_KIND, TK_REMOVED, S_MF_13)          // P_RemoveThinker
            S_MF_13:  `SX_SND(mf_sec, SFX_PSTOP, S_MF_EXIT)
            S_MF_EXIT: `POPF(S_MF_RST)
            S_MF_RST:  begin {mf_fl, mf_sec, mf_dir, mf_res} <= `FRAME >> 352; st <= `FRAME_RET; end

            // =====================================================================================
            // p_floor.c -- do_floor (ch08 §6.2): EV_DoFloor / EV_DoFloorTag -> rv0
            // =====================================================================================
            S_EV_DOFLOOR:    `MRD(EV_DoFloor_line + LN_TAG, S_EVDF_1)
            S_EVDF_1:        begin DoFloor_tag <= mrd; DoFloor_line <= EV_DoFloor_line; DoFloor_type <= EV_DoFloor_floortype; st <= S_DOFLOOR; end
            S_EV_DOFLOORTAG: begin DoFloor_tag <= EV_DoFloorTag_tag; DoFloor_line <= 0; DoFloor_type <= EV_DoFloorTag_floortype; st <= S_DOFLOOR; end
            S_DOFLOOR: begin
                `PUSHF({df_tag, df_line, df_type, df_rtn, df_secnum, df_sec, df_fl, df_own, df_min, df_n, df_i, df_ln, df_s, 64'd0})
                df_tag <= DoFloor_tag; df_line <= DoFloor_line; df_type <= DoFloor_type;
                df_rtn <= 0; df_secnum <= 32'hFFFFFFFF; st <= S_DF_LOOP;
            end
            S_DF_LOOP: `SX_FST(df_tag, df_secnum, S_DF_1)
            S_DF_1: begin
                if (rv0[31]) begin rv0 <= df_rtn; st <= S_DF_EXIT; end
                else begin
                    df_secnum <= rv0; df_sec <= SECTORS_BASE + (rv0 << SEC_SHIFT);
                    `MRD(SECTORS_BASE + (rv0 << SEC_SHIFT) + SEC_SPECDATA, S_DF_2)
                end
            end
            S_DF_2: begin
                if (mrd != 0) st <= S_DF_LOOP;          // only sectors without an attached mover
                else begin df_rtn <= 1; `SX_NEWMV(TK_FLOOR, df_sec, S_DF_3) end
            end
            S_DF_3: begin df_fl <= rv0; `MWR(df_sec + SEC_SPECDATA, rv0, S_DF_4) end
            S_DF_4: `MWR(df_fl + MV_TYPE, df_type, S_DF_5)
            S_DF_5: `MWR(df_fl + FL_CRUSH, 0, S_DF_6)
            S_DF_6: `MRD(df_sec + SEC_FLOORH, S_DF_7)
            S_DF_7: begin
                df_own <= mrd;
                case (df_type)
                    0, 1, 6: `MWR(df_fl + MV_DIR, 32'hFFFFFFFF, S_DF_A1)
                    2:       `MWR(df_fl + MV_DIR, 32'hFFFFFFFF, S_DF_T1)
                    9:       `MWR(df_fl + FL_CRUSH, 1, S_DF_R0)
                    3:       st <= S_DF_R0;
                    10:      `MWR(df_fl + MV_DIR, 1, S_DF_X1)
                    4, 5, 7, 8, 12: `MWR(df_fl + MV_DIR, 1, S_DF_B1)
                    default: st <= S_DF_LOOP;
                endcase
            end
            // lower (0), lower to lowest (1), lower and change (6)
            S_DF_A1: `MWR(df_fl + MV_SPEED, SX_FLOORSPEED, S_DF_A2)
            S_DF_A2: begin
                if (df_type == 0) begin P_FindHighestFloorSurrounding_sec <= df_sec; `CALL(S_P_FINDHIGHESTFLOORSURROUNDING, S_DF_DEST) end
                else if (df_type == 1) begin P_FindLowestFloorSurrounding_sec <= df_sec; `CALL(S_P_FINDLOWESTFLOORSURROUNDING, S_DF_DEST) end
                else begin P_FindLowestFloorSurrounding_sec <= df_sec; `CALL(S_P_FINDLOWESTFLOORSURROUNDING, S_DF_LC1) end
            end
            S_DF_DEST: `MWR(df_fl + FL_DEST, rv0, S_DF_LOOP)
            // turbo lower (2): 16 §16.5.13 (1.9)
            S_DF_T1: `MWR(df_fl + MV_SPEED, SX_FLOORSPEED * 4, S_DF_T2)
            S_DF_T2: begin P_FindHighestFloorSurrounding_sec <= df_sec; `CALL(S_P_FINDHIGHESTFLOORSURROUNDING, S_DF_T3) end
            S_DF_T3: `MWR(df_fl + FL_DEST, (rv0 != df_own) ? rv0 + 32'h80000 : rv0, S_DF_LOOP)
            // raise (3), raise crush (9)
            S_DF_R0: `MWR(df_fl + MV_DIR, 1, S_DF_R1)
            S_DF_R1: `MWR(df_fl + MV_SPEED, SX_FLOORSPEED, S_DF_R2)
            S_DF_R2: begin P_FindLowestCeilingSurrounding_sec <= df_sec; `CALL(S_P_FINDLOWESTCEILINGSURROUNDING, S_DF_R3) end
            S_DF_R3: begin df_min <= rv0; `MRD(df_sec + SEC_CEILH, S_DF_R4) end
            S_DF_R4: `MWR(df_fl + FL_DEST, (($signed(df_min) > $signed(mrd)) ? mrd : df_min) - ((df_type == 9) ? 32'h80000 : 32'd0), S_DF_LOOP)
            // raise turbo (10)
            S_DF_X1: `MWR(df_fl + MV_SPEED, SX_FLOORSPEED * 4, S_DF_X2)
            S_DF_X2: begin P_FindNextHighestFloor_sec <= df_sec; P_FindNextHighestFloor_currentheight <= df_own; `CALL(S_P_FINDNEXTHIGHESTFLOOR, S_DF_DEST) end
            // raise to nearest (4), 24 (7), 512 (12), 24 and change (8), to texture (5)
            S_DF_B1: `MWR(df_fl + MV_SPEED, SX_FLOORSPEED, S_DF_B2)
            S_DF_B2: begin
                case (df_type)
                    4:  begin P_FindNextHighestFloor_sec <= df_sec; P_FindNextHighestFloor_currentheight <= df_own; `CALL(S_P_FINDNEXTHIGHESTFLOOR, S_DF_DEST) end
                    7:  `MWR(df_fl + FL_DEST, df_own + 32'h180000, S_DF_LOOP)
                    12: `MWR(df_fl + FL_DEST, df_own + 32'h2000000, S_DF_LOOP)
                    8:  `MWR(df_fl + FL_DEST, df_own + 32'h180000, S_DF_C1)
                    default: begin df_min <= 32'h7FFFFFFF; `MRD(df_sec + SEC_LINECOUNT, S_DF_S1) end   // 5
                endcase
            end
            S_DF_C1: begin
                if (df_line == 0) begin err_code <= 8'hAC; st <= S_HALT; end      // type 8 needs a line
                else `MRD(df_line + LN_FRONTSEC, S_DF_C2)
            end
            S_DF_C2: begin df_oth <= mrd; `MRD(mrd + SEC_FLOORPIC, S_DF_C3) end
            S_DF_C3: `MWR(df_sec + SEC_FLOORPIC, mrd, S_DF_C4)
            S_DF_C4: `MRD(df_oth + SEC_SPECIAL, S_DF_C5)
            S_DF_C5: `MWR(df_sec + SEC_SPECIAL, mrd, S_DF_LOOP)
            // shortest lower texture (both sides of two-sided lines; missing side skipped, NOTES)
            S_DF_S1: begin df_n <= mrd; df_i <= 0; st <= S_DF_S2; end
            S_DF_S2: begin
                if (!($signed(df_i) < $signed(df_n))) `MWR(df_fl + FL_DEST, df_own + df_min, S_DF_LOOP)   // wraps
                else `MRD(df_sec + SEC_LINES, S_DF_S3)
            end
            S_DF_S3: `MRD(mrd + df_i, S_DF_S4)
            S_DF_S4: begin df_ln <= mrd; `MRD(mrd + LN_FLAGS, S_DF_S5) end
            S_DF_S5: begin
                if ((mrd & SX_ML_TWOSIDED) == 0) begin df_i <= df_i + 1; st <= S_DF_S2; end
                else begin df_s <= 0; `MRD(df_ln + LN_SIDE0, S_DF_S6) end
            end
            S_DF_S6: begin
                if (mrd == 0) st <= S_DF_S8;
                else `MRD(mrd + SD_BOTTEX, S_DF_S7)
            end
            S_DF_S7:  begin R_TextureHeight_tex <= mrd; `CALL(S_R_TEXTUREHEIGHT, S_DF_S7B) end
            S_DF_S7B: begin if ($signed(rv0) < $signed(df_min)) df_min <= rv0; st <= S_DF_S8; end
            S_DF_S8: begin
                if (df_s == 0) begin df_s <= 1; `MRD(df_ln + LN_SIDE1, S_DF_S6) end
                else begin df_i <= df_i + 1; st <= S_DF_S2; end
            end
            // lower and change (6): dest, own flat, special 0, then the search with the line-count
            // mistake (decision #32)
            S_DF_LC1: begin df_min <= rv0; `MWR(df_fl + FL_DEST, rv0, S_DF_LC2) end
            S_DF_LC2: `MRD(df_sec + SEC_FLOORPIC, S_DF_LC3)
            S_DF_LC3: `MWR(df_fl + FL_TEXTURE, mrd, S_DF_LC4)
            S_DF_LC4: `MWR(df_fl + FL_NEWSPECIAL, 0, S_DF_LC5)
            S_DF_LC5: `MRD(df_sec + SEC_LINES, S_DF_LC6)
            S_DF_LC6: begin df_base <= mrd; df_cur <= df_sec; df_i <= 0; st <= S_DF_LC7; end
            S_DF_LC7: `MRD(df_cur + SEC_LINECOUNT, S_DF_LC8)
            S_DF_LC8: begin
                if (!($signed(df_i) < $signed(mrd) && $signed(df_base + df_i) < $signed(LINELIST_BASE + linelist_total))) st <= S_DF_LOOP;
                else `MRD(df_base + df_i, S_DF_LC9)
            end
            S_DF_LC9: begin df_ln <= mrd; `MRD(mrd + LN_FLAGS, S_DF_LC10) end
            S_DF_LC10: begin
                if ((mrd & SX_ML_TWOSIDED) == 0) begin df_i <= df_i + 1; st <= S_DF_LC7; end
                else `MRD(df_ln + LN_FRONTSEC, S_DF_LC11)
            end
            S_DF_LC11: begin
                if (mrd == df_sec) `MRD(df_ln + LN_BACKSEC, S_DF_LC12)
                else begin df_oth <= mrd; st <= S_DF_LC13; end
            end
            S_DF_LC12: begin df_oth <= mrd; st <= S_DF_LC13; end
            S_DF_LC13: begin
                if (df_oth == 0) begin df_i <= df_i + 1; st <= S_DF_LC7; end
                else begin df_cur <= df_oth; `MRD(df_oth + SEC_FLOORH, S_DF_LC14) end
            end
            S_DF_LC14: begin
                if (mrd == df_min) `MRD(df_oth + SEC_FLOORPIC, S_DF_LC15)
                else begin df_i <= df_i + 1; st <= S_DF_LC7; end
            end
            S_DF_LC15: `MWR(df_fl + FL_TEXTURE, mrd, S_DF_LC16)
            S_DF_LC16: `MRD(df_oth + SEC_SPECIAL, S_DF_LC17)
            S_DF_LC17: `MWR(df_fl + FL_NEWSPECIAL, mrd, S_DF_LOOP)
            S_DF_EXIT: `POPF(S_DF_RST)
            S_DF_RST:  begin {df_tag, df_line, df_type, df_rtn, df_secnum, df_sec, df_fl, df_own, df_min, df_n, df_i, df_ln, df_s} <= `FRAME >> 64; st <= `FRAME_RET; end

            // =====================================================================================
            // p_floor.c -- EV_BuildStairs (ch08 §6.3) -> rv0   (calls only leaves: no re-entry)
            // =====================================================================================
            S_EV_BUILDSTAIRS: begin
                `PUSHF(480'd0)
                bs_rtn <= 0; bs_secnum <= 32'hFFFFFFFF;
                bs_speed <= (EV_BuildStairs_type == 1) ? SX_FLOORSPEED * 4 : SX_FLOORSPEED / 4;
                bs_size  <= (EV_BuildStairs_type == 1) ? 32'h100000 : 32'h80000;
                `MRD(EV_BuildStairs_line + LN_TAG, S_BS_0)
            end
            S_BS_0:    begin bs_tag <= mrd; st <= S_BS_LOOP; end
            S_BS_LOOP: `SX_FST(bs_tag, bs_secnum, S_BS_1)       // continues from the LAST step
            S_BS_1: begin
                if (rv0[31]) begin rv0 <= bs_rtn; st <= S_BS_EXIT; end
                else begin
                    bs_secnum <= rv0; bs_sec <= SECTORS_BASE + (rv0 << SEC_SHIFT);
                    `MRD(SECTORS_BASE + (rv0 << SEC_SHIFT) + SEC_SPECDATA, S_BS_2)
                end
            end
            S_BS_2: begin
                if (mrd != 0) st <= S_BS_LOOP;
                else begin bs_rtn <= 1; `SX_NEWMV(TK_FLOOR, bs_sec, S_BS_3) end    // step 1
            end
            S_BS_3:  begin bs_fl <= rv0; `MWR(bs_sec + SEC_SPECDATA, rv0, S_BS_4) end
            S_BS_4:  `MWR(bs_fl + MV_TYPE, 0, S_BS_5)             // #26: type 0, crushing 10
            S_BS_5:  `MWR(bs_fl + FL_CRUSH, 10, S_BS_6)
            S_BS_6:  `MWR(bs_fl + MV_DIR, 1, S_BS_7)
            S_BS_7:  `MWR(bs_fl + MV_SPEED, bs_speed, S_BS_8)
            S_BS_8:  `MRD(bs_sec + SEC_FLOORH, S_BS_9)
            S_BS_9:  begin bs_h <= mrd + bs_size; `MWR(bs_fl + FL_DEST, mrd + bs_size, S_BS_10) end
            S_BS_10: `MRD(bs_sec + SEC_FLOORPIC, S_BS_11)
            S_BS_11: begin bs_tex <= mrd; st <= S_BS_DO; end
            S_BS_DO: `MRD(bs_sec + SEC_LINECOUNT, S_BS_D1)        // steps 2..4
            S_BS_D1: begin bs_n <= mrd; bs_i <= 0; st <= S_BS_D2; end
            S_BS_D2: begin
                if (!($signed(bs_i) < $signed(bs_n))) st <= S_BS_LOOP;
                else `MRD(bs_sec + SEC_LINES, S_BS_D3)
            end
            S_BS_D3: `MRD(mrd + bs_i, S_BS_D4)
            S_BS_D4: begin bs_ln <= mrd; `MRD(mrd + LN_FLAGS, S_BS_D5) end
            S_BS_D5: begin
                if ((mrd & SX_ML_TWOSIDED) == 0) begin bs_i <= bs_i + 1; st <= S_BS_D2; end
                else `MRD(bs_ln + LN_FRONTSEC, S_BS_D6)
            end
            S_BS_D6: begin
                if (mrd != bs_sec) begin bs_i <= bs_i + 1; st <= S_BS_D2; end
                else `MRD(bs_ln + LN_BACKSEC, S_BS_D7)
            end
            S_BS_D7: begin
                bs_tsec <= mrd;
                if (mrd == 0) begin bs_i <= bs_i + 1; st <= S_BS_D2; end
                else `MRD(mrd + SEC_FLOORPIC, S_BS_D8)
            end
            S_BS_D8: begin
                if (mrd != bs_tex) begin bs_i <= bs_i + 1; st <= S_BS_D2; end
                else begin bs_h <= bs_h + bs_size; `MRD(bs_tsec + SEC_SPECDATA, S_BS_D9) end   // grows even if busy
            end
            S_BS_D9: begin
                if (mrd != 0) begin bs_i <= bs_i + 1; st <= S_BS_D2; end
                else begin bs_sec <= bs_tsec; `MRD(bs_tsec + SEC_INDEX, S_BS_D10) end
            end
            S_BS_D10: begin bs_secnum <= mrd; `SX_NEWMV(TK_FLOOR, bs_sec, S_BS_D11) end
            S_BS_D11: begin bs_fl <= rv0; `MWR(bs_sec + SEC_SPECDATA, rv0, S_BS_D12) end
            S_BS_D12: `MWR(bs_fl + MV_TYPE, 0, S_BS_D13)
            S_BS_D13: `MWR(bs_fl + FL_CRUSH, 10, S_BS_D14)
            S_BS_D14: `MWR(bs_fl + MV_DIR, 1, S_BS_D15)
            S_BS_D15: `MWR(bs_fl + MV_SPEED, bs_speed, S_BS_D16)
            S_BS_D16: `MWR(bs_fl + FL_DEST, bs_h, S_BS_DO)
            S_BS_EXIT: `POPF(S_BS_RST)
            S_BS_RST:  st <= `FRAME_RET;

            // =====================================================================================
            // p_floor.c -- EV_DoDonut (ch08 §6.4) -> rv0   (calls only leaves: no re-entry)
            // =====================================================================================
            S_EV_DODONUT: begin
                `PUSHF(480'd0)
                dn_rtn <= 0; dn_secnum <= 32'hFFFFFFFF;
                `MRD(EV_DoDonut_line + LN_TAG, S_DN_0)
            end
            S_DN_0:    begin dn_tag <= mrd; st <= S_DN_LOOP; end
            S_DN_LOOP: `SX_FST(dn_tag, dn_secnum, S_DN_1)
            S_DN_1: begin
                if (rv0[31]) begin rv0 <= dn_rtn; st <= S_DN_EXIT; end
                else begin
                    dn_secnum <= rv0; dn_s1 <= SECTORS_BASE + (rv0 << SEC_SHIFT);
                    `MRD(SECTORS_BASE + (rv0 << SEC_SHIFT) + SEC_SPECDATA, S_DN_2)
                end
            end
            S_DN_2: begin
                if (mrd != 0) st <= S_DN_LOOP;
                else begin dn_rtn <= 1; `MRD(dn_s1 + SEC_LINES, S_DN_3) end
            end
            S_DN_3: `MRD(mrd, S_DN_4)                                  // step 1: P_SectorLine(s1, 0)
            S_DN_4: begin dn_ln <= mrd; `MRD(mrd + LN_FLAGS, S_DN_5) end
            S_DN_5: begin
                if ((mrd & SX_ML_TWOSIDED) == 0) begin rv0 <= dn_rtn; st <= S_DN_EXIT; end   // #23: rule ends
                else `MRD(dn_ln + LN_FRONTSEC, S_DN_6)
            end
            S_DN_6: begin
                if (mrd == dn_s1) `MRD(dn_ln + LN_BACKSEC, S_DN_7)
                else begin dn_s2 <= mrd; st <= S_DN_8; end
            end
            S_DN_7: begin dn_s2 <= mrd; st <= S_DN_8; end
            S_DN_8: begin
                if (dn_s2 == 0) begin rv0 <= dn_rtn; st <= S_DN_EXIT; end
                else `MRD(dn_s2 + SEC_LINECOUNT, S_DN_9)
            end
            S_DN_9:  begin dn_n <= mrd; dn_i <= 0; st <= S_DN_10; end
            S_DN_10: begin                                             // step 2
                if (!($signed(dn_i) < $signed(dn_n))) st <= S_DN_LOOP;
                else `MRD(dn_s2 + SEC_LINES, S_DN_11)
            end
            S_DN_11: `MRD(mrd + dn_i, S_DN_12)
            S_DN_12: `MRD(mrd + LN_BACKSEC, S_DN_13)
            S_DN_13: begin
                dn_s3 <= mrd;
                if (mrd == dn_s1) begin dn_i <= dn_i + 1; st <= S_DN_10; end
                else if (mrd != 0) `MRD(mrd + SEC_FLOORH, S_DN_14)
                else begin dn_dest <= 0; dn_pic <= 22; st <= S_DN_16; end   // #23
            end
            S_DN_14: begin dn_dest <= mrd; `MRD(dn_s3 + SEC_FLOORPIC, S_DN_15) end
            S_DN_15: begin dn_pic <= mrd; st <= S_DN_16; end
            S_DN_16: `SX_NEWMV(TK_FLOOR, dn_s2, S_DN_17)               // step 3: the ring rises
            S_DN_17: begin dn_fl <= rv0; `MWR(dn_s2 + SEC_SPECDATA, rv0, S_DN_18) end
            S_DN_18: `MWR(dn_fl + MV_TYPE, SX_FLOOR_DONUT_RAISE, S_DN_19)
            S_DN_19: `MWR(dn_fl + FL_CRUSH, 0, S_DN_20)
            S_DN_20: `MWR(dn_fl + MV_DIR, 1, S_DN_21)
            S_DN_21: `MWR(dn_fl + MV_SPEED, SX_FLOORSPEED / 2, S_DN_22)
            S_DN_22: `MWR(dn_fl + FL_TEXTURE, dn_pic, S_DN_23)
            S_DN_23: `MWR(dn_fl + FL_NEWSPECIAL, 0, S_DN_24)
            S_DN_24: `MWR(dn_fl + FL_DEST, dn_dest, S_DN_25)
            S_DN_25: `SX_NEWMV(TK_FLOOR, dn_s1, S_DN_26)               // step 4: the hole sinks
            S_DN_26: begin dn_fl <= rv0; `MWR(dn_s1 + SEC_SPECDATA, rv0, S_DN_27) end
            S_DN_27: `MWR(dn_fl + MV_TYPE, 0, S_DN_28)
            S_DN_28: `MWR(dn_fl + FL_CRUSH, 0, S_DN_29)
            S_DN_29: `MWR(dn_fl + MV_DIR, 32'hFFFFFFFF, S_DN_30)
            S_DN_30: `MWR(dn_fl + MV_SPEED, SX_FLOORSPEED / 2, S_DN_31)
            S_DN_31: `MWR(dn_fl + FL_DEST, dn_dest, S_DN_LOOP)
            S_DN_EXIT: `POPF(S_DN_RST)
            S_DN_RST:  st <= `FRAME_RET;

            // =====================================================================================
            // p_doors.c -- T_VerticalDoor (ch08 §5.3)
            // =====================================================================================
            S_T_VERTICALDOOR: begin
                `PUSHF({vd_door, vd_sec, vd_type, 384'd0})
                vd_door <= T_VerticalDoor_door;
                `MRD(T_VerticalDoor_door + MV_SECTOR, S_VD_1)
            end
            S_VD_1: begin vd_sec <= mrd; `MRD(vd_door + MV_TYPE, S_VD_2) end
            S_VD_2: begin vd_type <= mrd; `MRD(vd_door + MV_DIR, S_VD_3) end
            S_VD_3: begin
                case (mrd)
                    0:            `MRD(vd_door + DR_TOPCOUNT, S_VD_W0)     // waiting
                    2:            `MRD(vd_door + DR_TOPCOUNT, S_VD_F0)     // first wait (5 minutes)
                    32'hFFFFFFFF: `MRD(vd_sec + SEC_FLOORH, S_VD_C0)       // closing
                    1:            `MRD(vd_door + MV_SPEED, S_VD_O0)        // opening
                    default:      st <= S_VD_EXIT;
                endcase
            end
            S_VD_W0: begin vd_t <= mrd - 1; `MWR(vd_door + DR_TOPCOUNT, mrd - 1, S_VD_W1) end
            S_VD_W1: begin
                if (vd_t != 0) st <= S_VD_EXIT;
                else case (vd_type)
                    5: begin vd_sfx <= SFX_BDCLS;  `MWR(vd_door + MV_DIR, 32'hFFFFFFFF, S_VD_SND) end
                    0: begin vd_sfx <= SFX_DORCLS; `MWR(vd_door + MV_DIR, 32'hFFFFFFFF, S_VD_SND) end
                    1: begin vd_sfx <= SFX_DOROPN; `MWR(vd_door + MV_DIR, 1, S_VD_SND) end
                    default: st <= S_VD_EXIT;      // remaining wait goes on falling below 0
                endcase
            end
            S_VD_SND: `SX_SND(vd_sec, vd_sfx, S_VD_EXIT)
            S_VD_F0: begin vd_t <= mrd - 1; `MWR(vd_door + DR_TOPCOUNT, mrd - 1, S_VD_F1) end
            S_VD_F1: begin
                if (vd_t == 0 && vd_type == 4) `MWR(vd_door + MV_DIR, 1, S_VD_F2)
                else st <= S_VD_EXIT;
            end
            S_VD_F2: begin vd_sfx <= SFX_DOROPN; `MWR(vd_door + MV_TYPE, 0, S_VD_SND) end
            // closing: toward the floor at its height in this tic; doors never crush
            S_VD_C0: begin T_MovePlane_dest <= mrd; `MRD(vd_door + MV_SPEED, S_VD_C1) end
            S_VD_C1: begin
                T_MovePlane_sector <= vd_sec; T_MovePlane_speed <= mrd; T_MovePlane_crush <= 0;
                T_MovePlane_floorOrCeiling <= 1; T_MovePlane_direction <= 32'hFFFFFFFF;
                `CALL(S_T_MOVEPLANE, S_VD_C2)
            end
            S_VD_C2: begin
                if (rv0 == SX_MP_PASTDEST) begin
                    case (vd_type)
                        5, 7: begin vd_sfx <= SFX_BDCLS; `MWR(vd_sec + SEC_SPECDATA, 0, S_VD_E1) end
                        0, 2: begin vd_sfx <= 0;         `MWR(vd_sec + SEC_SPECDATA, 0, S_VD_E1) end
                        1:    `MWR(vd_door + MV_DIR, 0, S_VD_C3)
                        default: st <= S_VD_EXIT;   // 3, 4, 6: stays closing
                    endcase
                end else if (rv0 == SX_MP_CRUSHED) begin
                    if (vd_type == 7 || vd_type == 2) st <= S_VD_EXIT;     // tries again next tic
                    else begin vd_sfx <= SFX_DOROPN; `MWR(vd_door + MV_DIR, 1, S_VD_SND) end
                end else st <= S_VD_EXIT;
            end
            S_VD_C3: `MWR(vd_door + DR_TOPCOUNT, 35 * 30, S_VD_EXIT)
            // door_end: sector's mover 0, P_RemoveThinker, then the sound if any
            S_VD_E1: `MWR(vd_door + TH_KIND, TK_REMOVED, (vd_sfx != 0) ? S_VD_SND : S_VD_EXIT)
            // opening
            S_VD_O0: begin T_MovePlane_speed <= mrd; `MRD(vd_door + DR_TOPHEIGHT, S_VD_O1) end
            S_VD_O1: begin
                T_MovePlane_sector <= vd_sec; T_MovePlane_dest <= mrd; T_MovePlane_crush <= 0;
                T_MovePlane_floorOrCeiling <= 1; T_MovePlane_direction <= 1;
                `CALL(S_T_MOVEPLANE, S_VD_O2)
            end
            S_VD_O2: begin
                if (rv0 == SX_MP_PASTDEST) begin
                    case (vd_type)
                        5, 0:    `MWR(vd_door + MV_DIR, 0, S_VD_O3)
                        1, 6, 3: begin vd_sfx <= 0; `MWR(vd_sec + SEC_SPECDATA, 0, S_VD_E1) end
                        default: st <= S_VD_EXIT;   // 2, 4, 7: stays opening
                    endcase
                end else st <= S_VD_EXIT;
            end
            S_VD_O3: `MRD(vd_door + DR_TOPWAIT, S_VD_O4)
            S_VD_O4: `MWR(vd_door + DR_TOPCOUNT, mrd, S_VD_EXIT)
            S_VD_EXIT: `POPF(S_VD_RST)
            S_VD_RST:  begin {vd_door, vd_sec, vd_type} <= `FRAME >> 384; st <= `FRAME_RET; end

            // =====================================================================================
            // p_doors.c -- do_door (ch08 §5.2): EV_DoDoor / EV_DoDoorTag -> rv0
            // =====================================================================================
            S_EV_DODOOR:    `MRD(EV_DoDoor_line + LN_TAG, S_EVDD_1)
            S_EVDD_1:       begin DoDoor_tag <= mrd; DoDoor_type <= EV_DoDoor_doortype; st <= S_DODOOR; end
            S_EV_DODOORTAG: begin DoDoor_tag <= EV_DoDoorTag_tag; DoDoor_type <= EV_DoDoorTag_doortype; st <= S_DODOOR; end
            S_DODOOR: begin
                `PUSHF({dd_tag, dd_type, dd_rtn, dd_secnum, dd_sec, dd_door, dd_t, dd_sfx, 224'd0})
                dd_tag <= DoDoor_tag; dd_type <= DoDoor_type; dd_rtn <= 0; dd_secnum <= 32'hFFFFFFFF;
                st <= S_DD_LOOP;
            end
            S_DD_LOOP: `SX_FST(dd_tag, dd_secnum, S_DD_1)
            S_DD_1: begin
                if (rv0[31]) begin rv0 <= dd_rtn; st <= S_DD_EXIT; end
                else begin
                    dd_secnum <= rv0; dd_sec <= SECTORS_BASE + (rv0 << SEC_SHIFT);
                    `MRD(SECTORS_BASE + (rv0 << SEC_SHIFT) + SEC_SPECDATA, S_DD_2)
                end
            end
            S_DD_2: begin
                if (mrd != 0) st <= S_DD_LOOP;
                else begin dd_rtn <= 1; `SX_NEWMV(TK_DOOR, dd_sec, S_DD_3) end
            end
            S_DD_3: begin dd_door <= rv0; `MWR(dd_sec + SEC_SPECDATA, rv0, S_DD_4) end
            S_DD_4: `MWR(dd_door + MV_TYPE, dd_type, S_DD_5)
            S_DD_5: `MWR(dd_door + DR_TOPWAIT, SX_VDOORWAIT, S_DD_6)
            S_DD_6: `MWR(dd_door + MV_SPEED, SX_VDOORSPEED, S_DD_7)
            S_DD_7: begin
                case (dd_type)
                    7:    begin dd_sfx <= SFX_BDCLS;  P_FindLowestCeilingSurrounding_sec <= dd_sec; `CALL(S_P_FINDLOWESTCEILINGSURROUNDING, S_DD_C1) end
                    2:    begin dd_sfx <= SFX_DORCLS; P_FindLowestCeilingSurrounding_sec <= dd_sec; `CALL(S_P_FINDLOWESTCEILINGSURROUNDING, S_DD_C1) end
                    1:    begin dd_sfx <= SFX_DORCLS; `MRD(dd_sec + SEC_CEILH, S_DD_C1M) end
                    5, 6: begin dd_sfx <= SFX_BDOPN;  `MWR(dd_door + MV_DIR, 1, S_DD_O1) end
                    0, 3: begin dd_sfx <= SFX_DOROPN; `MWR(dd_door + MV_DIR, 1, S_DD_O1) end
                    default: st <= S_DD_LOOP;
                endcase
            end
            S_DD_C1:  `MWR(dd_door + DR_TOPHEIGHT, rv0 - 32'h40000, S_DD_C2)
            S_DD_C1M: `MWR(dd_door + DR_TOPHEIGHT, mrd, S_DD_C2)
            S_DD_C2:  `MWR(dd_door + MV_DIR, 32'hFFFFFFFF, (dd_type == 7) ? S_DD_C3 : S_DD_SND)
            S_DD_C3:  `MWR(dd_door + MV_SPEED, SX_VDOORSPEED * 4, S_DD_SND)
            S_DD_SND: `SX_SND(dd_sec, dd_sfx, S_DD_LOOP)
            S_DD_O1:  begin P_FindLowestCeilingSurrounding_sec <= dd_sec; `CALL(S_P_FINDLOWESTCEILINGSURROUNDING, S_DD_O2) end
            S_DD_O2:  begin dd_t <= rv0 - 32'h40000; `MWR(dd_door + DR_TOPHEIGHT, rv0 - 32'h40000, (dd_type == 5 || dd_type == 6) ? S_DD_O3 : S_DD_O4) end
            S_DD_O3:  `MWR(dd_door + MV_SPEED, SX_VDOORSPEED * 4, S_DD_O4)
            S_DD_O4:  `MRD(dd_sec + SEC_CEILH, S_DD_O5)
            S_DD_O5:  st <= (dd_t != mrd) ? S_DD_SND : S_DD_LOOP;
            S_DD_EXIT: `POPF(S_DD_RST)
            S_DD_RST:  begin {dd_tag, dd_type, dd_rtn, dd_secnum, dd_sec, dd_door, dd_t, dd_sfx} <= `FRAME >> 224; st <= `FRAME_RET; end

            // =====================================================================================
            // p_doors.c -- EV_DoLockedDoor (ch08 §5.2 keys for 99, 133..137) -> rv0
            // =====================================================================================
            S_EV_DOLOCKEDDOOR: begin
                `PUSHF(480'd0)     // no local is read after a call
                ld_line <= EV_DoLockedDoor_line; ld_type <= EV_DoLockedDoor_doortype;
                `MRD(EV_DoLockedDoor_thing + MO_PLAYER, S_LD_1)
            end
            S_LD_1: begin
                ld_p <= mrd;
                if (mrd == 0) begin rv0 <= 0; st <= S_LD_EXIT; end
                else `MRD(ld_line + LN_SPECIAL, S_LD_2)
            end
            S_LD_2: begin
                case (mrd)
                    99, 133:  begin ld_k1 <= 3; ld_txt <= TXT_NEED_BLUE_KEY_FOR_SWITCH;   `MRD(ld_p + P_CARDS + 0, S_LD_3) end
                    134, 135: begin ld_k1 <= 5; ld_txt <= TXT_NEED_RED_KEY_FOR_SWITCH;    `MRD(ld_p + P_CARDS + 2, S_LD_3) end
                    136, 137: begin ld_k1 <= 4; ld_txt <= TXT_NEED_YELLOW_KEY_FOR_SWITCH; `MRD(ld_p + P_CARDS + 1, S_LD_3) end
                    default:  st <= S_LD_DOOR;
                endcase
            end
            S_LD_3: begin
                if (mrd != 0) st <= S_LD_DOOR;
                else `MRD(ld_p + P_CARDS + ld_k1, S_LD_4)
            end
            S_LD_4: begin
                if (mrd != 0) st <= S_LD_DOOR;
                else begin P_SetMessage_player <= ld_p; P_SetMessage_txt <= ld_txt; `CALL(S_P_SETMESSAGE, S_LD_5) end
            end
            S_LD_5:    `SX_SND(32'd0, SFX_OOF, S_LD_6)
            S_LD_6:    begin rv0 <= 0; st <= S_LD_EXIT; end
            S_LD_DOOR: `SX_DOOR(ld_line, ld_type, S_LD_EXIT)
            S_LD_EXIT: `POPF(S_LD_RST)
            S_LD_RST:  st <= `FRAME_RET;

            // =====================================================================================
            // p_doors.c -- EV_VerticalDoor (ch08 §5.4 direct doors)
            // =====================================================================================
            S_EV_VERTICALDOOR: begin
                `PUSHF({ev_line, ev_sp, ev_sec, ev_door, 352'd0})
                ev_line <= EV_VerticalDoor_line;
                `MRD(EV_VerticalDoor_thing + MO_PLAYER, S_EV_1)
            end
            S_EV_1: begin ev_p <= mrd; `MRD(ev_line + LN_SPECIAL, S_EV_2) end
            S_EV_2: begin   // step 1: keys
                ev_sp <= mrd;
                case (mrd)
                    26, 32: begin
                        if (ev_p == 0) st <= S_EV_EXIT;
                        else begin ev_k1 <= 3; ev_txt <= TXT_NEED_BLUE_KEY_FOR_DOOR; `MRD(ev_p + P_CARDS + 0, S_EV_K1) end
                    end
                    27, 34: begin
                        if (ev_p == 0) st <= S_EV_EXIT;
                        else begin ev_k1 <= 4; ev_txt <= TXT_NEED_YELLOW_KEY_FOR_DOOR; `MRD(ev_p + P_CARDS + 1, S_EV_K1) end
                    end
                    28, 33: begin
                        if (ev_p == 0) st <= S_EV_EXIT;
                        else begin ev_k1 <= 5; ev_txt <= TXT_NEED_RED_KEY_FOR_DOOR; `MRD(ev_p + P_CARDS + 2, S_EV_K1) end
                    end
                    default: st <= S_EV_S2;
                endcase
            end
            S_EV_K1: begin
                if (mrd != 0) st <= S_EV_S2;
                else `MRD(ev_p + P_CARDS + ev_k1, S_EV_K2)
            end
            S_EV_K2: begin
                if (mrd != 0) st <= S_EV_S2;
                else begin P_SetMessage_player <= ev_p; P_SetMessage_txt <= ev_txt; `CALL(S_P_SETMESSAGE, S_EV_K3) end
            end
            S_EV_K3: `SX_SND(32'd0, SFX_OOF, S_EV_EXIT)
            S_EV_S2: `MRD(ev_line + LN_SIDE1, S_EV_3)                 // step 2
            S_EV_3: begin
                if (mrd == 0) begin err_code <= 8'hA0; st <= S_HALT; end   // DR special on 1-sided line
                else `MRD(mrd + SD_SECTOR, S_EV_4)
            end
            S_EV_4: begin ev_sec <= mrd; `MRD(mrd + SEC_SPECDATA, S_EV_5) end
            S_EV_5: begin   // step 3: attached mover (field at the door's direction position, §5.4)
                ev_mv <= mrd;
                if (mrd != 0 && (ev_sp == 1 || ev_sp == 26 || ev_sp == 27 || ev_sp == 28 || ev_sp == 117))
                    `MRD(mrd + TH_KIND, S_EV_6)
                else `SX_SND(ev_sec, (ev_sp == 117 || ev_sp == 118) ? SFX_BDOPN : SFX_DOROPN, S_EV_7)   // step 4
            end
            S_EV_6: begin
                ev_fld <= (mrd == TK_PLAT) ? PL_WAIT : (mrd == TK_CEILING) ? MV_SPEED : (mrd == TK_FLOOR) ? FL_NEWSPECIAL : MV_DIR;
                `MRD(ev_mv + ((mrd == TK_PLAT) ? PL_WAIT : (mrd == TK_CEILING) ? MV_SPEED : (mrd == TK_FLOOR) ? FL_NEWSPECIAL : MV_DIR), S_EV_6B)
            end
            S_EV_6B: begin
                if (mrd == 32'hFFFFFFFF) `MWR(ev_mv + ev_fld, 1, S_EV_EXIT)       // closing: opens again
                else if (ev_p == 0) st <= S_EV_EXIT;                              // a monster does nothing
                else `MWR(ev_mv + ev_fld, 32'hFFFFFFFF, S_EV_EXIT)                // a player makes it close
            end
            S_EV_7:  `SX_NEWMV(TK_DOOR, ev_sec, S_EV_8)
            S_EV_8:  begin ev_door <= rv0; `MWR(ev_sec + SEC_SPECDATA, rv0, S_EV_9) end
            S_EV_9:  `MWR(ev_door + MV_DIR, 1, S_EV_10)
            S_EV_10: `MWR(ev_door + MV_SPEED, SX_VDOORSPEED, S_EV_11)
            S_EV_11: `MWR(ev_door + DR_TOPWAIT, SX_VDOORWAIT, S_EV_12)
            S_EV_12: begin
                case (ev_sp)
                    1, 26, 27, 28:  `MWR(ev_door + MV_TYPE, 0, S_EV_TOP)
                    31, 32, 33, 34: `MWR(ev_door + MV_TYPE, 3, S_EV_CLR)
                    117:            `MWR(ev_door + MV_TYPE, 5, S_EV_FAST)
                    118:            `MWR(ev_door + MV_TYPE, 6, S_EV_CLR2)
                    default:        st <= S_EV_TOP;
                endcase
            end
            S_EV_CLR:  `MWR(ev_line + LN_SPECIAL, 0, S_EV_TOP)
            S_EV_CLR2: `MWR(ev_line + LN_SPECIAL, 0, S_EV_FAST)
            S_EV_FAST: `MWR(ev_door + MV_SPEED, SX_VDOORSPEED * 4, S_EV_TOP)
            S_EV_TOP:  begin P_FindLowestCeilingSurrounding_sec <= ev_sec; `CALL(S_P_FINDLOWESTCEILINGSURROUNDING, S_EV_TOP2) end
            S_EV_TOP2: `MWR(ev_door + DR_TOPHEIGHT, rv0 - 32'h40000, S_EV_EXIT)
            S_EV_EXIT: `POPF(S_EV_RST)
            S_EV_RST:  begin {ev_line, ev_sp, ev_sec, ev_door} <= `FRAME >> 352; st <= `FRAME_RET; end

            // =====================================================================================
            // p_doors.c -- P_SpawnDoorCloseIn30 / P_SpawnDoorRaiseIn5Mins (ch08 §5.5)
            // =====================================================================================
            S_P_SPAWNDOORCLOSEIN30: begin
                `PUSHF({sd_sec, sd_door, 416'd0})
                sd_sec <= P_SpawnDoorCloseIn30_sec;
                `SX_NEWMV(TK_DOOR, P_SpawnDoorCloseIn30_sec, S_SD30_1)
            end
            S_SD30_1: begin sd_door <= rv0; `MWR(sd_sec + SEC_SPECDATA, rv0, S_SD30_2) end
            S_SD30_2: `MWR(sd_sec + SEC_SPECIAL, 0, S_SD30_3)
            S_SD30_3: `MWR(sd_door + MV_DIR, 0, S_SD30_4)
            S_SD30_4: `MWR(sd_door + MV_TYPE, 0, S_SD30_5)
            S_SD30_5: `MWR(sd_door + MV_SPEED, SX_VDOORSPEED, S_SD30_6)
            S_SD30_6: `MWR(sd_door + DR_TOPCOUNT, 30 * 35, S_SD_EXIT)    // top height and wait stay 0
            S_P_SPAWNDOORRAISEIN5MINS: begin
                `PUSHF({sd_sec, sd_door, 416'd0})
                sd_sec <= P_SpawnDoorRaiseIn5Mins_sec;
                `SX_NEWMV(TK_DOOR, P_SpawnDoorRaiseIn5Mins_sec, S_SD5_1)
            end
            S_SD5_1: begin sd_door <= rv0; `MWR(sd_sec + SEC_SPECDATA, rv0, S_SD5_2) end
            S_SD5_2: `MWR(sd_sec + SEC_SPECIAL, 0, S_SD5_3)
            S_SD5_3: `MWR(sd_door + MV_DIR, 2, S_SD5_4)
            S_SD5_4: `MWR(sd_door + MV_TYPE, 4, S_SD5_5)
            S_SD5_5: `MWR(sd_door + MV_SPEED, SX_VDOORSPEED, S_SD5_6)
            S_SD5_6: begin P_FindLowestCeilingSurrounding_sec <= sd_sec; `CALL(S_P_FINDLOWESTCEILINGSURROUNDING, S_SD5_7) end
            S_SD5_7: `MWR(sd_door + DR_TOPHEIGHT, rv0 - 32'h40000, S_SD5_8)
            S_SD5_8: `MWR(sd_door + DR_TOPWAIT, SX_VDOORWAIT, S_SD5_9)
            S_SD5_9: `MWR(sd_door + DR_TOPCOUNT, 5 * 60 * 35, S_SD_EXIT)
            S_SD_EXIT: `POPF(S_SD_RST)
            S_SD_RST:  begin {sd_sec, sd_door} <= `FRAME >> 416; st <= `FRAME_RET; end

            // =====================================================================================
            // p_ceilng.c -- active ceiling list (ch08 §7.3)
            // =====================================================================================
            S_P_CLEARACTIVECEILINGS: begin z_a <= ACTCEIL_BASE; z_n <= SX_MAXCEILINGS; st <= S_ZERO; end   // tail: leaf
            // P_RemoveActiveCeiling(rac_c) (leaf): an unlisted ceiling can't end
            S_RAC:   begin rac_i <= 0; st <= S_RAC_1; end
            S_RAC_1: begin
                if (rac_i == SX_MAXCEILINGS) `RET_LEAF;
                else `MRD(ACTCEIL_BASE + rac_i, S_RAC_2)
            end
            S_RAC_2: begin
                if (mrd == rac_c) `MRD(rac_c + MV_SECTOR, S_RAC_3)
                else begin rac_i <= rac_i + 1; st <= S_RAC_1; end
            end
            S_RAC_3: `MWR(mrd + SEC_SPECDATA, 0, S_RAC_4)
            S_RAC_4: `MWR(rac_c + TH_KIND, TK_REMOVED, S_RAC_5)
            S_RAC_5: `MWR(ACTCEIL_BASE + rac_i, 0, call_ret)
            // ---- EV_CeilingCrushStop (leaf, §7.3 pause) -> rv0 ----
            S_EV_CEILINGCRUSHSTOP: begin cs_rtn <= 0; cs_i <= 0; `MRD(EV_CeilingCrushStop_line + LN_TAG, S_CS_0) end
            S_CS_0: begin cs_tag <= mrd; st <= S_CS_1; end
            S_CS_1: begin
                if (cs_i == SX_MAXCEILINGS) begin rv0 <= cs_rtn; `RET_LEAF; end
                else `MRD(ACTCEIL_BASE + cs_i, S_CS_2)
            end
            S_CS_2: begin
                cs_c <= mrd;
                if (mrd == 0) begin cs_i <= cs_i + 1; st <= S_CS_1; end
                else `MRD(mrd + CE_TAG, S_CS_3)
            end
            S_CS_3: begin
                if (mrd != cs_tag) begin cs_i <= cs_i + 1; st <= S_CS_1; end
                else `MRD(cs_c + MV_DIR, S_CS_4)
            end
            S_CS_4: begin
                if (mrd == 0) begin cs_i <= cs_i + 1; st <= S_CS_1; end
                else `MWR(cs_c + CE_OLDDIR, mrd, S_CS_5)
            end
            S_CS_5: begin cs_rtn <= 1; cs_i <= cs_i + 1; `MWR(cs_c + MV_DIR, 0, S_CS_1) end

            // =====================================================================================
            // p_ceilng.c -- T_MoveCeiling (ch08 §7.2)
            // =====================================================================================
            S_T_MOVECEILING: begin
                `PUSHF({mc_c, mc_sec, mc_type, mc_res, 352'd0})
                mc_c <= T_MoveCeiling_c;
                `MRD(T_MoveCeiling_c + MV_SECTOR, S_MC_1)
            end
            S_MC_1: begin mc_sec <= mrd; `MRD(mc_c + MV_TYPE, S_MC_2) end
            S_MC_2: begin mc_type <= mrd; `MRD(mc_c + MV_DIR, S_MC_3) end
            S_MC_3: begin
                if (mrd == 1) `MRD(mc_c + MV_SPEED, S_MC_U1)                 // up, crushing 0
                else if (mrd == 32'hFFFFFFFF) `MRD(mc_c + MV_SPEED, S_MC_D1) // down, own crushing value
                else st <= S_MC_EXIT;                                        // paused
            end
            S_MC_U1: begin T_MovePlane_speed <= mrd; `MRD(mc_c + CE_TOP, S_MC_U2) end
            S_MC_U2: begin
                T_MovePlane_sector <= mc_sec; T_MovePlane_dest <= mrd; T_MovePlane_crush <= 0;
                T_MovePlane_floorOrCeiling <= 1; T_MovePlane_direction <= 1;
                `CALL(S_T_MOVEPLANE, S_MC_U3)
            end
            S_MC_U3: begin
                mc_res <= rv0;
                if (leveltime[2:0] == 0 && mc_type != 5) `SX_SND(mc_sec, SFX_STNMOV, S_MC_U4)
                else st <= S_MC_U4;
            end
            S_MC_U4: begin
                if (mc_res == SX_MP_PASTDEST) begin
                    case (mc_type)
                        1:    begin rac_c <= mc_c; `CALL(S_RAC, S_MC_EXIT) end
                        5:    `SX_SND(mc_sec, SFX_PSTOP, S_MC_U5)
                        4, 3: st <= S_MC_U5;
                        default: st <= S_MC_EXIT;
                    endcase
                end else st <= S_MC_EXIT;
            end
            S_MC_U5: `MWR(mc_c + MV_DIR, 32'hFFFFFFFF, S_MC_EXIT)
            S_MC_D1: begin T_MovePlane_speed <= mrd; `MRD(mc_c + CE_BOTTOM, S_MC_D2) end
            S_MC_D2: begin T_MovePlane_dest <= mrd; `MRD(mc_c + CE_CRUSH, S_MC_D3) end
            S_MC_D3: begin
                T_MovePlane_sector <= mc_sec; T_MovePlane_crush <= mrd;
                T_MovePlane_floorOrCeiling <= 1; T_MovePlane_direction <= 32'hFFFFFFFF;
                `CALL(S_T_MOVEPLANE, S_MC_D4)
            end
            S_MC_D4: begin
                mc_res <= rv0;
                if (leveltime[2:0] == 0 && mc_type != 5) `SX_SND(mc_sec, SFX_STNMOV, S_MC_D5)
                else st <= S_MC_D5;
            end
            S_MC_D5: begin
                if (mc_res == SX_MP_PASTDEST) begin
                    case (mc_type)
                        5:    `SX_SND(mc_sec, SFX_PSTOP, S_MC_D6)
                        3:    st <= S_MC_D6;
                        4:    st <= S_MC_D7;
                        2, 0: begin rac_c <= mc_c; `CALL(S_RAC, S_MC_EXIT) end
                        default: st <= S_MC_EXIT;
                    endcase
                end else if (mc_res == SX_MP_CRUSHED) begin
                    if (mc_type == 5 || mc_type == 3 || mc_type == 2) `MWR(mc_c + MV_SPEED, SX_CEILSPEED / 8, S_MC_EXIT)
                    else st <= S_MC_EXIT;
                end else st <= S_MC_EXIT;
            end
            S_MC_D6: `MWR(mc_c + MV_SPEED, SX_CEILSPEED, S_MC_D7)
            S_MC_D7: `MWR(mc_c + MV_DIR, 1, S_MC_EXIT)
            S_MC_EXIT: `POPF(S_MC_RST)
            S_MC_RST:  begin {mc_c, mc_sec, mc_type, mc_res} <= `FRAME >> 352; st <= `FRAME_RET; end

            // =====================================================================================
            // p_ceilng.c -- EV_DoCeiling (ch08 §7.1) -> rv0   (calls only leaves: no re-entry)
            // =====================================================================================
            S_EV_DOCEILING: begin
                `PUSHF(480'd0)
                dc_line <= EV_DoCeiling_line; dc_type <= EV_DoCeiling_type;
                dc_rtn <= 0; dc_secnum <= 32'hFFFFFFFF;
                `MRD(EV_DoCeiling_line + LN_TAG, S_DC_0)
            end
            S_DC_0: begin
                dc_tag <= mrd; dc_i <= 0;
                st <= (dc_type == 4 || dc_type == 5 || dc_type == 3) ? S_DC_A1 : S_DC_LOOP;   // §7.3 resume first
            end
            // P_ActivateInStasisCeiling
            S_DC_A1: begin
                if (dc_i == SX_MAXCEILINGS) st <= S_DC_LOOP;
                else `MRD(ACTCEIL_BASE + dc_i, S_DC_A2)
            end
            S_DC_A2: begin
                dc_c <= mrd;
                if (mrd == 0) begin dc_i <= dc_i + 1; st <= S_DC_A1; end
                else `MRD(mrd + CE_TAG, S_DC_A3)
            end
            S_DC_A3: begin
                if (mrd != dc_tag) begin dc_i <= dc_i + 1; st <= S_DC_A1; end
                else `MRD(dc_c + MV_DIR, S_DC_A4)
            end
            S_DC_A4: begin
                if (mrd != 0) begin dc_i <= dc_i + 1; st <= S_DC_A1; end
                else `MRD(dc_c + CE_OLDDIR, S_DC_A5)
            end
            S_DC_A5: begin dc_i <= dc_i + 1; `MWR(dc_c + MV_DIR, mrd, S_DC_A1) end
            S_DC_LOOP: `SX_FST(dc_tag, dc_secnum, S_DC_1)
            S_DC_1: begin
                if (rv0[31]) begin rv0 <= dc_rtn; st <= S_DC_EXIT; end
                else begin
                    dc_secnum <= rv0; dc_sec <= SECTORS_BASE + (rv0 << SEC_SHIFT);
                    `MRD(SECTORS_BASE + (rv0 << SEC_SHIFT) + SEC_SPECDATA, S_DC_2)
                end
            end
            S_DC_2: begin
                if (mrd != 0) st <= S_DC_LOOP;
                else begin dc_rtn <= 1; `SX_NEWMV(TK_CEILING, dc_sec, S_DC_3) end
            end
            S_DC_3: begin dc_c <= rv0; `MWR(dc_sec + SEC_SPECDATA, rv0, S_DC_4) end
            S_DC_4: `MWR(dc_c + CE_CRUSH, 0, S_DC_5)
            S_DC_5: begin
                case (dc_type)
                    4:    `MWR(dc_c + CE_CRUSH, 1, S_DC_F1)
                    5, 3: `MWR(dc_c + CE_CRUSH, 1, S_DC_S1)
                    2, 0: st <= S_DC_L1;
                    1:    begin P_FindHighestCeilingSurrounding_sec <= dc_sec; `CALL(S_P_FINDHIGHESTCEILINGSURROUNDING, S_DC_R1) end
                    default: st <= S_DC_TAIL;
                endcase
            end
            // fast crush and raise (4)
            S_DC_F1: `MRD(dc_sec + SEC_CEILH, S_DC_F2)
            S_DC_F2: `MWR(dc_c + CE_TOP, mrd, S_DC_F3)
            S_DC_F3: `MRD(dc_sec + SEC_FLOORH, S_DC_F4)
            S_DC_F4: `MWR(dc_c + CE_BOTTOM, mrd + 32'h80000, S_DC_F5)
            S_DC_F5: `MWR(dc_c + MV_DIR, 32'hFFFFFFFF, S_DC_F6)
            S_DC_F6: `MWR(dc_c + MV_SPEED, SX_CEILSPEED * 2, S_DC_TAIL)
            // silent / crush and raise (5, 3) fall through to lower (2, 0)
            S_DC_S1: `MRD(dc_sec + SEC_CEILH, S_DC_S2)
            S_DC_S2: `MWR(dc_c + CE_TOP, mrd, S_DC_L1)
            S_DC_L1: `MRD(dc_sec + SEC_FLOORH, S_DC_L2)
            S_DC_L2: begin dc_t <= mrd; `MWR(dc_c + CE_BOTTOM, mrd, (dc_type != 0) ? S_DC_L3 : S_DC_L4) end
            S_DC_L3: `MWR(dc_c + CE_BOTTOM, dc_t + 32'h80000, S_DC_L4)
            S_DC_L4: `MWR(dc_c + MV_DIR, 32'hFFFFFFFF, S_DC_L5)
            S_DC_L5: `MWR(dc_c + MV_SPEED, SX_CEILSPEED, S_DC_TAIL)
            // raise to highest (1)
            S_DC_R1: `MWR(dc_c + CE_TOP, rv0, S_DC_R2)
            S_DC_R2: `MWR(dc_c + MV_DIR, 1, S_DC_R3)
            S_DC_R3: `MWR(dc_c + MV_SPEED, SX_CEILSPEED, S_DC_TAIL)
            // tag of its sector, type, P_AddActiveCeiling (first free place, none: not listed)
            S_DC_TAIL: `MRD(dc_sec + SEC_TAG, S_DC_T1)
            S_DC_T1:   `MWR(dc_c + CE_TAG, mrd, S_DC_T2)
            S_DC_T2:   begin dc_i <= 0; `MWR(dc_c + MV_TYPE, dc_type, S_DC_T3) end
            S_DC_T3: begin
                if (dc_i == SX_MAXCEILINGS) st <= S_DC_LOOP;
                else `MRD(ACTCEIL_BASE + dc_i, S_DC_T4)
            end
            S_DC_T4: begin
                if (mrd == 0) `MWR(ACTCEIL_BASE + dc_i, dc_c, S_DC_LOOP)
                else begin dc_i <= dc_i + 1; st <= S_DC_T3; end
            end
            S_DC_EXIT: `POPF(S_DC_RST)
            S_DC_RST:  st <= `FRAME_RET;

            // =====================================================================================
            // p_plats.c -- lift list (ch08 §8.3)
            // =====================================================================================
            S_P_CLEARACTIVEPLATS: begin z_a <= ACTPLAT_BASE; z_n <= SX_MAXPLATS; st <= S_ZERO; end   // tail: leaf
            // P_RemoveActivePlat(rap_p) (leaf)
            S_RAP:   begin rap_i <= 0; st <= S_RAP_1; end
            S_RAP_1: begin
                if (rap_i == SX_MAXPLATS) begin err_code <= 8'hA9; st <= S_HALT; end   // can't find plat
                else `MRD(ACTPLAT_BASE + rap_i, S_RAP_2)
            end
            S_RAP_2: begin
                if (mrd == rap_p) `MRD(rap_p + MV_SECTOR, S_RAP_3)
                else begin rap_i <= rap_i + 1; st <= S_RAP_1; end
            end
            S_RAP_3: `MWR(mrd + SEC_SPECDATA, 0, S_RAP_4)
            S_RAP_4: `MWR(rap_p + TH_KIND, TK_REMOVED, S_RAP_5)
            S_RAP_5: `MWR(ACTPLAT_BASE + rap_i, 0, call_ret)
            // ---- EV_StopPlat (leaf, §8.3 pause) ----
            S_EV_STOPPLAT: begin sp_j <= 0; `MRD(EV_StopPlat_line + LN_TAG, S_SP_0) end
            S_SP_0: begin sp_tag <= mrd; st <= S_SP_1; end
            S_SP_1: begin
                if (sp_j == SX_MAXPLATS) `RET_LEAF;
                else `MRD(ACTPLAT_BASE + sp_j, S_SP_2)
            end
            S_SP_2: begin
                sp_p <= mrd;
                if (mrd == 0) begin sp_j <= sp_j + 1; st <= S_SP_1; end
                else `MRD(mrd + PL_STATUS, S_SP_3)
            end
            S_SP_3: begin
                sp_s <= mrd;
                if (mrd == SX_PS_IN_STASIS) begin sp_j <= sp_j + 1; st <= S_SP_1; end
                else `MRD(sp_p + PL_TAG, S_SP_4)
            end
            S_SP_4: begin
                if (mrd != sp_tag) begin sp_j <= sp_j + 1; st <= S_SP_1; end
                else `MWR(sp_p + PL_OLDSTATUS, sp_s, S_SP_5)
            end
            S_SP_5: begin sp_j <= sp_j + 1; `MWR(sp_p + PL_STATUS, SX_PS_IN_STASIS, S_SP_1) end

            // =====================================================================================
            // p_plats.c -- T_PlatRaise (ch08 §8.2)
            // =====================================================================================
            S_T_PLATRAISE: begin
                `PUSHF({pr_plat, pr_sec, pr_type, pr_res, 352'd0})
                pr_plat <= T_PlatRaise_plat;
                `MRD(T_PlatRaise_plat + MV_SECTOR, S_PR_1)
            end
            S_PR_1: begin pr_sec <= mrd; `MRD(pr_plat + MV_TYPE, S_PR_2) end
            S_PR_2: begin pr_type <= mrd; `MRD(pr_plat + PL_STATUS, S_PR_3) end
            S_PR_3: begin
                case (mrd)
                    SX_PS_UP:      `MRD(pr_plat + MV_SPEED, S_PR_U1)
                    SX_PS_DOWN:    `MRD(pr_plat + MV_SPEED, S_PR_D1)
                    SX_PS_WAITING: `MRD(pr_plat + PL_COUNT, S_PR_W1)
                    default:       st <= S_PR_EXIT;
                endcase
            end
            S_PR_U1: begin T_MovePlane_speed <= mrd; `MRD(pr_plat + PL_HIGH, S_PR_U2) end
            S_PR_U2: begin T_MovePlane_dest <= mrd; `MRD(pr_plat + PL_CRUSH, S_PR_U3) end
            S_PR_U3: begin
                T_MovePlane_sector <= pr_sec; T_MovePlane_crush <= mrd;
                T_MovePlane_floorOrCeiling <= 0; T_MovePlane_direction <= 1;
                `CALL(S_T_MOVEPLANE, S_PR_U4)
            end
            S_PR_U4: begin
                pr_res <= rv0;
                if ((pr_type == 2 || pr_type == 3) && leveltime[2:0] == 0) `SX_SND(pr_sec, SFX_STNMOV, S_PR_U5)
                else st <= S_PR_U5;
            end
            S_PR_U5: begin
                if (pr_res == SX_MP_CRUSHED) `MRD(pr_plat + PL_CRUSH, S_PR_U6)
                else if (pr_res == SX_MP_PASTDEST) `MRD(pr_plat + PL_WAIT, S_PR_U8)
                else st <= S_PR_EXIT;
            end
            S_PR_U6: begin
                if (mrd == 0) `MRD(pr_plat + PL_WAIT, S_PR_U7)
                else st <= S_PR_EXIT;      // crushed with crush != 0: not arrived either
            end
            S_PR_U7:  `MWR(pr_plat + PL_COUNT, mrd, S_PR_U7B)
            S_PR_U7B: `MWR(pr_plat + PL_STATUS, SX_PS_DOWN, S_PR_U7C)
            S_PR_U7C: `SX_SND(pr_sec, SFX_PSTART, S_PR_EXIT)
            S_PR_U8:  `MWR(pr_plat + PL_COUNT, mrd, S_PR_U9)
            S_PR_U9:  `MWR(pr_plat + PL_STATUS, SX_PS_WAITING, S_PR_U10)
            S_PR_U10: `SX_SND(pr_sec, SFX_PSTOP, S_PR_U11)
            S_PR_U11: begin
                if (pr_type == 4 || pr_type == 1 || pr_type == 2 || pr_type == 3) begin rap_p <= pr_plat; `CALL(S_RAP, S_PR_EXIT) end
                else st <= S_PR_EXIT;
            end
            S_PR_D1: begin T_MovePlane_speed <= mrd; `MRD(pr_plat + PL_LOW, S_PR_D2) end
            S_PR_D2: begin
                T_MovePlane_sector <= pr_sec; T_MovePlane_dest <= mrd; T_MovePlane_crush <= 0;
                T_MovePlane_floorOrCeiling <= 0; T_MovePlane_direction <= 32'hFFFFFFFF;
                `CALL(S_T_MOVEPLANE, S_PR_D3)
            end
            S_PR_D3: begin
                if (rv0 == SX_MP_PASTDEST) `MRD(pr_plat + PL_WAIT, S_PR_D4)
                else st <= S_PR_EXIT;
            end
            S_PR_D4: `MWR(pr_plat + PL_COUNT, mrd, S_PR_D5)
            S_PR_D5: `MWR(pr_plat + PL_STATUS, SX_PS_WAITING, S_PR_D6)
            S_PR_D6: `SX_SND(pr_sec, SFX_PSTOP, S_PR_EXIT)
            S_PR_W1: begin pr_t <= mrd - 1; `MWR(pr_plat + PL_COUNT, mrd - 1, S_PR_W2) end
            S_PR_W2: begin
                if (pr_t != 0) st <= S_PR_EXIT;
                else `MRD(pr_sec + SEC_FLOORH, S_PR_W3)
            end
            S_PR_W3: begin pr_t <= mrd; `MRD(pr_plat + PL_LOW, S_PR_W4) end
            S_PR_W4: `MWR(pr_plat + PL_STATUS, (pr_t == mrd) ? SX_PS_UP : SX_PS_DOWN, S_PR_W5)
            S_PR_W5: `SX_SND(pr_sec, SFX_PSTART, S_PR_EXIT)
            S_PR_EXIT: `POPF(S_PR_RST)
            S_PR_RST:  begin {pr_plat, pr_sec, pr_type, pr_res} <= `FRAME >> 352; st <= `FRAME_RET; end

            // =====================================================================================
            // p_plats.c -- EV_DoPlat (ch08 §8.1) -> rv0
            // =====================================================================================
            S_EV_DOPLAT: begin
                `PUSHF({dp_line, dp_type, dp_amount, dp_tag, dp_rtn, dp_secnum, dp_sec, dp_plat, dp_own, 192'd0})
                dp_line <= EV_DoPlat_line; dp_type <= EV_DoPlat_type; dp_amount <= EV_DoPlat_amount;
                dp_rtn <= 0; dp_secnum <= 32'hFFFFFFFF;
                `MRD(EV_DoPlat_line + LN_TAG, S_DP_0)
            end
            S_DP_0: begin dp_tag <= mrd; dp_i <= 0; st <= (dp_type == 0) ? S_DP_A1 : S_DP_LOOP; end   // §8.3 resume first
            // P_ActivateInStasis(tag)
            S_DP_A1: begin
                if (dp_i == SX_MAXPLATS) st <= S_DP_LOOP;
                else `MRD(ACTPLAT_BASE + dp_i, S_DP_A2)
            end
            S_DP_A2: begin
                dp_p <= mrd;
                if (mrd == 0) begin dp_i <= dp_i + 1; st <= S_DP_A1; end
                else `MRD(mrd + PL_TAG, S_DP_A3)
            end
            S_DP_A3: begin
                if (mrd != dp_tag) begin dp_i <= dp_i + 1; st <= S_DP_A1; end
                else `MRD(dp_p + PL_STATUS, S_DP_A4)
            end
            S_DP_A4: begin
                if (mrd != SX_PS_IN_STASIS) begin dp_i <= dp_i + 1; st <= S_DP_A1; end
                else `MRD(dp_p + PL_OLDSTATUS, S_DP_A5)
            end
            S_DP_A5: begin dp_i <= dp_i + 1; `MWR(dp_p + PL_STATUS, mrd, S_DP_A1) end
            S_DP_LOOP: `SX_FST(dp_tag, dp_secnum, S_DP_1)
            S_DP_1: begin
                if (rv0[31]) begin rv0 <= dp_rtn; st <= S_DP_EXIT; end
                else begin
                    dp_secnum <= rv0; dp_sec <= SECTORS_BASE + (rv0 << SEC_SHIFT);
                    `MRD(SECTORS_BASE + (rv0 << SEC_SHIFT) + SEC_SPECDATA, S_DP_2)
                end
            end
            S_DP_2: begin
                if (mrd != 0) st <= S_DP_LOOP;
                else begin dp_rtn <= 1; `SX_NEWMV(TK_PLAT, dp_sec, S_DP_3) end
            end
            S_DP_3: begin dp_plat <= rv0; `MWR(rv0 + MV_TYPE, dp_type, S_DP_4) end
            S_DP_4: `MWR(dp_sec + SEC_SPECDATA, dp_plat, S_DP_5)
            S_DP_5: `MWR(dp_plat + PL_CRUSH, 0, S_DP_6)
            S_DP_6: `MWR(dp_plat + PL_TAG, dp_tag, S_DP_7)          // §8.1: tag of the line
            S_DP_7: `MRD(dp_sec + SEC_FLOORH, S_DP_8)
            S_DP_8: begin
                dp_own <= mrd;
                case (dp_type)
                    3, 2: `MWR(dp_plat + MV_SPEED, SX_PLATSPEED / 2, S_DP_N1)
                    1, 4: `MWR(dp_plat + MV_SPEED, (dp_type == 4) ? SX_PLATSPEED * 8 : SX_PLATSPEED * 4, S_DP_W1)
                    0:    `MWR(dp_plat + MV_SPEED, SX_PLATSPEED, S_DP_P1)
                    default: st <= S_DP_ADD;
                endcase
            end
            // raise to nearest and change (3), raise and change (2)
            S_DP_N1: `MRD(dp_line + LN_FRONTSEC, S_DP_N2)
            S_DP_N2: `MRD(mrd + SEC_FLOORPIC, S_DP_N3)
            S_DP_N3: `MWR(dp_sec + SEC_FLOORPIC, mrd, (dp_type == 3) ? S_DP_N4 : S_DP_R1)
            S_DP_N4: begin P_FindNextHighestFloor_sec <= dp_sec; P_FindNextHighestFloor_currentheight <= dp_own; `CALL(S_P_FINDNEXTHIGHESTFLOOR, S_DP_N5) end
            S_DP_N5: `MWR(dp_plat + PL_HIGH, rv0, S_DP_N6)
            S_DP_N6: `MWR(dp_plat + PL_WAIT, 0, S_DP_N7)
            S_DP_N7: `MWR(dp_plat + PL_STATUS, SX_PS_UP, S_DP_N8)
            S_DP_N8: `MWR(dp_sec + SEC_SPECIAL, 0, S_DP_N9)         // type 3 clears the special
            S_DP_N9: `SX_SND(dp_sec, SFX_STNMOV, S_DP_ADD)
            S_DP_R1: `MWR(dp_plat + PL_HIGH, dp_own + (dp_amount << 16), S_DP_R2)
            S_DP_R2: `MWR(dp_plat + PL_WAIT, 0, S_DP_R3)
            S_DP_R3: `MWR(dp_plat + PL_STATUS, SX_PS_UP, S_DP_N9)
            // down wait up (1), blazing (4)
            S_DP_W1: begin P_FindLowestFloorSurrounding_sec <= dp_sec; `CALL(S_P_FINDLOWESTFLOORSURROUNDING, S_DP_W2) end
            S_DP_W2: `MWR(dp_plat + PL_LOW, ($signed(rv0) > $signed(dp_own)) ? dp_own : rv0, S_DP_W3)
            S_DP_W3: `MWR(dp_plat + PL_HIGH, dp_own, S_DP_W4)
            S_DP_W4: `MWR(dp_plat + PL_WAIT, 35 * SX_PLATWAIT, S_DP_W5)
            S_DP_W5: `MWR(dp_plat + PL_STATUS, SX_PS_DOWN, S_DP_SNDS)
            S_DP_SNDS: `SX_SND(dp_sec, SFX_PSTART, S_DP_ADD)
            // perpetual (0)
            S_DP_P1: begin P_FindLowestFloorSurrounding_sec <= dp_sec; `CALL(S_P_FINDLOWESTFLOORSURROUNDING, S_DP_P2) end
            S_DP_P2: `MWR(dp_plat + PL_LOW, ($signed(rv0) > $signed(dp_own)) ? dp_own : rv0, S_DP_P3)
            S_DP_P3: begin P_FindHighestFloorSurrounding_sec <= dp_sec; `CALL(S_P_FINDHIGHESTFLOORSURROUNDING, S_DP_P4) end
            S_DP_P4: `MWR(dp_plat + PL_HIGH, ($signed(rv0) < $signed(dp_own)) ? dp_own : rv0, S_DP_P5)
            S_DP_P5: `MWR(dp_plat + PL_WAIT, 35 * SX_PLATWAIT, S_DP_P6)
            S_DP_P6: begin `P_RANDOM_STEP; `MWR(dp_plat + PL_STATUS, {31'd0, `P_RANDOM_NEXT[0]}, S_DP_SNDS) end   // one draw
            // P_AddActivePlat: 31st is fatal
            S_DP_ADD: begin dp_i <= 0; st <= S_DP_AD1; end
            S_DP_AD1: begin
                if (dp_i == SX_MAXPLATS) begin err_code <= 8'hA8; st <= S_HALT; end   // no more plats
                else `MRD(ACTPLAT_BASE + dp_i, S_DP_AD2)
            end
            S_DP_AD2: begin
                if (mrd == 0) `MWR(ACTPLAT_BASE + dp_i, dp_plat, S_DP_LOOP)
                else begin dp_i <= dp_i + 1; st <= S_DP_AD1; end
            end
            S_DP_EXIT: `POPF(S_DP_RST)
            S_DP_RST:  begin {dp_line, dp_type, dp_amount, dp_tag, dp_rtn, dp_secnum, dp_sec, dp_plat, dp_own} <= `FRAME >> 192; st <= `FRAME_RET; end

            // =====================================================================================
            // p_lights.c -- movers' turns (leaves; ch08 §4.1 .. §4.4)
            // =====================================================================================
            // ---- T_LightFlash (§4.1) ----
            S_T_LIGHTFLASH: begin lf_f <= T_LightFlash_f; `MRD(T_LightFlash_f + MV_SECTOR, S_LF_1) end
            S_LF_1: begin lf_sec <= mrd; `MRD(lf_f + LT_COUNT, S_LF_2) end
            S_LF_2: begin lf_t <= mrd - 1; `MWR(lf_f + LT_COUNT, mrd - 1, S_LF_3) end
            S_LF_3: begin
                if (lf_t != 0) `RET_LEAF;
                else `MRD(lf_sec + SEC_LIGHT, S_LF_4)
            end
            S_LF_4: begin lf_t <= mrd; `MRD(lf_f + LT_MAXLIGHT, S_LF_5) end
            S_LF_5: begin
                if (lf_t == mrd) `MRD(lf_f + LT_MINLIGHT, S_LF_6)
                else `MRD(lf_f + LT_MAXLIGHT, S_LF_8)
            end
            S_LF_6:  `MWR(lf_sec + SEC_LIGHT, sx16(mrd), S_LF_7)
            S_LF_7:  `MRD(lf_f + LT_MINTIME, S_LF_10)
            S_LF_8:  `MWR(lf_sec + SEC_LIGHT, sx16(mrd), S_LF_9)
            S_LF_9:  `MRD(lf_f + LT_MAXTIME, S_LF_10)
            S_LF_10: begin `P_RANDOM_STEP; `MWR(lf_f + LT_COUNT, ({24'd0, `P_RANDOM_NEXT} & mrd) + 1, call_ret) end
            // ---- T_StrobeFlash (§4.2) ----
            S_T_STROBEFLASH: begin lf_f <= T_StrobeFlash_f; `MRD(T_StrobeFlash_f + MV_SECTOR, S_SF_1) end
            S_SF_1: begin lf_sec <= mrd; `MRD(lf_f + LT_COUNT, S_SF_2) end
            S_SF_2: begin lf_t <= mrd - 1; `MWR(lf_f + LT_COUNT, mrd - 1, S_SF_3) end
            S_SF_3: begin
                if (lf_t != 0) `RET_LEAF;
                else `MRD(lf_sec + SEC_LIGHT, S_SF_4)
            end
            S_SF_4: begin lf_t <= mrd; `MRD(lf_f + LT_MINLIGHT, S_SF_5) end
            S_SF_5: begin
                if (lf_t == mrd) `MRD(lf_f + LT_MAXLIGHT, S_SF_6)
                else `MRD(lf_f + LT_MINLIGHT, S_SF_8)
            end
            S_SF_6:  `MWR(lf_sec + SEC_LIGHT, sx16(mrd), S_SF_7)
            S_SF_7:  `MRD(lf_f + LT_MAXTIME, S_SF_10)       // bright time
            S_SF_8:  `MWR(lf_sec + SEC_LIGHT, sx16(mrd), S_SF_9)
            S_SF_9:  `MRD(lf_f + LT_MINTIME, S_SF_10)       // dark time
            S_SF_10: `MWR(lf_f + LT_COUNT, mrd, call_ret)
            // ---- T_FireFlicker (§4.3) ----
            S_T_FIREFLICKER: begin lf_f <= T_FireFlicker_f; `MRD(T_FireFlicker_f + MV_SECTOR, S_FF_1) end
            S_FF_1: begin lf_sec <= mrd; `MRD(lf_f + LT_COUNT, S_FF_2) end
            S_FF_2: begin lf_t <= mrd - 1; `MWR(lf_f + LT_COUNT, mrd - 1, S_FF_3) end
            S_FF_3: begin
                if (lf_t != 0) `RET_LEAF;
                else begin
                    `P_RANDOM_STEP; lf_amt <= {26'd0, `P_RANDOM_NEXT[1:0], 4'd0};    // (P_Random() & 3) * 16
                    `MRD(lf_sec + SEC_LIGHT, S_FF_4)
                end
            end
            S_FF_4: begin lf_t <= mrd; `MRD(lf_f + LT_MINLIGHT, S_FF_5) end
            S_FF_5: begin
                if ($signed(lf_t - lf_amt) < $signed(mrd)) `MWR(lf_sec + SEC_LIGHT, sx16(mrd), S_FF_7)
                else `MRD(lf_f + LT_MAXLIGHT, S_FF_6)
            end
            S_FF_6: `MWR(lf_sec + SEC_LIGHT, sx16(mrd - lf_amt), S_FF_7)
            S_FF_7: `MWR(lf_f + LT_COUNT, 4, call_ret)
            // ---- T_Glow (§4.4) ----
            S_T_GLOW: begin lf_f <= T_Glow_g; `MRD(T_Glow_g + MV_SECTOR, S_GL_1) end
            S_GL_1: begin lf_sec <= mrd; `MRD(lf_f + LT_DIR, S_GL_2) end
            S_GL_2: begin
                if (mrd == 32'hFFFFFFFF) `MRD(lf_sec + SEC_LIGHT, S_GL_D1)
                else if (mrd == 1) `MRD(lf_sec + SEC_LIGHT, S_GL_U1)
                else `RET_LEAF;
            end
            S_GL_D1: begin lf_t <= sx16(mrd - SX_GLOWSPEED); `MWR(lf_sec + SEC_LIGHT, sx16(mrd - SX_GLOWSPEED), S_GL_D2) end
            S_GL_D2: `MRD(lf_f + LT_MINLIGHT, S_GL_D3)
            S_GL_D3: begin
                if ($signed(lf_t) <= $signed(mrd)) `MWR(lf_sec + SEC_LIGHT, sx16(lf_t + SX_GLOWSPEED), S_GL_D4)
                else `RET_LEAF;
            end
            S_GL_D4: `MWR(lf_f + LT_DIR, 1, call_ret)
            S_GL_U1: begin lf_t <= sx16(mrd + SX_GLOWSPEED); `MWR(lf_sec + SEC_LIGHT, sx16(mrd + SX_GLOWSPEED), S_GL_U2) end
            S_GL_U2: `MRD(lf_f + LT_MAXLIGHT, S_GL_U3)
            S_GL_U3: begin
                if ($signed(lf_t) >= $signed(mrd)) `MWR(lf_sec + SEC_LIGHT, sx16(lf_t - SX_GLOWSPEED), S_GL_U4)
                else `RET_LEAF;
            end
            S_GL_U4: `MWR(lf_f + LT_DIR, 32'hFFFFFFFF, call_ret)

            // =====================================================================================
            // p_lights.c -- spawning light movers (ch08 §4.1 .. §4.4; calls only leaves)
            // =====================================================================================
            // ---- P_SpawnLightFlash ----
            S_P_SPAWNLIGHTFLASH: begin
                `PUSHF({sl_sec, sl_f, sl_l, sl_m, sl_dark, sl_sync, 288'd0})
                sl_sec <= P_SpawnLightFlash_sec;
                `MWR(P_SpawnLightFlash_sec + SEC_SPECIAL, 0, S_SLF_1)     // nothing special during gameplay
            end
            S_SLF_1: `SX_NEWMV(TK_FLASH, sl_sec, S_SLF_2)
            S_SLF_2: begin sl_f <= rv0; `MRD(sl_sec + SEC_LIGHT, S_SLF_3) end
            S_SLF_3: `MWR(sl_f + LT_MAXLIGHT, mrd, S_SLF_4)
            S_SLF_4: `MRD(sl_sec + SEC_LIGHT, S_SLF_5)
            S_SLF_5: `SX_MINLIGHT(sl_sec, mrd, S_SLF_6)
            S_SLF_6: `MWR(sl_f + LT_MINLIGHT, rv0, S_SLF_7)
            S_SLF_7: `MWR(sl_f + LT_MAXTIME, 64, S_SLF_8)
            S_SLF_8: `MWR(sl_f + LT_MINTIME, 7, S_SLF_9)
            S_SLF_9: begin `P_RANDOM_STEP; `MWR(sl_f + LT_COUNT, ({24'd0, `P_RANDOM_NEXT} & 32'd64) + 1, S_SL_EXIT) end   // 1 or 65
            // ---- P_SpawnStrobeFlash ----
            S_P_SPAWNSTROBEFLASH: begin
                `PUSHF({sl_sec, sl_f, sl_l, sl_m, sl_dark, sl_sync, 288'd0})
                sl_sec <= P_SpawnStrobeFlash_sec; sl_dark <= P_SpawnStrobeFlash_darktime; sl_sync <= P_SpawnStrobeFlash_inSync;
                `SX_NEWMV(TK_STROBE, P_SpawnStrobeFlash_sec, S_SSF_1)
            end
            S_SSF_1:  begin sl_f <= rv0; `MWR(rv0 + LT_MINTIME, sl_dark, S_SSF_2) end
            S_SSF_2:  `MWR(sl_f + LT_MAXTIME, SX_STROBEBRIGHT, S_SSF_3)
            S_SSF_3:  `MRD(sl_sec + SEC_LIGHT, S_SSF_4)
            S_SSF_4:  begin sl_l <= mrd; `MWR(sl_f + LT_MAXLIGHT, mrd, S_SSF_5) end
            S_SSF_5:  `MRD(sl_sec + SEC_LIGHT, S_SSF_6)
            S_SSF_6:  `SX_MINLIGHT(sl_sec, mrd, S_SSF_7)
            S_SSF_7:  begin sl_m <= rv0; `MWR(sl_f + LT_MINLIGHT, rv0, S_SSF_8) end
            S_SSF_8: begin
                if (sl_m == sl_l) `MWR(sl_f + LT_MINLIGHT, 0, S_SSF_9)
                else st <= S_SSF_9;
            end
            S_SSF_9:  `MWR(sl_sec + SEC_SPECIAL, 0, S_SSF_10)
            S_SSF_10: begin
                if (sl_sync == 0) begin `P_RANDOM_STEP; `MWR(sl_f + LT_COUNT, ({24'd0, `P_RANDOM_NEXT} & 32'd7) + 1, S_SL_EXIT) end
                else `MWR(sl_f + LT_COUNT, 1, S_SL_EXIT)
            end
            // ---- P_SpawnFireFlicker ----
            S_P_SPAWNFIREFLICKER: begin
                `PUSHF({sl_sec, sl_f, sl_l, sl_m, sl_dark, sl_sync, 288'd0})
                sl_sec <= P_SpawnFireFlicker_sec;
                `MWR(P_SpawnFireFlicker_sec + SEC_SPECIAL, 0, S_SFF_1)
            end
            S_SFF_1: `SX_NEWMV(TK_FIRE, sl_sec, S_SFF_2)
            S_SFF_2: begin sl_f <= rv0; `MRD(sl_sec + SEC_LIGHT, S_SFF_3) end
            S_SFF_3: `MWR(sl_f + LT_MAXLIGHT, mrd, S_SFF_4)
            S_SFF_4: `MRD(sl_sec + SEC_LIGHT, S_SFF_5)
            S_SFF_5: `SX_MINLIGHT(sl_sec, mrd, S_SFF_6)
            S_SFF_6: `MWR(sl_f + LT_MINLIGHT, rv0 + 16, S_SFF_7)
            S_SFF_7: `MWR(sl_f + LT_COUNT, 4, S_SL_EXIT)
            // ---- P_SpawnGlowingLight ----
            S_P_SPAWNGLOWINGLIGHT: begin
                `PUSHF({sl_sec, sl_f, sl_l, sl_m, sl_dark, sl_sync, 288'd0})
                sl_sec <= P_SpawnGlowingLight_sec;
                `SX_NEWMV(TK_GLOW, P_SpawnGlowingLight_sec, S_SGL_1)
            end
            S_SGL_1: begin sl_f <= rv0; `MRD(sl_sec + SEC_LIGHT, S_SGL_2) end
            S_SGL_2: `SX_MINLIGHT(sl_sec, mrd, S_SGL_3)
            S_SGL_3: `MWR(sl_f + LT_MINLIGHT, rv0, S_SGL_4)
            S_SGL_4: `MRD(sl_sec + SEC_LIGHT, S_SGL_5)
            S_SGL_5: `MWR(sl_f + LT_MAXLIGHT, mrd, S_SGL_6)
            S_SGL_6: `MWR(sl_f + LT_DIR, 32'hFFFFFFFF, S_SGL_7)
            S_SGL_7: `MWR(sl_sec + SEC_SPECIAL, 0, S_SL_EXIT)
            S_SL_EXIT: `POPF(S_SL_RST)
            S_SL_RST:  begin {sl_sec, sl_f, sl_l, sl_m, sl_dark, sl_sync} <= `FRAME >> 288; st <= `FRAME_RET; end

            // =====================================================================================
            // p_lights.c -- light rules of lines (ch08 §4.5)
            // =====================================================================================
            // ---- EV_StartLightStrobing (17): only sectors without an attached mover -> rv0 = 0 ----
            S_EV_STARTLIGHTSTROBING: begin
                `PUSHF({ls_tag, ls_secnum, ls_sec, 384'd0})
                ls_secnum <= 32'hFFFFFFFF;
                `MRD(EV_StartLightStrobing_line + LN_TAG, S_LS_0)
            end
            S_LS_0:    begin ls_tag <= mrd; st <= S_LS_LOOP; end
            S_LS_LOOP: `SX_FST(ls_tag, ls_secnum, S_LS_1)
            S_LS_1: begin
                if (rv0[31]) begin rv0 <= 0; st <= S_LS_EXIT; end
                else begin
                    ls_secnum <= rv0; ls_sec <= SECTORS_BASE + (rv0 << SEC_SHIFT);
                    `MRD(SECTORS_BASE + (rv0 << SEC_SHIFT) + SEC_SPECDATA, S_LS_2)
                end
            end
            S_LS_2: begin
                if (mrd != 0) st <= S_LS_LOOP;
                else `SX_STROBE(ls_sec, 35, 0, S_LS_LOOP)
            end
            S_LS_EXIT: `POPF(S_LS_RST)
            S_LS_RST:  begin {ls_tag, ls_secnum, ls_sec} <= `FRAME >> 384; st <= `FRAME_RET; end
            // ---- EV_TurnTagLightsOff (104) -> rv0 = 1 ----
            S_EV_TURNTAGLIGHTSOFF: begin
                `PUSHF(480'd0)     // calls only the neighbor scan leaf
                lo_j <= 0;
                `MRD(EV_TurnTagLightsOff_line + LN_TAG, S_LO_0)
            end
            S_LO_0: begin lo_tag <= mrd; st <= S_LO_1; end
            S_LO_1: begin
                if ($signed(lo_j) >= $signed(numsectors)) begin rv0 <= 1; st <= S_LO_EXIT; end
                else begin
                    lo_sec <= SECTORS_BASE + (lo_j << SEC_SHIFT);
                    `MRD(SECTORS_BASE + (lo_j << SEC_SHIFT) + SEC_TAG, S_LO_2)
                end
            end
            S_LO_2: begin
                if (mrd != lo_tag) begin lo_j <= lo_j + 1; st <= S_LO_1; end
                else `MRD(lo_sec + SEC_LIGHT, S_LO_3)
            end
            S_LO_3: `SX_MINLIGHT(lo_sec, mrd, S_LO_4)       // later sectors see earlier changes
            S_LO_4: begin lo_j <= lo_j + 1; `MWR(lo_sec + SEC_LIGHT, sx16(rv0), S_LO_1) end
            // ---- EV_LightTurnOn (12/80: 0, 13/81/138: 255, 35/79/139: 35) -> rv0 = 1.  With bright 0
            //      the first non-zero value found stays for all later tagged sectors (kept mistake) ----
            S_EV_LIGHTTURNON: begin
                `PUSHF(480'd0)
                lo_j <= 0; lo_bright <= EV_LightTurnOn_bright;
                `MRD(EV_LightTurnOn_line + LN_TAG, S_LN_0)
            end
            S_LN_0: begin lo_tag <= mrd; st <= S_LN_1; end
            S_LN_1: begin
                if ($signed(lo_j) >= $signed(numsectors)) begin rv0 <= 1; st <= S_LO_EXIT; end
                else begin
                    lo_sec <= SECTORS_BASE + (lo_j << SEC_SHIFT);
                    `MRD(SECTORS_BASE + (lo_j << SEC_SHIFT) + SEC_TAG, S_LN_2)
                end
            end
            S_LN_2: begin
                if (mrd != lo_tag) begin lo_j <= lo_j + 1; st <= S_LN_1; end
                else if (lo_bright == 0) begin nb_sec <= lo_sec; nb_val <= lo_bright; `CALL(S_NB_MAXLIGHT, S_LN_3) end
                else begin lo_j <= lo_j + 1; `MWR(lo_sec + SEC_LIGHT, sx16(lo_bright), S_LN_1) end
            end
            S_LN_3: begin lo_bright <= rv0; lo_j <= lo_j + 1; `MWR(lo_sec + SEC_LIGHT, sx16(rv0), S_LN_1) end
            S_LO_EXIT: `POPF(S_LO_RST)
            S_LO_RST:  st <= `FRAME_RET;

            // =====================================================================================
            // p_switch.c (ch08 §10)
            // =====================================================================================
            // ---- P_InitSwitchList (boot, decision #10): Doom II groups 1..3, otherwise 1..2 ----
            // TODO(sectors-rtl): shareware (group 1 only) not distinguished -- same as the C model (no flag).
            S_P_INITSWITCHLIST: begin
                `PUSHF({is_i, is_idx, is_t1, 384'd0})
                is_i <= 0; is_idx <= 0; st <= S_IS_1;
            end
            S_IS_1: begin
                if (is_i == NUMSWITCHES || sw_rom[{is_i[7:0], 3'd4}] == 0) begin
                    numswitches <= is_idx >> 1;
                    `MWR(SWITCHTEX_BASE + is_idx, 32'hFFFFFFFF, S_IS_EXIT)
                end else if ($signed(sw_rom[{is_i[7:0], 3'd4}]) <= $signed((is_doom2 != 0) ? 32'd3 : 32'd2)) begin
                    R_CheckTextureNumForName_n0 <= sw_rom[{is_i[7:0], 3'd0}];
                    R_CheckTextureNumForName_n1 <= sw_rom[{is_i[7:0], 3'd1}];
                    `CALL(S_R_CHECKTEXTURENUMFORNAME, S_IS_2)
                end else begin is_i <= is_i + 1; st <= S_IS_1; end
            end
            S_IS_2: begin
                is_t1 <= rv0;
                R_CheckTextureNumForName_n0 <= sw_rom[{is_i[7:0], 3'd2}];
                R_CheckTextureNumForName_n1 <= sw_rom[{is_i[7:0], 3'd3}];
                `CALL(S_R_CHECKTEXTURENUMFORNAME, S_IS_3)
            end
            S_IS_3: begin
                if (is_t1 == 32'hFFFFFFFF || rv0 == 32'hFFFFFFFF) begin err_code <= 8'hA6; st <= S_HALT; end
                else begin is_t2 <= rv0; `MWR(SWITCHTEX_BASE + is_idx, is_t1, S_IS_4) end
            end
            S_IS_4: `MWR(SWITCHTEX_BASE + is_idx + 1, is_t2, S_IS_5)
            S_IS_5: begin is_idx <= is_idx + 2; is_i <= is_i + 1; st <= S_IS_1; end
            S_IS_EXIT: `POPF(S_IS_RST)
            S_IS_RST:  begin {is_i, is_idx, is_t1} <= `FRAME >> 384; st <= `FRAME_RET; end
            // ---- P_ClearButtons (leaf) ----
            S_P_CLEARBUTTONS: begin z_a <= BUTTONS_BASE; z_n <= SX_MAXBUTTONS * SX_BUTTON_SIZE; st <= S_ZERO; end
            // ---- P_ChangeSwitchTexture (front side only) ----
            S_P_CHANGESWITCHTEXTURE: begin
                `PUSHF({cw_line, cw_again, cw_side, cw_where, cw_sw, cw_other, 288'd0})
                cw_line <= P_ChangeSwitchTexture_line; cw_again <= P_ChangeSwitchTexture_useAgain;
                if (P_ChangeSwitchTexture_useAgain == 0) `MWR(P_ChangeSwitchTexture_line + LN_SPECIAL, 0, S_CW_1)  // once: 0 first
                else st <= S_CW_1;
            end
            S_CW_1: `MRD(cw_line + LN_SIDE0, S_CW_2)
            S_CW_2: begin cw_side <= mrd; `MRD(mrd + SD_TOPTEX, S_CW_3) end
            S_CW_3: begin cw_top <= mrd; `MRD(cw_side + SD_MIDTEX, S_CW_4) end
            S_CW_4: begin cw_mid <= mrd; `MRD(cw_side + SD_BOTTEX, S_CW_5) end
            S_CW_5: begin cw_bot <= mrd; `MRD(cw_line + LN_SPECIAL, S_CW_6) end
            S_CW_6: begin   // never true for "once" lines: special already 0 (kept)
                cw_sound <= (mrd == 11) ? SFX_SWTCHX : SFX_SWTCHN;
                `MRD(BUTTONS_BASE + SX_BT_SOUNDORG, S_CW_7)            // sector of the FIRST place (#29)
            end
            S_CW_7: begin cw_org <= mrd; cw_i <= 0; st <= S_CW_8; end
            S_CW_8: begin
                if ($signed(cw_i) >= $signed(numswitches << 1)) st <= S_CW_EXIT;
                else `MRD(SWITCHTEX_BASE + cw_i, S_CW_9)
            end
            S_CW_9: begin cw_sw <= mrd; `MRD(SWITCHTEX_BASE + (cw_i ^ 32'd1), S_CW_10) end
            S_CW_10: begin
                cw_other <= mrd;
                if (cw_sw == cw_top)      begin cw_where <= 0; `SX_SND(cw_org, cw_sound, S_CW_11) end
                else if (cw_sw == cw_mid) begin cw_where <= 1; `SX_SND(cw_org, cw_sound, S_CW_11) end
                else if (cw_sw == cw_bot) begin cw_where <= 2; `SX_SND(cw_org, cw_sound, S_CW_11) end
                else begin cw_i <= cw_i + 1; st <= S_CW_8; end
            end
            S_CW_11: `MWR(cw_side + ((cw_where == 0) ? SD_TOPTEX : (cw_where == 1) ? SD_MIDTEX : SD_BOTTEX), cw_other,
                          (cw_again != 0) ? S_BT_0 : S_CW_EXIT)
            // P_StartButton(line, where, sw, BUTTONTIME): same line present -> nothing; first free place
            S_BT_0: begin cw_i <= 0; st <= S_BT_1; end
            S_BT_1: begin
                if (cw_i == SX_MAXBUTTONS) begin cw_i <= 0; st <= S_BT_4; end
                else `MRD(BUTTONS_BASE + (cw_i << 3) + SX_BT_TIMER, S_BT_2)
            end
            S_BT_2: begin
                if (mrd != 0) `MRD(BUTTONS_BASE + (cw_i << 3) + SX_BT_LINE, S_BT_3)
                else begin cw_i <= cw_i + 1; st <= S_BT_1; end
            end
            S_BT_3: begin
                if (mrd == cw_line) st <= S_CW_EXIT;
                else begin cw_i <= cw_i + 1; st <= S_BT_1; end
            end
            S_BT_4: begin
                if (cw_i == SX_MAXBUTTONS) begin err_code <= 8'hA7; st <= S_HALT; end   // no button slots left
                else `MRD(BUTTONS_BASE + (cw_i << 3) + SX_BT_TIMER, S_BT_5)
            end
            S_BT_5: begin
                if (mrd == 0) `MWR(BUTTONS_BASE + (cw_i << 3) + SX_BT_LINE, cw_line, S_BT_6)
                else begin cw_i <= cw_i + 1; st <= S_BT_4; end
            end
            S_BT_6:  `MWR(BUTTONS_BASE + (cw_i << 3) + SX_BT_WHERE, cw_where, S_BT_7)
            S_BT_7:  `MWR(BUTTONS_BASE + (cw_i << 3) + SX_BT_TEXTURE, cw_sw, S_BT_8)
            S_BT_8:  `MWR(BUTTONS_BASE + (cw_i << 3) + SX_BT_TIMER, SX_BUTTONTIME, S_BT_9)
            S_BT_9:  `MRD(cw_line + LN_FRONTSEC, S_BT_10)
            S_BT_10: `MWR(BUTTONS_BASE + (cw_i << 3) + SX_BT_SOUNDORG, mrd, S_CW_EXIT)
            S_CW_EXIT: `POPF(S_CW_RST)
            S_CW_RST:  begin {cw_line, cw_again, cw_side, cw_where, cw_sw, cw_other} <= `FRAME >> 288; st <= `FRAME_RET; end
            // ---- P_UpdateButtons: places in order; at 0 restore, swtchn from the place, free it ----
            S_P_UPDATEBUTTONS: begin
                `PUSHF({ub_i, 448'd0})
                ub_i <= 0; st <= S_UB_1;
            end
            S_UB_1: begin
                if (ub_i == SX_MAXBUTTONS) st <= S_UB_EXIT;
                else `MRD(BUTTONS_BASE + (ub_i << 3) + SX_BT_TIMER, S_UB_2)
            end
            S_UB_2: begin
                if (mrd == 0) begin ub_i <= ub_i + 1; st <= S_UB_1; end
                else begin ub_t <= mrd - 1; `MWR(BUTTONS_BASE + (ub_i << 3) + SX_BT_TIMER, mrd - 1, S_UB_3) end
            end
            S_UB_3: begin
                if (ub_t != 0) begin ub_i <= ub_i + 1; st <= S_UB_1; end
                else `MRD(BUTTONS_BASE + (ub_i << 3) + SX_BT_LINE, S_UB_4)
            end
            S_UB_4: `MRD(mrd + LN_SIDE0, S_UB_5)
            S_UB_5: begin ub_side <= mrd; `MRD(BUTTONS_BASE + (ub_i << 3) + SX_BT_WHERE, S_UB_6) end
            S_UB_6: begin ub_where <= mrd; `MRD(BUTTONS_BASE + (ub_i << 3) + SX_BT_TEXTURE, S_UB_7) end
            S_UB_7: begin
                case (ub_where)
                    0: `MWR(ub_side + SD_TOPTEX, mrd, S_UB_8)
                    1: `MWR(ub_side + SD_MIDTEX, mrd, S_UB_8)
                    2: `MWR(ub_side + SD_BOTTEX, mrd, S_UB_8)
                    default: st <= S_UB_8;
                endcase
            end
            S_UB_8:  `SX_SND(BUTTONS_BASE + (ub_i << 3), SFX_SWTCHN, S_UB_9)   // origin = switch timer i
            S_UB_9:  begin ub_k <= 0; st <= S_UB_10; end
            S_UB_10: begin
                if (ub_k == SX_BUTTON_SIZE) begin ub_i <= ub_i + 1; st <= S_UB_1; end
                else begin ub_k <= ub_k + 1; `MWR(BUTTONS_BASE + (ub_i << 3) + ub_k, 0, S_UB_10) end
            end
            S_UB_EXIT: `POPF(S_UB_RST)
            S_UB_RST:  begin ub_i <= `FRAME >> 448; st <= `FRAME_RET; end

            // =====================================================================================
            // p_telept.c -- EV_Teleport (ch08 §9) -> rv0
            // =====================================================================================
            S_EV_TELEPORT: begin
                `PUSHF({tp_thing, tp_m, tp_ox, tp_oy, tp_oz, tp_player, 288'd0})
                tp_line <= EV_Teleport_line; tp_side <= EV_Teleport_side; tp_thing <= EV_Teleport_thing;
                `MRD(EV_Teleport_thing + MO_FLAGS, S_TP_1)
            end
            S_TP_1: begin   // missiles never teleport; from the back nothing happens
                if ((mrd & MF_MISSILE) != 0 || tp_side == 1) begin rv0 <= 0; st <= S_TP_EXIT; end
                else `MRD(tp_line + LN_TAG, S_TP_2)
            end
            S_TP_2: begin tp_tag <= mrd; tp_i <= 0; st <= S_TP_3; end
            S_TP_3: begin   // step 1: tagged sectors in map order
                if ($signed(tp_i) >= $signed(numsectors)) begin rv0 <= 0; st <= S_TP_EXIT; end
                else `MRD(SECTORS_BASE + (tp_i << SEC_SHIFT) + SEC_TAG, S_TP_4)
            end
            S_TP_4: begin
                if (mrd != tp_tag) begin tp_i <= tp_i + 1; st <= S_TP_3; end
                else `MRD(THCAP + TH_NEXT, S_TP_5)
            end
            // first teleport destination, in order of creation, whose center lies in sector i
            S_TP_5: begin
                tp_m <= mrd;
                if (mrd == THCAP) begin tp_i <= tp_i + 1; st <= S_TP_3; end
                else `MRD(mrd + TH_KIND, S_TP_6)
            end
            S_TP_6: begin
                if (mrd != TK_MOBJ) `MRD(tp_m + TH_NEXT, S_TP_5)
                else `MRD(tp_m + MO_TYPE, S_TP_7)
            end
            S_TP_7: begin
                if (mrd != MT_TELEPORT_DESTINATION) `MRD(tp_m + TH_NEXT, S_TP_5)
                else `MRD(tp_m + MO_SUBSEC, S_TP_8)
            end
            S_TP_8: `MRD(mrd + SS_SECTOR, S_TP_9)
            S_TP_9: begin
                if (mrd != SECTORS_BASE + (tp_i << SEC_SHIFT)) `MRD(tp_m + TH_NEXT, S_TP_5)
                else `MRD(tp_thing + MO_X, S_TP_10)
            end
            S_TP_10: begin tp_ox <= mrd; `MRD(tp_thing + MO_Y, S_TP_11) end
            S_TP_11: begin tp_oy <= mrd; `MRD(tp_thing + MO_Z, S_TP_12) end
            S_TP_12: begin tp_oz <= mrd; `MRD(tp_m + MO_X, S_TP_13) end
            S_TP_13: begin P_TeleportMove_x <= mrd; `MRD(tp_m + MO_Y, S_TP_14) end
            S_TP_14: begin P_TeleportMove_mo <= tp_thing; P_TeleportMove_y <= mrd; `CALL(S_P_TELEPORTMOVE, S_TP_15) end   // step 2
            S_TP_15: begin
                if (rv0 == 0) begin rv0 <= 0; st <= S_TP_EXIT; end
                else `MRD(tp_thing + MO_FLOORZ, S_TP_16)
            end
            S_TP_16: begin tp_z <= mrd; `MWR(tp_thing + MO_Z, mrd, S_TP_17) end                 // step 3
            S_TP_17: `MRD(tp_thing + MO_PLAYER, S_TP_18)
            S_TP_18: begin
                tp_player <= mrd;
                if (mrd != 0) `MRD(mrd + P_VIEWHEIGHT, S_TP_19)
                else st <= S_TP_20;
            end
            S_TP_19: `MWR(tp_player + P_VIEWZ, tp_z + mrd, S_TP_20)
            S_TP_20: begin   // step 4 (one draw inside P_SpawnMobj)
                P_SpawnMobj_x <= tp_ox; P_SpawnMobj_y <= tp_oy; P_SpawnMobj_z <= tp_oz; P_SpawnMobj_type <= MT_TELEPORT_FOG;
                `CALL(S_P_SPAWNMOBJ, S_TP_21)
            end
            S_TP_21: `SX_SND(rv0, SFX_TELEPT, S_TP_22)
            S_TP_22: `MRD(tp_m + MO_ANGLE, S_TP_23)                                              // step 5
            S_TP_23: begin tp_an <= mrd >> 19; `TRIG_COS(mrd >> 19, S_TP_24) end
            S_TP_24: begin tp_cos <= trig_q; `TRIG_SIN(tp_an, S_TP_25) end
            S_TP_25: begin tp_sin <= trig_q; `MRD(tp_m + MO_X, S_TP_26) end
            S_TP_26: begin P_SpawnMobj_x <= mrd + (tp_cos << 4) + (tp_cos << 2); `MRD(tp_m + MO_Y, S_TP_27) end   // + 20*cos
            S_TP_27: begin P_SpawnMobj_y <= mrd + (tp_sin << 4) + (tp_sin << 2); `MRD(tp_thing + MO_Z, S_TP_28) end
            S_TP_28: begin P_SpawnMobj_z <= mrd; P_SpawnMobj_type <= MT_TELEPORT_FOG; `CALL(S_P_SPAWNMOBJ, S_TP_29) end
            S_TP_29: `SX_SND(rv0, SFX_TELEPT, S_TP_30)
            S_TP_30: begin                                                                        // step 6
                if (tp_player != 0) `MWR(tp_thing + MO_REACTION, 18, S_TP_31)
                else st <= S_TP_31;
            end
            S_TP_31: `MRD(tp_m + MO_ANGLE, S_TP_32)                                              // step 7
            S_TP_32: `MWR(tp_thing + MO_ANGLE, mrd, S_TP_33)
            S_TP_33: `MWR(tp_thing + MO_MOMX, 0, S_TP_34)
            S_TP_34: `MWR(tp_thing + MO_MOMY, 0, S_TP_35)
            S_TP_35: `MWR(tp_thing + MO_MOMZ, 0, S_TP_36)
            S_TP_36: begin rv0 <= 1; st <= S_TP_EXIT; end
            S_TP_EXIT: `POPF(S_TP_RST)
            S_TP_RST:  begin {tp_thing, tp_m, tp_ox, tp_oy, tp_oz, tp_player} <= `FRAME >> 288; st <= `FRAME_RET; end
