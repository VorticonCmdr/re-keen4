# Sourcing the exact Borland compiler for a byte-exact Keen 4 match

Goal: find the exact DOS Borland C++ build id Software used for Keen 4 (Dec 1991),
so `verify.py RESULT: MATCH` becomes reachable. This brief states the best
candidate, the evidence, concrete places to look, and a **cheap acceptance test**
to confirm a candidate before trusting it.

## What we need
- A **16-bit DOS command-line compiler** `BCC.EXE` (not the IDE, not TCW for Windows),
  plus its matching `C0M.OBJ` (medium-model startup), `CM.LIB`, `EMU.LIB`/`MATHM.LIB`,
  and `INCLUDE\` headers.
- Medium memory model (the game links `C0M.OBJ`; far code, near data).

## Best candidate: **Borland C++ 3.0** (retail, released Nov 1991)
Reasoning from evidence gathered this session:
- Keen 4 shipped **December 1991**. Borland C++ **3.1 is a 1992 release** (postdates
  the game); **2.0** is Feb 1991; **3.0** is Nov 1991 — the current Borland C++ at
  ship time.
- The shipped runtime embeds `Borland C++ - Copyright 1991 Borland Intl.` (so it is
  a *Borland C++* product, not *Turbo C++*; note this exact string is static branding
  and is identical in 2.0/3.0/3.1, so it does NOT by itself pick the version).
- Closeness test on a hard function (K4_MOD07, earlier): bc20 ~5/43, bc30 ~33/43,
  bc31 ~35/43. **2.0 is ruled out** (codegen far off; also cannot compile module 2's
  syntax cleanly). 3.0 and 3.1 are both close.

## Important caveat (read before spending money/time)
My bc30 and bc31 produce **byte-identical** output on the probe function ScaleViewUp
(both 729 bytes vs image 733, same 7 residuals). That means a generic 3.0-vs-3.1
swap likely will NOT change the result — so a different 3.0 *point release* is only
worth chasing if it is a genuinely different optimizer build. Two possibilities the
acceptance test will distinguish:
1. The shipping compiler is a specific 3.0x build whose optimizer differs from both
   my bc30 and bc31 (keeps dead stores, allocates registers differently).
2. Some residuals are **source-idiom**, not compiler — closable with the bc31 I
   already have by finding the exact original C (as was done for MakeAndMaskTable,
   which went 5 diffs -> 0 purely by idiom). Worth pursuing in parallel, free.

## The acceptance test (run on ANY candidate compiler)
A correct compiler must reproduce BOTH, with the project's flags
`bcc -c -mm -G -O -Z -f-`:

1. **MakeAndMaskTable must stay byte-exact** (regression guard). Source in
   `docs/wip/K4_MOD02_MakeAndMaskTable.c`; compare to image `0x57CB..0x5839` (110 B,
   expect DIFFS=0). Any compiler that breaks this is wrong.

2. **ScaleViewUp must reproduce the three residual signatures** that bc31/bc30 do NOT.
   Source in `docs/wip/K4_MOD02_ScaleViewUp_draft.c`; compare to image `0x4E8E`:
   - **Size 733 bytes** (bc31 emits 729 — 4 short).
   - **Double store** at image +0x55: `mov word [bp-0xa],0x21` appears **twice**
     (0x4EDE and 0x4EE3). bc31 emits it once.
   - **Inner-loop reg-alloc** (~+0x190): holds the `g_a0ef` segment in `dx`, stores a
     dead copy to `[bp-0x14]`, and `push dx` for the RenderMaskedRow list arg. bc31
     pushes the memory local instead.
   - **tc store** (~+0x267): `mov [a5ca],dx` reusing `dx` (holds TimeCount low word);
     bc31 reloads `[bp-0x12]`.
   A compiler that emits the double store and 733-byte size is the right one.

   Quick harness: append the draft to a copy of `src/K4_MOD02.C`, build with the
   candidate's INCLUDE path, and diff the `ScaleViewUp` symbol bytes against
   `work/keen4.bin[0x4E8E:]` (see the per-function strict/mnemonic diff snippets used
   throughout `docs/matching-progress.md`).

## Where to look
- **WinWorld** (winworldpc.com): "Borland C++ 3.0" and "3.1" DOS disk images (abandonware).
- **archive.org**: search `Borland C++ 3.0 1991` / `Turbo C++ 3.0` disk sets.
- Vintage-software forums / the `oldskool`/`VOGONS` community for exact point releases
  (3.0, 3.01) and OEM variants.
- Any id Software / Apogee tooling notes from 1991 naming the compiler build.

## What to deliver back into the repo
Drop the extracted tree at `work/tc/bc30real/` (BIN/BCC.EXE, LIB/, INCLUDE/), then
point a build at it and run the acceptance test above. If it passes #2, wire it into
`tools/dos.sh` (PATH + INCLUDE) and re-run `tools/progress.py`; the module-2 drafts
should then link in order and `tools/verify.py` can be attempted for real.
