FC = gfortran
FFLAGS ?= -O2 -g -fwrapv -ffree-line-length-none -fno-range-check
LIBS = -lSDL2

CORE = gen_tables.o m_fixed.o m_defs.o m_wad.o m_info.o m_sound.o p_sim.o v_video.o am_map.o g_game.o
UI = r_render.o ui.o m_menu.o m_config.o
MAIN = d_main.o
PLATFORM ?= i_sdl.o

all: doom-fortran

doom-fortran: $(CORE) $(UI) $(MAIN) $(PLATFORM)
	$(FC) $(FFLAGS) -o $@ $^ $(LIBS)

p_sim.o: p_sim.f90 p_tick.inc p_maputl.inc p_map.inc p_mobj.inc p_enemy.inc p_pspr.inc p_inter.inc p_user.inc p_spec.inc p_setup.inc
g_game.o: g_game.f90 g_saveg.inc

m_fixed.o: gen_tables.o
m_defs.o: m_fixed.o
m_wad.o: m_defs.o
m_info.o: gen_tables.o
m_sound.o: m_defs.o m_wad.o
p_sim.o: m_sound.o m_info.o
g_game.o: p_sim.o am_map.o
am_map.o: p_sim.o v_video.o
m_menu.o: ui.o am_map.o
m_config.o: m_menu.o d_main.o
d_main.o: g_game.o
v_video.o: m_wad.o m_defs.o
r_render.o: v_video.o p_sim.o
ui.o: r_render.o g_game.o am_map.o

%.o: %.f90
	$(FC) $(FFLAGS) -c $<

clean:
	rm -f *.o *.mod doom-fortran
i_null.o: d_main.o ui.o
i_sdl.o: d_main.o ui.o m_menu.o
