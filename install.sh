#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
projects=$(dirname -- "$root")

install -Dm755 "$root/target/release/lighting-toggle" /usr/bin/lighting-toggle
install -Dm755 "$root/lights-off" /usr/local/bin/lights-off
install -Dm755 "$root/lights-on" /usr/local/bin/lights-on
install -Dm755 "$projects/omen-rgb/target/release/omen-rgb" /usr/bin/omen-rgb
install -Dm755 "$projects/bloody-a70/target/release/bloody-a70" /usr/bin/bloody-a70
ln -sfn bloody-a70 /usr/bin/bloody-a70-light
install -Dm755 "$projects/hp-omen-gpu-rgb/target/release/omen-gpu-rgb" /usr/bin/omen-gpu-rgb
install -Dm644 "$projects/bloody-a70/70-bloody-a70.rules" /etc/udev/rules.d/70-bloody-a70.rules
udevadm control --reload
udevadm trigger --action=change --subsystem-match=hidraw
