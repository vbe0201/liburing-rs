HARNESS_DIR := $(shell pwd)
ROOT_DIR := $(HARNESS_DIR)/..
LIBURING_DIR := $(ROOT_DIR)/external/liburing
LIBURING_TEST_DIR := $(LIBURING_DIR)/test
LIBURING_SRC_DIR := $(LIBURING_DIR)/src
STUB_INCLUDE_DIR := $(HARNESS_DIR)/include
BUILD_DIR := $(HARNESS_DIR)/build
OUTPUT_DIR := $(HARNESS_DIR)/output

RUST_LIB_DIR := $(ROOT_DIR)/target/release
RUST_LIB := $(RUST_LIB_DIR)/liburing.so
RUST_STATIC_LIB := $(RUST_LIB_DIR)/liburing.a

CC ?= gcc
CXX ?= g++

CPPFLAGS := \
	-D_GNU_SOURCE \
	-D__SANE_USERSPACE_TYPES__ \
	-I$(STUB_INCLUDE_DIR) \
	-I$(LIBURING_SRC_DIR)/include \
	-I$(LIBURING_TEST_DIR) \
	-I$(LIBURING_DIR) \
	-D_LARGEFILE_SOURCE -D_FILE_OFFSET_BITS=64 \
	-DLIBURING_BUILD_TEST

CFLAGS := -g -O3 -Wall -Wextra \
	-Wno-unused-parameter -Wno-sign-compare

CXXFLAGS := $(CFLAGS) -std=c++11

LDFLAGS := -L$(RUST_LIB_DIR) -luring -lpthread -Wl,-rpath,$(RUST_LIB_DIR)

TEST_SRCS := $(wildcard $(LIBURING_TEST_DIR)/*.c)
TEST_SRCS := $(filter-out $(LIBURING_TEST_DIR)/helpers.c,$(TEST_SRCS))
TEST_SRCS := $(filter-out $(LIBURING_TEST_DIR)/nolibc.c,$(TEST_SRCS))
TEST_SRCS := $(filter-out $(LIBURING_TEST_DIR)/exec-target.c,$(TEST_SRCS))
TEST_SRCS := $(filter-out $(LIBURING_TEST_DIR)/mock_file.c,$(TEST_SRCS))
TEST_SRCS := $(filter-out $(LIBURING_TEST_DIR)/statx.c,$(TEST_SRCS))
TEST_SRCS := $(filter-out $(LIBURING_TEST_DIR)/xfail_%.c,$(TEST_SRCS))

TEST_NAMES := $(notdir $(basename $(TEST_SRCS)))
TEST_TARGETS := $(addprefix $(BUILD_DIR)/,$(addsuffix .t,$(TEST_NAMES)))
RUN_TARGETS := $(addsuffix .run,$(TEST_NAMES))

HELPERS_SRC := $(LIBURING_TEST_DIR)/helpers.c
HELPERS_OBJ := $(BUILD_DIR)/helpers.o

CONFIG_HOST_H := $(BUILD_DIR)/config-host.h

.PHONY: all clean rust-lib test run runtests help list-tests $(RUN_TARGETS)

all: stubs rust-lib $(TEST_TARGETS)

help:
	@echo "Makefile for testing Rust liburing against liburing test suite"
	@echo ""
	@echo "Targets:"
	@echo "  all          - Build Rust library and all tests"
	@echo "  stubs        - Generate stub headers"
	@echo "  rust-lib     - Build the Rust library"
	@echo "  test         - Build a single test (use TEST=testname)"
	@echo "  run          - Run a single test (use TEST=testname)"
	@echo "  runtests     - Run all tests (fails on first error)"
	@echo "  list-tests   - List all available tests"
	@echo "  clean        - Remove build artifacts"
	@echo ""
	@echo "Examples:"
	@echo "  make                    # Build everything"
	@echo "  make TEST=nop test      # Build only nop test"
	@echo "  make TEST=nop run       # Build and run nop test"
	@echo "  make runtests           # Run all tests"

stubs:
	@python $(HARNESS_DIR)/gen_liburing_stub.py \
	  $(LIBURING_SRC_DIR)/include/liburing.h \
	  $(STUB_INCLUDE_DIR)/liburing.h

rust-lib:
	cd $(ROOT_DIR) && cargo build --release

$(RUST_LIB): rust-lib

$(BUILD_DIR):
	mkdir -p $(BUILD_DIR)

$(OUTPUT_DIR):
	mkdir -p $(OUTPUT_DIR)

$(CONFIG_HOST_H): | $(BUILD_DIR)
	@echo "/* Generated config-host.h for test harness */" > $@
	@echo "#ifndef CONFIG_HOST_H" >> $@
	@echo "#define CONFIG_HOST_H" >> $@
	@echo "" >> $@
	@echo "/* Minimal configuration - add defines as needed */" >> $@
	@echo "" >> $@
	@echo "#endif /* CONFIG_HOST_H */" >> $@

$(HELPERS_OBJ): $(HELPERS_SRC) $(CONFIG_HOST_H) | $(BUILD_DIR)
	$(CC) $(CPPFLAGS) -include $(CONFIG_HOST_H) $(CFLAGS) -c -o $@ $<

$(BUILD_DIR)/%.t: $(LIBURING_TEST_DIR)/%.c $(HELPERS_OBJ) $(RUST_LIB) $(CONFIG_HOST_H) | $(BUILD_DIR)
	$(CC) $(CPPFLAGS) -include $(CONFIG_HOST_H) $(CFLAGS) -o $@ $< $(HELPERS_OBJ) $(LDFLAGS)

ifdef TEST
test: $(BUILD_DIR)/$(TEST).t
	@echo "Built $(BUILD_DIR)/$(TEST).t"
else
test:
	@echo "Usage: make test TEST=testname"
	@echo "Available tests:"
	@echo "$(TEST_NAMES)" | tr ' ' '\n' | head -20
	@echo "..."
endif

ifdef TEST
run: $(BUILD_DIR)/$(TEST).t
	@echo "Running $(TEST)..."
	@$(BUILD_DIR)/$(TEST).t
	@echo "$(TEST): PASS"
else
run:
	@echo "Usage: make run TEST=testname"
	@echo "Available tests:"
	@echo "$(TEST_NAMES)" | tr ' ' '\n' | head -20
	@echo "..."
endif

%.run: $(BUILD_DIR)/%.t
	@echo "Running $*..."
	@$<
	@echo "$*: PASS"

list-tests:
	@echo "Available tests ($(words $(TEST_NAMES)) total):"
	@echo "$(TEST_NAMES)" | tr ' ' '\n' | nl

runtests: all | $(OUTPUT_DIR)
	@echo "Running $(words $(TEST_TARGETS)) tests..."
	@echo ""
	@passed=0; failed=0; skipped=0; \
	failed_tests=""; \
	for test in $(TEST_TARGETS); do \
		name=$$(basename $$test .t); \
		printf "%-40s " "$$name..."; \
		if timeout 60 $$test > $(OUTPUT_DIR)/$$name.out 2>&1; then \
			echo "PASS"; \
			passed=$$((passed + 1)); \
		else \
			ret=$$?; \
			if [ $$ret -eq 77 ]; then \
				echo "SKIP"; \
				skipped=$$((skipped + 1)); \
			else \
				echo "FAIL (exit code $$ret)"; \
				failed=$$((failed + 1)); \
				failed_tests="$$failed_tests $$name"; \
			fi; \
		fi; \
	done; \
	echo ""; \
	echo "========================================"; \
	echo "Results: $$passed passed, $$failed failed, $$skipped skipped"; \
	if [ $$failed -gt 0 ]; then \
		echo ""; \
		echo "Failed tests:"; \
		for t in $$failed_tests; do \
			echo "  - $$t"; \
			echo "    Output: $(OUTPUT_DIR)/$$t.out"; \
		done; \
		echo ""; \
		exit 1; \
	fi

clean:
	rm -rf $(BUILD_DIR) $(OUTPUT_DIR) $(STUB_INCLUDE_DIR)/liburing.h
