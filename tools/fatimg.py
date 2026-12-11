#!/usr/bin/env python3
"""List or extract the files on a FAT12/FAT16 floppy image.

Usage: fatimg.py IMAGE            list files
       fatimg.py IMAGE OUTDIR     extract all files (keeps directories)
"""
import os
import struct
import sys


class Fat:
    def __init__(self, data):
        self.d = data
        (self.bps, self.spc, self.reserved, self.nfats, self.rootents,
         total16, _, self.spf) = struct.unpack_from('<HBHBHHBH', data, 11)
        total = total16 or struct.unpack_from('<I', data, 32)[0]
        self.fat_off = self.reserved * self.bps
        self.root_off = self.fat_off + self.nfats * self.spf * self.bps
        self.data_off = self.root_off + self.rootents * 32
        clusters = (total * self.bps - self.data_off) // (self.spc * self.bps)
        self.fat12 = clusters < 4085

    def next_cluster(self, c):
        if self.fat12:
            v = struct.unpack_from('<H', self.d, self.fat_off + c * 3 // 2)[0]
            v = v >> 4 if c & 1 else v & 0xFFF
            return None if v >= 0xFF8 else v
        v = struct.unpack_from('<H', self.d, self.fat_off + c * 2)[0]
        return None if v >= 0xFFF8 else v

    def chain(self, c):
        csize = self.spc * self.bps
        out = bytearray()
        seen = set()
        while c is not None and c >= 2 and c not in seen:
            seen.add(c)
            off = self.data_off + (c - 2) * csize
            out += self.d[off:off + csize]
            c = self.next_cluster(c)
        return bytes(out)

    def entries(self, raw):
        for i in range(0, len(raw), 32):
            e = raw[i:i + 32]
            if len(e) < 32 or e[0] == 0:
                break
            if e[0] == 0xE5 or e[11] == 0x0F or e[11] & 0x08:
                continue
            name = e[0:8].decode('cp437').rstrip()
            ext = e[8:11].decode('cp437').rstrip()
            if name in ('.', '..'):
                continue
            full = name + ('.' + ext if ext else '')
            attr = e[11]
            time, date, clus, size = struct.unpack_from('<HHHI', e, 22)
            stamp = '%04d-%02d-%02d %02d:%02d:%02d' % (
                1980 + (date >> 9), (date >> 5) & 15, date & 31,
                time >> 11, (time >> 5) & 63, (time & 31) * 2)
            yield full, attr, clus, size, stamp

    def walk(self, raw=None, prefix=''):
        if raw is None:
            raw = self.d[self.root_off:self.data_off]
        for name, attr, clus, size, stamp in self.entries(raw):
            path = prefix + name
            if attr & 0x10:
                yield path + '/', None, stamp
                yield from self.walk(self.chain(clus), path + '/')
            else:
                yield path, self.chain(clus)[:size], stamp


def main(argv):
    if len(argv) not in (2, 3):
        sys.exit(__doc__)
    fs = Fat(open(argv[1], 'rb').read())
    for path, data, stamp in fs.walk():
        if len(argv) == 2:
            print(f'{stamp}  {"<DIR>" if data is None else len(data):>8}  {path}')
            continue
        dest = os.path.join(argv[2], path)
        if data is None:
            os.makedirs(dest, exist_ok=True)
        else:
            os.makedirs(os.path.dirname(dest) or '.', exist_ok=True)
            open(dest, 'wb').write(data)


if __name__ == '__main__':
    main(sys.argv)
