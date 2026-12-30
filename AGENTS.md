# Gamepad

A tile app for Volvo Sensus head units (IHU): Windows CE 7 on ARM, Qt 5.1.0, 768x1024 portrait. PackageID `0x000000BF`: never change it.
**Read `kit/AGENTS.md` first**: the kit (`kit/`, a pinned submodule of sensus-kit) has the view program, the build, the simulator, and the rules that keep a unit working. They hold here.

## Layout

- `qml/main.qml`: the page. `import QtQuick 2.0` and ES5 only. `Button.qml` comes from `kit/qml`; a file of the same name here would replace it.
- `host/`: the program's side, if any: `page.def` names the page's signals and the function for each; `*.c` and `*.cpp` have those functions and the moments of `kit/host/tile.h` (`on_start`, `on_beat`, ...).
- `driver/`: `gamepad.dll`, Rust, loaded into the kernel by the unit's `usbd.dll`. `gip.rs` the pad's packets (no unsafe code), `usb.rs` the unit's calls, `shared.rs` the page of memory that apps read, `lib.rs` the thread and its life. `armdll.py` makes the DLL and refuses Thumb, floating point, a divide, and any way to a panic.
- `client/`: `ihupad.h`, `ihupad.c`: what a game includes. The page uses them as a game does.
- `app.conf`: name, ID and version, for the manifest and the program.
- `tests/run.py`: the program in the simulator and the page in the PC's Qt, with `kit/sim/ihu_app.py`.
- `site/page.json`: the texts and pictures of the landing page, which `kit/tools/ihu-site.py` makes with `app.conf` and GitHub is to serve once there is a release (`.github/workflows/pages.yml`, started by hand). `make site` makes it in `build/site`. Keep it true to the README: what it does, and what has run in a car.
- `kit/`: never edit it here. Change the kit in its own repository, then move the pin: `git -C kit fetch && git -C kit checkout <commit> && git add kit`.

## Rules for the driver

- **It is in the kernel: a fault takes the unit down.** Keep parsing in `gip.rs`, believe nothing that an app can write.
- **No endless restarts:** `pad_open` counts each try on the disk (`data\pad-tries`), the count goes after 10 good seconds, and after three bad tries nothing is touched until somebody taps "Try again".
- The kit allows one program in a package. `gamepad.dll` is an exception for this app only (`tests/run.py`, `package`); the manifest does not name it, so the unit does not start it by itself.
- A new layout of the shared page needs a new `PAD_SHARED_MAGIC` in both `ihupad.h` and `shared.rs`.

## Build and test

```sh
git submodule update --init      # once per clone
make test                        # every line must say PASS; ONLY="page kept" for some; pictures in build/test
make test KIT=../sensus-kit      # against a kit that is being changed
make run                         # by hand in the simulator
```

A pass says nothing about a car: say "simulator only" of a version until somebody reports a run in a car, with the IHU version.

## Release

`kit/skills/sensus-kit/scripts/release.py` has the steps and checks them: version in `app.conf`, `CHANGELOG.md`, tests, a tag `v<VersionName>`, the package. Ask the maintainer before a tag is pushed or a package goes to the store.
