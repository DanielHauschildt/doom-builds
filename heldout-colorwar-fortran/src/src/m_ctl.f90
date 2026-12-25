! Settings and requests that the menu, the window and the game share (chapter 01 §8).
module m_ctl
  use m_world
  implicit none
  public
  integer :: view = 1                                      ! 0 first person, 1 third person, 2 isometric, 3 from above
  integer :: zoom = 1                                      ! 0 one half, 1 normal, 2 one and a half
  integer :: screenblocks = 9, detail = 0, mousesens = 5, showmsg = 1, usegamma = 0
  logical :: sizechanged = .true.                          ! the view size or the detail is to be set anew
  integer :: g_skill = 2, g_episode = 1, g_map = 1         ! for a new game
  integer :: saveslot = 0, loadslot = 0
  logical :: sendsave = .false., sendpause = .false.
  character(len=24) :: savedesc = ''
  logical :: quitting = .false., usergame = .false., singledemo = .false., timingdemo = .false., devparm = .false.
  logical :: wantmelt = .false.                            ! the next picture begins with a melt
  logical :: musicchange = .false.
  integer :: music = 0
  character(len=:), allocatable :: savedir
  integer :: titlestep = -1
  logical :: wanttitle = .false.
  logical :: cleanmessage = .false.                        ! the waiting message has priority
  logical :: viewactive = .true.                           ! chapter 10 §0.5: false is the mark "automap hides the view"
  logical :: menuactive = .false.
  integer :: pick(0:639, 0:335) = 0                        ! the object on each pixel of the level, for aiming
  real(real64) :: cenx = 0, ceny = 0, cenz = 0             ! the center of the picture in views 2 and 3, in units
  logical :: levelstarted = .false.                        ! for the camera
  integer :: pars(9, 3), cpars(32)
  data pars / 30, 75, 120, 90, 165, 180, 180, 30, 165, 90, 90, 90, 120, 90, 360, 240, 30, 170, 90, 45, 90, 150, 90, 90, 165, 30, 135 /
  data cpars / 30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, &
    240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30 /
end module m_ctl
