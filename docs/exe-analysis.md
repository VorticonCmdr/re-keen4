# KEEN4.EXE analysis

## Summary

- **Packer:** LZEXE 0.91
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

### Unpacking

[`tools/unlz91.py`](../tools/unlz91.py) decompresses the program image:

```sh
python3 tools/unlz91.py game/KEEN4.EXE keen4.bin
```

- Packed: 106,178 bytes. Unpacked load image: 253,088 bytes.
- Original entry point: CS:IP = 0000:0000. Original stack: SS:SP = 3DC2:0080 (relative to the load segment).
- The script writes the raw load image only. It does not rebuild an MZ header or
  the relocation table, so the output cannot be run. It can be used for string
  searches and disassembly (for example, in Ghidra as a raw 16-bit x86 binary).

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
