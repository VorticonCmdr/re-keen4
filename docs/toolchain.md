# Toolchain identification (phase 1)

## Result

| Item           | Finding |
|----------------|---------|
| Compiler       | **Borland C++ 3.1** (BCC 3.1, 1992) |
| Linker         | Turbo Link 5.1 (comes with BC 3.1) |
| Assembler      | Turbo Assembler 3.1 is shipped with BC 3.1. Whether id's asm was built with it is still open |
| Memory model   | **Medium** (far code, near data): startup `C0M.OBJ`, runtime `CM.LIB` |
| Floating point | None linked: no emulator or 8087 library code found |

### Evidence

1. **Startup code.** The first 712 bytes of the image are BC 3.1's `C0M.OBJ`, byte for
   byte, apart from addresses the linker fills in. BC 2.0's and 3.0's startup code differ
   in real instructions. BC 3.0 loads the environment pointer with `les di,[...]`;
   the image and BC 3.1 use `mov ax,[...]; mov es,ax`.
2. **Runtime library.** All of the first code segment (`_TEXT`, image offsets
   0x0000–0x3D60, 15.7 KB) is accounted for by the startup code plus **107 modules of BC 3.1's
   `CM.LIB`**, in library order with no foreign bytes. BC 3.0's `CM.LIB` matches only
   74 modules (BC 2.0's 47): modules such as `EXIT`, `IOERROR` (DOS error table size
   0x30 against 0x23 in 3.0), `EXEC`, `FBRK` and `SEARCHP` differ from 3.0 and match 3.1.
3. **Other libraries.** No module of BC 3.1's `MATHM.LIB`, `EMU.LIB`, `FP87.LIB`,
   `OVERLAY.LIB` or `GRAPHICS.LIB` occurs. The game uses no floating point and no overlays.
4. **Copyright string.** "Borland C++ - Copyright 1991 Borland Intl." is in the
   startup data of BC 2.0, 3.0 *and* 3.1 alike, so it does not tell them apart. (An
   earlier note here assumed 3.1 would say 1992. That was wrong.)

The memory model follows from the startup and runtime match: `CM.LIB` gives by far the
most hits of the six models (`CS`, `CC`, `CL` and `CH` give a fraction of the matches).

### Linker: far calls rewritten as near calls

Inside the image, library code that the `.LIB` file has as a far call
`9A oooo ssss` appears as `90 0E E8 rrrr` (`nop; push cs; call near`), and a far jump
`EA oooo ssss` appears as `90 90 E9 rrrr` (`nop; nop; jmp near`). The linker does
this when the caller and the target end up in the same physical segment. TLINK 5.x
lists a `/P` "pack code segments" option. Which TLINK options produce this exactly is
for phase 6 to settle by experiment.

## Getting the tools

The disk images come from WinWorld (links from the user). They live in
`work/dl/`, and the installed tools in `work/tc/bc20`, `work/tc/bc30` and `work/tc/bc31`. Git ignores both.

| Version | Release | Notes |
|---------|---------|-------|
| Borland C++ 2.0 | 1991-04 | 11 × 720 KB. BCC, TLINK 4.0 and TASM 2.51 run under emu2 |
| Borland C++ 3.0 | 1991-11 | 8 × 1.44 MB. BCC and TLINK 5.0 need DPMI, so DOSBox only |
| Borland C++ 3.0 patch disk | 1992-01 | Updates only Turbo C++ for Windows, so irrelevant |
| **Borland C++ 3.1** | 1992-06 | 15 × 1.44 MB ("Application Frameworks"). Includes the **runtime library source** (`CLIBSRC*.ZIP`) |

Steps (BC 3.1 shown, the others are the same):

```sh
# 1. copy every file off the floppy images
for f in "work/dl/bc31/"*/Disk*.img; do python3 tools/fatimg.py "$f" work/tc/bc31/disks; done
# 2. join split archives (NAME.CA1, NAME.CA2, ... -> NAME.ZIP)
python3 tools/cajoin.py work/tc/bc31/disks
# 3. unzip with Borland's UNZIP.EXE under emu2 (the archives use "implode",
#    which Python's zipfile cannot read): TASM, BIN, CMDLINE -> BIN;
#    ?LIB -> LIB; STARTUP -> LIB\STARTUP; INCLUDE -> INCLUDE
```

Notes:

- **Split archives.** Each `.CAn` part starts with a header that has to be removed. From
  the second part on, its last three bytes hold the length of the previous part's data.
  The header is 4 bytes in BC 2.0 and 3.0 and 5 bytes in 3.1. `tools/cajoin.py` works
  this out by itself. Joining without removing the headers gives corrupt files where
  a file crosses a part boundary.
- `UNZIP.EXE /t` reports no errors for any archive of the three versions.
- emu2 lives at `/Users/valentin/projects/dosgames/Reachfor/compiler/bin/emu2`. It
  runs real-mode tools (BC 2.0, UNZIP, TASM) but not the DPMI programs of BC 3.x.

## Building

`tools/dos.sh` runs DOS commands in a headless DOSBox (the dosbox-automation build),
with the repository as `C:` and BC 3.1's `BIN` on the `PATH`. A compile takes under a second.

```sh
tools/dos.sh -d work/t "bcc -c -mm -IC:\WORK\TC\BC31\INCLUDE t.c > out.txt"
python3 tools/omf.py work/t/T.OBJ
```

## Analysis tools

- `tools/omf.py`: reads OMF `.OBJ` and `.LIB` files (segments, publics, fixup positions).
- `tools/libmatch.py IMAGE LIB...`: finds library modules in the image. Fixup bytes
  are wildcards, and the linker's far-to-near rewrites are accepted.
