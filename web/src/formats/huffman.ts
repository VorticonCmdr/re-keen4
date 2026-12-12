/**
 * id Software 255-node Huffman decoder used by EGAGRAPH.CK4 and AUDIO.CK4.
 */

export interface HuffNode {
  bit0: number;
  bit1: number;
}

export function parseHuffDict(bin: Uint8Array, offset: number): HuffNode[] {
  const view = new DataView(bin.buffer, bin.byteOffset, bin.byteLength);
  const nodes: HuffNode[] = new Array(255);
  for (let i = 0; i < 255; i++) {
    nodes[i] = {
      bit0: view.getUint16(offset + i * 4, true),
      bit1: view.getUint16(offset + i * 4 + 2, true),
    };
  }
  return nodes;
}

export function huffExpand(
  src: Uint8Array,
  srcOffset: number,
  outLen: number,
  nodes: HuffNode[],
): Uint8Array {
  const out = new Uint8Array(outLen);
  let node = 254;
  let bit = 0;
  let byteIdx = srcOffset;
  let outIdx = 0;
  let curByte = byteIdx < src.length ? src[byteIdx] : 0;

  while (outIdx < outLen) {
    const b = (curByte >> bit) & 1;
    bit += 1;
    if (bit === 8) {
      bit = 0;
      byteIdx += 1;
      curByte = byteIdx < src.length ? src[byteIdx] : 0;
    }
    const next = b === 0 ? nodes[node].bit0 : nodes[node].bit1;
    if (next < 256) {
      out[outIdx++] = next;
      node = 254;
    } else {
      node = next - 256;
      if (node < 0 || node >= 255) {
        throw new Error(`Invalid Huffman node index ${node}`);
      }
    }
  }
  return out;
}
