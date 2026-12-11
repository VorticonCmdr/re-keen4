#!/usr/bin/env python3
"""Pack an MZ executable the way LZEXE 0.91 does.

Usage: lzexe91.py IN.EXE OUT.EXE

A port of the compressor in Fabrice Bellard's LZEXE 0.91 (lzexe.pas and
lzss.asm, released under the MIT license in 2025, see
https://bellard.org/lzexe/). It follows the original step by step, including
its hash chains, tie-breaking and the "ecart" bookkeeping that sizes the
unpacker's memory block, so that the output is byte-identical to what
LZEXE.EXE writes.

LZEXE 0.91: Copyright (c) 1989-1990 Fabrice Bellard, MIT license
(full text in tools/LICENSE-LZEXE).
"""
import struct
import sys

# The unpacker stub that LZEXE 0.91 appends (exepack.asm, 330 bytes),
# as assembled in LZEXE.EXE 0.91. Copyright (c) 1989-1990 Fabrice Bellard, MIT license.
EXEPACK = bytes.fromhex(
    '060e1f8b0e0c008bf14e89f78cdb031e0a008ec3fdf3a453b82b0050cb2e8b2e'
    '08008cda89e83d00107603b8001029c529c229c38eda8ec3b103d3e089c1d1e0'
    '48488bf08bf8f3a509ed75d8fc8ec28edb31f631ffba1000ad89c5d1ed4a7505'
    'ad89c5b2107303a4ebf131c9d1ed4a7505ad89c5b2107222d1ed4a7505ad89c5'
    'b210d1d1d1ed4a7505ad89c5b210d1d14141acb7ff8ad8e91300ad8bd8b103d2'
    'ef80cfe080e407740c88e14141268a01aae2faeba6ac08c074343c01740588c1'
    '41ebea89fb83e70f81c70020b104d3eb8cc001d82d00028ec089f383e60fd3eb'
    '8cd801d88ed8e972ff2a4641422a0e1fbe58015b83c31089da31ffac08c07416'
    'b40001c78bc783e70fb104d3e801c28ec226011debe5ad09c0750881c2ff0f8e'
    'c2ebd83d010075da8bc38b3e04008b36060001c6010602002d10008ed88ec031'
    'dbfa8ed68be7fb2eff2f'
)
assert len(EXEPACK) == 330

BUFSIZE = 0x2000
RIEN = BUFSIZE * 2
LENMAX = 253
TABSIZE = 4096
TABAND = 0x0FFF


class Packer:
    def __init__(self, data):
        self.inp = data
        self.inpos = 0
        self.out = bytearray()
        # memory model of the asm: word arrays indexed by byte offset / 2
        self.tbuf = bytearray(BUFSIZE + LENMAX + 1)
        self.rson = [RIEN] * (BUFSIZE + TABSIZE + 1)
        self.dad = [RIEN] * (BUFSIZE + 1)
        self.masque = 1
        self.codebuf = 0
        self.codechars = bytearray()
        self.ecart = 0
        self.ecartmax = 0
        self.segsize = 0
        self.bp = 0

    # ---- input -----------------------------------------------------------
    def getc(self):
        if self.inpos >= len(self.inp):
            return None
        c = self.inp[self.inpos]
        self.inpos += 1
        return c

    # ---- output ----------------------------------------------------------
    def put_code_buf(self):
        chunk = struct.pack('<H', self.codebuf) + self.codechars
        self.ecart += len(chunk)
        self.out += chunk
        self.masque = 1
        self.codebuf = 0
        self.codechars = bytearray()

    def put_bit(self, b):
        if b:
            self.codebuf |= self.masque
        self.masque = (self.masque << 1) & 0xFFFF
        if self.masque == 0:
            self.put_code_buf()

    def put_ch(self, c):
        self.codechars.append(c & 0xFF)

    # ---- dictionary --------------------------------------------------------
    # Nodes are stored as byte offsets (2 * index), the way the asm does it.
    def head(self, r):
        w = self.tbuf[r] | (self.tbuf[r + 1] << 8)
        return (w & TABAND) * 2 + RIEN + 2

    def _link(self, si, di):
        """Insert node di (byte offset) at the head of chain si (byte offset)."""
        bx = self.rson[si >> 1]
        self.rson[di >> 1] = bx
        self.dad[bx >> 1] = di
        self.rson[si >> 1] = di
        self.dad[di >> 1] = si

    def insert_node(self, r):
        self._link(self.head(r), r * 2)

    def delete_node(self, s):
        bx = self.dad[s]
        if bx != RIEN:
            self.rson[bx >> 1] = RIEN
            self.dad[s] = RIEN

    def test_match(self, r):
        tb = self.tbuf
        hd = self.head(r)
        target = bytes(tb[r + 1:r + LENMAX])          # LENMAX-1 bytes compared
        ax = LENMAX - 1
        bx = hd
        while True:
            bx = self.rson[bx >> 1]
            if bx == RIEN:
                break
            node = bx >> 1
            cand = tb[node + 1:node + LENMAX]
            if cand == target:
                self.bp = bx
                ax = 0xFFFF
                break
            k = 0
            while cand[k] == target[k]:
                k += 1
            cx = (LENMAX - 1) - (k + 1)
            if cx >= ax:
                continue
            self.bp = bx
            ax = cx
        di = r * 2
        self.matchlen = (LENMAX - ax - 1) & 0xFFFF
        if self.matchlen & 0x8000:
            self.matchlen -= 0x10000
        self.matchpos = (((di - self.bp) & 0xFFFF) >> 1) & (BUFSIZE - 1)
        self.matchnpos = (-self.matchpos) & 0xFFFF
        self._link(hd, di)

    # ---- main loop -----------------------------------------------------------
    def compress(self):
        tb = self.tbuf
        di = BUFSIZE - LENMAX
        n = 0
        while n < LENMAX:
            c = self.getc()
            if c is None:
                break
            tb[di + n] = c
            n += 1
        self.lenrest = n
        di = BUFSIZE - LENMAX
        si = 0
        self.test_match(di)

        while True:
            if self.matchlen > self.lenrest:
                self.matchlen = self.lenrest
            ml = self.matchlen
            if ml < 2 or (ml == 2 and self.matchpos >= 256):
                self.matchlen = 1
                self.put_bit(1)
                self.put_ch(tb[di])
            else:
                self.put_bit(0)
                if ml <= 5 and self.matchpos < 256:
                    self.put_bit(0)
                    v = ml - 2
                    self.put_bit(v & 2)
                    self.put_bit(v & 1)
                    self.put_ch(self.matchnpos)
                else:
                    self.put_bit(1)
                    self.put_ch(self.matchnpos)
                    al = ((self.matchnpos >> 8) << 3) & 0xFF
                    if ml <= 9:
                        self.put_ch(al | (ml - 2))
                    else:
                        self.put_ch(al)
                        self.put_ch(ml - 1)
            ml = self.matchlen

            self.ecart -= ml
            while self.ecart < 0:
                self.ecartmax += 1
                self.ecart += 16

            self.segsize += ml
            if self.segsize >= 0xA000:
                self.put_bit(0)
                self.put_bit(1)
                self.put_ch(0x00)
                self.put_ch(0xF0)
                self.put_ch(0x01)
                self.segsize = 0

            first = True
            while True:
                if not first:
                    self.insert_node(di)
                first = False
                self.delete_node(si)
                c = self.getc()
                if c is not None:
                    tb[si] = c
                    if si < LENMAX - 1:
                        tb[si + BUFSIZE] = c
                else:
                    self.lenrest -= 1
                si = (si + 1) & (BUFSIZE - 1)
                di = (di + 1) & (BUFSIZE - 1)
                self.matchlen -= 1
                if self.matchlen == 0:
                    break
            self.test_match(di)
            if self.lenrest <= 0:
                break

        self.put_bit(0)
        self.put_bit(1)
        self.put_ch(0x00)
        self.put_ch(0xF0)
        self.put_ch(0x00)
        self.put_code_buf()
        return bytes(self.out), self.ecartmax


def pack(exe):
    h = list(struct.unpack_from('<16H', exe.ljust(0x20, b'\0'), 0))
    if h[0] != 0x5A4D:
        raise ValueError('not an MZ executable')
    if h[12] == 0x1C and h[3] == 0 and h[14] == 0x5A4C:
        raise ValueError('already packed with LZEXE')
    codesize = (h[2] - 1) * 512 + (h[1] if h[1] else 512)
    if codesize != len(exe):
        raise ValueError(f'file has {len(exe)} bytes, header says {codesize} (overlays?)')

    relocs = []
    for i in range(h[3]):
        off, seg = struct.unpack_from('<HH', exe, h[12] + 4 * i)
        relocs.append(off + seg * 16)

    image = exe[h[4] * 16:codesize]
    lz, ecartmax = Packer(image).compress()
    lzsizepar = (len(lz) + 15) // 16
    decalage = ecartmax + 16
    body = bytearray(lz.ljust(lzsizepar * 16, b'\0'))

    # unpacker stub: 7-word header, code, compressed relocation table
    table = bytearray()
    tmp = 0
    for r in sorted(relocs):
        while r - tmp > 0xFFF0:
            table += b'\0\0\0'
            tmp += 0xFFF0
        if r - tmp <= 255:
            table.append(r - tmp)
        else:
            table += b'\0' + struct.pack('<H', r - tmp)
        tmp = r
    table += b'\0\x01\0'
    dcmpsize = 0x0E + len(EXEPACK) + len(table)
    dcmpsizepar = (dcmpsize + 15) // 16
    hcmp = struct.pack('<7H', h[10], h[11], h[8], h[7], lzsizepar, decalage, dcmpsize)

    total = 0x20 + len(body) + dcmpsize
    n = decalage + dcmpsizepar + 9
    maxalloc = 0xFFFF if h[6] > 0xFFFF - n else h[6] + n
    header = struct.pack('<16H', 0x5A4D, total % 512, (total + 511) // 512, 0, 2,
                         (h[5] + n) & 0xFFFF, maxalloc,
                         lzsizepar + decalage + dcmpsizepar, 0x0080, 0,
                         0x000E, lzsizepar, 0x001C, 0, 0x5A4C, 0x3139)
    return header + bytes(body) + hcmp + EXEPACK + bytes(table)


def main(argv):
    if len(argv) != 3:
        sys.exit(__doc__)
    exe = open(argv[1], 'rb').read()
    out = pack(exe)
    open(argv[2], 'wb').write(out)
    print(f'{len(exe)} -> {len(out)} bytes -> {argv[2]}')


if __name__ == '__main__':
    main(sys.argv)
