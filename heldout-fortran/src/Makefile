# DOOM engine in Fortran. "make" builds ./doom-fortran
FC      = gfortran
PYTHON  = python3
SPEC   ?= /home/doombuild9/spec
FFLAGS ?= -O2
FLAGS   = $(FFLAGS) -g -std=f2018 -fwrapv -fno-range-check -frecursive -ffree-line-length-none -Ibuild -Isrc
SDLLIB ?= $(firstword $(wildcard /usr/lib/x86_64-linux-gnu/libSDL2.so /usr/lib/x86_64-linux-gnu/libSDL2-2.0.so.0 \
          /usr/lib/aarch64-linux-gnu/libSDL2.so /usr/lib64/libSDL2.so /usr/lib/libSDL2.so /usr/local/lib/libSDL2.so))
MODS    = m_tables m_strings m_base m_wad m_state m_rdata m_deh m_sound m_video m_ui m_am m_inter m_play m_hash m_render \
          m_display m_menu m_args
OBJS    = $(MODS:%=build/%.o)

# bin/doom          every command line option, no library besides libgfortran
# bin/doom-sdl      the same program with the SDL2 window (only when SDL2 is installed)
# ./doom-fortran    launcher that picks one of them
all: bin/doom $(if $(SDLLIB),bin/doom-sdl)

bin/doom: $(OBJS) src/m_nowindow.f90 src/main.f90
	mkdir -p bin build/nowin
	$(FC) $(FLAGS) -Jbuild/nowin -Ibuild/nowin -c -o build/nowin/m_window.o src/m_nowindow.f90
	$(FC) $(FLAGS) -Jbuild/nowin -Ibuild/nowin -c -o build/nowin/main.o src/main.f90
	$(FC) $(FFLAGS) -static-libgfortran -static-libgcc -o $@ $(OBJS) build/nowin/m_window.o build/nowin/main.o
bin/doom-sdl: $(OBJS) src/m_window.f90 src/main.f90
	mkdir -p bin build/win
	$(FC) $(FLAGS) -Jbuild/win -Ibuild/win -c -o build/win/m_window.o src/m_window.f90
	$(FC) $(FLAGS) -Jbuild/win -Ibuild/win -c -o build/win/main.o src/main.f90
	$(FC) $(FFLAGS) -static-libgfortran -static-libgcc -o $@ $(OBJS) build/win/m_window.o build/win/main.o $(SDLLIB)

# every module depends on all modules before it in MODS (simple and always right)
define RULE
build/$(1).o: src/$(1).f90 $(2) | build
	$(FC) $(FLAGS) -Jbuild -c -o $$@ $$<
endef
prev :=
$(foreach m,$(MODS),$(eval $(call RULE,$(m),$(prev)))$(eval prev := build/$(m).o))
build/m_play.o: $(wildcard src/*.inc)

src/m_tables.f90:
	$(PYTHON) tools/gen_tables.py $(SPEC)/data $@
build:
	mkdir -p build
clean:
	rm -rf build bin
.PHONY: all clean
