# Commander Keen 4 — Research Notes

Notes on *Commander Keen in Goodbye, Galaxy! Episode IV: Secret of the Oracle*
(id Software, 1991), studied from the v1.4 EGA release.

The game files themselves live in `game/` and are not part of this repository.

## Index

- [Game files](game-files.md): what is in the release and how to identify it
- [KEEN4.EXE analysis](exe-analysis.md): EXE packing (LZEXE 0.91), the unpacked reference, compiler (Borland C++)
- [Toolchain](toolchain.md): Borland C++ 3.1, medium model, how the tools are installed and run
- [Binary map](binary-map.md): code modules, far data, resource headers, DGROUP layout
- [References](references.md): official sibling sources and their build settings
- [Compiler options](compiler-options.md): which BCC options produced the code, with evidence
- [Matching workflow](workflow.md): compile, compare, link and verify (phases 5–7)
- [Matching plan](matching-plan.md): actionable handoff guide for executing phases 5–7
- [Reconstruction plan](reconstruction-plan.md): how to get to source that rebuilds the EXE byte for byte
- [HD graphics packs](hd-graphics-packs.md): replacing the graphics of the Rust/web engine with high-resolution art

## Tools

- [`tools/unlz91.py`](../tools/unlz91.py): unpacks an LZEXE 0.91 executable into a runnable EXE
- [`tools/lzexe91.py`](../tools/lzexe91.py): packs like LZEXE 0.91, byte for byte (Python port of Bellard's MIT-licensed source)
- [`tools/roundtrip.sh`](../tools/roundtrip.sh): unpacks, repacks and compares with the shipped `KEEN4.EXE`

- [`tools/fatimg.py`](../tools/fatimg.py): lists or extracts files on FAT12/16 floppy images
- [`tools/cajoin.py`](../tools/cajoin.py): joins Borland installer split archives (`.CA1`, `.CA2`, ...)
- [`tools/omf.py`](../tools/omf.py): reads OMF object files and libraries
- [`tools/libmatch.py`](../tools/libmatch.py): finds library modules in the program image
- [`tools/segmap.py`](../tools/segmap.py): maps code modules and far data from the relocation table
- [`tools/objdiff.py`](../tools/objdiff.py): compares a compiled object with the image, function by function
- [`tools/build.sh`](../tools/build.sh): compiles and links `src/` in DOSBox, then verifies
- [`tools/progress.py`](../tools/progress.py): matching progress per module
- [`tools/verify.py`](../tools/verify.py): checks a rebuilt EXE against the original and the shipped file
- [`tools/dos.sh`](../tools/dos.sh): runs DOS commands (BC 3.1) in a headless DOSBox

Generated files go in `work/`, which git ignores.
