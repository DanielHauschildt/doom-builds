# Build the Verilator simulation of the Hellcore circuit.  GPLv2.
VERILATOR ?= verilator
TIC_CYCLES ?= 40000
RTL := $(wildcard rtl/*.v)
VHDR := $(wildcard rtl/*.vh) gen/defs.vh
SDL_CFLAGS := $(shell sdl2-config --cflags)
SDL_LIBS := $(shell sdl2-config --libs)

# SIM=name builds build/name with its own object directory (parallel builds)
SIM ?= hellcore
all: build/$(SIM)

gen/defs.vh: tools/json2mem.py
	python3 tools/json2mem.py $(HOME)/spec/data gen

build/$(SIM): $(RTL) $(VHDR) sim/main.cpp
	mkdir -p build/obj_$(SIM)
	$(VERILATOR) --cc --exe --build -j 16 -O3 --x-assign fast --x-initial fast --noassert \
	  -Wno-WIDTH -Wno-CASEINCOMPLETE -Wno-UNUSEDSIGNAL -Wno-UNUSEDPARAM -Wno-BLKSEQ \
	  -Irtl -Igen --top-module hellcore -GTIC_CYCLES=$(TIC_CYCLES) \
	  -CFLAGS "-O2 $(SDL_CFLAGS) -I$(CURDIR)/model" -LDFLAGS "$(SDL_LIBS)" \
	  --Mdir build/obj_$(SIM) $(RTL) sim/main.cpp -o ../$(SIM)

# Synthesis form of the engine: preprocessed, main case nested in groups of 64 states (tools/nestcase.py).
# Equivalent to rtl/engine.v; Yosys' proc pass is far faster on it.  build/hellcore_syn simulates exactly this file.
build/engine_syn.v: $(RTL) $(VHDR) tools/nestcase.py
	$(VERILATOR) -E -P -DSYNTHESIS -Irtl -Igen rtl/engine.v > build/engine_pp.v
	python3 tools/nestcase.py build/engine_pp.v > $@

RTL_SYN := build/engine_syn.v $(filter-out rtl/engine.v,$(RTL))
build/hellcore_syn: $(RTL_SYN) sim/main.cpp
	$(VERILATOR) --cc --exe --build -j 16 -O3 --x-assign fast --x-initial fast --noassert \
	  -Wno-WIDTH -Wno-CASEINCOMPLETE -Wno-UNUSEDSIGNAL -Wno-UNUSEDPARAM -Wno-BLKSEQ \
	  -Irtl -Igen --top-module hellcore -GTIC_CYCLES=$(TIC_CYCLES) \
	  -CFLAGS "-O2 $(SDL_CFLAGS) -I$(CURDIR)/model" -LDFLAGS "$(SDL_LIBS)" \
	  --Mdir build/obj_syn $(RTL_SYN) sim/main.cpp -o ../hellcore_syn

clean:
	rm -rf build
