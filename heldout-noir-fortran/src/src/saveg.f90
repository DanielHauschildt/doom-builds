! Saved games (chapter 12 sections 4 to 6)
module saveg
  use playsim
  implicit none
  private
  public :: save_name, write_savegame, read_header, read_savegame, version_number

  integer, parameter :: maxsize = int(z'2C000')
  integer(b1), allocatable, save :: buf(:)
  integer, save :: pos = 0

contains

  pure integer function version_number()
    select case (version)
    case (v_1666); version_number = 106
    case (v_17); version_number = 107
    case (v_18); version_number = 108
    case default; version_number = 109
    end select
  end function

  function save_name(slot) result(n)
    integer, intent(in) :: slot
    character(len=:), allocatable :: n
    n = savedir // 'doomsav' // itoa(slot) // '.dsg'
  end function

  function version_text() result(s)
    character(len=16) :: s
    integer :: i
    s = 'version ' // itoa(version_number())
    do i = len_trim(s) + 1, 16
      s(i:i) = achar(0)
    end do
  end function

  ! ------------------------------------------------------------ bytes

  subroutine w8(v)
    integer, intent(in) :: v
    if (pos >= maxsize) call fatal('Savegame buffer overrun')
    pos = pos + 1
    buf(pos) = int(sext8(v), b1)
  end subroutine
  subroutine w16(v)
    integer, intent(in) :: v
    call w8(iand(v, 255)); call w8(iand(shiftr(v, 8), 255))
  end subroutine
  subroutine w32(v)
    integer, intent(in) :: v
    call w16(iand(v, 65535)); call w16(shiftr(v, 16))
  end subroutine
  subroutine wl(b)
    logical, intent(in) :: b
    call w32(merge(1, 0, b))
  end subroutine
  subroutine wz(n)
    integer, intent(in) :: n
    integer :: i
    do i = 1, n
      call w8(0)
    end do
  end subroutine
  subroutine align_write()
    do while (iand(pos, 3) /= 0)
      call w8(0)
    end do
  end subroutine

  integer function r8()
    pos = pos + 1
    if (pos > size(buf)) call fatal('Bad savegame: it ends too early')
    r8 = u8(buf, pos)
  end function
  integer function r16()
    integer :: a
    a = r8()
    r16 = sext16(ior(a, shiftl(r8(), 8)))
  end function
  integer function r32()
    integer :: a
    a = iand(r16(), 65535)
    r32 = ior(a, shiftl(r16(), 16))
  end function

  ! ------------------------------------------------------------ writing

  logical function write_savegame(slot, desc) result(ok)
    integer, intent(in) :: slot
    character(len=*), intent(in) :: desc
    type(mobj), pointer :: t
    character(len=16) :: v
    integer :: i, k
    if (allocated(buf)) deallocate (buf)
    allocate (buf(maxsize))
    pos = 0
    do i = 1, 24
      if (i <= len_trim(desc)) then
        call w8(iachar(desc(i:i)))
      else
        call w8(0)
      end if
    end do
    v = version_text()
    do i = 1, 16
      call w8(iachar(v(i:i)))
    end do
    call w8(gameskill); call w8(gameepisode); call w8(gamemap)
    do i = 0, 3
      call w8(merge(1, 0, playeringame(i)))
    end do
    call w8(shiftr(leveltime, 16)); call w8(shiftr(leveltime, 8)); call w8(leveltime)
    do i = 0, 3
      if (playeringame(i)) call put_player(i)
    end do
    do i = 0, numsectors - 1
      associate (s => sectors(i))
        call w16(shifta(s%floorh, 16)); call w16(shifta(s%ceilh, 16)); call w16(s%floorpic); call w16(s%ceilpic)
        call w16(s%light); call w16(s%special); call w16(s%tag)
      end associate
    end do
    do i = 0, numlines - 1
      call w16(lines(i)%flags); call w16(lines(i)%special); call w16(lines(i)%tag)
      do k = 0, 1
        if (lines(i)%side(k) == -1) cycle
        associate (s => sides(iand(lines(i)%side(k), 65535)))
          call w16(shifta(s%xoff, 16)); call w16(shifta(s%yoff, 16)); call w16(s%top); call w16(s%bottom); call w16(s%mid)
        end associate
      end do
    end do
    t => thinkhead%next
    do while (.not. associated(t, thinkhead))
      if (t%kind == k_mobj .and. .not. t%removed) call put_mobj(t)
      t => t%next
    end do
    call w8(0)
    t => thinkhead%next
    do while (.not. associated(t, thinkhead))
      if (t%kind /= k_mobj .and. .not. t%removed) call put_mover(t)
      t => t%next
    end do
    call w8(7)
    call w8(int(z'1D'))
    ok = save_file(save_name(slot), buf, pos)
  end function

  subroutine put_player(i)
    integer, intent(in) :: i
    integer :: k
    call align_write()
    associate (p => players(i))
      call w32(0)
      call w32(p%life)
      call w8(p%cmd%forward); call w8(p%cmd%side); call w16(p%cmd%turn); call w16(p%cmd%consist)
      call w8(p%cmd%chat); call w8(p%cmd%buttons)
      call w32(p%viewz); call w32(p%viewheight); call w32(p%deltaviewheight); call w32(p%bob)
      call w32(p%health); call w32(p%armorpoints); call w32(p%armortype)
      do k = 0, 5
        call w32(p%powers(k))
      end do
      do k = 0, 5
        call wl(p%cards(k))
      end do
      call wl(p%backpack)
      do k = 0, 3
        call w32(p%frags(k))
      end do
      call w32(p%ready); call w32(p%pending)
      do k = 0, 8
        call wl(p%owned(k))
      end do
      do k = 0, 3
        call w32(p%ammo(k))
      end do
      do k = 0, 3
        call w32(p%maxammo(k))
      end do
      call wl(p%attackdown); call wl(p%usedown)
      call w32(p%cheats); call w32(p%refire); call w32(p%kills); call w32(p%items); call w32(p%secrets)
      call w32(0); call w32(p%damagecount); call w32(p%bonuscount); call w32(0)
      call w32(p%extralight); call w32(p%fixedcolormap); call w32(i)
      do k = 0, 1
        call w32(p%psp_state(k)); call w32(p%psp_tics(k)); call w32(p%psp_x(k)); call w32(p%psp_y(k))
      end do
      call wl(p%didsecret)
    end associate
  end subroutine

  subroutine put_mobj(t)
    type(mobj), pointer, intent(in) :: t
    call w8(1)
    call align_write()
    call wz(12); call w32(t%x); call w32(t%y); call w32(t%z); call wz(8)
    call w32(t%angle); call w32(t%sprite); call w32(t%frame); call wz(20)
    call w32(t%radius); call w32(t%height); call w32(t%momx); call w32(t%momy); call w32(t%momz); call w32(0)
    call w32(t%typ); call w32(0); call w32(t%tics); call w32(t%state); call w32(t%flags); call w32(t%health)
    call w32(t%movedir); call w32(t%movecount); call w32(0); call w32(t%reactiontime); call w32(t%threshold)
    call w32(t%player + 1); call w32(t%lastlook)
    call w16(t%spx); call w16(t%spy); call w16(t%spang); call w16(t%sptype); call w16(t%spopt)
    call w32(0)
  end subroutine

  subroutine put_mover(t)
    type(mobj), pointer, intent(in) :: t
    select case (t%kind)
    case (k_ceil); call start(0)
      call w32(t%mtype); call w32(t%sec); call w32(t%bottom); call w32(t%top); call w32(t%speed); call w32(t%crush)
      call w32(t%direction); call w32(t%tag); call w32(t%olddir)
    case (k_door); call start(1)
      call w32(t%mtype); call w32(t%sec); call w32(t%top); call w32(t%speed); call w32(t%direction); call w32(t%wait)
      call w32(t%countdown)
    case (k_floor); call start(2)
      call w32(t%mtype); call w32(t%crush); call w32(t%sec); call w32(t%direction); call w32(t%newspecial)
      call w16(t%newflat); call w32(t%dest); call w32(t%speed)
    case (k_plat)
      if (t%paused) return
      call start(3)
      call w32(t%sec); call w32(t%speed); call w32(t%low); call w32(t%high); call w32(t%wait); call w32(t%cnt)
      call w32(t%status); call w32(t%oldstatus); call w32(t%crush); call w32(t%tag); call w32(t%mtype)
    case (k_lightflash); call start(4)
      call w32(t%sec); call w32(t%cnt); call w32(t%maxlight); call w32(t%minlight); call w32(t%maxtime); call w32(t%mintime)
    case (k_strobe); call start(5)
      call w32(t%sec); call w32(t%cnt); call w32(t%minlight); call w32(t%maxlight); call w32(t%mintime); call w32(t%maxtime)
    case (k_glow); call start(6)
      call w32(t%sec); call w32(t%minlight); call w32(t%maxlight); call w32(t%direction)
    end select
  contains
    subroutine start(k)
      integer, intent(in) :: k
      call w8(k)
      call align_write()
      call wz(8)
      call wl(.not. t%paused)
    end subroutine
  end subroutine

  ! ------------------------------------------------------------ reading

  ! Reads the file and its first values. False: the version is wrong, nothing is to be done
  logical function read_header(slot, skill, episode, map, ingame, clock) result(ok)
    integer, intent(in) :: slot
    integer, intent(out) :: skill, episode, map, clock
    logical, intent(out) :: ingame(0:3)
    character(len=16) :: v
    integer :: i
    skill = 0; episode = 0; map = 0; clock = 0; ingame = .false.
    if (.not. load_file(save_name(slot), buf)) call fatal("Couldn't read file " // save_name(slot))
    ok = .false.
    pos = 24
    do i = 1, 16
      v(i:i) = achar(r8())
    end do
    if (v /= version_text()) return
    ok = .true.
    skill = r8(); episode = r8(); map = r8()
    do i = 0, 3
      ingame(i) = r8() /= 0
    end do
    clock = shiftl(r8(), 16)
    clock = ior(clock, shiftl(r8(), 8))
    clock = ior(clock, r8())
  end function

  ! The rest of the file, after the level was started anew
  subroutine read_savegame()
    type(mobj), pointer :: t
    integer :: i, k, n
    numbraintargets = 0; braintargeton = 0      ! the list of spots is not stored
    do i = 0, 3
      if (playeringame(i)) call get_player(i)
    end do
    do i = 0, numsectors - 1
      associate (s => sectors(i))
        s%floorh = shiftl(r16(), 16); s%ceilh = shiftl(r16(), 16); s%floorpic = r16(); s%ceilpic = r16()
        s%light = r16(); s%special = r16(); s%tag = r16()
        nullify (s%mover, s%soundtarget)
        s%soundtraversed = 0
      end associate
    end do
    do i = 0, numlines - 1
      lines(i)%flags = r16(); lines(i)%special = r16(); lines(i)%tag = r16()
      do k = 0, 1
        if (lines(i)%side(k) == -1) cycle
        associate (s => sides(iand(lines(i)%side(k), 65535)))
          s%xoff = shiftl(r16(), 16); s%yoff = shiftl(r16(), 16); s%top = r16(); s%bottom = r16(); s%mid = r16()
        end associate
      end do
    end do
    t => thinkhead%next
    do while (.not. associated(t, thinkhead))
      if (t%kind == k_mobj .and. .not. t%removed) call remove_mobj(t)
      t => t%next
    end do
    call init_thinkers()
    do i = 0, 31
      nullify (bodyque(i)%p)
    end do
    do
      n = r8()
      if (n == 0) exit
      if (n /= 1) call fatal('Unknown tclass ' // itoa(n) // ' in savegame')
      call get_mobj()
    end do
    do
      n = r8()
      if (n == 7) exit
      call get_mover(n)
    end do
    if (r8() /= int(z'1D')) call fatal('Bad savegame')
    deallocate (buf)
  end subroutine

  subroutine align_read()
    pos = iand(pos + 3, not(3))
  end subroutine
  subroutine skip(n)
    integer, intent(in) :: n
    pos = pos + n
  end subroutine

  subroutine get_player(i)
    integer, intent(in) :: i
    integer :: k
    call align_read()
    associate (p => players(i))
      nullify (p%mo, p%attacker)
      p%hasmsg = .false.
      call skip(4)
      p%life = r32()
      p%cmd%forward = sext8(r8()); p%cmd%side = sext8(r8()); p%cmd%turn = r16(); p%cmd%consist = r16()
      p%cmd%chat = r8(); p%cmd%buttons = r8()
      p%viewz = r32(); p%viewheight = r32(); p%deltaviewheight = r32(); p%bob = r32()
      p%health = r32(); p%armorpoints = r32(); p%armortype = r32()
      do k = 0, 5
        p%powers(k) = r32()
      end do
      do k = 0, 5
        p%cards(k) = r32() /= 0
      end do
      p%backpack = r32() /= 0
      do k = 0, 3
        p%frags(k) = r32()
      end do
      p%ready = r32(); p%pending = r32()
      do k = 0, 8
        p%owned(k) = r32() /= 0
      end do
      do k = 0, 3
        p%ammo(k) = r32()
      end do
      do k = 0, 3
        p%maxammo(k) = r32()
      end do
      p%attackdown = r32() /= 0; p%usedown = r32() /= 0
      p%cheats = r32(); p%refire = r32(); p%kills = r32(); p%items = r32(); p%secrets = r32()
      call skip(4)
      p%damagecount = r32(); p%bonuscount = r32()
      call skip(4)
      p%extralight = r32(); p%fixedcolormap = r32(); p%colormap = r32()
      do k = 0, 1
        p%psp_state(k) = r32(); p%psp_tics(k) = r32(); p%psp_x(k) = r32(); p%psp_y(k) = r32()
      end do
      p%didsecret = r32() /= 0
    end associate
  end subroutine

  subroutine get_mobj()
    type(mobj), pointer :: t
    call align_read()
    t => new_thinker()
    call skip(12)
    t%x = r32(); t%y = r32(); t%z = r32()
    call skip(8)
    t%angle = r32(); t%sprite = r32(); t%frame = r32()
    call skip(20)
    t%radius = r32(); t%height = r32(); t%momx = r32(); t%momy = r32(); t%momz = r32()
    call skip(4)
    t%typ = r32()
    call skip(4)
    t%tics = r32(); t%state = r32(); t%flags = r32(); t%health = r32(); t%movedir = r32(); t%movecount = r32()
    call skip(4)
    t%reactiontime = r32(); t%threshold = r32(); t%player = r32() - 1; t%lastlook = r32()
    t%spx = r16(); t%spy = r16(); t%spang = r16(); t%sptype = r16(); t%spopt = r16()
    call skip(4)
    if (t%player >= 0 .and. t%player <= 3) then
      players(t%player)%mo => t
    else
      t%player = -1
    end if
    call set_thing_position(t)
    t%floorz = sectors(t%sec)%floorh
    t%ceilingz = sectors(t%sec)%ceilh
  end subroutine

  subroutine get_mover(n)
    integer, intent(in) :: n
    type(mobj), pointer :: t
    logical :: running
    if (n > 7) call fatal('P_UnarchiveSpecials: Unknown tclass ' // itoa(n) // ' in savegame')
    call align_read()
    t => new_thinker()
    call skip(8)
    running = r32() /= 0
    select case (n)
    case (0)
      t%kind = k_ceil
      t%mtype = r32(); t%sec = r32(); t%bottom = r32(); t%top = r32(); t%speed = r32(); t%crush = r32()
      t%direction = r32(); t%tag = r32(); t%olddir = r32()
      t%paused = .not. running
      call list_ceiling(t)
    case (1)
      t%kind = k_door
      t%mtype = r32(); t%sec = r32(); t%top = r32(); t%speed = r32(); t%direction = r32(); t%wait = r32(); t%countdown = r32()
    case (2)
      t%kind = k_floor
      t%mtype = r32(); t%crush = r32(); t%sec = r32(); t%direction = r32(); t%newspecial = r32(); t%newflat = r16()
      t%dest = r32(); t%speed = r32()
    case (3)
      t%kind = k_plat
      t%sec = r32(); t%speed = r32(); t%low = r32(); t%high = r32(); t%wait = r32(); t%cnt = r32(); t%status = r32()
      t%oldstatus = r32(); t%crush = r32(); t%tag = r32(); t%mtype = r32()
      t%paused = .not. running
      call list_plat(t)
    case (4)
      t%kind = k_lightflash
      t%sec = r32(); t%cnt = r32(); t%maxlight = r32(); t%minlight = r32(); t%maxtime = r32(); t%mintime = r32()
    case (5)
      t%kind = k_strobe
      t%sec = r32(); t%cnt = r32(); t%minlight = r32(); t%maxlight = r32(); t%mintime = r32(); t%maxtime = r32()
    case (6)
      t%kind = k_glow
      t%sec = r32(); t%minlight = r32(); t%maxlight = r32(); t%direction = r32()
    end select
    if (n <= 3) sectors(t%sec)%mover => t
  end subroutine
end module saveg
