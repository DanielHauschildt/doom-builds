! User interface: everything drawn besides the 3D view (chapter 10), the view border and the
! screen melt (chapter 09 §14), and the visibility meter of the Stealth variant (VARIANT §6).
!
! Parts, in include files:
!   u_video.inc     flat pictures, font, view border, melt, the order of a picture (UI_Display)
!   u_stbar.inc     status bar, face, palette, visibility meter
!   u_hud.inc       message, chat and map title lines
!   u_automap.inc   automap
!   u_menu.inc      menus, notes, questions, function keys
!   u_inter.inc     intermission
!   u_finale.inc    finale texts, end pictures, cast
module ui
  use iso_fortran_env, only: int8, int64
  use doomdata
  use wad
  use rdata
  use sound
  use render
  implicit none
  private :: b8

  ! ================= public settings / requests =================
  character(len=8) :: pagename = 'TITLEPIC'   ! title page lump shown in GS_DEMOSCREEN (set by the game flow)
  logical :: force_wipe = .false.             ! next picture begins with a melt (level start / load)
  character(len=80) :: chat_macros(0:9) = ' ' ! chatmacro0..9 (filled from the texts by UI_Init)
  integer :: joyb_fire = 0, joyb_use = 3      ! joystick buttons used by the menu

  ! ================= video =================
  integer(int8) :: backscreen(0:63999) = 0_int8   ! border pattern (screens[1])
  integer(int8) :: stbg(0:63999) = 0_int8         ! empty status bar, rows 0..31 (screens[4])
  integer(int8) :: wipe_old(0:63999) = 0_int8, wipe_new(0:63999) = 0_int8
  integer :: melt_y(0:319) = 0
  logical :: melt_running = .false.
  integer :: hu_font(0:62) = -1
  integer :: font_height = 7

  ! state of D_Display
  integer :: oldgamestate = -1
  logical :: fullscreen_prev = .false.
  logical :: menuactivestate = .false., viewactivestate = .false.
  logical :: inhelpscreens = .false., inhelpscreensstate = .false.
  integer :: borderdrawcount = 0

  ! ================= status bar =================
  integer :: lu_tallnum(0:9), lu_tallpercent, lu_shortnum(0:9), lu_minus = -1
  integer :: lu_arms(0:5, 0:1), lu_faces(0:41), lu_keys(0:5)
  integer :: lu_sbar = -1, lu_sbarl = -1, lu_sbarr = -1, lu_faceback = -1, lu_armsbg = -1
  integer :: st_startplayer = 0
  logical :: st_firsttime = .true., st_statusbaron = .true.
  logical :: st_armson = .true., st_fragson = .false., st_notdeathmatch = .true.
  integer :: st_palette = -1
  integer :: st_oldhealth = -1
  integer :: st_faceindex = 0, st_facecount = 0, st_priority = 0, st_lastattackdown = -1
  integer :: st_randomnumber = 0
  integer :: st_painlast = 0, st_painhealth = -1
  logical :: oldweaponsowned(0:8) = .false.
  integer :: keyboxes(0:2) = -1
  integer :: st_fragscount = 0
  integer :: w_arms_old(0:5) = -1, w_face_old = -1, w_keys_old(0:2) = -1
  logical :: w_armsbg_old = .false.
  integer :: st_clock = 0

  ! ================= messages and chat =================
  integer, parameter :: HU_MAXLINE = 80
  type textline_t
    character(len=HU_MAXLINE) :: s = ' '
    integer :: n = 0
  end type
  type(textline_t) :: w_message, w_chat, w_title, w_inputbuffer(0:3)
  logical :: message_on = .false., message_protected = .false., message_priority = .false.
  integer :: message_counter = 0
  logical :: chat_on = .false.
  integer :: chat_dest(0:3) = 0
  integer :: chatchars(0:127) = 0, chat_head = 0, chat_tail = 0
  logical :: shiftdown = .false., altdown = .false.
  integer :: num_nobrainers = 0
  logical :: headsupactive = .false.

  ! ================= automap =================
  integer :: am_m_x = 0, am_m_y = 0, am_m_w = 0, am_m_h = 0, am_m_x2 = 0, am_m_y2 = 0
  integer :: am_old_x = 0, am_old_y = 0, am_old_w = 0, am_old_h = 0
  integer :: am_min_x = 0, am_min_y = 0, am_max_x = 0, am_max_y = 0
  integer :: am_scale_mtof = 0, am_scale_ftom = 0, am_min_scale = 0, am_max_scale = 344064
  integer :: am_mtof_zoommul = 65536, am_ftom_zoommul = 65536
  integer :: am_paninc_x = 0, am_paninc_y = 0
  integer :: am_oldloc_x = MAXINT, am_oldloc_y = 0
  logical :: am_follow = .true., am_grid = .false., am_bigstate = .false.
  integer :: am_cheating = 0, am_cheatpos = 0
  logical :: am_stopped = .true.
  integer :: am_lastlevel = -1, am_lastepisode = -1
  integer :: am_markx(0:9) = -1, am_marky(0:9) = 0, am_marknum = 0
  integer :: am_plr = 0
  integer :: am_clock = 0
  integer :: lu_ammnum(0:9) = -1

  ! ================= menus =================
  integer, parameter :: MN_MAIN = 1, MN_EPI = 2, MN_NEW = 3, MN_OPT = 4, MN_SND = 5, MN_LOAD = 6, &
       MN_SAVE = 7, MN_READ1 = 8, MN_READ2 = 9, NUMMENUS = 9
  integer :: mn_numitems(NUMMENUS) = 0, mn_x(NUMMENUS) = 0, mn_y(NUMMENUS) = 0, mn_prev(NUMMENUS) = 0
  integer :: mn_laston(NUMMENUS) = 0
  character(len=8) :: it_name(0:7, NUMMENUS) = ' '
  integer :: it_status(0:7, NUMMENUS) = 0, it_key(0:7, NUMMENUS) = 0
  integer :: currentmenu = MN_MAIN, itemon = 0
  integer :: whichskull = 0, skullanimcounter = 10
  logical :: msg_active = .false., msg_needsinput = .false., msg_lastmenuactive = .false.
  character(len=:), allocatable :: msg_string
  integer :: msg_routine = 0
  integer, parameter :: MR_NONE = 0, MR_NIGHTMARE = 1, MR_ENDGAME = 2, MR_QUIT = 3, MR_QSAVE = 4, MR_QLOAD = 5
  integer :: menu_epi = 0
  character(len=24) :: savegamestrings(0:5) = ' '
  logical :: savestringenter = .false.
  integer :: saveslot = 0, savecharindex = 0
  character(len=24) :: saveoldstring = ' '
  integer :: menu_time = 0, mousewait = 0
  integer :: menu_mousex = 0, menu_mousey = 0

  ! ================= intermission =================
  integer, parameter :: WI_STATCOUNT = 0, WI_SHOWNEXTLOC = 1, WI_NOSTATE = 2
  integer :: wi_state = WI_STATCOUNT
  integer :: wi_accel = 0, wi_cnt = 0, wi_bcnt = 0
  integer :: wi_me = 0, wi_epsd = 0
  integer :: wi_maxkills = 1, wi_maxitems = 1, wi_maxsecret = 1
  integer :: sp_state = 1, ng_state = 1, dm_state = 1, cnt_pause = 0
  integer :: cnt_kills(0:3) = 0, cnt_items(0:3) = 0, cnt_secret(0:3) = 0, cnt_frags(0:3) = 0
  integer :: cnt_time = 0, cnt_par = 0
  integer :: dm_frags(0:3, 0:3) = 0, dm_totals(0:3) = 0
  integer :: wi_dofrags = 0
  logical :: snl_pointeron = .false.
  ! animations
  integer :: an_n(0:2) = [10, 9, 6]
  integer :: an_type(0:9, 0:2) = 0, an_period(0:9, 0:2) = 0, an_nanims(0:9, 0:2) = 0
  integer :: an_x(0:9, 0:2) = 0, an_y(0:9, 0:2) = 0, an_data1(0:9, 0:2) = 0
  integer :: an_ctr(0:9, 0:2) = -1, an_nexttic(0:9, 0:2) = 0
  integer :: an_lump(0:2, 0:9, 0:2) = -1

  ! ================= finale =================
  integer :: finalestage = 0, finalecount = 0
  character(len=8) :: finaleflat = 'F_SKY1'
  integer :: finaletext = TXT_FINALE_MAP06
  integer :: castnum = 0, caststate = 0, casttics = 0, castframes = 0, castonmelee = 0
  logical :: castdeath = .false., castattacking = .false.
  integer :: f_laststage = 0

contains

  include 'u_video.inc'
  include 'u_stbar.inc'
  include 'u_hud.inc'
  include 'u_automap.inc'
  include 'u_menu.inc'
  include 'u_inter.inc'
  include 'u_finale.inc'

  ! color number as a byte
  pure elemental integer(int8) function b8(c)
    integer, intent(in) :: c
    b8 = int(wrap8(c), int8)
  end function

end module ui
