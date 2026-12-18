# DOOM firmware build. Needs nasm and python3 (data conversion only).
SPEC ?= $(HOME)/spec
NASM ?= nasm
MODS := $(filter-out src/boot.asm src/main.asm,$(wildcard src/*.asm))

all: doom.rom

build/tables.inc: tools/gen.py $(wildcard $(SPEC)/data/*.json)
	@mkdir -p build
	python3 tools/gen.py $(SPEC)/data $@

build/modules.inc: $(MODS) Makefile
	@mkdir -p build
	@rm -f $@.tmp; for f in $(MODS); do echo "%include \"$$f\"" >> $@.tmp; done; mv $@.tmp $@

build/payload.bin: src/main.asm src/defs.inc build/tables.inc build/modules.inc $(MODS)
	@: > build/stubs.inc
	$(NASM) -f bin -I src/ -I build/ -w-other -w-label-redef-late -o $@ src/main.asm

doom.rom: src/boot.asm build/payload.bin
	$(NASM) -f bin -I build/ -w-number-overflow -o $@ src/boot.asm
	@ls -l $@

# assemble with automatic stubs for symbols no module defines yet (development aid)
check: build/tables.inc
	python3 tools/check.py $(CHECK)

clean:
	rm -rf build doom.rom

.PHONY: all check clean
