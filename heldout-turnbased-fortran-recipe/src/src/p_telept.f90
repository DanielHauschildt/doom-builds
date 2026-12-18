! Chapter 08 sec. 9: teleport (chapter 16 sec. 16.5.15 for Final Doom).
submodule (m_play) p_telept
  use m_sound
  implicit none
contains

  module procedure ev_teleport
    integer(int32) :: i, t, m, oldx, oldy, oldz, fog, an, pn
    rtn = 0
    if (iand(mobjs(thing)%flags, MF_MISSILE) /= 0) return
    if (side == 1) return
    do i = 0, numsectors - 1
      if (sectors(i)%tag /= lines(ld)%tag) cycle
      t = 0
      do
        t = th_next_mobj(t)
        if (t == 0) exit
        m = th_ref(t)
        if (mobjs(m)%type /= MT_TELEPORT_DESTINATION) cycle
        if (subsectors(mobjs(m)%subsector)%sector /= i) cycle
        oldx = mobjs(thing)%x
        oldy = mobjs(thing)%y
        oldz = mobjs(thing)%z
        if (.not. p_teleportmove(thing, mobjs(m)%x, mobjs(m)%y)) return
        if (gameversion /= GV_FINAL) mobjs(thing)%z = mobjs(thing)%floorz
        if (mobjs(thing)%player /= 0) then
          pn = mobjs(thing)%player - 1
          players(pn)%viewz = mobjs(thing)%z + players(pn)%viewheight
        end if
        fog = p_spawnmobj(oldx, oldy, oldz, MT_TELEPORT_FOG)
        call s_startsound(fog, SFX_TELEPT)
        an = fineidx(mobjs(m)%angle)
        fog = p_spawnmobj(mobjs(m)%x + 20 * finecosine(an), mobjs(m)%y + 20 * finesine(an), mobjs(thing)%z, &
                          MT_TELEPORT_FOG)
        call s_startsound(fog, SFX_TELEPT)
        if (mobjs(thing)%player /= 0) mobjs(thing)%reactiontime = 18
        mobjs(thing)%angle = mobjs(m)%angle
        mobjs(thing)%momx = 0
        mobjs(thing)%momy = 0
        mobjs(thing)%momz = 0
        rtn = 1
        return
      end do
    end do
  end procedure ev_teleport

end submodule p_telept
