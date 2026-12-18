!> Game loop interface module: chapter 01 (startup, commands, tics, game flow, title loop, settings), chapter 12
!> (recordings, saved games), chapter 16 parts of both, and the turn-based VARIANT (running/waiting tics, actions).
!> Submodules: g_input.f90 (settings, responder, making commands), g_game.f90 (tic, game flow, title loop, variant),
!> g_demo.f90 (recordings, saved games), g_main.f90 (startup, main loop, picture, quitting).
module m_game
  use iso_fortran_env, only: int8, int16, int32, int64
  use m_defs
  use m_ui, only: event_t
  implicit none
  public

  ! ------------------------------------------------------------------ settings (01 sec. 8), keys as key codes
  integer(int32) :: key_right = 174, key_left = 172, key_up = 173, key_down = 175
  integer(int32) :: key_strafeleft = 44, key_straferight = 46, key_fire = 157, key_use = 32, key_strafe = 184
  integer(int32) :: key_speed = 182, key_pausek = 255, key_spy = 216, key_demo_quit = 113, key_wait = 122
  integer(int32) :: key_weapon(8) = [49, 50, 51, 52, 53, 54, 55, 56]
  integer(int32) :: key_prevweapon = 0, key_nextweapon = 0
  integer(int32) :: use_mouse = 1, mouseb_fire = 0, mouseb_strafe = 1, mouseb_forward = 2, mouseb_speed = 3
  integer(int32) :: mouseb_strafeleft = -1, mouseb_straferight = -1, mouseb_turnleft = -1, mouseb_turnright = -1
  integer(int32) :: mouseb_backward = -1, mouseb_use = -1, mouseb_prevweapon = -1, mouseb_nextweapon = -1
  integer(int32) :: use_joystick = 0, joyb_fire = 0, joyb_strafe = 1, joyb_use = 3, joyb_speed = 2
  integer(int32) :: joyb_strafeleft = -1, joyb_straferight = -1, joyb_prevweapon = -1, joyb_nextweapon = -1
  integer(int32) :: dclick_use = 1
  character(len=:), allocatable :: configfile, extraconfigfile

  ! ------------------------------------------------------------------ input state (01 sec. 2)
  logical :: gamekeydown(0:255) = .false.
  logical :: mousebuttons(0:7) = .false., joybuttons(0:7) = .false.
  integer(int32) :: mousex = 0, mousey = 0, joyxmove = 0, joyymove = 0
  integer(int32) :: turnheld = 0, next_weapon_req = 0
  logical :: sendpause = .false.
  integer(int32) :: dclickstate = 0, dclicktime = 0, dclicks = 0
  integer(int32) :: dclickstate2 = 0, dclicktime2 = 0, dclicks2 = 0
  integer(int32) :: lowres_carry = 0
  logical :: shorttics = .false.
  integer(int32) :: forwardmove(0:1) = [25, 50], sidemove(0:1) = [24, 40]
  integer(int32), parameter :: angleturn_t(0:2) = [640, 1280, 320]
  integer(int32) :: consistancy(0:MAXPLAYERS-1, 0:127) = 0
  logical :: input_ignored = .false.                 ! Doom II file without MAP01 (01 sec. 2.1)

  ! commands made and waiting (01 sec. 3.5)
  integer(int32), parameter :: BACKUPTICS = 16
  type(ticcmd_t) :: localcmds(0:BACKUPTICS-1)
  type(ticcmd_t) :: netcmds(0:MAXPLAYERS-1)
  integer(int32) :: maketic = 0

  ! ------------------------------------------------------------------ title loop (01 sec. 7)
  integer(int32) :: demosequence = -1, pagetic = 0
  character(len=8) :: pagename = 'TITLEPIC'
  logical :: advancedemo = .false.

  ! ------------------------------------------------------------------ recordings (12)
  integer(int8), allocatable :: demobuffer(:)
  integer(int32) :: demo_p = 0, demoend = 0
  character(len=:), allocatable :: demoname, defdemoname
  integer(int64) :: demo_starttime = 0
  logical :: g_quitting = .false.

  ! ------------------------------------------------------------------ variant (VARIANT.md)
  logical :: tb_enabled = .true.        !< FORTDOOM_NOVARIANT=1 switches the variant off (developer check)
  integer(int32) :: tb_debug = 0        !< FORTDOOM_TBDEBUG=1: one line per level tic on stderr
  logical :: tb_lastrun = .false.       !< the last level tic was a running tic
  integer(int32) :: tb_levelevents = 0  !< count of completed levels (debug/test output)

  ! ------------------------------------------------------------------ picture state
  integer(int32) :: borderdrawcount = 0
  logical :: menuactivestate = .false., viewactivestate = .false., inhelpscreensstate = .false.
  integer(int32) :: g_oldgamestate = -1

  interface
    ! ---- g_input.f90
    !> 01 sec. 8: defaults, then the settings file (-config / default.cfg) and -extraconfig
    module subroutine g_load_settings()
    end subroutine g_load_settings
    module subroutine g_save_settings()
    end subroutine g_save_settings
    !> 01 sec. 2.2: one input report (after the menu didn't take it)
    module function g_responder(ev) result(eaten)
      type(event_t), intent(in) :: ev
      logical :: eaten
    end function g_responder
    !> 01 sec. 2.5: make the local player's command
    module subroutine g_buildticcmd(cmd)
      type(ticcmd_t), intent(out) :: cmd
    end subroutine g_buildticcmd
    !> 01 sec. 4.2 step 5: all keys released, movement dropped
    module subroutine g_clearinput()
    end subroutine g_clearinput

    ! ---- g_game.f90
    !> 01 sec. 3.1: one tic
    module subroutine g_ticker()
    end subroutine g_ticker
    module subroutine g_initnew(skill, episode, map)
      integer(int32), intent(in) :: skill, episode, map
    end subroutine g_initnew
    module subroutine g_doloadlevel()
    end subroutine g_doloadlevel
    module subroutine d_starttitle()
    end subroutine d_starttitle
    module subroutine d_pagedrawer()
    end subroutine d_pagedrawer
    !> anchor := angle of player 0's body (VARIANT sec. 3.3)
    module subroutine tb_setanchor()
    end subroutine tb_setanchor

    ! ---- g_demo.f90
    module subroutine g_recorddemo(name)
      character(len=*), intent(in) :: name
    end subroutine g_recorddemo
    module subroutine g_beginrecording()
    end subroutine g_beginrecording
    module subroutine g_deferedplaydemo(name)
      character(len=*), intent(in) :: name
    end subroutine g_deferedplaydemo
    module subroutine g_timedemo(name)
      character(len=*), intent(in) :: name
    end subroutine g_timedemo
    module subroutine g_doplaydemo()
    end subroutine g_doplaydemo
    !> 12 sec. 3.2: next command of player pn from the recording; .false. if the recording ended here
    module function g_readdemoticcmd(cmd) result(ok)
      type(ticcmd_t), intent(inout) :: cmd
      logical :: ok
    end function g_readdemoticcmd
    module subroutine g_writedemoticcmd(cmd)
      type(ticcmd_t), intent(inout) :: cmd
    end subroutine g_writedemoticcmd
    !> end of playback or recording (12 sec. 2/3.3); .true. if a playback ended
    module function g_checkdemostatus() result(ended)
      logical :: ended
    end function g_checkdemostatus
    module subroutine g_dosavegame()
    end subroutine g_dosavegame
    module subroutine g_doloadgame()
    end subroutine g_doloadgame
    !> recording being made is written (quit, fatal error)
    module subroutine g_finishrecording()
    end subroutine g_finishrecording

    ! ---- g_main.f90
    !> whole program after the startup of main.f90 (01 sec. 1.1 steps 3-5, then the main loop)
    module subroutine d_doommain()
    end subroutine d_doommain
    !> leave the program (01 sec. 7.1): settings, recording, window
    module subroutine g_quit(status)
      integer(int32), intent(in) :: status
    end subroutine g_quit
    module function g_time_ms() result(ms)
      integer(int64) :: ms
    end function g_time_ms
  end interface

contains

  !> 8-bit signed value of an integer (commands are stored in 8 / 16 bits, 01 sec. 2.4)
  pure integer(int32) function s8(v)
    integer(int32), intent(in) :: v
    s8 = iand(v, 255)
    if (s8 >= 128) s8 = s8 - 256
  end function s8

  pure integer(int32) function s16(v)
    integer(int32), intent(in) :: v
    s16 = iand(v, 65535)
    if (s16 >= 32768) s16 = s16 - 65536
  end function s16

end module m_game
