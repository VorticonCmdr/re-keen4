import sys, struct
d = open(sys.argv[1], 'rb').read()
hdr_paras = struct.unpack_from('<H', d, 8)[0]
ip, cs = struct.unpack_from('<HH', d, 0x14)
assert d[0x1c:0x20] == b'LZ91'
base = hdr_paras * 16
csoff = base + cs * 16
o_ip, o_cs, o_sp, o_ss = struct.unpack_from('<HHHH', d, csoff)
print(f'original CS:IP={o_cs:04x}:{o_ip:04x} SS:SP={o_ss:04x}:{o_sp:04x}', file=sys.stderr)
src = base; out = bytearray()
class B:
    def __init__(s):
        s.load()
    def load(s):
        global src
        s.buf = d[src] | d[src+1] << 8; src += 2; s.cnt = 16
    def bit(s):
        b = s.buf & 1; s.buf >>= 1; s.cnt -= 1
        if s.cnt == 0: s.load()
        return b
def byte():
    global src
    v = d[src]; src += 1; return v
bs = B()
while True:
    if bs.bit():
        out.append(byte()); continue
    if not bs.bit():
        ln = bs.bit() * 2; ln += bs.bit(); ln += 2
        span = byte() - 0x100
    else:
        lo = byte(); hi = byte()
        span = (lo | ((hi & 0xF8) << 5) | 0xE000) - 0x10000
        ln = hi & 7
        if ln == 0:
            ln = byte()
            if ln == 0: break
            if ln == 1: continue
            ln += 1
        else:
            ln += 2
    p = len(out) + span
    for i in range(ln): out.append(out[p + i])
open(sys.argv[2], 'wb').write(out)
print(f'unpacked {len(out)} bytes', file=sys.stderr)
