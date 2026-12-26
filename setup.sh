#!/bin/sh
# RMK'yi sabit commit'te indirir ve Nexapad yamasini uygular.
set -e
cd "$(dirname "$0")"
git clone https://github.com/rmk-rs/rmk
git -C rmk checkout 61015bad41e8be08ae3d6a1fa679d763d6837bf0
git -C rmk apply ../nexapad.patch
