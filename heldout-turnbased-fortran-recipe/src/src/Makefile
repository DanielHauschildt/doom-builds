# Fortdoom build. `make` here or in the project root -> ../build/fortdoom
ifeq ($(origin FC),default)
FC = gfortran
endif
FFLAGS ?= -O2 -g -fwrapv -frecursive -fno-range-check -ffree-line-length-none -fimplicit-none
BUILD   := ../build
OBJDIR  := $(BUILD)/obj
MODDIR  := $(BUILD)/mod
SPEC_DATA ?= $(HOME)/spec/data
LDLIBS  ?=
# Other areas append their libraries, e.g.  LDLIBS += $(shell sdl2-config --libs)
LDLIBS += $(shell sdl2-config --libs)

# Normal and interface modules, compiled first, in this order (each may use the ones before it).
# Add a new module to this list (interface modules such as m_render m_ui m_sound m_game m_sys go after m_play).
MODULES := gen_tables m_fixed m_defs m_wad m_data m_deh m_argv m_video m_sound m_play m_render m_ui m_synth m_sys m_game

# Everything else except main.f90 is a submodule, compiled after all modules in any order.
ALLSRC  := $(basename $(wildcard *.f90))
SUBMODS := $(filter-out $(MODULES) main,$(ALLSRC))

MODOBJS := $(addprefix $(OBJDIR)/,$(addsuffix .o,$(MODULES)))
SUBOBJS := $(addprefix $(OBJDIR)/,$(addsuffix .o,$(SUBMODS)))
MAINOBJ := $(OBJDIR)/main.o

all: $(BUILD)/fortdoom

$(BUILD)/fortdoom: $(MODOBJS) $(SUBOBJS) $(MAINOBJ)
	$(FC) $(FFLAGS) -o $@ $^ $(LDLIBS)

$(OBJDIR) $(MODDIR):
	mkdir -p $@

# generated tables (the generated file is committed; it is remade when the script or the json files change)
JSON := $(wildcard $(SPEC_DATA)/*.json)
gen_tables.f90: ../tools/gen_tables.py $(JSON)
	@if [ -d "$(SPEC_DATA)" ]; then echo "python3 ../tools/gen_tables.py $(SPEC_DATA) $@"; \
	  python3 ../tools/gen_tables.py $(SPEC_DATA) $@; else touch $@; fi

# modules: a chain, each depends on the previous one
define modrule
$(OBJDIR)/$(1).o: $(1).f90 $(2) | $(OBJDIR) $(MODDIR)
	$$(FC) $$(FFLAGS) -J $(MODDIR) -c $$< -o $$@
endef
$(eval $(call modrule,$(firstword $(MODULES)),))
$(foreach i,$(shell seq 2 $(words $(MODULES))),$(eval $(call modrule,$(word $(i),$(MODULES)),$(OBJDIR)/$(word $(shell expr $(i) - 1),$(MODULES)).o)))

# submodules and main depend on all modules
$(OBJDIR)/%.o: %.f90 $(MODOBJS) | $(OBJDIR) $(MODDIR)
	$(FC) $(FFLAGS) -J $(MODDIR) -c $< -o $@

# tests: ../tests/test_*.f90, each a program linked with all objects except main
TESTS := $(basename $(notdir $(wildcard ../tests/test_*.f90)))
test: $(addprefix $(BUILD)/,$(TESTS))
	@for t in $(TESTS); do echo "== $$t"; $(BUILD)/$$t || exit 1; done

$(BUILD)/test_%: ../tests/test_%.f90 $(MODOBJS) $(SUBOBJS)
	$(FC) $(FFLAGS) -I $(MODDIR) -J $(OBJDIR) -o $@ $< $(MODOBJS) $(SUBOBJS) $(LDLIBS)

clean:
	rm -rf $(BUILD)

.PHONY: all clean test
