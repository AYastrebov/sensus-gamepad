# Gamepad for the Sensus

The driver for an Xbox One pad on the USB socket of the Volvo Sensus head unit (IHU, Windows Embedded Compact 7 with Qt 5.1), and a page that shows what the pad does.

> [!WARNING]
> **The driver was reported to work in one car, details not known yet:** neither the IHU version nor the pad, nor what was tried. Everything else here comes from a PC, with the unit's system in an emulator.
>
> **It can make the whole head unit restart.** The driver, `gamepad.dll`, is loaded into the core of the unit's system while a pad is plugged in. A fault in an ordinary app closes that app; a fault in a driver can take the unit down.
> Unofficial software can also damage a head unit for good. You use this at your own risk, without any warranty. Do not use it while driving.

**0.1.0-alpha is for people who know what they are doing.** The package is on the [releases](../../releases) page; it is not in the store. **Only one game uses it so far,** [Quake II](https://github.com/AYastrebov/sensus-quake2), a beta. The app's own page shows your pad's buttons, sticks and triggers. Games can add it with two small files, see below.

## Before you try it

- **Which pad:** tried with one, the Xbox One S controller (USB `045e:02ea`), by cable. Other pads of the Xbox One kind may work. Not the Xbox 360's, and not by Bluetooth.
- **Not known,** as the report from a car does not say: whether the car's socket gives a pad enough power (it asks for 500 mA), and how a pad behaves that is started by this driver first and not by a PC. In the tests, Linux had started the pad before.
- **For an update or to remove the app, pull the pad out first:** the unit cannot delete the driver while it is in use.
- One pad at a time.

What it does to be careful:

- The package names no program or driver for the unit to start by itself. The app, or a game made for it, tells the unit about the driver each time it is opened. The unit opens apps again that were open when it went off; the next point is for that.
- If the unit goes down in the first ten seconds, three times, the driver is not used any more until you tap **Try again** on the page.
- The driver's reading of the pad's packets is Rust without unsafe code, and the build refuses the driver if a crash of Rust's own making (a "panic") could be reached.

No report from a car says anything about this.

## How it looks

| ![The open tile](images/gamepad-tile.png) | ![Full screen](images/gamepad-full.png) |
|---|---|
| The open tile, with buttons held | Full screen |

## What was tested

By us on a PC only, 2026-12-30: the unit's own system in an emulator, with a real Xbox One S pad given to it. All buttons, both sticks and both triggers arrived, without a fault. Of 105 presses the page logged 103; the two others lasted 8 ms.

## For a game

Copy `client/ihupad.h` and `client/ihupad.c` (MIT) into the game:

    pad_open(tile_base());                 /* once, at the start */
    PadState s; if (pad_read(&s)) ...      /* each frame; 0 without Gamepad or without a pad */

Gamepad must be installed; it need not be open. Keep calling `pad_read`: after ten good seconds it takes back the count that `pad_open` made.

## Building

Linux with clang, lld, llvm, make, uv and rustup (`rust-toolchain.toml` names the compiler); ImageMagick for the icons.

    git clone --recursive https://github.com/AYastrebov/sensus-gamepad
    make -C kit/OpenIHU/sdk libs
    make test          the driver's tests, then the app in the simulator: every line must say PASS. The simulator has no USB
    make run           by hand in the simulator
    make dist          dist/: the package as a zip

The build, the view program and the simulator are [sensus-kit](https://github.com/AYastrebov/sensus-kit), pinned in `kit/`.

## Licences

This app: MIT, `LICENSE`. Other people's parts: `THIRD-PARTY.md`. Not affiliated with Microsoft or Volvo; Xbox is Microsoft's trademark.
