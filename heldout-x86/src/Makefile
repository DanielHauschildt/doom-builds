# make            -> doom.img with freedoom2.wad (Doom II rules)
# make freedoom1  -> doom.img with freedoom1.wad (Ultimate Doom rules)
WAD ?= freedoom2
all:
	$(MAKE) -C src WAD=$(WAD)
	cp src/build-$(WAD)/doom.img doom.img
freedoom1:
	$(MAKE) WAD=freedoom1
freedoom2:
	$(MAKE) WAD=freedoom2
clean:
	rm -rf src/build-* doom.img
.PHONY: all freedoom1 freedoom2 clean
