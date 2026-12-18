! Fortdoom main program. Startup order of 01 sec. 1.1 steps 1-3 (game file, edition/version, patch, added files,
! picture data). The game loop (m_game, d_doommain) takes over after that. Test mode:
!   -testload : load every map of the game files, print counts, exit 0
program fortdoom
  use iso_fortran_env, only: int32
  use m_defs
  use m_wad
  use m_data
  use m_deh
  use m_argv
  use m_play
  use m_game
  implicit none
  character(len=:), allocatable :: iwad, w
  integer(int32) :: p, i
  logical :: ok

  call m_init_args()
  call init_texts()
  call g_load_settings()
  nodeh = m_checkparm('-nodeh') > 0
  nocheats = m_checkparm('-nocheats') > 0

  iwad = m_find_iwad(m_arg_after('-iwad'))
  iwadfile = iwad
  if (.not. w_addfile(iwad)) call i_error('Could not open the game file ' // iwad)
  call d_identify(iwad, m_arg_after('-gameversion'), m_arg_after('-pack'))
  call d_apply_version_patches(iwad)

  ! added files (01 sec. 1.4)
  p = m_checkparm('-file')
  if (p > 0) then
    do i = p + 1, myargc - 1
      w = myargv(i)
      if (w(1:1) == '-') exit
      modifiedgame = .true.
      ok = w_addfile(w)
    end do
  end if

  call d_check_added_files()
  call d_init_data()

  if (m_checkparm('-testload') > 0) then
    call test_load_all()
    stop
  end if

  call d_doommain()

contains

  subroutine test_load_all()
    integer(int32) :: l, e, m, nmaps, resolved, s
    character(len=8) :: nm
    write (*, '(a)') 'game file: ' // iwad
    write (*, '(a,i0,a,i0,a,a)') 'game ', gamemission, ' edition ', gamemode, ' version ', version_name(gameversion)
    write (*, '(a,i0,a,i0,a,i0,a,i0)') 'lumps ', numlumps, ' textures ', numtextures, ' flats ', numflats, &
      ' sprite lumps ', numspritelumps
    write (*, '(a,i0,a,i0)') 'animations ', numanims, ' switch pairs ', numswitches
    write (*, '(a,i0,a,i0,a,i0)') 'state 47 tics ', states(47)%tics, ' state 185 frame ', states(185)%frame, &
      ' fist ammo ', weaponinfo(WP_FIST)%ammo
    write (*, '(a)') 'text GOTARMOR: ' // get_text(TXT_PICKUP_GREEN_ARMOR)
    write (*, '(a)') 'cheat noclip1: ' // trim(cheat_codes(CHT_NOCLIP)) // ' noclip2: ' // trim(cheat_codes(CHT_COMMERCIAL_NOCLIP))
    playeringame = .false.
    playeringame(0) = .true.
    nmaps = 0
    do l = 0, numlumps - 1
      nm = lumpinfo(l)%name
      e = 0; m = 0
      if (gamemode == GM_COMMERCIAL) then
        if (nm(1:3) == 'MAP' .and. is_digit(nm(4:4)) .and. is_digit(nm(5:5)) .and. nm(6:6) == ' ') then
          e = 1
          m = (iachar(nm(4:4)) - 48) * 10 + iachar(nm(5:5)) - 48
        end if
      else
        if (nm(1:1) == 'E' .and. is_digit(nm(2:2)) .and. nm(3:3) == 'M' .and. is_digit(nm(4:4)) .and. nm(5:5) == ' ') then
          e = iachar(nm(2:2)) - 48
          m = iachar(nm(4:4)) - 48
        end if
      end if
      if (m == 0) cycle
      if (w_checknumforname(nm) /= l) cycle
      gameepisode = e
      gamemap = m
      call p_setuplevel(e, m)
      resolved = 0
      do s = 0, numsides - 1
        if (sides(s)%toptexture > 0) resolved = resolved + 1
        if (sides(s)%midtexture > 0) resolved = resolved + 1
        if (sides(s)%bottomtexture > 0) resolved = resolved + 1
      end do
      nmaps = nmaps + 1
      write (*, '(a8,a,i5,a,i5,a,i5,a,i5,a,i5,a,i5,a,i5,a,i6,a,i6,a,i4,a,i4)') nm, ' things', nummapthings, &
        ' lines', numlines, ' sides', numsides, ' sectors', numsectors, ' segs', numsegs, ' ssectors', numsubsectors, &
        ' nodes', numnodes, ' linebuf', totallinebuffer, ' textures', resolved, ' bmap', bmapwidth, 'x', bmapheight
    end do
    write (*, '(a,i0)') 'maps loaded: ', nmaps
  end subroutine test_load_all

  logical function is_digit(c)
    character, intent(in) :: c
    is_digit = c >= '0' .and. c <= '9'
  end function is_digit

end program fortdoom
