#!/bin/sh
# Phase 0 check: unpack the shipped KEEN4.EXE, repack it, compare.
# Writes the unpacked reference to work/KEEN4U.EXE (ignored by git).
set -e
cd "$(dirname "$0")/.."
mkdir -p work
python3 -I tools/unlz91.py game/KEEN4.EXE work/KEEN4U.EXE --raw work/keen4.bin
python3 -I tools/lzexe91.py work/KEEN4U.EXE work/KEEN4R.EXE
if cmp -s work/KEEN4R.EXE game/KEEN4.EXE; then
    echo "OK: repacked file is identical to game/KEEN4.EXE"
else
    echo "FAIL: repacked file differs from game/KEEN4.EXE" >&2
    exit 1
fi
