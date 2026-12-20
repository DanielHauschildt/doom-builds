CFLAGS ?= -O2 -g -Wall -Wno-unused-function -fwrapv -fno-strict-aliasing
SRCS := $(wildcard *.c)
SED := sed -n 's/^localparam \([A-Za-z0-9_]*\) *= *\([^;]*\);.*/enum { \1 = \2 };/p'
refmodel: $(SRCS) *.h layout_c.h defs_c.h
	$(CC) $(CFLAGS) -o $@ $(SRCS)
layout_c.h: ../rtl/layout.vh
	$(SED) $< > $@
defs_c.h: ../gen/defs.vh
	$(SED) $< > $@
clean:
	rm -f refmodel layout_c.h defs_c.h
