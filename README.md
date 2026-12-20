# lighting-toggle

Standalone Rust CLI that turns all computer lighting off or on white.

It links the lighting controllers directly instead of shelling out to their
CLIs:

- case/outer lighting via `omen-rgb` (`OuterLight` over `OuterLed::NAMED`)
- GPU diamond lighting via `hp-omen-gpu-rgb` (`Controller::off` /
  `Controller::set_static(Rgb::WHITE, 255)`)
- Bloody A70 mouse via `bloody-a70` (`off` / max brightness + constant white)

## Build and install

Cargo dependencies use relative sibling paths, so keep the projects next to
each other:

```text
projects/
  lighting-toggle/
  omen-rgb/
  bloody-a70/
  hp-omen-gpu-rgb/
```

Build the dependencies and this binary in release mode, then install:

```sh
(cd ../omen-rgb && cargo build --release)
(cd ../bloody-a70 && cargo build --release)
(cd ../hp-omen-gpu-rgb && cargo build --release)
cargo build --release
pkexec ./install.sh
```

`install.sh` installs `/usr/bin/lighting-toggle` plus the sibling CLIs, the
Bloody A70 udev rule, and the `/usr/local/bin/lights-off` and `lights-on`
wrappers.

## Usage

```sh
lighting-toggle off
lighting-toggle on
```

`lights-off` and `lights-on` delegate to `lighting-toggle off|on`. `on` uses
white where a color is required. If one component fails, the remaining
components are still updated and `lighting-toggle` exits non-zero.
