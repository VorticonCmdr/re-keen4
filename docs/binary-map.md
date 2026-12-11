# Binary map (phase 2)

How the 253,088-byte load image of the unpacked `KEEN4.EXE` is laid out. Generated
with `python3 tools/segmap.py work/KEEN4U.EXE`. Addresses are linear offsets into
the load image, frames are segment values (paragraphs).

## Overview

| Range         | Size    | Contents |
|---------------|---------|----------|
| 00000–03D60   | 15,712  | `_TEXT`: BC 3.1 startup (`C0M`, 712 bytes) + 107 runtime library modules |
| 03D60–1F210   | 111,792 | 23 game code modules, one code segment each |
| 1F210–2F350   | 65,856  | Far data: strings, tables, resource headers, far BSS |
| 2F350–3DCA0   | 59,728  | DGROUP (frame 2F35): near data, BSS, stack |

The relocation table holds 2,929 entries: 1,921 far calls (`9A`) and 1,008 other
segment references (far pointers in data, `mov ax,seg` and so on).

## Code modules

In the medium model every C module gets its own code segment (`MODULE_TEXT`), and
calls between modules are far calls, so each module shows up as one frame that far
calls go into. Within a module, BC calls with `push cs; call near`. Code segments are
byte-aligned. A module starts in the first 16 bytes of its frame, right after the
previous module's last byte.

```
code modules:
 #  frame  start  end     size   far calls in  targets  relocs
 0  0000   00000  03D60   15712           314       55       6
 1  03D6   03D60  04461    1793            68        5      99
 2  0446   04461  061B6    7509            12        6     127
 3  061B   061B6  07159    4003            10        5     148
 4  0715   07159  096CC    9587            79        8     310
 5  096C   096CC  0A335    3177             5        2      95
 6  0A33   0A335  0BD7E    6729           169       18      20
 7  0BD7   0BD7E  0DE5B    8413            21        4     111
 8  0DE5   0DE5B  0EE55    4090            30        8      53
 9  0EE5   0EE55  0FFD6    4481             6        6     201
10  0FFD   0FFD6  10D58    3458            11       10      90
11  10D5   10D58  11F80    4648             9        9      93
12  11F8   11F80  12FC1    4161            11        9      82
13  12FC   12FC1  14B4D    7052            94       18     130
14  14B4   14B4D? 15B2F    4066           128       19      23
15  15B2   15B2F  16A98    3945           112       11      48
16  16A9   16A98  1879D    7429           111       17      57
17  1879   1879D? 18C82    1253             8        3       1
18  18C8   18C82  19852    3024           110       13      11
19  1985   19852  1ADAB    5465           177       19     104
20  1ADA   1ADAB  1D52E   10115             3        1     184
21  1D52   1D52E? 1D573      69            49        2       2
22  1D57   1D573  1E584    4113           302       29      35
23  1E58   1E584  1F210    3212            82       13       0
```

- Module 0 is `_TEXT`: startup and runtime (see [toolchain](toolchain.md)).
- `?` marks a start without a `push bp; mov bp,sp` prologue, i.e. assembly code. The
  start is then taken as the byte after the previous module's last `retf`. In module 17
  three zero bytes of alignment follow. Module 14 starts with
  `push ax; push bx; push cx; ...`, which looks like an interrupt handler.
- Module 21 is only 69 bytes.
- The code ends at 0x1F210. Module 23 runs up to the first far-data block.

Names for the modules are still open. They will come from what each module does,
not from other reconstructions. A few early clues: module 18 programs the PIT
(`out 43h, 36h`), module 23 writes the EGA sequencer (port 3C4h), and module 22
is the most-called module (302 far calls).

## Far data (1F210–2F350)

| Frame | Start | Size   | Contents |
|-------|-------|--------|----------|
| 1F21  | 1F210 | 272    | binary table |
| 1F32  | 1F320 | 512    | text: "Episode Four", "Secret of the Oracle", ... |
| 1F52–1F5F | 1F520 | 16–32 each | level names ("Shadowlands", "Border Village", "Slug Village", ...) |
| 1F5F–1FA2 | 1F5F0 | 16–64 each | level entry texts ("Keen enters ...", "Keen slips into ...") |
| 1FA6–1FB3 | 1FA60 | 32–96 each | dialogue / message texts |
| 1FB6  | 1FB60 | 128    | scan code → ASCII table (unshifted) |
| 1FBE  | 1FBE0 | 128    | scan code → ASCII table (shifted) |
| 1FC6  | 1FC60 | 128    | scan code table (mostly zero) |
| 1FCE  | 1FCE0 | 48     | scan code list |
| 1FD1–2026 | 1FD10 | 64–272 each | small structure tables with far pointers (relocations inside) |
| 2032  | 20320 | 4,016  | table, not yet identified |
| 212D  | 212D0 | 656    | **audio header**: 163 ascending offsets into `AUDIO.CK4`, the last equal to its size (33,325), plus 4 bytes of padding |
| 2156  | 21560 | 14,256 | **graphics header**: 4,752 three-byte offsets into `EGAGRAPH.CK4`, the last equal to its size (513,074) |
| 24D1  | 24D10 | 23,408 | **map header**: RLEW tag 0xABCD, 100 map offsets (20 used, all inside `GAMEMAPS.CK4`), then 23,006 bytes of tile information |
| 2A88  | 2A880 | 4,752  | zero-filled far array, one byte per graphics chunk (33 references) |
| 2BB1  | 2BB10 | 14,400 | zero-filled far array (4 references) |

## DGROUP (frame 2F35, 2F350–3DCA0)

| DGROUP offset | Contents |
|---------------|----------|
| 0000–00AA     | `C0M` `_DATA` (matches BC 3.1 byte for byte) |
| 00AA–74E0     | initialized data of runtime and game modules, strings |
| 6686, 6A86    | two **Huffman dictionaries**, 1,024 bytes each (255 nodes; the only places in the image where every leaf and node value occurs exactly once) |
| 74E0–E8C8     | BSS (29,672 bytes), zeroed by the startup code (`mov di,74E0h; mov cx,0E8C8h`) |
| E8C8–E950     | `_BSSEND`, alignment, 128-byte stack (SS:SP = 3DC2:0080) |

### Clue for linking

The BSS and the stack are stored in the file as zeros, and the original header asked for
a minimum allocation of 0. TLINK normally leaves trailing uninitialized segments out of
the file and asks for them through the minimum allocation instead. Writing them out
suggests TLINK's **`/i`** option ("initialize all segments"). Phase 6 should test this.
