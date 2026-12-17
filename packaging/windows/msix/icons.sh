#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
mkdir -p Assets
for n in 44 50 150; do
    file="Square${n}x${n}Logo"
    if [ "$n" = 50 ]; then file=StoreLogo; fi
    inkscape ../../../assets/idetea.svg -w "$n" -h "$n" -o "Assets/$file.png"
done
