# Commander Keen 4 — Research Notes

Notes on *Commander Keen in Goodbye, Galaxy! Episode IV: Secret of the Oracle*
(id Software, 1991), studied from the v1.4 EGA release.

The game files themselves live in `game/` and are not part of this repository.

## Index

- [Game files](game-files.md): what is in the release and how to identify it
- [KEEN4.EXE analysis](exe-analysis.md): EXE packing (LZEXE 0.91), the unpacked reference, compiler (Borland C++)
- [Reconstruction plan](reconstruction-plan.md): how to get to source that rebuilds the EXE byte for byte

## Tools

- [`tools/unlz91.py`](../tools/unlz91.py): unpacks an LZEXE 0.91 executable into a runnable EXE
- [`tools/lzexe91.py`](../tools/lzexe91.py): packs like LZEXE 0.91, byte for byte (Python port of Bellard's MIT-licensed source)
- [`tools/roundtrip.sh`](../tools/roundtrip.sh): unpacks, repacks and compares with the shipped `KEEN4.EXE`

Generated files go in `work/`, which git ignores.
