# Builds the game. Run `make` here or in the folder above.
FC = gfortran
FFLAGS = -O2 -Wall -Wno-maybe-uninitialized -Wno-unused-function -fwrapv -frecursive -ffree-line-length-none
B = build
# The window needs SDL2. Without it, the game still runs its checks.
SDL := $(shell (sdl2-config --libs || pkg-config --libs sdl2) 2>/dev/null)
ifneq ($(SDL),)
WINDOW = window_sdl
else
WINDOW = window_none
endif
MODS = tables util wad state sound texdata playsim video intermission dehacked finale statusbar hud saveg cheat automap menu \
  statehash game render display $(WINDOW) main
OBJS = $(MODS:%=$(B)/%.o)

all: doom-fortran-bin

doom-fortran-bin: $(OBJS)
	$(FC) -O2 -o $@ $(OBJS) $(SDL)

tables.f90: ../tools/gen_tables.py
	@test -f $@ && touch $@ || echo "tables.f90 is missing; run tools/gen_tables.py with the spec's data folder"

$(B)/%.o: %.f90 | $(B)
	$(FC) $(FFLAGS) -J$(B) -I$(B) -c $< -o $@

$(B):
	mkdir -p $(B)

# every module is compiled after the ones before it
define after
$(B)/$(1).o: $(2)
endef
PREV :=
$(foreach m,$(MODS),$(eval $(call after,$(m),$(PREV)))$(eval PREV := $(B)/$(m).o))
$(B)/playsim.o: $(wildcard *.inc)

clean:
	rm -rf $(B) doom-fortran-bin

.PHONY: all clean
