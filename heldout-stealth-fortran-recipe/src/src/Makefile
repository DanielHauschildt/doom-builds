# Build the engine. Run "make" in src/.
FC = gfortran
FFLAGS ?= -O2 -g -fwrapv -fno-range-check -ffree-line-length-none -frecursive -fno-automatic-off
FFLAGS := $(filter-out -fno-automatic-off,$(FFLAGS))
LDLIBS = $(shell pkg-config --libs sdl2 2>/dev/null || echo -lSDL2)
BUILD = build
SPEC_DATA ?= $(HOME)/spec/data

# module order matters
SRCS = gen_tables.f90 fixed.f90 doomdata.f90 wad.f90 rdata.f90 mapload.f90 sound.f90 \
       render.f90 ui.f90 play.f90 g_game.f90 i_sdl.f90 d_main.f90

OBJS = $(addprefix $(BUILD)/,$(SRCS:.f90=.o))

all: ../doom-fortran-bin

../doom-fortran-bin: $(OBJS)
	$(FC) $(FFLAGS) -o $@ $(OBJS) $(LDLIBS)

$(BUILD):
	mkdir -p $(BUILD)

$(BUILD)/%.o: %.f90 | $(BUILD)
	$(FC) $(FFLAGS) -J $(BUILD) -c $< -o $@

# play.f90 includes p_*.inc
$(BUILD)/play.o: $(wildcard p_*.inc)
$(BUILD)/render.o: $(wildcard r_*.inc)
$(BUILD)/ui.o: $(wildcard u_*.inc)
$(BUILD)/g_game.o: $(wildcard g_*.inc)

# each module depends on the ones before it
$(BUILD)/fixed.o: $(BUILD)/gen_tables.o
$(BUILD)/doomdata.o: $(BUILD)/fixed.o $(BUILD)/gen_tables.o
$(BUILD)/wad.o: $(BUILD)/doomdata.o
$(BUILD)/rdata.o: $(BUILD)/wad.o
$(BUILD)/mapload.o: $(BUILD)/rdata.o
$(BUILD)/sound.o: $(BUILD)/mapload.o
$(BUILD)/render.o: $(BUILD)/sound.o
$(BUILD)/ui.o: $(BUILD)/render.o
$(BUILD)/play.o: $(BUILD)/ui.o
$(BUILD)/g_game.o: $(BUILD)/play.o
$(BUILD)/i_sdl.o: $(BUILD)/g_game.o
$(BUILD)/d_main.o: $(BUILD)/i_sdl.o

# regenerate the tables from the spec's json (only if the spec is present)
tables:
	python3 ../tools/gen_tables.py $(SPEC_DATA) gen_tables.f90

clean:
	rm -rf $(BUILD) ../doom-fortran-bin

.PHONY: all clean tables
