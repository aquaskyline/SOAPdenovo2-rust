MAKEFLAGS += --no-print-directory
.NOTPARALLEL:
CXX = clang++
OPT_FLAGS ?= -O3 -fomit-frame-pointer -DNDEBUG
ARCH_FLAGS ?=
ifdef debug
CFLAGS=         -O0 -g -fomit-frame-pointer -DDEBUG
else
CFLAGS=         $(OPT_FLAGS)
endif
CFLAGS += $(ARCH_FLAGS)

SUBDIRS = sparsePregraph standardPregraph fusion
PROG=       SOAPdenovo-63mer SOAPdenovo-127mer SOAPdenovo-fusion
INCLUDES=   -I./sparsePregraph/inc -I./standardPregraph/inc

LIBPATH=
LIBS=       -pthread -lz -lm
EXTRA_FLAGS= 

BIT_ERR = 0
ifeq (,$(findstring $(shell uname -m), x86_64 ppc64 ia64))
BIT_ERR = 1
endif

ifneq (,$(findstring Linux,$(shell uname)))
EXTRA_FLAGS += -Wl,--hash-style=both
LIBS += -lbam -lrt
endif

ifeq ($(shell uname),Darwin)
LIBS += $(shell pkg-config --libs htslib)
endif

ifneq (,$(findstring $(shell uname -m), x86_64))
CFLAGS += -m64
endif

ifneq (,$(findstring $(shell uname -m), ia64))
CFLAGS +=
endif

ifneq (,$(findstring $(shell uname -m), ppc64))
CFLAGS += -mpowerpc64
endif


all: SOAPdenovo-63mer SOAPdenovo-127mer SOAPdenovo-fusion

.PHONY: rust rust-test rust-clean

rust:
	RUSTC_BOOTSTRAP=1 cargo build --release --manifest-path rust/standard63/Cargo.toml --bin main
	RUSTC_BOOTSTRAP=1 cargo build --release --manifest-path rust/standard127/Cargo.toml --bin main
	RUSTC_BOOTSTRAP=1 cargo build --release --manifest-path rust/fusion/Cargo.toml
	cp rust/standard63/target/release/main SOAPdenovo-rust-63mer
	cp rust/standard127/target/release/main SOAPdenovo-rust-127mer
	cp rust/fusion/target/release/main SOAPdenovo-rust-fusion
	python3 benchmarks/scripts/rust_build_manifest.py

rust-test:
	cargo test --release --manifest-path rust/sparse/Cargo.toml
	cargo test --release --manifest-path rust/sparse/Cargo.toml --features mer127
	RUSTC_BOOTSTRAP=1 cargo test --release --manifest-path rust/standard63/Cargo.toml --bin hash_probe

rust-clean:
	cargo clean --manifest-path rust/standard63/Cargo.toml
	cargo clean --manifest-path rust/standard127/Cargo.toml
	cargo clean --manifest-path rust/fusion/Cargo.toml
	cargo clean --manifest-path rust/sparse/Cargo.toml
	rm -f SOAPdenovo-rust-63mer SOAPdenovo-rust-127mer SOAPdenovo-rust-fusion

SOAPdenovo-fusion:
	@$(MAKE) -C fusion
	@cp fusion/SOAPdenovo-fusion .

ifdef debug
SOAPdenovo-63mer:
	@$(MAKE) -C sparsePregraph 63mer=1 debug=1 clean all
	@$(MAKE) -C standardPregraph 63mer=1 debug=1 clean all
	@$(CXX) $(CFLAGS) sparsePregraph/*.o standardPregraph/*.o $(LIBPATH) $(LIBS) $(EXTRA_FLAGS) -o SOAPdenovo-63mer
SOAPdenovo-127mer:
	@$(MAKE) -C sparsePregraph 127mer=1 debug=1 clean all
	@$(MAKE) -C standardPregraph 127mer=1 debug=1 clean all
	@$(CXX) $(CFLAGS) sparsePregraph/*.o standardPregraph/*.o $(LIBPATH) $(LIBS) $(EXTRA_FLAGS) -o SOAPdenovo-127mer
else
SOAPdenovo-63mer:
	@$(MAKE) -C sparsePregraph 63mer=1 clean all
	@$(MAKE) -C standardPregraph 63mer=1 clean all
	@$(CXX) $(CFLAGS) sparsePregraph/*.o standardPregraph/*.o $(LIBPATH) $(LIBS) $(EXTRA_FLAGS) -o SOAPdenovo-63mer
SOAPdenovo-127mer:
	@$(MAKE) -C sparsePregraph 127mer=1 clean all
	@$(MAKE) -C standardPregraph 127mer=1 clean all
	@$(CXX) $(CFLAGS) sparsePregraph/*.o standardPregraph/*.o $(LIBPATH) $(LIBS) $(EXTRA_FLAGS) -o SOAPdenovo-127mer
endif

clean: rust-clean
	@$(MAKE) -C sparsePregraph clean
	@$(MAKE) -C standardPregraph clean
	@$(MAKE) -C fusion clean
	@rm -f SOAPdenovo-63mer SOAPdenovo-127mer SOAPdenovo-fusion
