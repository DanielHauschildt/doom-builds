! Status bar and heads-up messages (spec chapter 10 §10.1, §10.2)
module m_ui
  use m_video
  use m_state
  use m_strings
  implicit none
  ! ---- status bar ----
  integer, save :: p_tall(0:9), p_short(0:9), p_tallpct, p_minus, p_keys(0:5), p_armsbg, p_gnum(0:5), p_faceback, p_sbar, p_faces(0:41)
  logical, save :: st_ready=.false., st_firsttime=.true., st_statusbaron=.true.
  integer, save :: st_clock=0, st_randomnumber=0, st_oldhealth=-1, st_faceindex=0, st_facecount=0, st_palette=-1
  integer, save :: st_priority=0, st_lastattackdown=-1, st_paincalc=0, st_painhealth=-1
  integer, save :: keyboxes(0:2)=-1, st_fragscount=0
  logical, save :: oldweaponsowned(0:8)=.false.
  ! widgets remember what they last drew
  integer, save :: old_arms(0:5)=-1, old_face=-1, old_key(0:2)=-1, old_armsbg=0
  ! ---- messages ----
  logical, save :: message_on=.false., message_force=.false., message_hold=.false.
  integer, save :: message_counter=0, showMessages=1
  character(len=160), save :: message_line=' '
  integer, save :: viewwindowx=16, viewwindowy=12, scaledviewwidth=288, viewhgt=144     ! set by the renderer
contains
  subroutine ST_Init()
    integer :: i, p, r, f
    character(len=8) :: n
    call font_init()
    do i = 0, 9
      p_tall(i) = W_GetNumForName('STTNUM'//achar(48+i))
      p_short(i) = W_GetNumForName('STYSNUM'//achar(48+i))
    end do
    p_tallpct = W_GetNumForName('STTPRCNT')
    p_minus = W_CheckNumForName('STTMINUS')
    do i = 0, 5
      p_keys(i) = W_GetNumForName('STKEYS'//achar(48+i))
      p_gnum(i) = W_GetNumForName('STGNUM'//achar(50+i))
    end do
    p_armsbg = W_GetNumForName('STARMS')
    p_faceback = W_GetNumForName('STFB'//achar(48+consoleplayer))
    p_sbar = W_GetNumForName('STBAR')
    f = 0
    do p = 0, 4
      do r = 0, 2
        n = 'STFST'//achar(48+p)//achar(48+r); p_faces(f) = W_GetNumForName(n); f = f+1
      end do
      p_faces(f) = W_GetNumForName('STFTR'//achar(48+p)//'0'); f = f+1
      p_faces(f) = W_GetNumForName('STFTL'//achar(48+p)//'0'); f = f+1
      p_faces(f) = W_GetNumForName('STFOUCH'//achar(48+p)); f = f+1
      p_faces(f) = W_GetNumForName('STFEVL'//achar(48+p)); f = f+1
      p_faces(f) = W_GetNumForName('STFKILL'//achar(48+p)); f = f+1
    end do
    p_faces(40) = W_GetNumForName('STFGOD0')
    p_faces(41) = W_GetNumForName('STFDEAD0')
    st_ready = .true.
  end subroutine

  subroutine ST_Start()
    palnum = 0                                  ! ST_Stop
    st_firsttime = .true.
    st_clock = 0; st_statusbaron = .true.; st_faceindex = 0; st_palette = -1; st_oldhealth = -1
    oldweaponsowned = players(consoleplayer)%weaponowned
    keyboxes = -1
    old_arms = -1; old_face = -1; old_key = -1; old_armsbg = 0
  end subroutine

  integer function pain_offset() result(r)
    integer :: h
    h = min(players(consoleplayer)%health, 100)
    if (h /= st_painhealth) then
      st_paincalc = 8*(((100 - h)*5)/101)
      st_painhealth = h
    end if
    r = st_paincalc
  end function

  subroutine ST_Ticker()
    integer :: i
    type(player_t), pointer :: p
    p => players(consoleplayer)
    st_clock = st_clock + 1
    st_randomnumber = M_Random()
    do i = 0, 2
      keyboxes(i) = merge(i, -1, p%cards(i))
      if (p%cards(i+3)) keyboxes(i) = i+3
    end do
    call update_face()
    st_fragscount = sum(p%frags) - 2*p%frags(consoleplayer)
    st_oldhealth = p%health
  end subroutine

  subroutine update_face()
    type(player_t), pointer :: p
    integer :: i, badguy, diff
    logical :: grin, side, att
    p => players(consoleplayer)
    if (st_priority < 10) then
      if (p%health == 0) then
        st_priority = 9; st_faceindex = 41; st_facecount = 1
      end if
    end if
    if (st_priority < 9) then
      if (p%bonuscount /= 0) then
        grin = .false.
        do i = 0, 8
          if (oldweaponsowned(i) .neqv. p%weaponowned(i)) then
            grin = .true.
            oldweaponsowned(i) = p%weaponowned(i)
          end if
        end do
        if (grin) then
          st_priority = 8; st_facecount = 70
          st_faceindex = pain_offset() + 6
        end if
      end if
    end if
    if (st_priority < 8) then
      att = .false.
      if (p%damagecount /= 0 .and. associated(p%attacker)) att = .not. associated(p%attacker, p%mo)
      if (att) then
        st_priority = 7
        if (p%health - st_oldhealth > 20) then
          st_facecount = 35; st_faceindex = pain_offset() + 5
        else
          badguy = PointToAngle2(p%mo%x, p%mo%y, p%attacker%x, p%attacker%y)
          if (bgt(badguy, p%mo%angle)) then
            diff = badguy - p%mo%angle
            side = bgt(diff, ANG180)
          else
            diff = p%mo%angle - badguy
            side = ble(diff, ANG180)
          end if
          st_facecount = 35
          st_faceindex = pain_offset()
          if (blt(diff, ANG45)) then
            st_faceindex = st_faceindex + 7
          else if (side) then
            st_faceindex = st_faceindex + 3
          else
            st_faceindex = st_faceindex + 4
          end if
        end if
      end if
    end if
    if (st_priority < 7) then
      if (p%damagecount /= 0) then
        if (p%health - st_oldhealth > 20) then
          st_priority = 7; st_facecount = 35; st_faceindex = pain_offset() + 5
        else
          st_priority = 6; st_facecount = 35; st_faceindex = pain_offset() + 7
        end if
      end if
    end if
    if (st_priority < 6) then
      if (p%attackdown) then
        if (st_lastattackdown == -1) then
          st_lastattackdown = 70
        else
          st_lastattackdown = st_lastattackdown - 1
          if (st_lastattackdown == 0) then
            st_priority = 5; st_faceindex = pain_offset() + 7; st_facecount = 1; st_lastattackdown = 1
          end if
        end if
      else
        st_lastattackdown = -1
      end if
    end if
    if (st_priority < 5) then
      if (iand(p%cheats, CF_GODMODE) /= 0 .or. p%powers(pw_invulnerability) /= 0) then
        st_priority = 4; st_faceindex = 40; st_facecount = 1
      end if
    end if
    if (st_facecount == 0) then
      st_faceindex = pain_offset() + mod(st_randomnumber, 3)
      st_facecount = 17
      st_priority = 0
    end if
    st_facecount = st_facecount - 1
  end subroutine

  subroutine ST_Drawer(fullscreen, refresh)
    logical, intent(in) :: fullscreen, refresh
    type(player_t), pointer :: p
    integer :: cnt, bzc, pal, i, am, v
    logical :: rf, arms, dm
    integer, parameter :: ay(0:3) = [173, 179, 191, 185]
    p => players(consoleplayer)
    st_statusbaron = .not. fullscreen .or. automapactive
    st_firsttime = st_firsttime .or. refresh
    ! palette effects
    cnt = p%damagecount
    if (p%powers(pw_strength) /= 0) then
      bzc = 12 - shifta(p%powers(pw_strength), 6)
      cnt = max(cnt, bzc)
    end if
    if (cnt /= 0) then
      pal = min(7, shifta(cnt + 7, 3)) + 1
    else if (p%bonuscount /= 0) then
      pal = min(3, shifta(p%bonuscount + 7, 3)) + 9
    else if (p%powers(pw_ironfeet) > 128 .or. iand(p%powers(pw_ironfeet), 8) /= 0) then
      pal = 13
    else
      pal = 0
    end if
    if (pal /= st_palette) then
      st_palette = pal; palnum = pal
    end if
    ! the bar is drawn incrementally: screen 4 (STBAR only) is the erase source
    rf = st_firsttime
    if (rf) then
      st_firsttime = .false.
      if (st_statusbaron) then
        call V_DrawPatch(0, 168, 4, p_sbar)
        if (netgame) call V_DrawPatch(143, 168, 4, p_faceback)
        call V_CopyRect(0, 168, 4, 320, 32, 0)
      end if
    end if
    if (.not. st_statusbaron) return
    dm = deathmatch /= 0
    arms = .not. dm
    am = wp_i_ammo(p%readyweapon)
    if (am == am_noammo) then
      call num(44, 171, 1994, 3, p_tall)
    else
      call num(44, 171, p%ammo(am), 3, p_tall)
    end if
    do i = 0, 3
      call num(288, ay(i), p%ammo(i), 3, p_short)
      call num(314, ay(i), p%maxammo(i), 3, p_short)
    end do
    call pct(90, 171, p%health)
    call pct(221, 171, p%armorpoints)
    v = merge(1, 0, arms)
    if (rf .or. old_armsbg /= v) then
      if (arms) then
        call V_DrawPatch(104, 168, 0, p_armsbg)
      else
        call erase_patch(104, 168, p_armsbg)
      end if
      old_armsbg = v
    end if
    if (arms) then
      do i = 0, 5
        v = merge(1, 0, p%weaponowned(i+1))
        if (old_arms(i) /= v .or. rf) then
          if (old_arms(i) /= -1) call erase_patch(111 + mod(i,3)*12, 172 + (i/3)*10, merge(p_short(i+2), p_gnum(i), old_arms(i) == 1))
          call V_DrawPatch(111 + mod(i,3)*12, 172 + (i/3)*10, 0, merge(p_short(i+2), p_gnum(i), v == 1))
          old_arms(i) = v
        end if
      end do
    end if
    call icon(143, 168, st_faceindex, old_face, p_faces)
    do i = 0, 2
      call icon(239, 171 + 10*i, keyboxes(i), old_key(i), p_keys)
    end do
    if (dm) call num(138, 171, st_fragscount, 2, p_tall)
  contains
    subroutine num(x0, y, n0, width, digits)
      integer, intent(in) :: x0, y, n0, width, digits(0:9)
      integer :: n, w, h, x, k
      logical :: neg
      n = n0; w = patch_width(digits(0)); h = patch_height(digits(0))
      neg = n < 0
      if (neg) then
        if (width == 2 .and. n < -9) n = -9
        if (width == 3 .and. n < -99) n = -99
        n = -n
      end if
      x = x0 - width*w
      call V_CopyRect(x, y, 4, width*w, h, 0)
      if (n == 1994) return
      x = x0; k = width
      if (n == 0) call V_DrawPatch(x - w, y, 0, digits(0))
      do while (n /= 0 .and. k > 0)
        x = x - w
        call V_DrawPatch(x, y, 0, digits(mod(n, 10)))
        n = n/10; k = k - 1
      end do
      if (neg) call V_DrawPatch(x - 8, y, 0, p_minus)
    end subroutine
    subroutine pct(x, y, n)
      integer, intent(in) :: x, y, n
      if (rf) call V_DrawPatch(x, y, 0, p_tallpct)
      call num(x, y, n, 3, p_tall)
    end subroutine
    subroutine icon(x, y, v, old, tab)
      integer, intent(in) :: x, y, v, tab(0:)
      integer, intent(inout) :: old
      if (v == -1 .or. (v == old .and. .not. rf)) return
      if (old /= -1) call erase_patch(x, y, tab(old))
      call V_DrawPatch(x, y, 0, tab(v))
      old = v
    end subroutine
    subroutine erase_patch(x, y, l)
      integer, intent(in) :: x, y, l
      call V_CopyRect(x - i16(lumppos(l)+4), y - i16(lumppos(l)+6), 4, patch_width(l), patch_height(l), 0)
    end subroutine
  end subroutine

  ! ---- heads-up ----
  subroutine HU_Start()
    message_on = .false.; message_force = .false.; message_hold = .false.
    message_line = ' '
  end subroutine

  subroutine HU_Ticker()
    type(player_t), pointer :: p
    p => players(consoleplayer)
    if (message_counter /= 0) then
      message_counter = message_counter - 1
      if (message_counter == 0) then
        message_on = .false.; message_hold = .false.
      end if
    end if
    if (showMessages /= 0 .or. message_force) then
      if (p%hasmsg .and. (.not. message_hold .or. message_force)) then
        message_line = p%message
        p%hasmsg = .false.
        message_on = .true.; message_counter = 140
        message_hold = message_force
        message_force = .false.
      end if
    end if
  end subroutine

  ! restore the view border below the message line
  subroutine HU_Erase()
    integer :: y, lh, o
    if (automapactive .or. viewwindowx == 0) return
    lh = patch_height(hufont(0)) + 1
    do y = 0, lh-1
      o = y*SCREENW
      if (y < viewwindowy .or. y >= viewwindowy + viewhgt) then
        screens(o:o+SCREENW-1, 0) = screens(o:o+SCREENW-1, 1)
      else
        screens(o:o+viewwindowx-1, 0) = screens(o:o+viewwindowx-1, 1)
        o = o + viewwindowx + scaledviewwidth
        screens(o:o+viewwindowx-1, 0) = screens(o:o+viewwindowx-1, 1)
      end if
    end do
  end subroutine

  subroutine HU_Drawer()
    integer :: k
    if (message_on) call V_DrawText(0, 0, trim(message_line), .false.)
    if (automapactive) then
      if (gamemode == commercial) then
        k = str_HUSTR_1 + min(32, gamemap) - 1
      else
        k = str_HUSTR_E1M1 + min(35, (gameepisode-1)*9 + gamemap - 1)
      end if
      call V_DrawText(0, 167 - patch_height(hufont(0)), trim(strtab(k)), .false.)
    end if
  end subroutine
end module m_ui
