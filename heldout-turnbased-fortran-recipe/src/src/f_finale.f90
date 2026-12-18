!> Finale: story text, end pictures of Doom 1, cast of Doom II (10 sec. 6)
submodule (m_ui) f_finale
  use m_data
  use m_sound
  implicit none

  integer(int32) :: finalestage = 0, finalecount = 0
  character(len=:), allocatable :: finaletext
  character(len=8) :: finaleflat = ''
  integer(int32) :: laststage = 0

  ! cast
  integer(int32), parameter :: castorder(0:16) = [MT_ZOMBIEMAN, MT_SHOTGUN_GUY, MT_CHAINGUNNER, MT_IMP, MT_DEMON, &
      MT_LOST_SOUL, MT_CACODEMON, MT_HELL_KNIGHT, MT_BARON, MT_ARACHNOTRON, MT_PAIN_ELEMENTAL, MT_REVENANT, &
      MT_MANCUBUS, MT_ARCH_VILE, MT_SPIDER_MASTERMIND, MT_CYBERDEMON, MT_PLAYER]
  integer(int32) :: castnum = 0, casttics = 0, caststate = 0, castframes = 0, castonmelee = 0
  logical :: castdeath = .false., castattacking = .false.

contains

  module procedure f_start
    integer(int32) :: id
    gameaction = GA_NOTHING
    gamestate = GS_FINALE
    viewactive = .false.
    automapactive = .false.
    id = 0
    if (gamemode /= GM_COMMERCIAL) then
      call s_changemusic(MUS_VICTOR, .true.)
      select case (gameepisode)
      case (1); finaleflat = bgflat_e(1); id = TXT_FINALE_E1
      case (2); finaleflat = bgflat_e(2); id = TXT_FINALE_E2
      case (3); finaleflat = bgflat_e(3); id = TXT_FINALE_E3
      case (4); finaleflat = bgflat_e(4); id = TXT_FINALE_E4
      end select
    else
      call s_changemusic(MUS_READ_M, .true.)
      select case (gamemap)
      case (6); finaleflat = bgflat06; id = TXT_FINALE_MAP06
      case (11); finaleflat = bgflat11; id = TXT_FINALE_MAP11
      case (20); finaleflat = bgflat20; id = TXT_FINALE_MAP20
      case (30); finaleflat = bgflat30; id = TXT_FINALE_MAP30
      case (15); finaleflat = bgflat15; id = TXT_FINALE_MAP15
      case (31); finaleflat = bgflat31; id = TXT_FINALE_MAP31
      end select
      if (id /= 0) then
        if (gamemission == GAME_PLUTONIA) id = id + (TXT_FINALE_PLUTONIA_MAP06 - TXT_FINALE_MAP06)
        if (gamemission == GAME_TNT) id = id + (TXT_FINALE_TNT_MAP06 - TXT_FINALE_MAP06)
      end if
    end if
    if (id /= 0) then
      finaletext = get_text(id)
    else if (.not. allocated(finaletext)) then
      finaletext = ''
    end if
    finalestage = 0
    finalecount = 0
    laststage = 0
  end procedure f_start

  subroutine start_cast()
    castnum = 0
    caststate = mobjinfo(castorder(castnum))%seestate
    casttics = states(caststate)%tics
    castdeath = .false.
    finalestage = 2
    castframes = 0
    castonmelee = 0
    castattacking = .false.
    ui_wantmelt = .true.
    call s_changemusic(MUS_EVIL, .true.)
  end subroutine start_cast

  subroutine cast_ticker()
    integer(int32) :: st, sfx, ty
    logical :: stopattack
    casttics = casttics - 1
    if (casttics > 0) return
    stopattack = .false.
    ty = castorder(castnum)
    if (states(caststate)%tics == -1 .or. states(caststate)%nextstate == 0) then
      castnum = castnum + 1
      castdeath = .false.
      if (castnum > 16) castnum = 0
      ty = castorder(castnum)
      if (mobjinfo(ty)%seesound /= 0) call s_startsound(0, mobjinfo(ty)%seesound)
      caststate = mobjinfo(ty)%seestate
      castframes = 0
    else
      if (caststate == 154) then
        stopattack = .true.
      else
        st = states(caststate)%nextstate
        caststate = st
        castframes = castframes + 1
        select case (st)
        case (154); sfx = SFX_DSHTGN
        case (185); sfx = SFX_PISTOL
        case (218); sfx = SFX_SHOTGN
        case (256); sfx = SFX_VILATK
        case (336); sfx = SFX_SKESWG
        case (338); sfx = SFX_SKEPCH
        case (340); sfx = SFX_SKEATK
        case (377, 380, 383); sfx = SFX_FIRSHT
        case (417, 418, 419); sfx = SFX_SHOTGN
        case (454); sfx = SFX_CLAW
        case (486); sfx = SFX_SGTATK
        case (505, 538, 567); sfx = SFX_FIRSHT
        case (590); sfx = SFX_SKLATK
        case (616, 617); sfx = SFX_SHOTGN
        case (648); sfx = SFX_PLASMA
        case (685, 687, 689); sfx = SFX_RLAUNC
        case (710); sfx = SFX_SKLATK
        case default; sfx = 0
        end select
        if (sfx /= 0) call s_startsound(0, sfx)
      end if
    end if
    if (.not. stopattack) then
      if (castframes == 12) then
        castattacking = .true.
        if (castonmelee /= 0) then
          caststate = mobjinfo(ty)%meleestate
        else
          caststate = mobjinfo(ty)%missilestate
        end if
        castonmelee = ieor(castonmelee, 1)
        if (caststate == 0) then
          if (castonmelee /= 0) then
            caststate = mobjinfo(ty)%meleestate
          else
            caststate = mobjinfo(ty)%missilestate
          end if
        end if
      end if
      if (castattacking) then
        if (castframes == 24 .or. caststate == mobjinfo(ty)%seestate) stopattack = .true.
      end if
    end if
    if (stopattack) then
      castattacking = .false.
      castframes = 0
      caststate = mobjinfo(ty)%seestate
    end if
    casttics = states(caststate)%tics
    if (casttics == -1) casttics = 15
  end subroutine cast_ticker

  module procedure f_ticker
    integer(int32) :: i
    logical :: anybutton
    if (gamemode == GM_COMMERCIAL .and. finalecount > 50) then
      anybutton = .false.
      do i = 0, MAXPLAYERS - 1
        ! the wait button of the variant has no effect of its own (VARIANT 3.2)
        if (iand(players(i)%cmd%buttons, not(BT_WAIT)) /= 0) anybutton = .true.
      end do
      if (anybutton) then
        if (gamemap == 30) then
          call start_cast()
        else
          gameaction = GA_WORLDDONE
        end if
      end if
    end if
    finalecount = finalecount + 1
    if (finalestage == 2) then
      call cast_ticker()
      return
    end if
    if (gamemode == GM_COMMERCIAL) return
    if (finalestage == 0 .and. finalecount > len(finaletext) * 3 + 250) then
      finalecount = 0
      finalestage = 1
      ui_wantmelt = .true.
      if (gameepisode == 3) call s_changemusic(MUS_BUNNY, .false.)
    end if
  end procedure f_ticker

  module procedure f_responder
    eaten = .false.
    if (finalestage /= 2) return
    if (ev%type /= EV_KEYDOWN) return
    eaten = .true.
    if (castdeath) return
    castdeath = .true.
    caststate = mobjinfo(castorder(castnum))%deathstate
    casttics = states(caststate)%tics
    castframes = 0
    castattacking = .false.
    if (mobjinfo(castorder(castnum))%deathsound /= 0) call s_startsound(0, mobjinfo(castorder(castnum))%deathsound)
  end procedure f_responder

  ! ---------------------------------------------------------------------- drawing
  subroutine text_write()
    integer(int32) :: cx, cy, count, i, k, w
    if (len_trim(finaleflat) > 0) call v_tileflat(0, w_getnumforname(finaleflat), 0, 0, 320, 200)
    cx = 10; cy = 10
    count = (finalecount - 10) / 3
    if (count < 0) count = 0
    do i = 1, len(finaletext)
      if (count <= 0) exit
      count = count - 1
      if (finaletext(i:i) == achar(10)) then
        cx = 10
        cy = cy + 11
        cycle
      end if
      k = ui_fontidx(iachar(finaletext(i:i)))
      if (k < 0) then
        cx = cx + 4
        cycle
      end if
      w = v_patch_width(hu_fontlump(k))
      if (cx + w > SCREENWIDTH) exit
      call v_drawpatch(cx, cy, 0, hu_fontlump(k))
      cx = cx + w
    end do
  end subroutine text_write

  !> one column of a patch (no offsets) at screen column x
  subroutine draw_patch_col(x, lump, col)
    integer(int32), intent(in) :: x, lump, col
    integer(int8), pointer :: p(:)
    integer(int32) :: ofs, top, cnt, k, n
    p => w_lump(lump)
    n = size(p)
    ofs = rd_s32(p, 8 + 4 * col)
    do
      if (ofs < 0 .or. ofs + 1 >= n) exit
      top = rd_u8(p, ofs)
      if (top == 255) exit
      cnt = rd_u8(p, ofs + 1)
      do k = 0, cnt - 1
        if (top + k < SCREENHEIGHT .and. ofs + 3 + k < n) screens(x, top + k, 0) = p(ofs + 3 + k)
      end do
      ofs = ofs + cnt + 4
    end do
  end subroutine draw_patch_col

  subroutine bunny_scroll()
    integer(int32) :: scrolled, x, stage, p1, p2
    p1 = ui_lump('PFUB2')
    p2 = ui_lump('PFUB1')
    scrolled = 320 - (finalecount - 230) / 2
    if (scrolled > 320) scrolled = 320
    if (scrolled < 0) scrolled = 0
    do x = 0, 319
      if (x + scrolled < 320) then
        call draw_patch_col(x, p1, x + scrolled)
      else
        call draw_patch_col(x, p2, x + scrolled - 320)
      end if
    end do
    if (finalecount < 1130) return
    if (finalecount < 1180) then
      call ui_dp((320 - 13 * 8) / 2, (200 - 8 * 8) / 2, 'END0')
      laststage = 0
      return
    end if
    stage = (finalecount - 1180) / 5
    if (stage > 6) stage = 6
    if (stage > laststage) then
      call s_startsound(0, SFX_PISTOL)
      laststage = stage
    end if
    call ui_dp((320 - 13 * 8) / 2, (200 - 8 * 8) / 2, 'END' // ui_i1(stage))
  end subroutine bunny_scroll

  subroutine cast_print(s)
    character(len=*), intent(in) :: s
    integer(int32) :: cx, i, k
    cx = 160 - ui_textwidth(s) / 2
    do i = 1, len(s)
      k = ui_fontidx(iachar(s(i:i)))
      if (k < 0) then
        cx = cx + 4
      else
        call v_drawpatch(cx, 180, 0, hu_fontlump(k))
        cx = cx + v_patch_width(hu_fontlump(k))
      end if
    end do
  end subroutine cast_print

  subroutine cast_drawer()
    integer(int32) :: spr, fr, lump
    logical :: flip
    call v_drawpatch(0, 0, 0, w_getnumforname(bgcastcall))
    call cast_print(get_text(TXT_CAST_ZOMBIEMAN + castnum))
    spr = states(caststate)%sprite
    fr = iand(states(caststate)%frame, FF_FRAMEMASK)
    lump = sprites(spr)%frames(fr)%lump(0)
    flip = sprites(spr)%frames(fr)%flip(0)
    if (flip) then
      call v_drawpatchflipped(160, 170, 0, lump)
    else
      call v_drawpatch(160, 170, 0, lump)
    end if
  end subroutine cast_drawer

  module procedure f_drawer
    if (finalestage == 2) then
      call cast_drawer()
      return
    end if
    if (finalestage == 0) then
      call text_write()
      return
    end if
    select case (gameepisode)
    case (1)
      if (gameversion >= GV_ULTIMATE) then
        call ui_dp(0, 0, 'CREDIT')
      else
        call ui_dp(0, 0, 'HELP2')
      end if
    case (2); call ui_dp(0, 0, 'VICTORY2')
    case (3); call bunny_scroll()
    case (4); call ui_dp(0, 0, 'ENDPIC')
    end select
  end procedure f_drawer

end submodule f_finale
