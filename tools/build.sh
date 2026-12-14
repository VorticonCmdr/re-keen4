#!/bin/sh
# Build KEEN4.EXE from the reconstructed sources and verify it (phases 5-7).
#
# Usage: tools/build.sh [--no-verify]
#
# Reads src/modules.txt: one line per module in link order,
#   ADDRESS  FILE  [extra options]
# where ADDRESS is the module start from docs/binary-map.md (hex, used by
# tools/progress.py), FILE is a .C or .ASM file in src/, and extra options
# are added to the BCC or TASM command line for that file. Lines starting
# with # are ignored.
#
# Compiler and linker settings come from the environment (defaults below,
# from docs/compiler-options.md and the phase 6 TLINK tests):
#   BCC_OPTS  default: -c -mm -G -O -f-   (-K is OFF: Keen 4 uses signed char by
#             default and the id-style `byte`/`unsigned char` where unsigned is meant;
#             confirmed because ID_US_1 USL_HardError compares a plain `char` signed)
#   TASM_OPTS default: /MX /ZI /O
#   TLINK_OPTS default: /c /i /x
# Objects go to build/, the EXE to build/KEEN4.EXE.
set -e
# Capture the flag BEFORE `set --` rebuilds $@ into the compile-command list,
# otherwise $1 is the first bcc command and --no-verify never matches.
NOVERIFY=0
[ "$1" = "--no-verify" ] && { NOVERIFY=1; shift; }
ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
LIST=src/modules.txt
[ -f "$LIST" ] || { echo "missing $LIST" >&2; exit 2; }
BCC_OPTS=${BCC_OPTS:--c -mm -G -O -Z -f- -a -Fc}
TASM_OPTS=${TASM_OPTS:-/MX /ZI /O}
TLINK_OPTS=${TLINK_OPTS:-/c /i /m}
LIB='C:\WORK\TC\BC31\LIB'
INC='C:\WORK\TC\BC31\INCLUDE'
mkdir -p build
rm -f build/*.OBJ build/KEEN4.EXE build/*.LOG build/*.MAP

# Generate the game-module (7-12) DGROUP data block as a prebuilt OMF object before the
# module loop (which passes it through to the link). (GEN_DATA=0 to skip.)
if [ "${GEN_DATA:-1}" = 1 ]; then
    "${PYBIN:-/Users/valentin/projects/dosgames/Reachfor/compiler/venv/bin/python}" \
        tools/gen_data_obj.py >/dev/null || echo "gen_data_obj failed (continuing)" >&2
fi

# Generate the 6 binary-asset OMF objects (BSAVE screen + audio/EGA/map heads + 2 Huffman dicts)
# extracted byte-exact from the image, linked in standard order after ID_VW_A. (GEN_FAR=0 to skip.)
if [ "${GEN_FAR:-1}" = 1 ]; then
    "${PYBIN:-/Users/valentin/projects/dosgames/Reachfor/compiler/venv/bin/python}" \
        tools/gen_far_obj.py >/dev/null || echo "gen_far_obj failed (continuing)" >&2
fi

# Generate the game far strings (story + level names + entry texts) as FARSTR.OBJ, one
# paragraph-aligned FAR_DATA segment per string. Linked FIRST (listed first in modules.txt) so
# the story block lands at far 0x110 (paragraph 0x1F32). (GEN_FARSTR=0 to skip.)
if [ "${GEN_FARSTR:-1}" = 1 ]; then
    "${PYBIN:-/Users/valentin/projects/dosgames/Reachfor/compiler/venv/bin/python}" \
        tools/gen_farstr_obj.py >/dev/null || echo "gen_farstr_obj failed (continuing)" >&2
fi

objs=""
set --
while read -r addr file extra; do
    case "$addr" in ''|\#*) continue ;; esac
    base=$(basename "$file" | sed 's/\.[^.]*$//' | tr '[:lower:]' '[:upper:]')
    case "$file" in
        *.[Cc]) set -- "$@" "bcc $BCC_OPTS $extra -I$INC -I..\\SRC -o..\\BUILD\\$base.OBJ $file >> ..\\BUILD\\COMPILE.LOG" ;;
        *.[Aa][Ss][Mm]) set -- "$@" "tasm $TASM_OPTS $extra $file, ..\\BUILD\\$base.OBJ >> ..\\BUILD\\COMPILE.LOG" ;;
        *.[Oo][Bb][Jj]) # prebuilt OMF object (e.g. a binary-asset data blob): pass through to the link
            if [ -f "build/$base.OBJ" ]; then : ;  # already generated (e.g. K4_DATA.OBJ)
            elif [ -f "src/$file" ]; then cp "src/$file" "build/$base.OBJ";
            elif [ -f "$file" ]; then cp "$file" "build/$base.OBJ";
            else echo "missing prebuilt object: $file" >&2; exit 2; fi ;;
        *) echo "unknown file type: $file" >&2; exit 2 ;;
    esac
    objs="$objs ${base}.OBJ"
done < "$LIST"
tools/dos.sh -d src "$@"

# Stage-6 symbol unification: inject OMF alias PUBDEFs into the freshly-compiled
# .OBJs so the reconstruction's ad-hoc inter-module placeholder names (modN_XXXX etc.)
# resolve at link. PUBDEFs add only symbol-table entries -- no code/data bytes -- so
# the linked image stays byte-for-byte exact. (ALIAS_INJECT=0 to skip.)
if [ "${ALIAS_INJECT:-1}" = 1 ]; then
    "${PYBIN:-/Users/valentin/projects/dosgames/Reachfor/compiler/venv/bin/python}" \
        tools/alias_inject.py || echo "alias_inject skipped/failed (continuing)" >&2
fi

# response file for TLINK: startup first, then the modules in list order
{
    printf '%s\\C0M.OBJ' "$LIB"
    for o in $objs; do printf ' +\r\n%s' "$o"; done
    printf '\r\nKEEN4.EXE\r\nKEEN4.MAP\r\n%s\\CM.LIB\r\n' "$LIB"
} > build/KEEN4.RSP
tools/dos.sh -d build "tlink $TLINK_OPTS @KEEN4.RSP > LINK.LOG"

tr -d '\r' < build/COMPILE.LOG | grep -iE 'error|warning' || true
tr -d '\r' < build/LINK.LOG | grep -v '^Turbo Link' | grep -v '^$' || true
[ -f build/KEEN4.EXE ] || { echo "link failed, see build/LINK.LOG" >&2; exit 1; }
[ "$NOVERIFY" = 1 ] && exit 0
python3 -I tools/verify.py build/KEEN4.EXE

# Pack the verified EXE the way the shipped game was packed (LZEXE 0.91) and compare
# the result with game/KEEN4.EXE. Uses the original packer when it is present at
# work/lzexe/LZEXE.EXE (from https://bellard.org/lzexe/lzexe91.zip; work/ is not in
# git), otherwise the tools/lzexe91.py reimplementation. Output: build/PACK/KEEN4.EXE.
# (PACK=0 to skip.)
if [ "${PACK:-1}" = 1 ]; then
    rm -rf build/PACK; mkdir -p build/PACK
    if [ -f work/lzexe/LZEXE.EXE ]; then
        cp build/KEEN4.EXE build/PACK/KEEN4.EXE
        tools/dos.sh -d build/PACK "C:\\WORK\\LZEXE\\LZEXE.EXE KEEN4.EXE > LZEXE.LOG"
        [ -f build/PACK/KEEN4.OLD ] || { echo "PACK: LZEXE did not run" >&2; exit 1; }
        packer="LZEXE 0.91"
    else
        python3 -I tools/lzexe91.py build/KEEN4.EXE build/PACK/KEEN4.EXE
        packer="tools/lzexe91.py"
    fi
    if cmp -s build/PACK/KEEN4.EXE game/KEEN4.EXE; then
        echo "PACKED:   identical to game/KEEN4.EXE ($packer)"
    else
        echo "PACKED:   DIFFERENT from game/KEEN4.EXE ($packer)" >&2
        exit 1
    fi
fi
