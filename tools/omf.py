#!/usr/bin/env python3
"""Read Intel OMF object modules (.OBJ) and Borland/Microsoft libraries (.LIB).

Usage: omf.py FILE.OBJ|FILE.LIB [MODULE]

Prints, per module, the segments (name, class, size), the public symbols and
how many bytes of each segment are covered by fixups.

As a library: Module objects with `segments` (name -> Segment with `data`
bytearray and `mask` bytearray, where mask[i] == 1 marks a byte a fixup will
overwrite), `publics` (name -> (segment name, offset)) and `externs`.
"""
import struct
import sys


class Segment:
    def __init__(self, name, cls, length, attr):
        self.name = name
        self.cls = cls
        self.length = length
        self.attr = attr
        self.data = bytearray(length)
        self.mask = bytearray(length)       # 1 = fixup target, 0 = literal byte
        self.defined = bytearray(length)    # 1 = byte given by LEDATA/LIDATA


class Module:
    def __init__(self):
        self.name = None
        self.lnames = [None]
        self.segs = [None]
        self.groups = [None]
        self.externs = [None]
        self.publics = {}
        self.comments = []

    @property
    def segments(self):
        out = {}
        for s in self.segs[1:]:
            out.setdefault(s.name, s)
        return out


def _index(d, p):
    v = d[p]
    if v & 0x80:
        return ((v & 0x7F) << 8) | d[p + 1], p + 2
    return v, p + 1


def _name(d, p):
    n = d[p]
    return d[p + 1:p + 1 + n].decode('latin-1'), p + 1 + n


def _lidata(d, p, end, big):
    """Expand an LIDATA block, returning (bytes, new position)."""
    out = bytearray()
    while p < end:
        if big:
            rep = struct.unpack_from('<I', d, p)[0]
            p += 4
        else:
            rep = struct.unpack_from('<H', d, p)[0]
            p += 2
        cnt = struct.unpack_from('<H', d, p)[0]
        p += 2
        if cnt == 0:
            n = d[p]
            block = d[p + 1:p + 1 + n]
            p += 1 + n
        else:
            block = bytearray()
            for _ in range(cnt):
                sub, p = _lidata_one(d, p, big)
                block += sub
        out += bytes(block) * rep
        return out, p
    return out, p


def _lidata_one(d, p, big):
    if big:
        rep = struct.unpack_from('<I', d, p)[0]
        p += 4
    else:
        rep = struct.unpack_from('<H', d, p)[0]
        p += 2
    cnt = struct.unpack_from('<H', d, p)[0]
    p += 2
    if cnt == 0:
        n = d[p]
        block = bytes(d[p + 1:p + 1 + n])
        p += 1 + n
    else:
        block = bytearray()
        for _ in range(cnt):
            sub, p = _lidata_one(d, p, big)
            block += sub
        block = bytes(block)
    return block * rep, p


FIXUP_SIZE = {0: 1, 1: 2, 2: 2, 3: 4, 4: 1, 5: 2, 9: 4, 11: 6, 13: 4}


def parse_module(d, pos=0):
    """Parse one module starting at pos. Returns (Module, position after MODEND)."""
    m = Module()
    last = None          # (segment, offset) of last LEDATA/LIDATA
    threads = {}
    while pos < len(d):
        typ = d[pos]
        ln = struct.unpack_from('<H', d, pos + 1)[0]
        body = pos + 3
        end = body + ln - 1          # excludes checksum
        big = typ & 1
        p = body
        t = typ & 0xFE
        if typ == 0x80:              # THEADR
            m.name, _ = _name(d, p)
        elif t == 0x88:              # COMENT
            m.comments.append((d[p + 1], bytes(d[p + 2:end])))
        elif t == 0x96:              # LNAMES
            while p < end:
                n, p = _name(d, p)
                m.lnames.append(n)
        elif t == 0x98:              # SEGDEF
            attr = d[p]
            p += 1
            if (attr >> 5) == 0:
                p += 3
            if big:
                length = struct.unpack_from('<I', d, p)[0]
                p += 4
            else:
                length = struct.unpack_from('<H', d, p)[0]
                p += 2
            if attr & 2:
                length = 0x10000
            ni, p = _index(d, p)
            ci, p = _index(d, p)
            m.segs.append(Segment(m.lnames[ni], m.lnames[ci], length, attr))
        elif t == 0x9A:              # GRPDEF
            ni, p = _index(d, p)
            m.groups.append(m.lnames[ni])
        elif t in (0x8C, 0xB4):      # EXTDEF, LEXTDEF
            while p < end:
                n, p = _name(d, p)
                _, p = _index(d, p)
                m.externs.append(n)
        elif t == 0xBC:              # COMDEF
            while p < end:
                n, p = _name(d, p)
                _, p = _index(d, p)
                kind = d[p]
                p += 1
                for _ in range(2 if kind == 0x61 else 1):
                    v = d[p]
                    p += 1
                    if v == 0x81:
                        p += 2
                    elif v == 0x84:
                        p += 3
                    elif v == 0x88:
                        p += 4
                m.externs.append(n)
        elif t in (0x90, 0xB6):      # PUBDEF, LPUBDEF
            gi, p = _index(d, p)
            si, p = _index(d, p)
            if si == 0:
                p += 2
            while p < end:
                n, p = _name(d, p)
                if big:
                    off = struct.unpack_from('<I', d, p)[0]
                    p += 4
                else:
                    off = struct.unpack_from('<H', d, p)[0]
                    p += 2
                _, p = _index(d, p)
                m.publics[n] = (m.segs[si].name if si else None, off, si)
        elif t == 0xA0:              # LEDATA
            si, p = _index(d, p)
            if big:
                off = struct.unpack_from('<I', d, p)[0]
                p += 4
            else:
                off = struct.unpack_from('<H', d, p)[0]
                p += 2
            seg = m.segs[si]
            data = d[p:end]
            seg.data[off:off + len(data)] = data
            seg.defined[off:off + len(data)] = b'\1' * len(data)
            last = (seg, off)
        elif t == 0xA2:              # LIDATA
            si, p = _index(d, p)
            if big:
                off = struct.unpack_from('<I', d, p)[0]
                p += 4
            else:
                off = struct.unpack_from('<H', d, p)[0]
                p += 2
            seg = m.segs[si]
            data = bytearray()
            while p < end:
                blk, p = _lidata_one(d, p, big)
                data += blk
            seg.data[off:off + len(data)] = data
            seg.defined[off:off + len(data)] = b'\1' * len(data)
            last = (seg, off)
        elif t == 0x9C:              # FIXUPP
            while p < end:
                b = d[p]
                if b & 0x80:         # FIXUP subrecord
                    loc = ((b << 8) | d[p + 1])
                    p += 2
                    kind = (loc >> 10) & 0x0F
                    drec = loc & 0x3FF
                    fix = d[p]
                    p += 1
                    if not fix & 0x80:           # frame not by thread
                        fm = (fix >> 4) & 7
                        if fm < 3:
                            _, p = _index(d, p)
                    if not fix & 0x08:           # target not by thread
                        _, p = _index(d, p)
                    if not fix & 0x04:           # displacement present
                        p += 4 if big else 2
                    if last:
                        seg, base = last
                        size = FIXUP_SIZE.get(kind, 2)
                        a = base + drec
                        seg.mask[a:a + size] = b'\1' * size
                else:                # THREAD subrecord
                    p += 1
                    method = (b >> 2) & 7
                    if not (b & 0x40) and method < 3:
                        _, p = _index(d, p)
                    elif (b & 0x40) and method < 3:
                        _, p = _index(d, p)
        elif t == 0x8A:              # MODEND
            return m, end + 1
        pos = end + 1
    return m, pos


def read_lib(d):
    """Split a library into modules."""
    if d[0] != 0xF0:
        raise ValueError('not an OMF library')
    page = struct.unpack_from('<H', d, 1)[0] + 3
    dict_off = struct.unpack_from('<I', d, 3)[0]
    mods = []
    pos = page
    while pos < dict_off and d[pos] in (0x80, 0x82):
        m, end = parse_module(d, pos)
        m.offset = pos
        mods.append(m)
        pos = (end + page - 1) // page * page
        if pos < len(d) and d[pos] == 0xF1:
            break
    return mods


def read(path):
    d = open(path, 'rb').read()
    if d[0] == 0xF0:
        return read_lib(d)
    mods = []
    pos = 0
    while pos < len(d) and d[pos] in (0x80, 0x82):
        m, pos = parse_module(d, pos)
        mods.append(m)
    return mods


def main(argv):
    if len(argv) < 2:
        sys.exit(__doc__)
    for m in read(argv[1]):
        if len(argv) > 2 and m.name.lower() != argv[2].lower():
            continue
        print(f'module {m.name}')
        for s in m.segs[1:]:
            print(f'  seg {s.name:<12} class {s.cls:<8} {s.length:6} bytes  '
                  f'fixup bytes {sum(s.mask)}')
        for n, (sname, off, _) in sorted(m.publics.items(), key=lambda x: (str(x[1][0]), x[1][1])):
            print(f'  pub {sname}:{off:04X}  {n}')


if __name__ == '__main__':
    main(sys.argv)
