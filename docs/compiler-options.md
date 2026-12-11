# Compiler options (phase 4)

Which BCC 3.1 options produced Keen 4's code. Each finding comes from test compiles
with `tools/dos.sh` (in `work/t/`), compared with idioms counted in the image.

## Findings

| Option | Keen 4 | Evidence |
|--------|--------|----------|
| `-mm` medium model | **yes** | `C0M`/`CM.LIB` match; one code segment per module, far calls between them |
| `-O` jump optimization | **yes** | Without `-O`, BCC puts `jmp $+2` (`EB 00`) before every epilogue; the game code has no `EB 00 5D CB` |
| `-G` generate for speed | **yes** | With `-G` one argument is popped with `add sp,2` instead of `pop cx`: 690 `add sp,2` after calls, 0 `pop cx` |
| `-1` 80186 instructions | **no** | No `enter`/`leave`/`push imm`/shift-by-immediate in real code (a dozen hits are data bytes decoded as code) |
| `-a` word alignment | **no** | With `-a`, word variables are even. Keen 4 has 1,341 word accesses to odd fixed addresses in modules 1–12 |
| `-k-` no standard stack frame | **probably not** | With `-k-`, functions without parameters or locals get no `push bp` frame. 442 of 447 function entries have frames; the 5 without are in assembly modules |
| `-d` merge duplicate strings | **probably not** | The same literal appears more than once close together in DGROUP (e.g. `TED5.EXE` ×4 within 0xBC–0xEF, two identical `RF_MarkTileGraphics` messages) |
| `-K` unsigned char | **NO** (off) | The zero-extend-heavy statistic comes from id's pervasive `byte`/`unsigned char` declarations, not from `-K`. Decisively off: ID_US_1 `USL_HardError` compares a plain `char c = peekb(0x40,0x49)` as `if (c < 4)` and the image uses a **signed** `jge` — `-K` would force unsigned `jae`. All four C engine modules (ID_CA/ID_MM/ID_SD/ID_VW) match byte-for-byte with `-K` either on or off (their byte code declares `byte`/`signed char` explicitly), so they don't discriminate; ID_US_1 does. id's Borland builds rely on the default **signed** `char` and write `byte` where unsigned is meant |
| `-N` stack checking | **no** | The runtime's stack overflow routine is not linked |
| floating point | **none** | No emulator or 8087 library code linked (`-f-`) |
| `-Z` suppress register reloads | **yes** | `SDL_SetTimer0` matches only with `-Z`: the third `outportb(0x40,..)` reuses `dx=0x40` instead of reloading it (`mov dx,0x40`). Confirmed by byte-matching module 18's first functions |
| `-r`, other `-O` flags | open | No clear statistical signature; settle by matching individual functions |
| `-v` debug info | no effect on code | Same code with and without `-v` in tests. The shipped EXE carries no debug data |

So Keen 4 does **not** use the sibling projects' settings unchanged. Like them it uses
medium model, `-G` and `-O`, but not `-a`, and probably neither `-d` nor `-k-`.

A suggested starting command line for matching:

```
bcc -c -mm -G -O -Z -f- <file>.c
```

Port I/O (`outportb`/`inportb`) is emitted inline (`out dx,al`) only when
`<dos.h>` is included, so the engine C modules that do port I/O must include it.

## Compiler behaviour worth knowing

Observed in test compiles. Useful for phase 5 matching and phase 6 data layout:

- **Calls within a module** use `push cs; call near` (`0E E8`), calls to other
  modules use `call far` (`9A`). TLINK can later rewrite a far call to the same segment
  as `nop; push cs; call near`.
- **Uninitialized globals are laid out in reverse declaration order** (`int i1; char c2;
  int i2;` puts `i2` at 0, `c2` at 2, `i1` at 3). Initialized data stays in order.
- **Code segments are byte-aligned**, whatever `-a` says. `-a` only affects data.
- Without `-O`: a `jmp $+2` before each epilogue. With `-k-`: no frame for functions
  without parameters or locals.
