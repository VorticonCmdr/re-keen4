# Plan: byte-exact source reconstruction of KEEN4.EXE

## Goal

C and assembly source that, built with the original tools, produces an EXE
identical to the original, checked in two steps:

1. The linked EXE equals the **unpacked** original (header, relocation table, image).
2. Packing that EXE with LZEXE 0.91 gives the shipped file
   (SHA-256 `2e4617f1…756c43`).

Step 1 is the real target. Step 2 should follow for free, since LZEXE is deterministic.

## Phase 0: Reference target (done, 2026-12-11)

**Result:** `tools/roundtrip.sh` unpacks the shipped EXE and repacks it with a
Python port of LZEXE 0.91. The result is byte-identical to the shipped file, and
the real `LZEXE.EXE` in DOSBox gives the same bytes. The unpacked EXE runs in DOSBox.
What LZEXE keeps and loses is in [exe-analysis](exe-analysis.md#what-lzexe-keeps-and-what-it-loses).
The image, the entry point, the stack and min alloc can be checked exactly. The
header layout and relocation order can't.

Original tasks:

- Extend `tools/unlz91.py` to rebuild a complete, runnable EXE: MZ header plus the
  relocation table (LZEXE stores it compressed after the unpacker stub).
- Confirm the unpacked EXE runs in DOSBox and that re-packing it with LZEXE 0.91
  reproduces the original bytes. This proves the reference is right before any
  code is written against it.

## Phase 1: Pin the toolchain (done, 2026-12-11)

**Result:** Borland C++ 3.1, medium model, TLINK 5.1. The startup code and all of
`_TEXT` (0x0000–0x3D60) match BC 3.1's `C0M.OBJ` and 107 `CM.LIB` modules. BC 2.0
and 3.0 were ruled out. Headless builds run through `tools/dos.sh`. Details are in
[toolchain](toolchain.md).

Original tasks:

- Obtain Borland C++ 2.0 and 3.0 (with their TASM and TLINK). The user gave
  WinWorld download links for both.
- Compare the startup code (`c0?.obj`) and a few runtime functions from each
  version's libraries against the image. The matching set fixes the **compiler
  version** and the **memory model** (medium or large expected).
- Set up a scripted build inside DOSBox so a full build and compare is one command.

## Phase 2: Map the binary (largely done, 2026-12-11)

**Result** ([binary-map](binary-map.md)): 23 game code modules plus `_TEXT`, with
starts and sizes. That fixes the link order as the order of the modules in the image.
The runtime library is fully labeled. Also found: the far data blocks, the graphics,
map and audio headers, the two Huffman dictionaries, and the DGROUP layout
(initialized data, BSS, stack). Still open: module names, and splitting
DGROUP's initialized data among the modules.

Original tasks:

- **Code segments.** In the medium and large models each source module gets its own code
  segment. The relocation table and the far-call targets give the segment
  boundaries, which gives the module list and the **link order**.
- **Data segment.** Record the layout: initialized data, string literals, BSS.
  Within a module, data follows definition order, so the layout constrains the
  order of globals in the source.
- **Runtime library.** Identify and label all Borland library functions (signatures made
  from the library objects). These come from the `.LIB` and need no reconstruction.
- **Embedded data.** Find the linked-in binary blobs (graphics, map and audio headers,
  Huffman dictionaries) and extract them so they can be linked back in as objects.
- Record everything in a module table: segment, size, name, status.

## Phase 3: Reference material (done, 2026-12-11)

**Result** ([references](references.md)): official Keen Dreams, Catacomb 3-D and Wolf3D
sources cloned; their project files decoded with `PRJ2MAK`. All three use medium model,
`-G -O -Z -d -a`, and so on.

Original tasks:

- id Software released the source of sibling games built on the same engine
  generation: **Keen Dreams**, **Catacomb 3-D** and **Wolfenstein 3D**. Their
  `ID_*` modules (memory, caching, video, refresh, input, sound, user manager)
  show module structure, naming, coding style, and makefile and compiler options.
  The Keen 4 engine code will differ in detail, but these are the best guide to
  what the original source looked like.
- **Decision (2026-12-11): this reconstruction is independent.** The community
  reconstruction of Keen 4–6 is not consulted: not its source, its symbol names,
  its notes or its build setup. Only id's official source releases and Borland's
  own tools and documentation are used as references.

## Phase 4: Learn the compiler (largely done, 2026-12-11)

**Result** ([compiler-options](compiler-options.md)): `-mm -G -O`, no `-1`, no `-a`,
probably `-K`, probably neither `-d` nor `-k-`. Settling `-Z` and the finer `-O`
flags needs function-level matching.

Original tasks:

- Find the compiler options: start from the options in the released sibling
  sources, compile small test functions, and compare the idioms (stack frames,
  register variables, switch tables, 286 instructions, alignment) with the image.
- Keep notes on how source constructs map to output: declaration order drives
  register allocation and stack layout, `for` against `while` shapes, signed
  against unsigned compares, and so on. This is the knowledge that makes matching fast.

## Phase 5: Matching loop (tools ready, 2026-12-11)

**Status:** the tools are done and validated ([workflow](workflow.md)): `objdiff.py` compares an
object file per function against the image, with side-by-side disassembly, and
`progress.py` reports per module. BC 3.1's own `rand.c` was matched byte for byte to
test them. Writing the game's source is the user's part.

Original tasks:

Per function:

1. Read the disassembly or decompilation (Ghidra).
2. Write the C.
3. Compile with the pinned compiler.
4. Diff the object code against the target bytes, ignoring relocated addresses.
5. Adjust until identical, then mark it matched.

Tooling needed: a per-function diff script and a progress report (bytes and
functions matched per module).

Order of work:

1. Assembly modules (close to a direct transcription).
2. `ID_*` engine modules (closest to published reference code).
3. Shared Keen game code (play loop, physics, objects, menus).
4. Episode 4 specific code (actors, level-specific behavior, text).

## Phase 6: Link and data layout (tools ready, settings partly known)

**Status:** `build.sh` links in DOSBox in `modules.txt` order. Settled by test: TLINK
`/i` (gives the original min alloc 0 and BSS in the file); far-to-near rewrites
happen on their own; the TLINK 5.1 header layout; reverse order of uninitialized
globals. Open until there is source: `/P` and segment packing, the TASM options,
and the order of data in DGROUP.

Original tasks:

- Reproduce the link order, the segment classes and alignment, and the order of
  globals until all addresses match.
- Handle padding and uninitialized areas stored in the file, which may hold
  build-time junk and need special treatment.
- Match the MZ header fields and the relocation table order.

## Phase 7: Verify (tool ready)

**Status:** `verify.py` checks the image, the header values and the relocation set,
and packs to the shipped file's bytes. Tested on the reference and on a damaged copy.

Original tasks:

- A full build in DOSBox, then a byte compare with the unpacked reference.
- Pack with LZEXE 0.91, then compare the hash with the shipped file.
- Play-test as a sanity check.

## Risks

- **Compiler quirks.** Some functions may only match with odd source shapes;
  budget time for a stubborn tail.
- **Mixed options.** Individual modules may have been built with different
  options or by hand-tuned assembly.
- **Tool availability.** The exact compiler and TASM and TLINK builds matter;
  a patch-level difference can change output.
