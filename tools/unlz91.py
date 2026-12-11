#!/usr/bin/env python3
"""Unpack an LZEXE 0.91 executable into a runnable MZ executable.

Usage: unlz91.py PACKED.EXE OUT.EXE [--raw IMAGE.BIN]

Rebuilds the original program: the decompressed load image, the relocation
table and the MZ header (entry point, stack, memory requirements).

The original header cannot be recovered exactly: LZEXE keeps only the entry
point, the stack and the memory sizes. The rebuilt header uses a plain
layout: relocation table at 0x1C, header padded to a 512-byte boundary.
"""
import struct
import sys

HEADER_ALIGN = 512


class Reader:
    def __init__(self, data, pos):
        self.d = data
        self.pos = pos

    def byte(self):
        v = self.d[self.pos]
        self.pos += 1
        return v

    def word(self):
        v = struct.unpack_from('<H', self.d, self.pos)[0]
        self.pos += 2
        return v


class Bits:
    """LZEXE bit stream: 16-bit little-endian words, least significant bit first.
    The next word is loaded as soon as the current one runs out."""

    def __init__(self, r):
        self.r = r
        self.load()

    def load(self):
        self.buf = self.r.word()
        self.cnt = 16

    def bit(self):
        b = self.buf & 1
        self.buf >>= 1
        self.cnt -= 1
        if self.cnt == 0:
            self.load()
        return b


def decompress(d, start):
    r = Reader(d, start)
    bits = Bits(r)
    out = bytearray()
    while True:
        if bits.bit():
            out.append(r.byte())
            continue
        if not bits.bit():
            ln = bits.bit() * 2
            ln += bits.bit()
            ln += 2
            span = r.byte() - 0x100
        else:
            lo = r.byte()
            hi = r.byte()
            span = (lo | ((hi & 0xF8) << 5) | 0xE000) - 0x10000
            ln = hi & 7
            if ln == 0:
                ln = r.byte()
                if ln == 0:
                    break           # end of data
                if ln == 1:
                    continue        # segment change marker, no output
                ln += 1
            else:
                ln += 2
        p = len(out) + span
        if p < 0:
            raise ValueError(f'back reference before start at output {len(out):#x}')
        for i in range(ln):
            out.append(out[p + i])
    return bytes(out), r.pos


def relocations(d, pos):
    """Decode the LZEXE 0.91 relocation table into (segment, offset) pairs."""
    r = Reader(d, pos)
    seg = off = 0
    rel = []
    while True:
        span = r.byte()
        if span == 0:
            span = r.word()
            if span == 0:
                seg += 0x0FFF
                continue
            if span == 1:
                break
        off += span
        seg += off >> 4
        off &= 0x0F
        rel.append((seg, off))
    return rel


def unpack(d):
    if d[:2] != b'MZ':
        raise ValueError('not an MZ executable')
    if d[0x1C:0x20] != b'LZ91':
        raise ValueError('not packed with LZEXE 0.91')
    h = struct.unpack_from('<14H', d, 0)
    hdr_paras, minalloc, maxalloc, cs = h[4], h[5], h[6], h[11]
    base = hdr_paras * 16
    stub = base + cs * 16
    o_ip, o_cs, o_sp, o_ss, comp_paras, inc_paras, stub_len, _ = \
        struct.unpack_from('<8H', d, stub)

    image, end = decompress(d, base)
    if end > stub:
        raise ValueError('compressed data runs into the unpacker stub')
    rel = relocations(d, stub + 0x158)

    for seg, off in rel:
        lin = seg * 16 + off
        if lin + 2 > len(image):
            raise ValueError(f'relocation {seg:04x}:{off:04x} outside image')

    # Same arithmetic as the LZEXE stub uses to size its memory block.
    o_minalloc = minalloc - (inc_paras + ((stub_len + 15) >> 4) + 9)
    if o_minalloc < 0:
        raise ValueError('inconsistent memory sizes')
    o_maxalloc = maxalloc if maxalloc == 0xFFFF else \
        maxalloc - (minalloc - o_minalloc)

    rel_bytes = b''.join(struct.pack('<HH', off, seg) for seg, off in rel)
    hdr_len = 0x1C + len(rel_bytes)
    hdr_len = (hdr_len + HEADER_ALIGN - 1) // HEADER_ALIGN * HEADER_ALIGN
    total = hdr_len + len(image)
    header = struct.pack('<14H', 0x5A4D, total % 512, (total + 511) // 512,
                         len(rel), hdr_len // 16, o_minalloc, o_maxalloc,
                         o_ss, o_sp, 0, o_ip, o_cs, 0x1C, 0)
    exe = (header + rel_bytes).ljust(hdr_len, b'\0') + image

    info = {
        'entry': (o_cs, o_ip), 'stack': (o_ss, o_sp),
        'image_len': len(image), 'relocs': len(rel),
        'minalloc': o_minalloc, 'maxalloc': o_maxalloc,
        'compressed_end': end - base, 'compressed_paras': comp_paras,
    }
    return exe, image, info


def main(argv):
    args = [a for a in argv[1:] if a != '--raw']
    raw = None
    if '--raw' in argv:
        raw = argv[argv.index('--raw') + 1]
        args.remove(raw)
    if len(args) != 2:
        sys.exit(__doc__)
    d = open(args[0], 'rb').read()
    exe, image, info = unpack(d)
    open(args[1], 'wb').write(exe)
    if raw:
        open(raw, 'wb').write(image)
    print(f"entry      CS:IP = {info['entry'][0]:04X}:{info['entry'][1]:04X}")
    print(f"stack      SS:SP = {info['stack'][0]:04X}:{info['stack'][1]:04X}")
    print(f"image      {info['image_len']} bytes")
    print(f"relocs     {info['relocs']}")
    print(f"minalloc   {info['minalloc']:#06x} paras")
    print(f"maxalloc   {info['maxalloc']:#06x} paras")
    print(f"exe        {len(exe)} bytes -> {args[1]}")


if __name__ == '__main__':
    main(sys.argv)
