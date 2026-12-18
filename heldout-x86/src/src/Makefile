# Build $(B)/doom.img:  make            (freedoom2.wad, build-freedoom2/doom.img)
#                       make WAD=freedoom1 (build-freedoom1/doom.img)
WAD ?= freedoom2
SPEC ?= $(HOME)/spec
IWAD := $(SPEC)/iwads/$(WAD).wad
B ?= build-$(WAD)
IMG ?= $(B)/doom.img
MAIN ?= main.asm

ASMSRC := $(shell find . -name '*.asm' -o -name '*.inc' | grep -v '^./boot' | grep -v '^./build')

all: $(IMG)

$(B)/gen.stamp: tools/mkdata.py $(wildcard $(SPEC)/data/*.json) $(IWAD)
	@mkdir -p $(B)/gen
	python3 tools/mkdata.py $(SPEC)/data $(IWAD) $(B)/gen
	echo $(WAD) > $@

$(B)/mbr.bin: boot/mbr.asm
	@mkdir -p $(B)
	nasm -f bin -o $@ $<

$(B)/stage2.bin: boot/stage2.asm
	@mkdir -p $(B)
	nasm -f bin -o $@ $<

$(B)/kernel.bin: $(ASMSRC) $(B)/gen.stamp
	nasm -f bin -w-other $(NASMFLAGS) -I. -I$(B)/ -o $@ -l $(B)/kernel.lst -Dmapfile=$(B)/kernel.map $(MAIN)

$(IMG): $(B)/mbr.bin $(B)/stage2.bin $(B)/kernel.bin
	python3 tools/mkimage.py $(B)/mbr.bin $(B)/stage2.bin $(B)/kernel.bin $(IWAD) $@

clean:
	rm -rf $(B) doom.img

.PHONY: all clean
