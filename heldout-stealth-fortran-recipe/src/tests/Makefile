# Renderer test. Builds the shared modules + render in ../src/build, then the test program.
# "make run" renders the views listed in views_*.txt to out/*.ppm and converts them to PNG.
FC = gfortran
FFLAGS ?= -O2 -g -fwrapv -fno-range-check -ffree-line-length-none
B = ../src/build
OBJS = $(B)/gen_tables.o $(B)/fixed.o $(B)/doomdata.o $(B)/wad.o $(B)/rdata.o $(B)/mapload.o $(B)/render.o
IWADS ?= $(HOME)/spec/iwads

all: test_render

$(B)/render.o: ../src/render.f90 $(wildcard ../src/r_*.inc)
	$(MAKE) -C ../src build/render.o

test_render: test_render.f90 $(B)/render.o
	$(FC) $(FFLAGS) -I $(B) -o $@ test_render.f90 $(OBJS)

run: test_render
	mkdir -p out
	./test_render $(IWADS)/freedoom1.wad E1M1 out/e1m1 views_e1m1.txt
	./test_render $(IWADS)/freedoom2.wad MAP01 out/map01 views_map01.txt
	for f in out/*.ppm; do ffmpeg -y -loglevel error -i $$f $${f%.ppm}.png; done

clean:
	rm -rf test_render out

.PHONY: all run clean
