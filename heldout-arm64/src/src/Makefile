# DOOM for bare-metal QEMU virt (aarch64).  `make` builds build/doom.bin.
SPEC  ?= $(HOME)/spec
WAD   ?= $(SPEC)/iwads/freedoom1.wad
AS     = aarch64-linux-gnu-as
LD     = aarch64-linux-gnu-ld
OBJCOPY= aarch64-linux-gnu-objcopy
B      = build
G      = $(B)/gen
TIMESCALE ?= 1
ASFLAGS= -mcpu=cortex-a72 -I . -I $(G) --defsym TIMESCALE=$(TIMESCALE)

SRCS   = $(wildcard *.S)
OBJS   = $(patsubst %.S,$(B)/%.o,$(SRCS))
GENOBJ = $(G)/info.o $(G)/tables.o $(G)/texts.o $(G)/anims.o $(G)/wad.o

QEMU_CMD = qemu-system-aarch64 -M virt -cpu cortex-a72 -m 256M -kernel doom.bin \
	-global virtio-mmio.force-legacy=false -device ramfb -device virtio-keyboard-device

all: doom.bin

doom.bin: $(B)/doom.elf
	$(OBJCOPY) -O binary $< $@

$(B)/doom.elf: $(OBJS) $(GENOBJ) link.ld
	$(LD) -T link.ld -o $@ $(OBJS) $(GENOBJ) -Map $(B)/doom.map

$(G)/info.inc: tools/gen.py $(WAD)
	@mkdir -p $(G)
	python3 tools/gen.py $(SPEC)/data $(WAD) $(G)

$(G)/%.s: $(G)/info.inc ;

$(G)/%.o: $(G)/%.s
	$(AS) $(ASFLAGS) -o $@ $<

$(B)/%.o: %.S doom.inc $(G)/info.inc $(wildcard *.inc)
	@mkdir -p $(B)
	$(AS) $(ASFLAGS) -o $@ $<

check: $(OBJS) $(GENOBJ)

undef: $(OBJS) $(GENOBJ)
	@$(LD) -T link.ld -o /dev/null $(OBJS) $(GENOBJ) 2>&1 | grep -o "undefined reference to \`[^']*'" | sort | uniq -c | sort -rn

run: doom.bin
	$(QEMU_CMD) -serial stdio

clean:
	rm -rf $(B) doom.bin

.PHONY: all check undef run clean
