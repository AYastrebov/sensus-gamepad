# make            the package folder, build/pkg: the page, its program, and the driver gamepad.dll
# make test       the driver's tests, then the app in the simulator and the page in the PC's Qt
# make emulator   driver, pad and app in an emulated unit; needs EMU=its folder (tests/emulator.py)
KIT ?= kit
DRIVER  := build/gamepad.dll
OWN_OBJ := build/own/ihupad.o
OWN_CFLAGS := -Iclient
include $(KIT)/app.mk
.DEFAULT_GOAL := package
package: pkg $(DRIVER)
	cp $(DRIVER) $(PKG)/
test: driver-test package
shots dist run: package
build/own/ihupad.o: client/ihupad.c client/ihupad.h Makefile | build
	$(CC) $(IHU_CFLAGS) -c $< -o $@
LIBRARY := driver/target/armv7a-none-eabi/release/libgamepad.a
$(LIBRARY): $(wildcard driver/src/*.rs) driver/Cargo.toml driver/Cargo.lock rust-toolchain.toml Makefile
	cd driver && RUSTFLAGS="-C target-cpu=cortex-a9 -C target-feature=+no-movt,+strict-align -C relocation-model=static -D warnings" \
	  cargo build --locked --release --target armv7a-none-eabi -Zbuild-std=core,compiler_builtins -Zbuild-std-features=compiler-builtins-mem
$(DRIVER): $(LIBRARY) driver/armdll.py | build
	python3 driver/armdll.py $@ USBDeviceAttach,USBInstallDriver,USBUnInstallDriver $(LIBRARY)
	python3 $(IHU_SDK)/tools/ihu-check.py $@
driver-test:
	cd driver && cargo test --locked --quiet
emulator: package
	python3 tests/emulator.py $(EMU)
.PHONY: package driver-test emulator
