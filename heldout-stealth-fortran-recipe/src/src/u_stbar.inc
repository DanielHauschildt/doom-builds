! ---------------------------------------------------------------------------------------------
! Status bar (chapter 10 §1), palette choice (§1.5) and the visibility meter (VARIANT §6).
! The empty bar is kept in stbg rows 0..31 (the original's background screen).
! ---------------------------------------------------------------------------------------------

  subroutine ST_Init()
    integer :: i, p, k
    character(len=8) :: nm
    do i = 0, 9
      write(nm, '(a,i1)') 'STTNUM', i
      lu_tallnum(i) = glump(nm)
      write(nm, '(a,i1)') 'STYSNUM', i
      lu_shortnum(i) = glump(nm)
    end do
    lu_tallpercent = glump('STTPRCNT')
    lu_minus = W_CheckNumForName('STTMINUS')
    do i = 0, 5
      write(nm, '(a,i1)') 'STKEYS', i
      lu_keys(i) = glump(nm)
      write(nm, '(a,i1)') 'STGNUM', i + 2
      lu_arms(i, 0) = glump(nm)
      lu_arms(i, 1) = lu_shortnum(i + 2)
    end do
    lu_armsbg = glump('STARMS')
    lu_sbar = W_CheckNumForName('STBAR')
    if (lu_sbar < 0) then
      lu_sbarl = glump('STMBARL')
      lu_sbarr = glump('STMBARR')
    end if
    write(nm, '(a,i1)') 'STFB', st_startplayer
    lu_faceback = glump(nm)
    k = 0
    do p = 0, 4
      do i = 0, 2
        write(nm, '(a,i1,i1)') 'STFST', p, i
        lu_faces(k) = glump(nm); k = k + 1
      end do
      write(nm, '(a,i1,a)') 'STFTR', p, '0'
      lu_faces(k) = glump(nm); k = k + 1
      write(nm, '(a,i1,a)') 'STFTL', p, '0'
      lu_faces(k) = glump(nm); k = k + 1
      write(nm, '(a,i1)') 'STFOUCH', p
      lu_faces(k) = glump(nm); k = k + 1
      write(nm, '(a,i1)') 'STFEVL', p
      lu_faces(k) = glump(nm); k = k + 1
      write(nm, '(a,i1)') 'STFKILL', p
      lu_faces(k) = glump(nm); k = k + 1
    end do
    lu_faces(40) = glump('STFGOD0')
    lu_faces(41) = glump('STFDEAD0')
  end subroutine

  ! the local player's body was created (level start, rebirth)
  subroutine ST_Start()
    integer :: i
    cur_palette = 0
    st_firsttime = .true.
    st_clock = 0
    st_statusbaron = .true.
    st_faceindex = 0
    st_palette = -1
    st_oldhealth = -1
    do i = 0, 8
      oldweaponsowned(i) = players(consoleplayer)%weaponowned(i)
    end do
    keyboxes = -1
    w_arms_old = -1
    w_face_old = -1
    w_keys_old = -1
    w_armsbg_old = .false.
  end subroutine

  integer function ST_calcPainOffset()
    integer :: health
    health = players(consoleplayer)%health
    if (health > 100) health = 100
    if (health /= st_painhealth) then
      st_painlast = 8 * (((100 - health) * 5) / 101)
      st_painhealth = health
    end if
    ST_calcPainOffset = st_painlast
  end function

  subroutine ST_updateFaceWidget()
    integer :: i, badguyangle, diffang, mo, att
    logical :: doevilgrin, turna
    type(player_t), pointer :: plyr
    plyr => players(consoleplayer)
    if (st_priority < 10) then
      if (plyr%health == 0) then
        st_priority = 9
        st_faceindex = 41
        st_facecount = 1
      end if
    end if
    if (st_priority < 9) then
      if (plyr%bonuscount /= 0) then
        doevilgrin = .false.
        do i = 0, 8
          if (oldweaponsowned(i) .neqv. plyr%weaponowned(i)) then
            doevilgrin = .true.
            oldweaponsowned(i) = plyr%weaponowned(i)
          end if
        end do
        if (doevilgrin) then
          st_priority = 8
          st_facecount = 70
          st_faceindex = ST_calcPainOffset() + 6
        end if
      end if
    end if
    if (st_priority < 8) then
      mo = plyr%mo
      att = plyr%attacker
      if (plyr%damagecount /= 0 .and. att /= 0 .and. att /= mo) then
        st_priority = 7
        if (plyr%health - st_oldhealth > 20) then
          st_facecount = 35
          st_faceindex = ST_calcPainOffset() + 5
        else
          badguyangle = R_PointToAngle2(mobjs(mo)%x, mobjs(mo)%y, mobjs(att)%x, mobjs(att)%y)
          if (ugt(badguyangle, mobjs(mo)%angle)) then
            diffang = badguyangle - mobjs(mo)%angle
            turna = ugt(diffang, ANG180)
          else
            diffang = mobjs(mo)%angle - badguyangle
            turna = ule(diffang, ANG180)
          end if
          st_facecount = 35
          st_faceindex = ST_calcPainOffset()
          if (ult(diffang, ANG45)) then
            st_faceindex = st_faceindex + 7
          else if (turna) then
            st_faceindex = st_faceindex + 3
          else
            st_faceindex = st_faceindex + 4
          end if
        end if
      end if
    end if
    if (st_priority < 7) then
      if (plyr%damagecount /= 0) then
        if (plyr%health - st_oldhealth > 20) then
          st_priority = 7
          st_facecount = 35
          st_faceindex = ST_calcPainOffset() + 5
        else
          st_priority = 6
          st_facecount = 35
          st_faceindex = ST_calcPainOffset() + 7
        end if
      end if
    end if
    if (st_priority < 6) then
      if (plyr%attackdown) then
        if (st_lastattackdown == -1) then
          st_lastattackdown = 70
        else
          st_lastattackdown = st_lastattackdown - 1
          if (st_lastattackdown == 0) then
            st_priority = 5
            st_faceindex = ST_calcPainOffset() + 7
            st_facecount = 1
            st_lastattackdown = 1
          end if
        end if
      else
        st_lastattackdown = -1
      end if
    end if
    if (st_priority < 5) then
      if (iand(plyr%cheats, CF_GODMODE) /= 0 .or. plyr%powers(PW_INVULNERABILITY) /= 0) then
        st_priority = 4
        st_faceindex = 40
        st_facecount = 1
      end if
    end if
    if (st_facecount == 0) then
      st_faceindex = ST_calcPainOffset() + mod(st_randomnumber, 3)
      st_facecount = 17
      st_priority = 0
    end if
    st_facecount = st_facecount - 1
  end subroutine

  ! once per tic of a level, also when paused or halted by the menu
  subroutine ST_Ticker()
    integer :: i
    type(player_t), pointer :: plyr
    plyr => players(consoleplayer)
    st_clock = st_clock + 1
    st_randomnumber = M_Random()
    ! keys
    do i = 0, 2
      if (plyr%cards(i)) then
        keyboxes(i) = i
      else
        keyboxes(i) = -1
      end if
      if (plyr%cards(i + 3)) keyboxes(i) = i + 3
    end do
    call ST_updateFaceWidget()
    st_notdeathmatch = deathmatch == 0
    st_armson = st_statusbaron .and. deathmatch == 0
    st_fragson = deathmatch /= 0 .and. st_statusbaron
    st_fragscount = 0
    do i = 0, MAXPLAYERS - 1
      if (i /= consoleplayer) then
        st_fragscount = st_fragscount + plyr%frags(i)
      else
        st_fragscount = st_fragscount - plyr%frags(i)
      end if
    end do
    st_oldhealth = plyr%health
  end subroutine

  ! palette choice (chapter 10 §1.5)
  subroutine ST_doPaletteStuff()
    integer :: cnt, bzc, palette
    type(player_t), pointer :: plyr
    plyr => players(consoleplayer)
    cnt = plyr%damagecount
    if (plyr%powers(PW_STRENGTH) /= 0) then
      bzc = 12 - shifta(plyr%powers(PW_STRENGTH), 6)
      if (bzc > cnt) cnt = bzc
    end if
    if (cnt /= 0) then
      palette = shifta(cnt + 7, 3)
      if (palette >= 8) palette = 7
      palette = palette + 1
    else if (plyr%bonuscount /= 0) then
      palette = shifta(plyr%bonuscount + 7, 3)
      if (palette >= 4) palette = 3
      palette = palette + 9
    else if (plyr%powers(PW_IRONFEET) > 4 * 32 .or. iand(plyr%powers(PW_IRONFEET), 8) /= 0) then
      palette = 13
    else
      palette = 0
    end if
    if (palette /= st_palette) then
      st_palette = palette
      cur_palette = palette
    end if
  end subroutine

  ! ---- widgets ----
  ! number, right-aligned at x (chapter 10 §1.3); field restored from the empty bar first
  subroutine st_drawnum(x0, y, num0, digits, lumps)
    integer, intent(in) :: x0, y, num0, digits
    integer, intent(in) :: lumps(0:9)
    integer :: num, w, h, x, nd
    logical :: neg
    num = num0
    nd = digits
    w = pwidth(lumps(0)); h = pheight(lumps(0))
    neg = num < 0
    if (neg) then
      if (nd == 2 .and. num < -9) then
        num = -9
      else if (nd == 3 .and. num < -99) then
        num = -99
      end if
      num = -num
    end if
    x = x0 - nd * w
    call copy_rect(stbg, x, y - 168, w * nd, h, screen, x, y)
    if (num == 1994) return
    x = x0
    if (num == 0) call V_DrawPatch(x - w, y, lumps(0), .false.)
    do while (num /= 0 .and. nd > 0)
      nd = nd - 1
      x = x - w
      call V_DrawPatch(x, y, lumps(mod(num, 10)), .false.)
      num = num / 10
    end do
    if (neg .and. lu_minus >= 0) call V_DrawPatch(x - 8, y, lu_minus, .false.)
  end subroutine

  ! multi-icon: restore the old graphic's field from the empty bar, draw the new one
  subroutine st_multicon(x, y, oldi, newi, lumps, n, refresh, on)
    integer, intent(in) :: x, y, newi, n
    integer, intent(inout) :: oldi
    integer, intent(in) :: lumps(0:n-1)
    logical, intent(in) :: refresh, on
    integer :: ex, ey, w, h
    if (on .and. (oldi /= newi .or. refresh) .and. newi /= -1) then
      if (oldi /= -1) then
        ex = x - pleft(lumps(oldi))
        ey = y - ptop(lumps(oldi))
        w = pwidth(lumps(oldi)); h = pheight(lumps(oldi))
        call copy_rect(stbg, ex, ey - 168, w, h, screen, ex, ey)
      end if
      call V_DrawPatch(x, y, lumps(newi), .false.)
      oldi = newi
    end if
  end subroutine

  subroutine ST_drawWidgets(refresh)
    logical, intent(in) :: refresh
    integer :: i, ammo, at
    integer, parameter :: ammo_y(0:3) = [173, 179, 191, 185]
    integer :: tmp(0:1)
    type(player_t), pointer :: plyr
    plyr => players(consoleplayer)
    st_armson = st_statusbaron .and. deathmatch == 0
    st_fragson = deathmatch /= 0 .and. st_statusbaron
    if (st_statusbaron) then
      at = wp_ammo(plyr%readyweapon)
      if (at == AM_NOAMMO .or. at < 0 .or. at > 3) then
        ammo = 1994
      else
        ammo = plyr%ammo(at)
      end if
      call st_drawnum(44, 171, ammo, 3, lu_tallnum)
      do i = 0, 3
        call st_drawnum(288, ammo_y(i), plyr%ammo(i), 3, lu_shortnum)
        call st_drawnum(314, ammo_y(i), plyr%maxammo(i), 3, lu_shortnum)
      end do
      if (refresh) call V_DrawPatch(90, 171, lu_tallpercent, .false.)
      call st_drawnum(90, 171, plyr%health, 3, lu_tallnum)
      if (refresh) call V_DrawPatch(221, 171, lu_tallpercent, .false.)
      call st_drawnum(221, 171, plyr%armorpoints, 3, lu_tallnum)
      ! arms panel (binary icon)
      if ((w_armsbg_old .neqv. st_notdeathmatch) .or. refresh) then
        if (st_notdeathmatch) then
          call V_DrawPatch(104, 168, lu_armsbg, .false.)
        else
          call copy_rect(stbg, 104 - pleft(lu_armsbg), 168 - ptop(lu_armsbg) - 168, pwidth(lu_armsbg), &
               pheight(lu_armsbg), screen, 104 - pleft(lu_armsbg), 168 - ptop(lu_armsbg))
        end if
        w_armsbg_old = st_notdeathmatch
      end if
    end if
    do i = 0, 5
      tmp = lu_arms(i, :)
      call st_multicon(111 + mod(i, 3) * 12, 172 + (i / 3) * 10, w_arms_old(i), &
           merge(1, 0, plyr%weaponowned(i + 1)), tmp, 2, refresh, st_armson)
    end do
    call st_multicon(143, 168, w_face_old, st_faceindex, lu_faces, 42, refresh, st_statusbaron)
    do i = 0, 2
      call st_multicon(239, 171 + 10 * i, w_keys_old(i), keyboxes(i), lu_keys, 6, refresh, st_statusbaron)
    end do
    if (st_fragson) call st_drawnum(138, 171, st_fragscount, 2, lu_tallnum)
  end subroutine

  subroutine ST_refreshBackground()
    if (st_statusbaron) then
      if (lu_sbar >= 0) then
        call draw_patch_buf(stbg, 0, 0, lu_sbar, .false.)
      else
        call draw_patch_buf(stbg, 0, 0, lu_sbarl, .false.)
        call draw_patch_buf(stbg, 104, 0, lu_sbarr, .false.)
      end if
      if (netgame) call draw_patch_buf(stbg, 143, 0, lu_faceback, .false.)
      screen(168 * 320 : 63999) = stbg(0 : 32 * 320 - 1)
    end if
  end subroutine

  ! visibility meter (VARIANT §6), drawn last and whole
  subroutine ST_drawMeter()
    integer :: v, k, y, x, c
    if (players(consoleplayer)%playerstate == PST_DEAD) then
      v = 0
    else
      v = P_Visibility(consoleplayer)
    end if
    do y = 191, 196
      screen(y * 320 + 106 : y * 320 + 141) = 0_int8
    end do
    do k = 1, 18
      x = 106 + 2 * (k - 1)
      if (k <= v) then
        if (k <= 4) then
          c = 112
        else if (k <= 10) then
          c = 231
        else
          c = 176
        end if
      else
        c = 100
      end if
      do y = 192, 195
        screen(y * 320 + x) = b8(c)
      end do
    end do
  end subroutine

  subroutine ST_Drawer(fullscreen, refresh)
    logical, intent(in) :: fullscreen, refresh
    st_statusbaron = (.not. fullscreen) .or. automapactive
    st_firsttime = st_firsttime .or. refresh
    call ST_doPaletteStuff()
    if (st_firsttime) then
      st_firsttime = .false.
      call ST_refreshBackground()
      call ST_drawWidgets(.true.)
    else
      call ST_drawWidgets(.false.)
    end if
    if (st_statusbaron) call ST_drawMeter()
  end subroutine
