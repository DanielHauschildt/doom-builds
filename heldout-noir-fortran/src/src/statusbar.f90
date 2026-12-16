! The status bar, the face and the palette of a level (chapter 10 section 1)
module statusbar
  use state
  use video
  implicit none
  private
  public :: st_init, st_start, st_ticker, st_drawer, st_stop, st_full

  logical, save :: st_full = .true.          ! the next picture draws everything
  integer, save :: bar(0:319, 0:31) = 0      ! the empty bar
  integer, save :: shownpal = -1
  integer, save :: barplayer = 0
  ! graphics
  integer, save :: tall(0:9), short(0:9), gray(2:7), tallminus = -1, percent, armspic, keypic(0:5)
  integer, save :: faces(0:41)
  ! what was drawn last
  integer, save :: oldarms(2:7) = -1, oldface = -1, oldkeys(0:2) = -1
  ! once per tic
  integer, save :: keys(0:2) = -1, frags = 0
  integer, save :: face = 0, facetime = 0, rank = 0, firecount = -1, oldhealth = -1
  logical, save :: oldowned(0:8) = .false.
  integer, parameter :: f_turna = 3, f_turnb = 4, f_ouch = 5, f_grin = 6, f_rage = 7, f_god = 40, f_dead = 41

contains

  subroutine st_init()
    character(len=8) :: n
    integer :: i, k
    do i = 0, 9
      tall(i) = get_lump('STTNUM' // itoa(i))
      short(i) = get_lump('STYSNUM' // itoa(i))
    end do
    do i = 2, 7
      gray(i) = get_lump('STGNUM' // itoa(i))
    end do
    tallminus = find_lump('STTMINUS')
    percent = get_lump('STTPRCNT')
    armspic = get_lump('STARMS')
    do i = 0, 5
      keypic(i) = get_lump('STKEYS' // itoa(i))
    end do
    do k = 0, 4
      do i = 0, 2
        write (n, '("STFST",i1,i1)') k, i
        faces(8*k + i) = get_lump(n)
      end do
      faces(8*k + f_turna) = get_lump('STFTR' // itoa(k) // '0')
      faces(8*k + f_turnb) = get_lump('STFTL' // itoa(k) // '0')
      faces(8*k + f_ouch) = get_lump('STFOUCH' // itoa(k))
      faces(8*k + f_grin) = get_lump('STFEVL' // itoa(k))
      faces(8*k + f_rage) = get_lump('STFKILL' // itoa(k))
    end do
    faces(f_god) = get_lump('STFGOD0')
    faces(f_dead) = get_lump('STFDEAD0')
    barplayer = consoleplayer
  end subroutine

  ! The local player's body was created
  subroutine st_start()
    st_full = .true.
    palnum = 0
    shownpal = -1
    face = 0
    oldhealth = -1
    oldowned = players(consoleplayer)%owned
    oldarms = -1; oldface = -1; oldkeys = -1
    keys = -1
  end subroutine

  ! A level has ended
  subroutine st_stop()
    palnum = 0
    shownpal = -1
  end subroutine

  subroutine st_ticker()
    integer :: i, draw, ang, diff, pain
    logical :: right, change
    draw = m_random()
    associate (p => players(consoleplayer))
      do i = 0, 2
        keys(i) = -1
        if (p%cards(i)) keys(i) = i
        if (p%cards(i+3)) keys(i) = i + 3
      end do
      frags = 0
      do i = 0, 3
        if (i /= consoleplayer) then
          frags = frags + p%frags(i)
        else
          frags = frags - p%frags(i)
        end if
      end do
      pain = 8*((100 - min(100, p%health))*5/101)
      if (rank < 10 .and. p%health == 0) then
        rank = 9; face = f_dead; facetime = 1
      end if
      if (rank < 9 .and. p%bonuscount /= 0) then
        change = any(oldowned .neqv. p%owned)
        oldowned = p%owned
        if (change) then
          rank = 8; facetime = 70; face = pain + f_grin
        end if
      end if
      if (rank < 8 .and. p%damagecount /= 0 .and. associated(p%attacker)) then
        if (.not. associated(p%attacker, p%mo)) then
          rank = 7; facetime = 35
          if (p%health - oldhealth > 20) then
            face = pain + f_ouch
          else
            ang = point_to_angle2(p%mo%x, p%mo%y, p%attacker%x, p%attacker%y)
            if (bgt(ang, p%mo%angle)) then
              diff = ang - p%mo%angle
              right = bgt(diff, ang180)
            else
              diff = p%mo%angle - ang
              right = ble(diff, ang180)
            end if
            if (blt(diff, ang45)) then
              face = pain + f_rage
            else if (right) then
              face = pain + f_turna
            else
              face = pain + f_turnb
            end if
          end if
        end if
      end if
      if (rank < 7 .and. p%damagecount /= 0) then
        facetime = 35
        if (p%health - oldhealth > 20) then
          rank = 7; face = pain + f_ouch
        else
          rank = 6; face = pain + f_rage
        end if
      end if
      if (rank < 6) then
        if (p%attackdown) then
          if (firecount == -1) then
            firecount = 70
          else
            firecount = firecount - 1
            if (firecount == 0) then
              rank = 5; face = pain + f_rage; facetime = 1
              firecount = 1
            end if
          end if
        else
          firecount = -1
        end if
      end if
      if (rank < 5) then
        if (iand(p%cheats, cf_godmode) /= 0 .or. p%powers(pw_invuln) /= 0) then
          rank = 4; face = f_god; facetime = 1
        end if
      end if
      if (facetime == 0) then
        face = pain + mod(draw, 3)
        facetime = 17
        rank = 0
      end if
      facetime = facetime - 1
      oldhealth = p%health
    end associate
  end subroutine

  subroutine choose_palette()
    integer :: r, n
    associate (p => players(consoleplayer))
      r = p%damagecount
      if (p%powers(pw_strength) /= 0) r = max(r, 12 - shifta(p%powers(pw_strength), 6))
      if (r /= 0) then
        n = min(7, shifta(r + 7, 3)) + 1
      else if (p%bonuscount /= 0) then
        n = min(3, shifta(p%bonuscount + 7, 3)) + 9
      else if (p%powers(pw_ironfeet) > 128 .or. iand(p%powers(pw_ironfeet), 8) /= 0) then
        n = 13
      else
        n = 0
      end if
    end associate
    if (n /= shownpal) then
      shownpal = n
      palnum = n
    end if
  end subroutine

  subroutine st_drawer(fullscreen, redraw)
    logical, intent(in) :: fullscreen, redraw
    logical :: full, on
    integer :: i, j, n, pic
    call choose_palette()
    full = st_full .or. redraw
    st_full = .false.
    on = .not. fullscreen .or. automapactive
    if (.not. on) return
    if (full) call empty_bar()
    associate (p => players(consoleplayer))
      n = wi_ammo(p%ready)
      if (n >= 0 .and. n <= 3) then
        n = p%ammo(n)
      else
        n = 1994
      end if
      call number(44, 171, 3, n, tall, tallminus)
      do i = 0, 3
        j = i
        if (i >= 2) j = 5 - i                      ! the list shows rockets before cells
        n = 173 + 6*j
        call number(288, n, 3, p%ammo(i), short, -1)
        call number(314, n, 3, p%maxammo(i), short, -1)
      end do
      if (full) call draw_pic(90, 171, percent)
      call number(90, 171, 3, p%health, tall, tallminus)
      if (full) call draw_pic(221, 171, percent)
      call number(221, 171, 3, p%armorpoints, tall, tallminus)
      if (deathmatch == 0) then
        if (full) call draw_pic(104, 168, armspic)
        do i = 2, 7
          pic = merge(short(i), gray(i), p%owned(i-1))
          call icon(111 + 12*mod(i - 2, 3), merge(172, 182, i <= 4), pic, oldarms(i), full)
        end do
      end if
      call icon(143, 168, faces(face), oldface, full)
      do i = 0, 2
        pic = -1
        if (keys(i) >= 0) pic = keypic(keys(i))
        call icon(239, 171 + 10*i, pic, oldkeys(i), full)
      end do
      if (deathmatch /= 0) call number(138, 171, 2, frags, tall, tallminus)
    end associate
  end subroutine

  subroutine empty_bar()
    integer :: x, y
    if (find_lump('STBAR') >= 0) then
      call draw_name(0, 168, 'STBAR')
    else
      call draw_name(0, 168, 'STMBARL')
      call draw_name(104, 168, 'STMBARR')
    end if
    if (netgame) call draw_name(143, 168, 'STFB' // itoa(barplayer))
    do y = 0, 31
      do x = 0, 319
        bar(x, y) = scr((168 + y)*320 + x)
      end do
    end do
  end subroutine

  subroutine restore(x0, y0, w, h)
    integer, intent(in) :: x0, y0, w, h
    integer :: x, y
    do y = max(168, y0), min(199, y0 + h - 1)
      do x = max(0, x0), min(319, x0 + w - 1)
        scr(y*320 + x) = bar(x, y - 168)
      end do
    end do
  end subroutine

  ! A picture that is only drawn when it changes
  subroutine icon(x, y, pic, old, full)
    integer, intent(in) :: x, y, pic
    integer, intent(inout) :: old
    logical, intent(in) :: full
    integer(b1), pointer, contiguous :: p(:)
    if (pic == -1) return
    if (pic == old .and. .not. full) return
    if (old /= -1) then
      p => lump_data(old)
      call restore(x - s16(p, 5), y - s16(p, 7), s16(p, 1), s16(p, 3))
    end if
    call draw_pic(x, y, pic)
    old = pic
  end subroutine

  subroutine number(x0, y, digits, n0, font, minus)
    integer, intent(in) :: x0, y, digits, n0, font(0:9), minus
    integer :: x, n, w, d
    w = pic_width(font(0))
    call restore(x0 - digits*w, y, digits*w, pic_height(font(0)))
    if (n0 == 1994) return
    n = n0
    if (n < 0) then
      if (digits == 2) n = max(-9, n)
      if (digits == 3) n = max(-99, n)
      n = -n
    end if
    x = x0
    if (n == 0) call draw_pic(x - w, y, font(0))
    d = digits
    do while (n /= 0 .and. d > 0)
      x = x - w
      call draw_pic(x, y, font(mod(n, 10)))
      n = n/10
      d = d - 1
    end do
    if (n0 < 0 .and. minus /= -1) call draw_pic(x - 8, y, minus)
  end subroutine
end module statusbar
