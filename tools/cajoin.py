#!/usr/bin/env python3
"""Join Borland installer split archives (NAME.CA1, NAME.CA2, ...) into NAME.ZIP.

Usage: cajoin.py DIR [NAME...]     (default: every NAME.CA1 in DIR)

Each part starts with a small header that INSTALL.EXE reads. From the second
part on, the last three bytes of the header give the length of the previous
part's data. That gives the header length, which differs between releases
(4 bytes for Borland C++ 2.0 and 3.0, 5 bytes for 3.1).
"""
import glob
import os
import sys


def header_len(parts):
    if len(parts) < 2:
        return 4
    first, second = parts[0], parts[1]
    for h in (4, 5, 6, 3):
        if int.from_bytes(second[h - 3:h], 'little') == len(first) - h:
            return h
    raise ValueError('cannot work out the part header length')


def join(directory, name):
    files = sorted(glob.glob(os.path.join(directory, name + '.CA?')))
    parts = [open(f, 'rb').read() for f in files]
    h = header_len(parts)
    out = os.path.join(directory, name + '.ZIP')
    open(out, 'wb').write(b''.join(p[h:] for p in parts))
    return out, len(parts), h


def main(argv):
    if len(argv) < 2:
        sys.exit(__doc__)
    d = argv[1]
    names = argv[2:] or sorted(os.path.basename(f)[:-4] for f in glob.glob(os.path.join(d, '*.CA1')))
    for n in names:
        out, k, h = join(d, n)
        print(f'{out}: {k} parts, {h}-byte headers')


if __name__ == '__main__':
    main(sys.argv)
