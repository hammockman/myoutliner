CC := gcc
TARGET_MUSL := x86_64-unknown-linux-musl
TARGET_WIN := x86_64-pc-windows-gnu
BINARY_NAME := myoutliner
RELEASE_BIN := target/$(TARGET_MUSL)/release/$(BINARY_NAME)
LOCAL_BIN := target/release/$(BINARY_NAME)
WIN_BIN := target/$(TARGET_WIN)/release/$(BINARY_NAME).exe
PREFIX ?= $(HOME)/.local/bin

.PHONY: all static release debug run test install clean check-static check-target win windows check-win-target

# Default target: build standard release binary for desktop GUI
all: release

# Build standard glibc release binary
release:
	cargo build --release

# Build debug binary for fast iteration
debug:
	cargo build

# Build Windows release binary (.exe) using MinGW cross-compiler
win: windows
windows: check-win-target
	cargo build --release --target $(TARGET_WIN)
	@echo "\n==> Built Windows binary: $(WIN_BIN)"
	@file $(WIN_BIN) || true

# Build static release binary using musl (Note: desktop GUI require glibc dynamic linking for Wayland/X11 winit event loops)
static: check-target
	@cargo clean -p libsqlite3-sys >/dev/null 2>&1 || true
	CC=$(CC) CFLAGS_x86_64_unknown_linux_musl="-DSQLITE_DISABLE_LFS=1 -D_LARGEFILE64_SOURCE=0" cargo build --release --target $(TARGET_MUSL)
	@echo "\n==> Built fully static binary: $(RELEASE_BIN)"
	@file $(RELEASE_BIN)

# Ensure musl target is installed
check-target:
	@rustup target list | grep -q "$(TARGET_MUSL) (installed)" || rustup target add $(TARGET_MUSL)

# Ensure Windows target is installed
check-win-target:
	@rustup target list | grep -q "$(TARGET_WIN) (installed)" || rustup target add $(TARGET_WIN)

# Run the application on your desktop
run: release
	@./target/release/$(BINARY_NAME)

# Run test suite
test:
	cargo test

# Install release executable into PREFIX (~/.local/bin)
install: release
	@mkdir -p $(PREFIX)
	@rm -f $(PREFIX)/$(BINARY_NAME)
	@cp $(LOCAL_BIN) $(PREFIX)/$(BINARY_NAME)
	@chmod +x $(PREFIX)/$(BINARY_NAME)
	@echo "Installed $(BINARY_NAME) to $(PREFIX)/$(BINARY_NAME)"

# Inspect binary dynamic linkages (should report "statically linked")
check-static: static
	@echo "\n==> Inspecting $(RELEASE_BIN) linkage:"
	@ldd $(RELEASE_BIN) 2>&1 || true
	@file $(RELEASE_BIN)

# Clean build artifacts and generated outline files
clean:
	cargo clean
	rm -f outline.md outline.org outline.opml
