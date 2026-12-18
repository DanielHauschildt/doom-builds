# DOOM for the bare RISC-V QEMU "virt" machine, written in RISC-V assembly.
SPEC   ?= $(HOME)/spec
WAD    ?= $(SPEC)/iwads/freedoom1.wad
AS      = riscv64-unknown-elf-as
LD      = riscv64-unknown-elf-ld
ASFLAGS = -march=rv64gc -mabi=lp64 -I . -I build
SRCS    = $(wildcard *.s)
OBJS    = $(patsubst %.s,build/%.o,$(SRCS)) build/tables.o

all: build/doom.elf

build/wadname: FORCE
	mkdir -p build
	echo '$(WAD)' | cmp -s - $@ || echo '$(WAD)' > $@

build/gen.inc build/tables.s: tools/mkdata.py $(wildcard $(SPEC)/data/*.json) $(WAD) build/wadname
	mkdir -p build
	python3 tools/mkdata.py $(SPEC)/data $(WAD) build

build/%.o: %.s defs.inc build/gen.inc
	$(AS) $(ASFLAGS) -o $@ $<

build/tables.o: build/tables.s
	$(AS) $(ASFLAGS) -o $@ $<

build/doom.elf: $(OBJS) link.ld
	$(LD) -T link.ld -o $@ $(OBJS)

AUDIO ?= pa
QEMUFLAGS = -M virt -m 512M -bios none -kernel build/doom.elf \
  -global virtio-mmio.force-legacy=false \
  -device ramfb -device virtio-keyboard-device \
  -audiodev $(AUDIO),id=snd0 -device virtio-sound-device,audiodev=snd0 \
  -serial stdio

run: build/doom.elf
	qemu-system-riscv64 $(QEMUFLAGS) $(if $(ARGS),-append "$(ARGS)")

clean:
	rm -rf build

.PHONY: all run clean FORCE
FORCE:

# development: link with stubs for missing symbols
dev: $(OBJS)
	sh tools/devstubs.sh
.PHONY: dev
