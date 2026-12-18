CXX ?= g++
CXXFLAGS ?= -O3 -march=native -std=c++17 -Wall -fwrapv -fopenmp
SDL_CFLAGS := $(shell sdl2-config --cflags)
SDL_LIBS := $(shell sdl2-config --libs)

all: build/neural_freedoom

build/neural_freedoom: src/main.cpp src/runtime/nnet.cpp src/runtime/nnet.h src/render/render.cpp src/render/wad.cpp src/render/render.h src/render/wad.h
	mkdir -p build
	$(CXX) $(CXXFLAGS) $(SDL_CFLAGS) -Isrc -o $@ src/main.cpp src/runtime/nnet.cpp src/render/render.cpp src/render/wad.cpp $(SDL_LIBS)

network: build/map03.nnet

build/map03.nnet: build/neural_freedoom
	sh tools/build_level.sh $(HOME)/spec/iwads/freedoom2.wad MAP03 build/map03

clean:
	rm -f build/neural_freedoom
