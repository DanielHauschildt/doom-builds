CXX ?= g++
CXXFLAGS ?= -O2 -std=c++17 -Wall -fwrapv

rtest: rtest.cpp render.cpp wad.cpp render.h wad.h
	$(CXX) $(CXXFLAGS) -o rtest rtest.cpp render.cpp wad.cpp

clean:
	rm -f rtest
