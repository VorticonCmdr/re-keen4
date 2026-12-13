/* Stage-6 symbol unification.
   The reconstruction named inter-module call targets with ad-hoc per-pass
   conventions (modN_XXXX / mN_XXXX / role_XXXX), where XXXX is the target's
   image segment-relative offset. The DEFINING module exports the same function
   under a readable local name, so the ad-hoc name is undefined at link.

   Each #define below renames a caller's reference to the real public name of
   the defining module. The emitted far call is byte-IDENTICAL -- only the
   FIXUP's external-symbol name changes, not the instruction bytes -- so this
   is byte-exact-neutral (fdiff masks the reloc slot) and resolves at link
   because the target is already PUBLIC in its module.

   Mappings are verified by matching the caller offset (image seg-relative) to
   the defining module's OBJ public offset via a consistent per-module delta
   (module 2 = +8). See docs/stage6-link.md. */
#ifndef K4_UNIFY_H
#define K4_UNIFY_H

/* ---- module 2 = K4_MOD02 (delta +8 vs OBJ publics) ---- */
#define mod2_0FCC	SetupGameLevel		/* OBJ 0x0FC4 */
#define mod2_18A1	PlayEndSequence		/* OBJ 0x1899 */
#define mod2_19B3	Func5E13		/* OBJ 0x19AB */
#define mod2_1A1A	LoadLevelChunk		/* OBJ 0x1A12 */
#define mod2_1BE4	InsertHighScore		/* OBJ 0x1BDC */
#define mod2_1D35	LoadWorldMap		/* OBJ 0x1D2D */

#endif
