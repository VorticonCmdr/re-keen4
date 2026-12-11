# KEEN4.EXE analysis

## Summary

- **Packer:** LZEXE 0.91. Unpacking and repacking reproduce the shipped file byte for byte.
- **Compiler:** Borland C++ 2.0 or 3.0 (runtime library copyright 1991)

## Packing: LZEXE 0.91

The file is a DOS MZ executable. Its header fields are:

| Offset | Field               | Value  | Notes                                     |
|--------|---------------------|--------|-------------------------------------------|
| 0x02   | Bytes in last page  | 0x00C2 |                                           |
| 0x04   | Pages (512 B)       | 0x00D0 | (0xD0−1)·512 + 0xC2 = 106,178, the file size |
| 0x06   | Relocation count    | 0      | The packer stores relocations itself      |
| 0x08   | Header size (paras) | 0x0002 | 32-byte header                            |
| 0x0A   | Min alloc (paras)   | 0x25A8 |                                           |
| 0x0C   | Max alloc (paras)   | 0xFFFF |                                           |
| 0x0E   | SS:SP               | 3EB3:0080 | The unpacker's stack                   |
| 0x14   | CS:IP               | 1914:000E | Entry point of the LZEXE unpacker      |
| 0x18   | Relocation table    | 0x001C |                                           |
| 0x1C   | Signature           | `LZ91` | Marks LZEXE 0.91                          |

LZEXE was a freeware DOS packer by Fabrice Bellard. A packed EXE carries a small
unpacking routine that runs first, decompresses the program in memory, applies
the relocations and jumps to the original entry point. The point was a smaller
file for downloads and floppies.

### Unpacking and repacking

Two tools turn the shipped file into the unpacked original and back:

- [`tools/unlz91.py`](../tools/unlz91.py) unpacks: it decompresses the image,
  decodes the relocation table and writes a runnable MZ executable.
- [`tools/lzexe91.py`](../tools/lzexe91.py) packs: a step-by-step Python port of
  the compressor in LZEXE 0.91, from the source Bellard released under the MIT
  license in 2025 (<https://bellard.org/lzexe/>).
- [`tools/roundtrip.sh`](../tools/roundtrip.sh) runs both and compares the result
  with the shipped file.

```sh
tools/roundtrip.sh     # writes work/KEEN4U.EXE, the unpacked reference
```

**Verified (2026-12-11):**

- The unpacked EXE runs in DOSBox: the startup screen, the intro, the title and
  the attract-mode demo all work.
- Packing the unpacked EXE with `tools/lzexe91.py` gives a file byte-identical
  to the shipped `KEEN4.EXE`.
- Packing it with the real `LZEXE.EXE` 0.91 in DOSBox also gives a byte-identical file.

So the unpacked EXE is the target for the reconstruction. A build that matches it
byte for byte also matches the shipped file after packing.

| Unpacked reference `work/KEEN4U.EXE` | Value |
|---------------------------------------|-------|
| Size        | 264,864 bytes (11,776-byte header + 253,088-byte image) |
| Relocations | 2,929 |
| CS:IP       | 0000:0000 |
| SS:SP       | 3DC2:0080 |
| Min alloc   | 0x0000 paragraphs |
| Max alloc   | 0xFFFF paragraphs |
| MD5         | `3f0241741ec7b252e0eeecf955347fa4` |
| SHA-256     | `f9826f18527e6493c6d77ab3ce1618b1ecd22a0d688f3da0af452449accdbed2` |
| Image only, SHA-256 | `1b25241b71210516d35339257898d5767a48bcc561bae74848210b84dc8097cb` |

The header hashes describe this tool's rebuilt header, not the original one (see below).
The image hash is the one that matters.

### What LZEXE keeps and what it loses

From the LZEXE source (`lzexe.pas`):

**Kept exactly:**

- **The load image, as stored in the original file.** LZEXE compresses every byte
  after the header, so the 253,088-byte image is the original byte for byte. That
  includes 29,810 trailing zero bytes (0x7472), which the original linker wrote
  into the file instead of leaving them to the memory allocation.
- **Entry point and stack:** CS:IP 0000:0000, SS:SP 3DC2:0080. The stack top is
  exactly the end of the image.
- **Min alloc.** The packed header stores the original value plus a computed amount,
  which gives exactly **0** for the original.
- **The relocation targets**, as linear addresses.

**Lost:**

- **Header size and padding.** LZEXE skips the header, so its length and any
  padding bytes are gone. The rebuilt header puts the table at 0x1C and pads to
  512 bytes. The TLINK header layout will have to be inferred.
- **Relocation order and segment:offset form.** LZEXE converts each entry to a
  linear address and sorts them, so the original order and the segment:offset
  split are gone. Both come out of the linker, so the reconstruction can produce them,
  but there is nothing to check them against.
- **Max alloc, partly.** The packed value 0xFFFF only shows the original was at
  least 0xDA57. 0xFFFF, the linker default, is assumed.
- **Header checksum and overlay number.** These were probably 0, but that can't be confirmed.

In short, only the image and a few header fields can be checked byte for byte.
The rest of the header gets reconstructed from what TLINK normally writes.

## Compiler: Borland C++

The unpacked image contains Borland's C runtime library and its standard messages:

```
Borland C++ - Copyright 1991 Borland Intl.
Null pointer assignment
Divide error
Abnormal program termination
print scanf : floating point formats not linked
```

- The entry point at offset 0000:0000 of the first segment matches Borland's
  startup module (`c0.obj`). The packed file also still shows its start, including the
  DOS version check (`mov ah,30h; int 21h`).
- "Borland C++" rules out Turbo C. Turbo C++ calls itself "Turbo C++".
- The 1991 copyright fits **Borland C++ 2.0** or **3.0**. Borland C++ 3.1 says 1992.

### Open questions

- **2.0 or 3.0?** Compare the startup and runtime code byte for byte against both
  versions' libraries. The community reconstruction of the Keen 4–6 source reportedly
  used Borland C++ 2.0 to rebuild matching EXEs. *(Not yet verified.)*
- **Memory model.** Likely medium or large. To be found from the call and return
  instructions (far calls) in the code.
