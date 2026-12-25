! Starting the program: game file, edition, version, options (chapters 01 §1 and 16 §2).
module m_start
  use m_game
  use m_hash
  implicit none
  public
contains
  subroutine locate_iwad(f)
    character(len=:), allocatable, intent(out) :: f
    integer :: i
    character(len=12), parameter :: nm(11) = [character(len=12) :: 'doom2.wad', 'plutonia.wad', 'tnt.wad', 'doom.wad', 'doom1.wad', 'doom2f.wad', &
      'chex.wad', 'hacx.wad', 'freedoom2.wad', 'freedoom1.wad', 'freedm.wad']
    i = parmv('-iwad', 1)
    if (i > 0) then
      f = trim(args(i+1)); if (there(f)) return
      call search(f); if (allocated(f)) return
      call fatal('IWAD file '//trim(args(i+1))//' not found!')
    end if
    do i = 1, 11
      f = trim(nm(i))
      call search(f); if (allocated(f)) return
    end do
    call fatal('Game mode indeterminate.  No IWAD file was found.  Try specifying one with the -iwad command line parameter.')
  contains
    logical function there(p)
      character(len=*), intent(in) :: p
      integer :: u, ios
      open (newunit=u, file=p, status='old', action='read', access='stream', iostat=ios)
      there = ios == 0; if (there) close (u)
    end function there
    subroutine search(g)
      character(len=:), allocatable, intent(inout) :: g
      character(len=:), allocatable :: d, n
      integer :: k, a, b
      character(len=4096) :: e
      n = g; deallocate (g)
      if (there(n)) then; g = n; return; end if
      call get_command_argument(0, e); k = index(e, '/', back=.true.)
      if (k > 0) then; if (there(e(1:k)//n)) then; g = e(1:k)//n; return; end if; end if
      call get_environment_variable('DOOMWADDIR', e)
      if (e /= '') then; if (there(trim(e)//'/'//n)) then; g = trim(e)//'/'//n; return; end if; end if
      call get_environment_variable('DOOMWADPATH', e); a = 1
      do while (a <= len_trim(e))
        b = index(e(a:), ':'); if (b == 0) then; b = len_trim(e) + 1; else; b = a + b - 1; end if
        d = e(a:b-1); a = b + 1
        if (there(d//'/'//n)) then; g = d//'/'//n; return; end if
      end do
      do k = 1, 3
        select case (k)
        case (1); d = '/usr/share/games/doom/'
        case (2); d = '/usr/local/share/games/doom/'
        case (3); d = '/usr/share/doom/'
        end select
        if (there(d//n)) then; g = d//n; return; end if
      end do
    end subroutine search
  end subroutine locate_iwad
  subroutine decide_version(f)
    character(len=*), intent(in) :: f
    character(len=:), allocatable :: n
    integer :: i
    integer(int8), pointer, contiguous :: b(:)
    character(len=8), parameter :: vn(11) = [character(len=8) :: '1.2', '1.5', '1.666', '1.7', '1.8', '1.9', 'hacx', 'ultimate', 'final', 'final2', 'chex']
    n = lower(f(index(f, '/', back=.true.)+1:)); game = -1
    select case (n)
    case ('doom2.wad', 'doom2f.wad', 'freedoom2.wad', 'freedm.wad'); game = G_DOOM2
    case ('plutonia.wad'); game = G_PLUT
    case ('tnt.wad'); game = G_TNT
    case ('doom.wad', 'doom1.wad', 'freedoom1.wad'); game = G_DOOM
    case ('chex.wad'); game = G_CHEX
    case ('hacx.wad'); game = G_HACX
    case default
      do i = 0, nlumps-1
        if (lump(i)%name == 'MAP01') then; game = G_DOOM2; exit; end if
        if (lump(i)%name == 'E1M1') then; game = G_DOOM; exit; end if
      end do
      if (game < 0) call fatal('Unknown or invalid IWAD file.')
    end select
    if (game == G_DOOM .or. game == G_CHEX) then
      edition = ED_SHAREWARE
      if (findlump('E4M1') > 0) then; edition = ED_RETAIL; else if (findlump('E3M1') > 0) then; edition = ED_REGISTERED; end if
    else
      edition = ED_DOOM2
      i = parmv('-pack', 1)
      if (i > 0) then
        select case (lower(trim(args(i+1))))
        case ('doom2'); game = G_DOOM2
        case ('tnt'); game = G_TNT
        case ('plutonia'); game = G_PLUT
        case default; call fatal('Unknown mission pack name: '//trim(args(i+1)))
        end select
      end if
    end if
    i = parmv('-gameversion', 1)
    if (i > 0) then
      do version = 1, 11; if (vn(version) == trim(args(i+1))) exit; end do
      if (version > 11) then
        do version = 1, 11; print '(a)', trim(vn(version)); end do
        call fatal("Unknown game version '"//trim(args(i+1))//"'")
      end if
    else if (game == G_CHEX) then; version = V_CHEX
    else if (game == G_HACX) then; version = V_HACX
    else if (game == G_TNT .or. game == G_PLUT) then; version = V_FINAL
    else if (game == G_DOOM .and. edition == ED_RETAIL) then; version = V_ULT
    else
      version = V_19
      do i = 1, 3
        if (findlump('DEMO'//achar(48 + i)) <= 0) cycle
        b => ldata(findlump('DEMO'//achar(48 + i))); if (size(b) < 1) cycle
        select case (u8(b(1)))
        case (0:4); version = V_12; exit
        case (106); version = V_1666; exit
        case (107); version = V_17; exit
        case (108); version = V_18; exit
        case (109); version = V_19; exit
        end select
      end do
    end if
    if (version == V_12 .or. version == V_CHEX .or. version == V_HACX) call fatal('this game version is not supported (chapter 16 §16.2.4)')
    if (version < V_ULT .and. edition == ED_RETAIL) edition = ED_REGISTERED
    if (version < V_FINAL .and. (game == G_TNT .or. game == G_PLUT)) game = G_DOOM2
  end subroutine decide_version
  integer function digit(s)
    character(len=*), intent(in) :: s
    digit = iachar(s(1:1)) - 48
  end function digit
  subroutine startup()
    character(len=:), allocatable :: f
    integer :: i, j, p
    logical :: ok, auto
    call read_args(); call init_texts()
    call locate_iwad(f)
    call add_file(f, ok); if (.not. ok) call fatal('cannot read '//f)
    call decide_version(f)
    call apply_deh()
    i = parm('-file')
    if (i > 0) then
      if (edition == ED_SHAREWARE) call fatal('You cannot -file with the shareware version. Register!')
      do j = i + 1, nargs
        if (args(j)(1:1) == '-') exit
        call add_file(trim(args(j)), ok); if (.not. ok) call fatal('cannot read '//trim(args(j)))
        files_added = .true.
      end do
    end if
    call init_res(); call init_specials()
    p = 0
    fonth = 7; if (findlump('STCFN033') >= 0) then; block; type(pic_t), pointer :: q; q => getpicn('STCFN033'); fonth = q%h; end block; end if
    nodraw = parm('-nodraw') > 0
    devparm = parm('-devparm') > 0
    respawnparm = parm('-respawn') > 0; fastparm = parm('-fast') > 0; nomonsters = parm('-nomonsters') > 0
    if (parm('-deathmatch') > 0) deathmatch = 1
    if (parm('-altdeath') > 0) deathmatch = 2
    i = parmv('-timer', 1); if (i > 0) timelimit = atoi(trim(args(i+1)))
    if (parm('-avg') > 0) timelimit = 20
    i = parm('-turbo')
    if (i > 0) then
      j = 200; if (i < nargs) j = atoi(trim(args(i+1)))
      j = max(10, min(400, j)); fwdmove = fwdmove*j/100; sidemove = sidemove*j/100
    end if
    i = parmv('-dup', 1); if (i > 0) then; ticdup = atoi(trim(args(i+1))); if (ticdup < 1) call fatal('-dup must be at least 1'); end if
    i = parmv('-maxdemo', 1); if (i > 0) dmax = max(1, atoi(trim(args(i+1))))*1024
    i = parmv('-view', 1); if (i > 0) view = max(0, min(3, atoi(trim(args(i+1)))))
    i = parmv('-screenblocks', 1); if (i > 0) screenblocks = max(3, min(11, atoi(trim(args(i+1)))))
    i = parmv('-detail', 1); if (i > 0) detail = max(0, min(1, atoi(trim(args(i+1)))))
    if (.not. allocated(savedir)) savedir = ''
    i = parmv('-savedir', 1); if (i > 0) savedir = trim(args(i+1))//'/'
    on_local_spawn => localspawn
    ingame = [.true., .false., .false., .false.]; netgame = parm('-solo-net') > 0
    auto = .false.; g_skill = 2; g_episode = 1; g_map = 1
    i = parmv('-skill', 1); if (i > 0) then; g_skill = digit(args(i+1)) - 1; auto = .true.; end if
    i = parmv('-episode', 1); if (i > 0) then; g_episode = digit(args(i+1)); g_map = 1; auto = .true.; end if
    i = parmv('-warp', 1)
    if (i > 0) then
      auto = .true.
      if (edition == ED_DOOM2) then
        g_map = atoi(trim(args(i+1)))
      else
        g_episode = digit(args(i+1)); g_map = 1; if (i + 2 <= nargs) then; if (args(i+2)(1:1) /= '-') g_map = digit(args(i+2)); end if
      end if
    end if
    gskill = 0
    i = parmv('-timedemo', 1); if (i > 0) timingdemo = .true.
    if (i == 0) i = parmv('-playdemo', 1)
    if (i > 0) then
      demoname = trim(args(i+1)); demoisfile = .true.; singledemo = .true.; gaction = GA_PLAYDEMO; return
    end if
    j = parmv('-record', 1)
    i = parmv('-loadgame', 1)
    if (i > 0) then
      loadslot = digit(args(i+1)); gaction = GA_LOADGAME
      if (j > 0) then; gskill = 0; gepisode = 0; gmap = 0; end if
    else if (auto .or. j > 0 .or. netgame) then
      call initnew(g_skill, g_episode, g_map)
    else
      wanttitle = .true.
    end if
    if (j > 0) then
      recname = trim(args(j+1)); if (len(recname) < 4) then; recname = recname//'.lmp'; else if (lower(recname(len(recname)-3:)) /= '.lmp') then; recname = recname//'.lmp'; end if
      call start_record()
    end if
  end subroutine startup
end module m_start
