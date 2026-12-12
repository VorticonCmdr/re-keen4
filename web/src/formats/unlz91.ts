/**
 * LZEXE 0.91 decompressor for retail KEEN4.EXE.
 * Direct TypeScript port of tools/unlz91.py returning the raw unpacked load image.
 */

export function unpackLzexe91(data: Uint8Array): Uint8Array {
  if (data.length < 0x20 || data[0] !== 0x4d || data[1] !== 0x5a) {
    throw new Error('Not a valid MZ executable');
  }
  const sig = String.fromCharCode(data[0x1c], data[0x1d], data[0x1e], data[0x1f]);
  if (sig !== 'LZ91') {
    throw new Error(`Expected LZ91 signature, found ${sig}`);
  }

  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  const hdrParas = view.getUint16(8, true);
  const cs = view.getUint16(22, true);
  const base = hdrParas * 16;
  const stub = base + cs * 16;

  // Header inside LZEXE stub: [ip, cs, sp, ss, comp_size_paras]
  const compSizeParas = view.getUint16(stub + 8, true);
  let pos = stub - compSizeParas * 16;

  const readByte = (): number => {
    if (pos >= data.length) throw new Error('Unexpected EOF in LZEXE stream');
    return data[pos++];
  };
  const readWord = (): number => {
    const lo = readByte();
    const hi = readByte();
    return lo | (hi << 8);
  };

  let buf = readWord();
  let cnt = 16;
  const readBit = (): number => {
    const b = buf & 1;
    buf >>= 1;
    cnt -= 1;
    if (cnt === 0) {
      buf = readWord();
      cnt = 16;
    }
    return b;
  };

  const out: number[] = [];
  while (true) {
    if (readBit()) {
      out.push(readByte());
      continue;
    }
    let ln: number;
    let span: number;
    if (!readBit()) {
      ln = readBit() * 2;
      ln += readBit();
      ln += 2;
      span = readByte() - 0x100;
    } else {
      const lo = readByte();
      const hi = readByte();
      span = (lo | ((hi & 0xf8) << 5) | 0xe000) - 0x10000;
      ln = hi & 7;
      if (ln === 0) {
        ln = readByte();
        if (ln === 0) break; // end of compressed image
        if (ln === 1) continue; // segment change marker
        ln += 1;
      } else {
        ln += 2;
      }
    }
    const p = out.length + span;
    if (p < 0) {
      throw new Error(`Invalid LZEXE back reference at offset ${out.length}`);
    }
    for (let i = 0; i < ln; i++) {
      out.push(out[p + i]);
    }
  }

  return new Uint8Array(out);
}
