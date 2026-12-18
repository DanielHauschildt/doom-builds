! ---------------------------------------------------------------------------------------------
! Finale: texts, end pictures of Doom 1, cast of Doom II (chapter 10 §6).
! ---------------------------------------------------------------------------------------------

  subroutine F_StartFinale()
    gameaction = GA_NOTHING
    gamestate = GS_FINALE
    automapactive = .false.
    am_hides_view = .true.
    st_palette = -1
    if (gamemode == GM_COMMERCIAL) then
      call S_ChangeMusic(S_MusicNum('read_m'), .true.)
      select case (gamemap)
      case (6);  finaleflat = 'SLIME16'; finaletext = TXT_FINALE_MAP06
      case (11); finaleflat = 'RROCK14'; finaletext = TXT_FINALE_MAP11
      case (20); finaleflat = 'RROCK07'; finaletext = TXT_FINALE_MAP20
      case (30); finaleflat = 'RROCK17'; finaletext = TXT_FINALE_MAP30
      case (15); finaleflat = 'RROCK13'; finaletext = TXT_FINALE_MAP15
      case (31); finaleflat = 'RROCK19'; finaletext = TXT_FINALE_MAP31
      case default; finaleflat = 'F_SKY1'; finaletext = TXT_FINALE_MAP06
      end select
    else
      call S_ChangeMusic(S_MusicNum('victor'), .true.)
      select case (gameepisode)
      case (1); finaleflat = 'FLOOR4_8'; finaletext = TXT_FINALE_E1
      case (2); finaleflat = 'SFLR6_1';  finaletext = TXT_FINALE_E2
      case (3); finaleflat = 'MFLR8_4';  finaletext = TXT_FINALE_E3
      case (4); finaleflat = 'MFLR8_3';  finaletext = TXT_FINALE_E4
      case default; finaleflat = 'F_SKY1'; finaletext = TXT_FINALE_E1
      end select
    end if
    finalestage = 0
    finalecount = 0
  end subroutine

  subroutine F_StartCast()
    force_wipe = .true.
    castnum = 0
    caststate = mi_seestate(cast_type(castnum))
    casttics = st_tics(caststate)
    castdeath = .false.
    finalestage = 2
    castframes = 0
    castonmelee = 0
    castattacking = .false.
    call S_ChangeMusic(S_MusicNum('evil'), .true.)
  end subroutine

  integer function cast_type(n)
    integer, intent(in) :: n
    integer, parameter :: types(0:16) = [MT_ZOMBIEMAN, MT_SHOTGUN_GUY, MT_CHAINGUNNER, MT_IMP, MT_DEMON, &
         MT_LOST_SOUL, MT_CACODEMON, MT_HELL_KNIGHT, MT_BARON, MT_ARACHNOTRON, MT_PAIN_ELEMENTAL, &
         MT_REVENANT, MT_MANCUBUS, MT_ARCH_VILE, MT_SPIDER_MASTERMIND, MT_CYBERDEMON, MT_PLAYER]
    cast_type = types(n)
  end function

  integer function cast_name(n)
    integer, intent(in) :: n
    integer, parameter :: names(0:16) = [TXT_CAST_ZOMBIEMAN, TXT_CAST_SHOTGUN_GUY, TXT_CAST_CHAINGUNNER, &
         TXT_CAST_IMP, TXT_CAST_DEMON, TXT_CAST_LOST_SOUL, TXT_CAST_CACODEMON, TXT_CAST_HELL_KNIGHT, &
         TXT_CAST_BARON, TXT_CAST_ARACHNOTRON, TXT_CAST_PAIN_ELEMENTAL, TXT_CAST_REVENANT, TXT_CAST_MANCUBUS, &
         TXT_CAST_ARCH_VILE, TXT_CAST_SPIDER_MASTERMIND, TXT_CAST_CYBERDEMON, TXT_CAST_PLAYER]
    cast_name = names(n)
  end function

  subroutine F_CastTicker()
    integer :: st, sfx, t
    logical :: stopattack
    casttics = casttics - 1
    if (casttics > 0) return
    stopattack = .false.
    if (st_tics(caststate) == -1 .or. st_next(caststate) == 0) then
      castnum = castnum + 1
      castdeath = .false.
      if (castnum > 16) castnum = 0
      t = cast_type(castnum)
      if (mi_seesound(t) /= 0) call S_StartSound(0, mi_seesound(t))
      caststate = mi_seestate(t)
      castframes = 0
    else
      if (caststate == 154) then
        stopattack = .true.
      else
        st = st_next(caststate)
        caststate = st
        castframes = castframes + 1
        select case (st)
        case (154); sfx = sfx_dshtgn
        case (185); sfx = sfx_pistol
        case (218); sfx = sfx_shotgn
        case (256); sfx = sfx_vilatk
        case (336); sfx = sfx_skeswg
        case (338); sfx = sfx_skepch
        case (340); sfx = sfx_skeatk
        case (377, 380, 383); sfx = sfx_firsht
        case (417, 418, 419); sfx = sfx_shotgn
        case (454); sfx = sfx_claw
        case (486); sfx = sfx_sgtatk
        case (505, 538, 567); sfx = sfx_firsht
        case (590); sfx = sfx_sklatk
        case (616, 617); sfx = sfx_shotgn
        case (648); sfx = sfx_plasma
        case (685, 687, 689); sfx = sfx_rlaunc
        case (710); sfx = sfx_sklatk
        case default; sfx = 0
        end select
        if (sfx /= 0) call S_StartSound(0, sfx)
      end if
    end if
    t = cast_type(castnum)
    if (.not. stopattack) then
      if (castframes == 12) then
        castattacking = .true.
        if (castonmelee /= 0) then
          caststate = mi_meleestate(t)
        else
          caststate = mi_missilestate(t)
        end if
        castonmelee = ieor(castonmelee, 1)
        if (caststate == 0) then
          if (castonmelee /= 0) then
            caststate = mi_meleestate(t)
          else
            caststate = mi_missilestate(t)
          end if
        end if
      end if
    end if
    if (stopattack .or. castattacking) then
      if (stopattack .or. castframes == 24 .or. caststate == mi_seestate(t)) then
        castattacking = .false.
        castframes = 0
        caststate = mi_seestate(t)
      end if
    end if
    casttics = st_tics(caststate)
    if (casttics == -1) casttics = 15
  end subroutine

  logical function F_Responder(ev) result(eaten)
    type(event_t), intent(in) :: ev
    integer :: t
    eaten = .false.
    if (finalestage /= 2) return
    if (ev%type /= EV_KEYDOWN) return
    eaten = .true.
    if (castdeath) return
    castdeath = .true.
    t = cast_type(castnum)
    caststate = mi_deathstate(t)
    casttics = st_tics(caststate)
    castframes = 0
    castattacking = .false.
    if (mi_deathsound(t) /= 0) call S_StartSound(0, mi_deathsound(t))
  end function

  ! once per tic of the finale
  subroutine F_Ticker()
    integer :: i
    if (gamemode == GM_COMMERCIAL .and. finalecount > 50) then
      do i = 0, MAXPLAYERS - 1
        if (players(i)%cmd%buttons /= 0) exit
      end do
      if (i < MAXPLAYERS) then
        if (gamemap == 30) then
          call F_StartCast()
        else
          gameaction = GA_WORLDDONE
        end if
      end if
    end if
    finalecount = finalecount + 1
    if (finalestage == 2) then
      call F_CastTicker()
      return
    end if
    if (gamemode == GM_COMMERCIAL) return
    if (finalestage == 0 .and. finalecount > len(txt(finaletext)%s) * 3 + 250) then
      finalecount = 0
      finalestage = 1
      force_wipe = .true.
      if (gameepisode == 3) call S_ChangeMusic(S_MusicNum('bunny'), .false.)
    end if
  end subroutine

  subroutine F_TextWrite()
    integer :: cx, cy, count, i, f, w
    character(len=:), allocatable :: s
    call tile_flat(screen, glump(trim(finaleflat)), 0, 199)
    s = txt(finaletext)%s
    cx = 10; cy = 10
    count = (finalecount - 10) / 3
    if (count < 0) count = 0
    i = 0
    do while (count > 0)
      count = count - 1
      i = i + 1
      if (i > len(s)) exit
      if (s(i:i) == achar(10)) then
        cx = 10; cy = cy + 11
        cycle
      end if
      f = font_index(s(i:i))
      if (f < 0) then
        cx = cx + 4
        cycle
      end if
      w = pwidth(hu_font(f))
      if (cx + w > SCREENWIDTH) exit
      call V_DrawPatch(cx, cy, hu_font(f), .false.)
      cx = cx + w
    end do
  end subroutine

  ! one column of a picture, offsets ignored
  subroutine F_DrawPatchCol(x, lump, col)
    integer, intent(in) :: x, lump, col
    integer :: p, cp, td, n, k, dest
    p = lumppos(lump)
    cp = p + rd32(p + 8 + 4 * col)
    do
      td = rd8(cp)
      if (td == 255) exit
      n = rd8(cp + 1)
      dest = td * 320 + x
      do k = 0, n - 1
        if (dest + k * 320 <= 63999) screen(dest + k * 320) = wadbytes(cp + 3 + k)
      end do
      cp = cp + n + 4
    end do
  end subroutine

  subroutine F_BunnyScroll()
    integer :: p1, p2, scrolled, x, stage
    character(len=8) :: nm
    p1 = glump('PFUB2'); p2 = glump('PFUB1')
    scrolled = 320 - (finalecount - 230) / 2
    if (scrolled > 320) scrolled = 320
    if (scrolled < 0) scrolled = 0
    do x = 0, 319
      if (x + scrolled < 320) then
        call F_DrawPatchCol(x, p1, x + scrolled)
      else
        call F_DrawPatchCol(x, p2, x + scrolled - 320)
      end if
    end do
    if (finalecount < 1130) return
    if (finalecount < 1180) then
      call V_DrawPatchName((320 - 13 * 8) / 2, (200 - 8 * 8) / 2, 'END0')
      f_laststage = 0
      return
    end if
    stage = (finalecount - 1180) / 5
    if (stage > 6) stage = 6
    if (stage > f_laststage) then
      call S_StartSound(0, sfx_pistol)
      f_laststage = stage
    end if
    write(nm, '(a,i1)') 'END', stage
    call V_DrawPatchName((320 - 13 * 8) / 2, (200 - 8 * 8) / 2, trim(nm))
  end subroutine

  subroutine F_CastDrawer()
    integer :: s, fr, l, width, i, f, cx
    logical :: flip
    character(len=:), allocatable :: name
    call V_DrawPatchName(0, 0, trim(deh_bgcastcall))
    name = txt(cast_name(castnum))%s
    width = text_width(name)
    cx = 160 - width / 2
    do i = 1, len(name)
      f = font_index(name(i:i))
      if (f < 0) then
        cx = cx + 4
        cycle
      end if
      call V_DrawPatch(cx, 180, hu_font(f), .false.)
      cx = cx + pwidth(hu_font(f))
    end do
    s = st_sprite(caststate)
    fr = iand(st_frame(caststate), 32767)
    if (.not. allocated(sprdefs)) return
    if (fr >= sprdefs(s)%numframes) call I_Error('F_CastDrawer: bad sprite frame')
    l = sprdefs(s)%frames(fr)%lump(0)
    flip = sprdefs(s)%frames(fr)%flip(0)
    if (l < 0) call I_Error('F_CastDrawer: missing sprite')
    call V_DrawPatch(160, 170, l, flip)
  end subroutine

  subroutine F_Drawer()
    if (finalestage == 2) then
      call F_CastDrawer()
      return
    end if
    if (finalestage == 0) then
      call F_TextWrite()
    else
      select case (gameepisode)
      case (1)
        if (gamemode == GM_RETAIL) then
          call V_DrawPatchName(0, 0, 'CREDIT')
        else
          call V_DrawPatchName(0, 0, 'HELP2')
        end if
      case (2)
        call V_DrawPatchName(0, 0, 'VICTORY2')
      case (3)
        call F_BunnyScroll()
      case (4)
        call V_DrawPatchName(0, 0, 'ENDPIC')
      end select
    end if
  end subroutine
