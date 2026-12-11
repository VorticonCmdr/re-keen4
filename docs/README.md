# Commander Keen 4 — Research Notes

Notes on *Commander Keen in Goodbye, Galaxy! Episode IV: Secret of the Oracle*
(id Software, 1991), studied from the v1.4 EGA release.

The game files themselves live in `game/` and are not part of this repository.

## Index

- [Game files](game-files.md): what is in the release and how to identify it
- [KEEN4.EXE analysis](exe-analysis.md): EXE packing (LZEXE 0.91) and compiler (Borland C++)
- [Reconstruction plan](reconstruction-plan.md): how to get to source that rebuilds the EXE byte for byte

## Tools

- [`tools/unlz91.py`](../tools/unlz91.py): unpacks LZEXE 0.91 executables
