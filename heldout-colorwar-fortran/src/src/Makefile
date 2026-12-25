# Builds the game: make. Needs gfortran and the SDL2 library (only the window uses it).
FC = gfortran
FFLAGS = -O2 -g -ffree-line-length-none -fno-range-check -fwrapv -frecursive -fimplicit-none
SRC = m_tab.f90 m_base.f90 m_wad.f90 m_deh.f90 m_res.f90 m_world.f90 m_snd.f90 sim.f90 m_hash.f90 m_ctl.f90 m_draw.f90 m_know.f90 m_look.f90 m_scene.f90 m_inter.f90 m_ui.f90 \
 m_menu.f90 m_save.f90 m_game.f90 m_view0.f90 m_view1.f90 m_view2.f90 m_pic.f90 m_start.f90 m_sdl.f90 m_cfg.f90 main.f90
OBJ = $(SRC:.f90=.o)
LIBS = $(shell sdl2-config --libs 2>/dev/null || echo -lSDL2)
all: doom
doom: $(OBJ)
	$(FC) $(FFLAGS) -o $@ $(OBJ) $(LIBS)
%.o: %.f90
	$(FC) $(FFLAGS) -c $< -o $@
m_base.o: m_tab.o
m_wad.o: m_base.o
m_deh.o m_res.o: m_wad.o
m_world.o: m_base.o
m_snd.o: m_world.o m_wad.o
sim.o: m_world.o m_res.o m_snd.o $(wildcard p_*.inc)
m_hash.o m_ctl.o m_know.o: m_world.o
m_draw.o: m_res.o
m_inter.o m_ui.o: sim.o m_draw.o m_ctl.o m_deh.o m_know.o
m_menu.o: m_ui.o
m_save.o: sim.o m_ctl.o
m_look.o: m_res.o m_world.o
m_scene.o: m_look.o m_ctl.o
m_game.o: m_menu.o m_inter.o m_save.o m_know.o m_scene.o
m_view0.o: m_look.o m_ctl.o m_draw.o
m_view1.o: m_scene.o sim.o
m_view2.o: m_scene.o m_know.o m_game.o
m_pic.o: m_view0.o m_view1.o m_view2.o
m_start.o: m_game.o m_hash.o m_pic.o
m_cfg.o: m_game.o
main.o: m_start.o m_pic.o m_sdl.o m_cfg.o
clean:
	rm -f *.o *.mod doom
