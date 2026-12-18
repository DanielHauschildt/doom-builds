!> Sound interface (chapter 11). Implemented in submodule s_sound.f90 (sound agent).
!> Playsim/UI call these; they never influence the game state (except display draws, 11 §3.1).
module m_sound
  use iso_fortran_env, only: int32
  implicit none
  !> settings (01 sec. 8.2): number of channels (1..64, 8) and pitch variation (off; decision 13)
  integer(int32) :: snd_channels = 8
  logical :: snd_pitchshift = .false.
  interface
    !> initialise sound (after the WAD is loaded): reads -nosound/-nosfx/-nomusic, opens the audio device, loads GENMIDI
    module subroutine s_init()
    end subroutine
    module subroutine s_shutdown()
    end subroutine
    !> once per displayed frame: mix the playing sounds and music and queue them to the audio device (keeps about 100 ms)
    module subroutine s_mix_and_queue()
    end subroutine
    !> mix nframes of stereo (interleaved L,R) into out(1:2*nframes) without a device (tests, WAV writing)
    module subroutine s_mix_render(out, nframes)
      use iso_fortran_env, only: int16
      integer(int16), intent(out) :: out(:)
      integer(int32), intent(in) :: nframes
    end subroutine
    !> number of channels in use (tests)
    module function s_channels_busy() result(n)
      integer(int32) :: n
    end function
    !> flags (tests): turn sfx / music output off or on
    module subroutine s_set_enabled(sfx, music)
      logical, intent(in) :: sfx, music
    end subroutine
    !> 11 §3: start sound sfx (sfxinfo number) from object mo (mobj id; 0 = no origin: full volume, centered)
    module subroutine s_startsound(mo, sfx)
      integer(int32), intent(in) :: mo, sfx
    end subroutine
    !> 11 §3: start a sound whose origin is the sound spot of sector sec (0-based sector number, 03 §2.8 soundorg)
    module subroutine s_startsound_sector(sec, sfx)
      integer(int32), intent(in) :: sec, sfx
    end subroutine
    !> start a sound at a fixed point x,y (e.g. decision 29: switch returning sound from about 0,0)
    module subroutine s_startsound_xy(x, y, sfx)
      integer(int32), intent(in) :: x, y, sfx
    end subroutine
    !> 11: stop the sounds of object mo (e.g. when removed)
    module subroutine s_stopsound(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    !> 11 §5: change music (music number of music.json), looping
    module subroutine s_changemusic(mus, looping)
      integer(int32), intent(in) :: mus
      logical, intent(in) :: looping
    end subroutine
    !> 11: level start: stop all sounds (level-start step), choose level music
    module subroutine s_start_level()
    end subroutine
    !> 11 §4: once per group of tics: update volume/direction of playing sounds for the listener
    module subroutine s_updatesounds(listener_mo)
      integer(int32), intent(in) :: listener_mo
    end subroutine
    module subroutine s_pausesound()
    end subroutine
    module subroutine s_resumesound()
    end subroutine
  end interface
end module m_sound
