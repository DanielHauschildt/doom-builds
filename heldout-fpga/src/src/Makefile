# Build: make            -> build/obj/Vfreedoom_top (simulator)
#        make synth      -> Yosys generic synthesis report (build/synth.log)
SPEC  ?= $(HOME)/spec
B     := ../build
RTL   := rtl/top.v rtl/engine.v
INCS  := $(wildcard rtl/inc/*.vh)
VEXTRA ?=
VFLAGS := $(VEXTRA) -Wno-fatal -Wno-WIDTH -Wno-CASEINCOMPLETE -Wno-UNUSED -Wno-BLKSEQ -Wno-UNOPTFLAT --x-assign fast --x-initial fast \
          -O3 -Irtl/inc -I$(B) --top-module freedoom_top -CFLAGS "-O2 -std=c++17" -LDFLAGS "-lSDL2"

all: $(B)/obj/Vfreedoom_top $(B)/tables.bin $(B)/random.hex

$(B)/tables.bin $(B)/ids.vh $(B)/random.hex: tools/mkimage.py
	mkdir -p $(B)
	python3 tools/mkimage.py $(SPEC)/data $(B)

$(B)/obj/Vfreedoom_top: $(RTL) $(INCS) sim/main.cpp $(B)/ids.vh
	verilator --cc --exe --build -j 32 $(VFLAGS) --Mdir $(B)/obj $(RTL) sim/main.cpp -o Vfreedoom_top

synth: $(B)/ids.vh
	cd $(B) && yosys -q -l synth.log -p "read_verilog -DSYNTHESIS -I../src/rtl/inc -I. ../src/rtl/top.v ../src/rtl/engine.v; synth -top freedoom_top -flatten; stat" > /dev/null

.PHONY: all synth
