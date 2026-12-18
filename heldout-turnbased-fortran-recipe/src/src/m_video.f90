!> Shared 320x200 paletted screens (09 §1, 10 §0.2), patch drawing (09 §1.2), display colors (09 §1.3),
!> picture files (PPM/BMP, 01 §3.2 screenshots) and the melt (09 §14.2, 10 §7). Owned by the renderer agent;
!> UI uses it too. Screen 0 is what is shown; 1 = view border backing (r_fillbackscreen), 2/3 = melt old/new,
!> 4 = free for the status bar background.
module m_video
  use iso_fortran_env, only: int8, int16, int32, int64
  use m_fixed, only: m_random
  use m_defs, only: i_error, itoa
  use m_wad, only: w_lump, w_getnumforname, rd_s16, rd_s32, rd_u8
  use m_data, only: playpal
  use gen_tables, only: gammatable
  implicit none
  integer(int32), parameter :: SCREENWIDTH = 320, SCREENHEIGHT = 200
  !> screens(x, y, n), palette indices 0..255 stored as int8 bit pattern (use iand(int(.,int32),255))
  integer(int8) :: screens(0:SCREENWIDTH-1, 0:SCREENHEIGHT-1, 0:4) = 0_int8
  integer(int32) :: usegamma = 0          ! 0..4 (gamma.json curve)
  integer(int32) :: cur_palette = 0       ! PLAYPAL palette number 0..13 shown (09 §1.3)

  ! melt state (09 §14.2)
  integer(int32), private :: melt_y(0:159) = 0

contains

  ! ------------------------------------------------------------------ patch headers
  integer(int32) function v_patch_width(lump)
    integer(int32), intent(in) :: lump
    v_patch_width = rd_s16(w_lump(lump), 0)
  end function v_patch_width

  integer(int32) function v_patch_height(lump)
    integer(int32), intent(in) :: lump
    v_patch_height = rd_s16(w_lump(lump), 2)
  end function v_patch_height

  integer(int32) function v_patch_leftoffset(lump)
    integer(int32), intent(in) :: lump
    v_patch_leftoffset = rd_s16(w_lump(lump), 4)
  end function v_patch_leftoffset

  integer(int32) function v_patch_topoffset(lump)
    integer(int32), intent(in) :: lump
    v_patch_topoffset = rd_s16(w_lump(lump), 6)
  end function v_patch_topoffset

  ! ------------------------------------------------------------------ 09 §1.2
  !> draw patch lump at x, y (offsets applied) into screen scrn. Off-screen rectangle = fatal error.
  subroutine v_drawpatch(x, y, scrn, lump)
    integer(int32), intent(in) :: x, y, scrn, lump
    call drawpatch_impl(x, y, scrn, lump, .false.)
  end subroutine v_drawpatch

  !> mirrored: columns right to left, same corner (09 §1.2)
  subroutine v_drawpatchflipped(x, y, scrn, lump)
    integer(int32), intent(in) :: x, y, scrn, lump
    call drawpatch_impl(x, y, scrn, lump, .true.)
  end subroutine v_drawpatchflipped

  !> by lump name
  subroutine v_drawpatchname(x, y, scrn, name)
    integer(int32), intent(in) :: x, y, scrn
    character(len=*), intent(in) :: name
    call drawpatch_impl(x, y, scrn, w_getnumforname(name), .false.)
  end subroutine v_drawpatchname

  subroutine drawpatch_impl(x0, y0, scrn, lump, flip)
    integer(int32), intent(in) :: x0, y0, scrn, lump
    logical, intent(in) :: flip
    integer(int8), pointer :: p(:)
    integer(int32) :: x, y, w, h, col, sc, ofs, top, cnt, k, yy, n
    p => w_lump(lump)
    n = size(p)
    w = rd_s16(p, 0); h = rd_s16(p, 2)
    x = x0 - rd_s16(p, 4)
    y = y0 - rd_s16(p, 6)
    if (x < 0 .or. x + w > SCREENWIDTH .or. y < 0 .or. y + h > SCREENHEIGHT .or. scrn < 0 .or. scrn > 4) &
      call i_error('Bad V_DrawPatch (x=' // itoa(x) // ', y=' // itoa(y) // ')')
    do col = 0, w - 1
      if (flip) then
        sc = rd_s32(p, 8 + 4 * (w - 1 - col))
      else
        sc = rd_s32(p, 8 + 4 * col)
      end if
      ofs = sc
      do
        if (ofs < 0 .or. ofs >= n) exit
        top = rd_u8(p, ofs)
        if (top == 255) exit
        if (ofs + 1 >= n) exit
        cnt = rd_u8(p, ofs + 1)
        do k = 0, cnt - 1
          yy = y + top + k
          if (yy < 0 .or. yy >= SCREENHEIGHT) cycle
          if (ofs + 3 + k < n) then
            screens(x + col, yy, scrn) = p(ofs + 3 + k)
          else
            screens(x + col, yy, scrn) = 0
          end if
        end do
        ofs = ofs + cnt + 4
      end do
    end do
  end subroutine drawpatch_impl

  !> copy a rectangle between screens (V_CopyRect)
  subroutine v_copyrect(srcx, srcy, srcscrn, width, height, destx, desty, destscrn)
    integer(int32), intent(in) :: srcx, srcy, srcscrn, width, height, destx, desty, destscrn
    integer(int32) :: j
    if (width <= 0 .or. height <= 0) return
    if (srcx < 0 .or. srcx + width > SCREENWIDTH .or. srcy < 0 .or. srcy + height > SCREENHEIGHT .or. &
        destx < 0 .or. destx + width > SCREENWIDTH .or. desty < 0 .or. desty + height > SCREENHEIGHT) &
      call i_error('Bad V_CopyRect')
    do j = 0, height - 1
      screens(destx:destx+width-1, desty+j, destscrn) = screens(srcx:srcx+width-1, srcy+j, srcscrn)
    end do
  end subroutine v_copyrect

  !> draw a block of pixels src(0:width*height-1) (row by row) at x, y (V_DrawBlock)
  subroutine v_drawblock(x, y, scrn, width, height, src)
    integer(int32), intent(in) :: x, y, scrn, width, height
    integer(int8), intent(in) :: src(0:)
    integer(int32) :: j
    if (x < 0 .or. x + width > SCREENWIDTH .or. y < 0 .or. y + height > SCREENHEIGHT) call i_error('Bad V_DrawBlock')
    do j = 0, height - 1
      screens(x:x+width-1, y+j, scrn) = src(j*width:j*width+width-1)
    end do
  end subroutine v_drawblock

  !> read a block of pixels (V_GetBlock)
  subroutine v_getblock(x, y, scrn, width, height, dest)
    integer(int32), intent(in) :: x, y, scrn, width, height
    integer(int8), intent(out) :: dest(0:)
    integer(int32) :: j
    if (x < 0 .or. x + width > SCREENWIDTH .or. y < 0 .or. y + height > SCREENHEIGHT) call i_error('Bad V_GetBlock')
    do j = 0, height - 1
      dest(j*width:j*width+width-1) = screens(x:x+width-1, y+j, scrn)
    end do
  end subroutine v_getblock

  !> fill the rectangle x..x+w-1, y..y+h-1 of a screen with a 64x64 flat (lump), repeated every 64 pixels from
  !> the screen's top left corner (view border 09 §14.1, finale text background 10 §6)
  subroutine v_tileflat(scrn, flatlump, x, y, w, h)
    integer(int32), intent(in) :: scrn, flatlump, x, y, w, h
    integer(int8), pointer :: p(:)
    integer(int32) :: i, j, idx
    p => w_lump(flatlump)
    do j = max(y, 0), min(y + h, SCREENHEIGHT) - 1
      do i = max(x, 0), min(x + w, SCREENWIDTH) - 1
        idx = iand(j, 63) * 64 + iand(i, 63)
        if (idx < size(p)) then
          screens(i, j, scrn) = p(idx)
        else
          screens(i, j, scrn) = 0
        end if
      end do
    end do
  end subroutine v_tileflat

  ! ------------------------------------------------------------------ 09 §1.3 display colors
  !> rgb(0:2, x, y) of screen 0 through palette cur_palette and gamma usegamma (lowest two bits cleared)
  subroutine v_screen_rgb(rgb)
    integer(int8), intent(out) :: rgb(0:2, 0:SCREENWIDTH-1, 0:SCREENHEIGHT-1)
    integer(int8) :: lut(0:2, 0:255)
    integer(int32) :: x, y
    call v_palette_lut(lut)
    do y = 0, SCREENHEIGHT - 1
      do x = 0, SCREENWIDTH - 1
        rgb(:, x, y) = lut(:, iand(int(screens(x, y, 0), int32), 255))
      end do
    end do
  end subroutine v_screen_rgb

  !> the 256 display colors of the current palette and gamma (r, g, b bytes; 0..252)
  subroutine v_palette_lut(lut)
    integer(int8), intent(out) :: lut(0:2, 0:255)
    integer(int32) :: c, k, v, g, pal
    g = max(0, min(4, usegamma))
    pal = max(0, min(13, cur_palette))
    do c = 0, 255
      do k = 0, 2
        v = gammatable(iand(playpal(k, c, pal), 255), g)
        v = iand(v, 252)
        lut(k, c) = int(v - merge(256, 0, v > 127), int8)
      end do
    end do
  end subroutine v_palette_lut

  !> write screen 0 as a binary PPM (P6) file
  subroutine v_write_ppm(fname, ok)
    character(len=*), intent(in) :: fname
    logical, intent(out), optional :: ok
    integer(int8), allocatable :: rgb(:, :, :)
    integer :: u, ios
    character(len=32) :: hdr
    allocate (rgb(0:2, 0:SCREENWIDTH-1, 0:SCREENHEIGHT-1))
    call v_screen_rgb(rgb)
    write (hdr, '(a,i0,a,i0,a)') 'P6' // char(10), SCREENWIDTH, ' ', SCREENHEIGHT, char(10) // '255' // char(10)
    open (newunit=u, file=fname, access='stream', form='unformatted', status='replace', action='write', iostat=ios)
    if (ios /= 0) then
      if (present(ok)) ok = .false.
      return
    end if
    write (u) trim(hdr), rgb
    close (u)
    if (present(ok)) ok = .true.
  end subroutine v_write_ppm

  !> write screen 0 as an 8-bit paletted BMP file (palette = colors as shown)
  subroutine v_write_bmp(fname, ok)
    character(len=*), intent(in) :: fname
    logical, intent(out), optional :: ok
    integer(int8) :: lut(0:2, 0:255), pal(0:3, 0:255)
    integer(int8), allocatable :: pix(:, :)
    integer :: u, ios, y
    integer(int32), parameter :: hsize = 14 + 40 + 1024
    call v_palette_lut(lut)
    pal(0, :) = lut(2, :); pal(1, :) = lut(1, :); pal(2, :) = lut(0, :); pal(3, :) = 0
    allocate (pix(0:SCREENWIDTH-1, 0:SCREENHEIGHT-1))
    do y = 0, SCREENHEIGHT - 1
      pix(:, y) = screens(:, SCREENHEIGHT - 1 - y, 0)       ! bottom-up
    end do
    open (newunit=u, file=fname, access='stream', form='unformatted', status='replace', action='write', iostat=ios)
    if (ios /= 0) then
      if (present(ok)) ok = .false.
      return
    end if
    write (u) 'BM', int(hsize + SCREENWIDTH * SCREENHEIGHT, int32), 0_int32, hsize
    write (u) 40_int32, SCREENWIDTH, SCREENHEIGHT, 1_int16, 8_int16, 0_int32, int(SCREENWIDTH * SCREENHEIGHT, int32), &
              2835_int32, 2835_int32, 256_int32, 0_int32
    write (u) pal, pix
    close (u)
    if (present(ok)) ok = .true.
  end subroutine v_write_bmp

  ! ------------------------------------------------------------------ 09 §14.2 / 10 §7 melt
  !> before the new picture is drawn: keep the old one (screen 0 -> screen 2)
  subroutine wipe_start_screen()
    screens(:, :, 2) = screens(:, :, 0)
  end subroutine wipe_start_screen

  !> after the new picture (with menu) was drawn: keep it in screen 3, show the old one again, and make the
  !> 320 display draws of the start values
  subroutine wipe_end_screen()
    integer(int32) :: i, r, yy(0:319)
    screens(:, :, 3) = screens(:, :, 0)
    screens(:, :, 0) = screens(:, :, 2)
    yy(0) = -mod(m_random(), 16)
    do i = 1, 319
      r = mod(m_random(), 3) - 1
      yy(i) = yy(i - 1) + r
      if (yy(i) > 0) then
        yy(i) = 0
      else if (yy(i) == -16) then
        yy(i) = -15
      end if
    end do
    melt_y = yy(0:159)
  end subroutine wipe_end_screen

  !> make nsteps (at least 1) melt steps and compose screen 0. Returns .true. when no band changed (melt over).
  logical function wipe_do_melt(nsteps) result(done)
    integer(int32), intent(in) :: nsteps
    integer(int32) :: s, i, dy, f, x
    done = .true.
    do s = 1, max(1, nsteps)
      do i = 0, 159
        if (melt_y(i) < 0) then
          melt_y(i) = melt_y(i) + 1
          done = .false.
        else if (melt_y(i) < SCREENHEIGHT) then
          if (melt_y(i) <= 15) then
            dy = melt_y(i) + 1
          else
            dy = 8
          end if
          melt_y(i) = min(melt_y(i) + dy, SCREENHEIGHT)
          done = .false.
        end if
      end do
    end do
    do i = 0, 159
      f = max(melt_y(i), 0)
      do x = 2 * i, 2 * i + 1
        if (f > 0) screens(x, 0:f-1, 0) = screens(x, 0:f-1, 3)
        if (f < SCREENHEIGHT) screens(x, f:SCREENHEIGHT-1, 0) = screens(x, 0:SCREENHEIGHT-1-f, 2)
      end do
    end do
  end function wipe_do_melt

  !> -devparm dots (09 §1.3): first n of the 20 dots in row 199 get color 255, the others 0
  subroutine v_devparm_dots(n)
    integer(int32), intent(in) :: n
    integer(int32) :: i
    do i = 0, 19
      if (i < min(n, 20)) then
        screens(4 * i, 199, 0) = -1_int8
      else
        screens(4 * i, 199, 0) = 0_int8
      end if
    end do
  end subroutine v_devparm_dots
end module m_video
