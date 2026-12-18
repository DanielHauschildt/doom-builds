! Chapter 08 sec. 4: lights (broken 4.1, strobe 4.2, fire flicker 4.3, glow 4.4, line rules 4.5).
! The light is a signed 16-bit number (wrapped by setlight).
submodule (m_play) p_lights
  implicit none
contains

  subroutine setlight(sec, v)
    integer(int32), intent(in) :: sec, v
    sectors(sec)%lightlevel = iand(v + 32768, 65535) - 32768
  end subroutine setlight

  ! ---------------------------------------------------------------- 08 sec. 4.1
  module procedure t_lightflash
    integer(int32) :: sec
    lightflashes(i)%count = lightflashes(i)%count - 1
    if (lightflashes(i)%count /= 0) return
    sec = lightflashes(i)%sector
    if (sectors(sec)%lightlevel == lightflashes(i)%maxlight) then
      call setlight(sec, lightflashes(i)%minlight)
      lightflashes(i)%count = iand(p_random(), lightflashes(i)%mintime) + 1
    else
      call setlight(sec, lightflashes(i)%maxlight)
      lightflashes(i)%count = iand(p_random(), lightflashes(i)%maxtime) + 1
    end if
  end procedure t_lightflash

  module procedure p_spawnlightflash
    integer(int32) :: f
    sectors(sec)%special = 0
    f = new_lightflash()
    lightflashes(f)%sector = sec
    lightflashes(f)%maxlight = sectors(sec)%lightlevel
    lightflashes(f)%minlight = p_findminsurroundinglight(sec, sectors(sec)%lightlevel)
    lightflashes(f)%maxtime = 64
    lightflashes(f)%mintime = 7
    lightflashes(f)%count = iand(p_random(), lightflashes(f)%maxtime) + 1
  end procedure p_spawnlightflash

  ! ---------------------------------------------------------------- 08 sec. 4.2
  module procedure t_strobeflash
    integer(int32) :: sec
    strobes(i)%count = strobes(i)%count - 1
    if (strobes(i)%count /= 0) return
    sec = strobes(i)%sector
    if (sectors(sec)%lightlevel == strobes(i)%minlight) then
      call setlight(sec, strobes(i)%maxlight)
      strobes(i)%count = strobes(i)%brighttime
    else
      call setlight(sec, strobes(i)%minlight)
      strobes(i)%count = strobes(i)%darktime
    end if
  end procedure t_strobeflash

  module procedure p_spawnstrobeflash
    integer(int32) :: f
    f = new_strobe()
    strobes(f)%sector = sec
    strobes(f)%darktime = fastorslow
    strobes(f)%brighttime = 5
    strobes(f)%maxlight = sectors(sec)%lightlevel
    strobes(f)%minlight = p_findminsurroundinglight(sec, sectors(sec)%lightlevel)
    if (strobes(f)%minlight == strobes(f)%maxlight) strobes(f)%minlight = 0
    sectors(sec)%special = 0
    if (.not. insync) then
      strobes(f)%count = iand(p_random(), 7) + 1
    else
      strobes(f)%count = 1
    end if
  end procedure p_spawnstrobeflash

  ! ---------------------------------------------------------------- 08 sec. 4.4
  module procedure t_glow
    integer(int32) :: sec
    sec = glows(i)%sector
    select case (glows(i)%direction)
    case (-1)
      call setlight(sec, sectors(sec)%lightlevel - 8)
      if (sectors(sec)%lightlevel <= glows(i)%minlight) then
        call setlight(sec, sectors(sec)%lightlevel + 8)
        glows(i)%direction = 1
      end if
    case (1)
      call setlight(sec, sectors(sec)%lightlevel + 8)
      if (sectors(sec)%lightlevel >= glows(i)%maxlight) then
        call setlight(sec, sectors(sec)%lightlevel - 8)
        glows(i)%direction = -1
      end if
    end select
  end procedure t_glow

  module procedure p_spawnglowinglight
    integer(int32) :: g
    g = new_glow()
    glows(g)%sector = sec
    glows(g)%minlight = p_findminsurroundinglight(sec, sectors(sec)%lightlevel)
    glows(g)%maxlight = sectors(sec)%lightlevel
    glows(g)%direction = -1
    sectors(sec)%special = 0
  end procedure p_spawnglowinglight

  ! ---------------------------------------------------------------- 08 sec. 4.3
  module procedure t_fireflicker
    integer(int32) :: sec, amount
    fireflickers(i)%count = fireflickers(i)%count - 1
    if (fireflickers(i)%count /= 0) return
    sec = fireflickers(i)%sector
    amount = iand(p_random(), 3) * 16
    if (sectors(sec)%lightlevel - amount < fireflickers(i)%minlight) then
      call setlight(sec, fireflickers(i)%minlight)
    else
      call setlight(sec, fireflickers(i)%maxlight - amount)
    end if
    fireflickers(i)%count = 4
  end procedure t_fireflicker

  module procedure p_spawnfireflicker
    integer(int32) :: f
    sectors(sec)%special = 0
    f = new_fireflicker()
    fireflickers(f)%sector = sec
    fireflickers(f)%maxlight = sectors(sec)%lightlevel
    fireflickers(f)%minlight = p_findminsurroundinglight(sec, sectors(sec)%lightlevel) + 16
    fireflickers(f)%count = 4
  end procedure p_spawnfireflicker

  ! ---------------------------------------------------------------- 08 sec. 4.5
  module procedure ev_startlightstrobing
    integer(int32) :: secnum
    secnum = -1
    do
      secnum = p_findsectorfromlinetag(ld, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      call p_spawnstrobeflash(secnum, 35, .false.)
    end do
  end procedure ev_startlightstrobing

  module procedure ev_turntaglightsoff
    integer(int32) :: j, i, mn, o
    do j = 0, numsectors - 1
      if (sectors(j)%tag /= lines(ld)%tag) cycle
      mn = sectors(j)%lightlevel
      do i = 0, sectors(j)%linecount - 1
        o = getnextsector(linebuffer(sectors(j)%firstline + i), j)
        if (o < 0) cycle
        if (sectors(o)%lightlevel < mn) mn = sectors(o)%lightlevel
      end do
      sectors(j)%lightlevel = mn
    end do
  end procedure ev_turntaglightsoff

  module procedure ev_lightturnon
    integer(int32) :: j, i, b, o
    b = bright
    do j = 0, numsectors - 1
      if (sectors(j)%tag /= lines(ld)%tag) cycle
      if (b == 0) then
        do i = 0, sectors(j)%linecount - 1
          o = getnextsector(linebuffer(sectors(j)%firstline + i), j)
          if (o < 0) cycle
          if (sectors(o)%lightlevel > b) b = sectors(o)%lightlevel
        end do
      end if
      call setlight(j, b)
    end do
  end procedure ev_lightturnon

end submodule p_lights
