#!/usr/bin/env python3
"""Matching progress per module (phase 5).

Usage: progress.py [src/modules.txt] [build/]

For every module in the list whose object file exists in build/, compares its
code segment with the original image (via objdiff's rules) and prints how many
bytes are in fully matching functions.
"""
import io
import os
import sys
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import objdiff  # noqa: E402

ROOT = os.path.dirname(HERE)


def main(argv):
    lst = argv[1] if len(argv) > 1 else os.path.join(ROOT, 'src', 'modules.txt')
    bdir = argv[2] if len(argv) > 2 else os.path.join(ROOT, 'build')
    img = os.path.join(ROOT, 'work', 'keen4.bin')
    tot_ok = tot = 0
    for line in open(lst):
        p = line.split()
        if not p or p[0].startswith('#'):
            continue
        addr, f = p[0], p[1]
        obj = os.path.join(bdir, os.path.splitext(os.path.basename(f))[0].upper() + '.OBJ')
        if not os.path.exists(obj):
            print(f'{addr:>6}  {f:<16} (not built)')
            continue
        buf = io.StringIO()
        with redirect_stdout(buf):
            try:
                # --resync realigns the byte streams across the 1-byte align
                # pads the compiler inserts after switch jump tables; without it
                # every function after the first switch in a module is reported
                # shifted (a false mismatch).  The relocation-driven masking that
                # makes link-time-equal bytes compare equal is always on.
                objdiff.main(['objdiff', img, obj, addr, '--resync'])
            except SystemExit:
                pass
        last = buf.getvalue().strip().splitlines()[-1]
        summary = last.split(': ', 1)[-1]
        ok, n = summary.split(' bytes')[0].split('/')
        tot_ok += int(ok)
        tot += int(n)
        print(f'{addr:>6}  {f:<16} {summary}')
    if tot:
        print(f'total: {tot_ok}/{tot} bytes in matching functions ({100 * tot_ok / tot:.1f}%)')


if __name__ == '__main__':
    main(sys.argv)
