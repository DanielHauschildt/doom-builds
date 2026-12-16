! The picture of 320 x 200 colour numbers, flat pictures, texts, the colours shown, and the melt (chapters 09, 10).
module video
  use state
  use wad
  use texdata
  implicit none
  public
  integer, save :: scr(0:63999) = 0           ! the picture
  integer, save :: oldscr(0:63999) = 0        ! what the melt replaces
  integer, save :: newscr(0:63999) = 0
  integer, save :: palnum = 0
  integer, save :: noirpal(0:2, 0:255, 0:13) = 0
  integer, save :: fontlump(33:95) = -1, fontheight = 7
  integer, save :: meltcol(0:159) = 0
  ! set when a picture must begin with a melt although the kind of screen is the same
  logical, save :: force_melt = .false.

contains

  subroutine init_video()
    integer(b1), pointer, contiguous :: p(:)
    integer :: i, c, r, g, b, y, k, cols
    character(len=8) :: name
    p => lump_data(get_lump('PLAYPAL'))
    cols = min(14*256, size(p)/3)
    do i = 0, cols - 1
      k = i/256
      c = iand(i, 255)
      r = u8(p, 3*i+1); g = u8(p, 3*i+2); b = u8(p, 3*i+3)
      if (r >= 80 .and. r >= 2*g .and. r >= 2*b) then
        noirpal(:, c, k) = [r, g/4, b/4]
      else
        y = (77*r + 150*g + 29*b)/256
        if (y < 128) then
          y = y*y/128
        else
          y = 255 - (255 - y)*(255 - y)/128
        end if
        noirpal(:, c, k) = y
      end if
    end do
    do i = 33, 95
      write (name, '("STCFN",i3.3)') i
      fontlump(i) = get_lump(name)
    end do
    fontheight = pic_height(fontlump(33))
  end subroutine

  ! The colours on the display, 0 to 255
  subroutine shown_palette(gamma, rgb)
    integer, intent(in) :: gamma
    integer, intent(out) :: rgb(0:2, 0:255)
    integer :: i, j
    do i = 0, 255
      do j = 0, 2
        rgb(j, i) = iand(gammatable(noirpal(j, i, palnum), gamma), 252)
      end do
    end do
  end subroutine

  integer function pic_width(l)
    integer, intent(in) :: l
    integer(b1), pointer, contiguous :: p(:)
    p => lump_data(l)
    pic_width = s16(p, 1)
  end function
  integer function pic_height(l)
    integer, intent(in) :: l
    integer(b1), pointer, contiguous :: p(:)
    p => lump_data(l)
    pic_height = s16(p, 3)
  end function
  integer function name_width(name)
    character(len=*), intent(in) :: name
    name_width = pic_width(get_lump(name))
  end function
  integer function name_height(name)
    character(len=*), intent(in) :: name
    name_height = pic_height(get_lump(name))
  end function

  ! Does the picture, drawn at this place, fit completely?
  logical function pic_fits(x, y, l)
    integer, intent(in) :: x, y, l
    integer(b1), pointer, contiguous :: p(:)
    integer :: a, b
    p => lump_data(l)
    a = x - s16(p, 5); b = y - s16(p, 7)
    pic_fits = a >= 0 .and. b >= 0 .and. a + s16(p, 1) <= 320 .and. b + s16(p, 3) <= 200
  end function

  subroutine draw_pic(x, y, l, flipped)
    integer, intent(in) :: x, y, l
    logical, intent(in), optional :: flipped
    integer(b1), pointer, contiguous :: p(:)
    integer :: x0, y0, w, h, c, o, n, t, i, d
    logical :: fl
    fl = .false.
    if (present(flipped)) fl = flipped
    p => lump_data(l)
    w = s16(p, 1); h = s16(p, 3)
    x0 = x - s16(p, 5); y0 = y - s16(p, 7)
    if (x0 < 0 .or. y0 < 0 .or. x0 + w > 320 .or. y0 + h > 200) &
      call fatal('Bad V_DrawPatch: ' // trim(lumps(l)%name) // ' at ' // itoa(x) // ', ' // itoa(y))
    do c = 0, w - 1
      if (fl) then
        o = s32(p, 9 + 4*(w - 1 - c)) + 1
      else
        o = s32(p, 9 + 4*c) + 1
      end if
      do
        t = u8(p, o)
        if (t == 255) exit
        n = u8(p, o+1)
        d = (y0 + t)*320 + x0 + c
        do i = 0, n - 1
          if (d <= 63999) scr(d) = u8(p, o + 3 + i)
          d = d + 320
        end do
        o = o + n + 4
      end do
    end do
  end subroutine

  subroutine draw_name(x, y, name)
    integer, intent(in) :: x, y
    character(len=*), intent(in) :: name
    call draw_pic(x, y, get_lump(name))
  end subroutine

  subroutine fill_flat(name)
    character(len=*), intent(in) :: name
    integer(b1), pointer, contiguous :: p(:)
    integer :: x, y
    p => lump_data(get_lump(name))
    if (size(p) < 4096) call fatal('flat ' // trim(name) // ' is too short')
    do y = 0, 199
      do x = 0, 319
        scr(y*320 + x) = u8(p, iand(y, 63)*64 + iand(x, 63) + 1)
      end do
    end do
  end subroutine

  ! The step of one character: its width, or 4
  integer function char_width(c)
    character, intent(in) :: c
    integer :: i
    i = iachar(upper(c))
    char_width = 4
    if (i >= 33 .and. i <= 95) char_width = pic_width(fontlump(i))
  end function

  integer function text_width(s) result(w)
    character(len=*), intent(in) :: s
    integer :: i
    w = 0
    do i = 1, len(s)
      w = w + char_width(s(i:i))
    end do
  end function

  subroutine draw_char(x, y, c)
    integer, intent(in) :: x, y
    character, intent(in) :: c
    integer :: i
    i = iachar(upper(c))
    if (i >= 33 .and. i <= 95) call draw_pic(x, y, fontlump(i))
  end subroutine

  ! ------------------------------------------------------------ the melt

  subroutine melt_init()
    integer :: i, r
    meltcol(0) = -mod(m_random(), 16)
    do i = 1, 319
      r = mod(m_random(), 3) - 1
      if (i > 159) cycle
      meltcol(i) = meltcol(i-1) + r
      if (meltcol(i) > 0) meltcol(i) = 0
      if (meltcol(i) == -16) meltcol(i) = -15
    end do
  end subroutine

  ! One step; false if no strip moved any more
  logical function melt_step() result(moved)
    integer :: i
    moved = .false.
    do i = 0, 159
      if (meltcol(i) < 0) then
        meltcol(i) = meltcol(i) + 1
        moved = .true.
      else if (meltcol(i) < 200) then
        if (meltcol(i) < 16) then
          meltcol(i) = meltcol(i) + meltcol(i) + 1
        else
          meltcol(i) = meltcol(i) + 8
        end if
        meltcol(i) = min(200, meltcol(i))
        moved = .true.
      end if
    end do
  end function

  subroutine melt_draw()
    integer :: i, v, y, x
    do i = 0, 159
      v = max(0, meltcol(i))
      do x = 2*i, 2*i + 1
        do y = 0, v - 1
          scr(y*320 + x) = newscr(y*320 + x)
        end do
        do y = v, 199
          scr(y*320 + x) = oldscr((y - v)*320 + x)
        end do
      end do
    end do
  end subroutine
end module video
