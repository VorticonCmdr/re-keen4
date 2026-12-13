# Compiler sourcing — RETRACTED. The compiler is already in the repo.

**Status: this brief's original premise was wrong. Do NOT hunt for another Borland
compiler.** The correct compiler, Borland C++ 3.1, is already installed at
`work/tc/bc31`. What looked like "compiler residuals" were **C-source idiom bugs** in
the reconstructions, closable with the bc31 we have. This file is kept as a record of
the mistake and its correction.

## The two facts that settle it (both already in the repo)
1. **Target build.** `docs/game-files.md`: the target is **Keen 4 v1.4 EGA,
   GT Software, 1993-07-19** (SHA-256 `2e4617f1…`), *not* the December 1991 v1.0. The
   original brief chose "Borland C++ 3.0 (Nov 1991)" by reasoning from a Dec-1991 ship
   date — a date that does not apply to this binary.
2. **Toolchain proof.** `docs/toolchain.md`: BC **3.1**'s `C0M.OBJ` matches the image's
   first 712 bytes, and **107/107** `CM.LIB` `_TEXT` modules match byte-for-byte, in
   library order. BC 3.0 matches only **74**; BC 2.0 only **47** (different `IOERROR`
   table size, different `EXIT`/`EXEC`/`FBRK`/`SEARCHP`). No BC 3.0 build can pass
   `verify.py` on `_TEXT`. **bc31 is the compiler.**

## Proof the "residuals" were source bugs, not the compiler
`ScaleViewUp` (`0x4E8E`, 733 B) was the flagship "7 compiler residuals, needs the exact
1991 compiler" function. Under the **bc31 already in the repo**, fixing only the C source
took it to **byte-exact (733/733, 0 codegen diffs)**. The bugs were:

| Symptom (was blamed on compiler) | Real C-source cause | Fix |
|---|---|---|
| Double store `mov [bp-0xa],0x21` ×2 | `step` was assigned twice in the source | duplicate the assignment |
| Inner-loop `dx` push + dead `[bp-0x14]` spill | a 4-byte `byte far *` split into two `int`s | one `byte far *src` |
| `tc`/`a5ca` `dx`-reuse, extra reloads | `((unsigned*)&tc)[1]` — `&tc` disables `-Z` | one `long g_lasttimecount`; no `&` |
| scrn init store order | `scrn[1]=scrn[0]=…` vs image `scrn[0]=scrn[1]=…` | swap |
| whole loop-tail codegen off | **wrong control flow**: `if(i!=total){…}`+`goto done` | `if(i==total)break;` then unguarded update; `if(a5c7)return;` (abort skips the `mod15_0990` cleanup) |
| `i += g_a5ce` reg-cache vs add-to-memory | loop counter declared `int` | **`unsigned i`** |

The last one is the general lesson: an `int` vs `unsigned` loop counter changes bc31's
compare form (`jbe`/`ja`) **and** its accumulate codegen (`add [mem],reg` vs load-to-reg).

## The lesson (apply to every remaining "compiler-gap" function)
When a reconstruction does not match, the cause is almost always one of these C-source
issues — never the compiler:
- a split `long`/`far *` local or global that should be a single 4-byte object;
- an accidental `&local` (or `(T*)&x`) that disables `-Z` register tracking;
- a duplicated assignment, or `goto`/explicit `return` epilogue vs `break`/fall-through;
- **signed vs unsigned** on a counter or compared value (flips `jl/jg`↔`jb/ja` and
  accumulate form);
- wrong control-flow shape (guard inverted; early-exit that skips cleanup vs one that runs it).

Re-audit the functions previously parked as "compiler residual": `RenderMaskedRow`
(the suspected dead double-epilogue — it currently builds ~6 bytes short, which is why
`ScaleViewUp`'s one remaining strict byte is a call displacement off by 6), module-7
functions, `Func5E13`, `InsertHighScore`'s `dec si` high-score shift.

## The acceptance test is still useful — as a regression guard
`tools/accept_compiler.sh` and the two probes (MakeAndMaskTable byte-exact; ScaleViewUp
733 B) remain valid as a **regression guard** on the bc31 install and on source edits —
not as a compiler search. `ScaleViewUp` now passes on bc31.
