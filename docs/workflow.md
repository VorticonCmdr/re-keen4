# Matching workflow (phases 5–7)

The tools for writing source that rebuilds `KEEN4.EXE` byte for byte. The
reconstructed C and assembly go in `src/`. Writing it is your work. These tools
compile it, compare it with the original, and verify the final EXE.

## Setup (once)

```sh
tools/roundtrip.sh        # makes work/KEEN4U.EXE and work/keen4.bin (the target)
```

Borland C++ 3.1 has to be installed in `work/tc/bc31` ([toolchain](toolchain.md)).

## Phase 5: match one function at a time

1. Pick a module from [binary-map](binary-map.md) and note its start address.
2. Write the C file, compile it with the options from [compiler-options](compiler-options.md):

   ```sh
   tools/dos.sh -d src "bcc -c -mm -G -O -K -f- -IC:\WORK\TC\BC31\INCLUDE MYMOD.C > OUT.TXT"
   ```

3. Compare with the original at the module's start address:

   ```sh
   python tools/objdiff.py work/keen4.bin src/MYMOD.OBJ 1D573 -v
   ```

   Functions are delimited by the public symbols. Fixup bytes are wildcards, so
   addresses don't need to match yet. At the first differing byte the tool shows both
   versions disassembled side by side. Use a Python with `capstone` for the
   disassembly (for example `/Users/valentin/projects/dosgames/Reachfor/compiler/venv/bin/python`).

4. Change the source until every function says `MATCH`.

**Validated:** BC 3.1's own `rand.c`, compiled with `-mm -O -k- -zC_TEXT`, gives
`MATCH` for both functions at image address 0x9AE.

Function order within a module follows the source, and static functions count too:
they are called with `push cs; call near` and don't appear as public symbols. Put a
function where it sits in the image.

## Phase 6: link

`src/modules.txt` lists the modules in link order, one per line:

```
# address  file        extra options
3D60       MOD01.C
...
1879D      MOD17.ASM
```

```sh
tools/build.sh            # compile all, link, verify
python tools/progress.py  # bytes in matching functions, per module
```

`build.sh` uses the settings found so far:

| Setting | Value | Why |
|---------|-------|-----|
| startup | `C0M.OBJ` first, then the modules in list order, `CM.LIB` last | [toolchain](toolchain.md), [binary-map](binary-map.md) |
| `BCC_OPTS` | `-c -mm -G -O -K -f-` | [compiler-options](compiler-options.md) |
| `TASM_OPTS` | `/MX /ZI /O` | as in id's released projects; to be confirmed |
| `TLINK_OPTS` | `/c /i /x` | `/i` tested: only with it does TLINK store BSS in the file and give min alloc 0, as in the original |

Linker facts from tests with TLINK 5.1:

- It rewrites far calls/jumps to targets in the same segment as `nop; push cs; call`
  and `nop; nop; jmp`, with or without `/P-`.
- Header layout: relocation table at 0x3E, the TLINK signature `01 00 FB 50 6A 72` at
  0x1C, the header padded to a 512-byte boundary, relocations in fixup order. For
  Keen 4 that predicts a 12,288-byte header (0x3E + 2,929 × 4, rounded up). LZEXE kept
  none of this, so it can't be checked. A correct build gets it right on its own.
- Data layout: BC puts uninitialized globals in reverse declaration order; initialized
  data stays in source order.

## Phase 7: verify

```sh
python3 tools/verify.py build/KEEN4.EXE
```

1. **Image:** byte-for-byte against `work/KEEN4U.EXE`. Differences are listed per module.
2. **Header values:** CS:IP, SS:SP, min/max alloc, and the set of relocations.
3. **Packed:** packs with `tools/lzexe91.py` and compares with `game/KEEN4.EXE`.

`RESULT: MATCH` means the rebuilt EXE packs to exactly the shipped file. Tested on the
reference (passes) and on a copy with 4 flipped bytes (fails, each difference shown
in its module).
