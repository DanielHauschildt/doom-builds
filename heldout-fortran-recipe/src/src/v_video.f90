! The 320x200 screen, lump cache for pictures, drawing of flat pictures (chapter 09 section 1).
module v_video
  use iso_fortran_env, only: int8, int16, int32, int64
  use m_defs, only: fatal
  use m_wad
  implicit none
  integer, parameter :: SCREENWIDTH = 320, SCREENHEIGHT = 200
  integer(int8) :: screen(0:SCREENWIDTH*SCREENHEIGHT-1) = 0
  integer(int8) :: screen_old(0:SCREENWIDTH*SCREENHEIGHT-1) = 0
  type :: bytes_t
    integer(int8), allocatable :: d(:)
  end type
  type(bytes_t), allocatable :: lcache(:)
  logical, allocatable :: lcached(:)
  integer(int8), allocatable :: colormaps(:)    ! 34*256
  integer(int8), allocatable :: playpal(:)      ! 14*768
contains
  subroutine v_init()
    integer(int8), allocatable :: b(:)
    allocate(lcache(0:numlumps-1), lcached(0:numlumps-1))
    lcached = .false.
    call lump_data(get_num_for_name('COLORMAP'), b)
    allocate(colormaps(0:max(size(b), 34*256)-1))
    colormaps = 0
    colormaps(0:size(b)-1) = b
    call lump_data(get_num_for_name('PLAYPAL'), b)
    allocate(playpal(0:max(size(b), 14*768)-1))
    playpal = 0
    playpal(0:size(b)-1) = b
  end subroutine

  ! cached lump bytes, 0-based access through lbyte
  subroutine cache_lump(l)
    integer, intent(in) :: l
    if (lcached(l)) return
    call lump_data(l, lcache(l)%d)
    lcached(l) = .true.
  end subroutine

  integer function lbyte(l, ofs)
    integer, intent(in) :: l, ofs
    if (.not. lcached(l)) call cache_lump(l)
    if (ofs < 0 .or. ofs >= size(lcache(l)%d)) then
      lbyte = 0
    else
      lbyte = iand(int(lcache(l)%d(ofs + 1)), 255)
    end if
  end function

  integer function lshort(l, ofs)
    integer, intent(in) :: l, ofs
    lshort = lbyte(l, ofs) + 256 * lbyte(l, ofs + 1)
    if (lshort >= 32768) lshort = lshort - 65536
  end function

  integer function llong(l, ofs)
    integer, intent(in) :: l, ofs
    integer(int64) :: v
    v = int(lbyte(l, ofs), int64) + 256_int64 * lbyte(l, ofs + 1) + 65536_int64 * lbyte(l, ofs + 2) + &
        16777216_int64 * lbyte(l, ofs + 3)
    if (v >= 2147483648_int64) v = v - 4294967296_int64
    llong = int(v)
  end function

  integer function pic_width(l)
    integer, intent(in) :: l
    pic_width = lshort(l, 0)
  end function
  integer function pic_height(l)
    integer, intent(in) :: l
    pic_height = lshort(l, 2)
  end function
  integer function pic_left(l)
    integer, intent(in) :: l
    pic_left = lshort(l, 4)
  end function
  integer function pic_top(l)
    integer, intent(in) :: l
    pic_top = lshort(l, 6)
  end function

  integer function pic_lump(name)
    character(len=*), intent(in) :: name
    pic_lump = get_num_for_name(name)
  end function

  ! draw a picture into buf (screen-sized), section 1.2
  subroutine v_draw_patch_buf(buf, x0, y0, l, flipped)
    integer(int8), intent(inout) :: buf(0:)
    integer, intent(in) :: x0, y0, l
    logical, intent(in) :: flipped
    integer :: w, h, x, y, col, ofs, top, n, i, dx
    w = pic_width(l); h = pic_height(l)
    x = x0 - pic_left(l); y = y0 - pic_top(l)
    if (x < 0 .or. x + w > SCREENWIDTH .or. y < 0 .or. y + h > SCREENHEIGHT) then
      call fatal('Bad V_DrawPatch: patch ' // trim(lumpname(l)) // ' out of the screen')
    end if
    do col = 0, w - 1
      if (flipped) then
        ofs = llong(l, 8 + 4 * (w - 1 - col))
      else
        ofs = llong(l, 8 + 4 * col)
      end if
      dx = x + col
      do
        top = lbyte(l, ofs)
        if (top == 255) exit
        n = lbyte(l, ofs + 1)
        do i = 0, n - 1
          if (y + top + i < SCREENHEIGHT) buf((y + top + i) * SCREENWIDTH + dx) = int(lbyte(l, ofs + 3 + i), int8)
        end do
        ofs = ofs + n + 4
        if (ofs >= size(lcache(l)%d)) exit
      end do
    end do
  end subroutine

  subroutine v_draw_patch(x, y, l)
    integer, intent(in) :: x, y, l
    call v_draw_patch_buf(screen, x, y, l, .false.)
  end subroutine

  subroutine v_draw_patch_name(x, y, name)
    integer, intent(in) :: x, y
    character(len=*), intent(in) :: name
    call v_draw_patch_buf(screen, x, y, get_num_for_name(name), .false.)
  end subroutine

  subroutine v_draw_patch_flipped(x, y, l)
    integer, intent(in) :: x, y, l
    call v_draw_patch_buf(screen, x, y, l, .true.)
  end subroutine

  ! fill a rectangle with a 64x64 flat pattern anchored at the screen's top left corner
  subroutine v_fill_flat(flatlump, x0, y0, w, h)
    integer, intent(in) :: flatlump, x0, y0, w, h
    integer :: x, y
    do y = y0, y0 + h - 1
      do x = x0, x0 + w - 1
        screen(y * SCREENWIDTH + x) = int(lbyte(flatlump, iand(y, 63) * 64 + iand(x, 63)), int8)
      end do
    end do
  end subroutine
end module v_video
