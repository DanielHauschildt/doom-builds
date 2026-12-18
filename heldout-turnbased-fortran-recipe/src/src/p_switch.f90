! Chapter 08 sec. 10: switches (texture change, returning switches and their sound positions); decisions 10, 29.
! The switch list itself (decision 10) is built by m_data (d_init_switchlist). Returning is done in p_updatespecials.
submodule (m_play) p_switch
  use m_sound
  implicit none
contains

  module procedure p_changeswitchtexture
    integer(int32) :: sd, textop, texmid, texbot, i, other
    if (.not. useagain) lines(ld)%special = 0
    sd = lines(ld)%sidenum(0)
    textop = sides(sd)%toptexture
    texmid = sides(sd)%midtexture
    texbot = sides(sd)%bottomtexture
    do i = 1, 2 * numswitches
      other = switchlist(ieor(i - 1, 1) + 1)
      if (switchlist(i) == textop) then
        call use_sound()
        sides(sd)%toptexture = other
        if (useagain) call p_startbutton(ld, SW_TOP, switchlist(i), BUTTONTIME)
        return
      else if (switchlist(i) == texmid) then
        call use_sound()
        sides(sd)%midtexture = other
        if (useagain) call p_startbutton(ld, SW_MIDDLE, switchlist(i), BUTTONTIME)
        return
      else if (switchlist(i) == texbot) then
        call use_sound()
        sides(sd)%bottomtexture = other
        if (useagain) call p_startbutton(ld, SW_BOTTOM, switchlist(i), BUTTONTIME)
        return
      end if
    end do
  contains
    !> 08 sec. 10: the sound comes from the sector stored in the FIRST place (no position if it is free)
    subroutine use_sound()
      if (buttonlist(1)%btimer /= 0 .and. buttonlist(1)%soundsector >= 0) then
        call s_startsound_sector(buttonlist(1)%soundsector, SFX_SWTCHN)
      else
        call s_startsound(0, SFX_SWTCHN)
      end if
    end subroutine use_sound
  end procedure p_changeswitchtexture

  module procedure p_startbutton
    integer(int32) :: i
    do i = 1, MAXBUTTONS
      if (buttonlist(i)%btimer /= 0 .and. buttonlist(i)%line == ld) return
    end do
    do i = 1, MAXBUTTONS
      if (buttonlist(i)%btimer == 0) then
        buttonlist(i)%line = ld
        buttonlist(i)%where = where
        buttonlist(i)%btexture = texture
        buttonlist(i)%btimer = time
        buttonlist(i)%soundsector = lines(ld)%frontsector
        return
      end if
    end do
    call i_error('P_StartButton: no button slots left!')
  end procedure p_startbutton

end submodule p_switch
