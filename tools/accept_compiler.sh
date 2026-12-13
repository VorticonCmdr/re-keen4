#!/bin/bash
# accept_compiler.sh VER  --  test whether a candidate Borland compiler reproduces
# the Keen 4 codegen.  VER is a dir name under work/tc/ (e.g. bc30, bc31, bc30real).
# Builds K4_MOD02 + the two docs/wip probe functions with that compiler and checks:
#   (1) MakeAndMaskTable byte-exact vs image 0x57CB  (regression guard)
#   (2) ScaleViewUp == 733 bytes AND the double-store at +0x55 appears TWICE
# A compiler that passes BOTH is the one that built the shipped EXE.
# See docs/compiler-sourcing.md.
set -e
ROOT="$(cd "$(dirname "$0")/.."; pwd)"
cd "$ROOT"
VER="${1:?usage: accept_compiler.sh <ver-dir-under-work/tc> (e.g. bc30)}"
UVER="$(echo "$VER" | tr a-z A-Z)"
PY="/Users/valentin/projects/dosgames/Reachfor/compiler/venv/bin/python"
[ -f "work/tc/$VER/BIN/bcc.exe" ] || { echo "no bcc.exe at work/tc/$VER/BIN"; exit 2; }

TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"; rm -f src/_ACC.C src/O.TXT build/_ACC.OBJ tools/_acc_dos.sh' EXIT
# Assemble a test source: clean module + the two probe drafts + their externs.
cp src/K4_MOD02.C src/_ACC.C
perl -0pi -e 's{(extern unsigned\tg_a5ce;\n)}{$1extern unsigned\tg_a0ed,g_a836,g_a5cc,g_a5ca,g_a0f5;\nextern char\tpalette2[];\nextern void\tmod22_0641(unsigned a,int b,int c,int d,int e);\nextern void\tmod15_0990(unsigned *p);\n}' src/_ACC.C
awk '/^void ScaleViewUp/{p=1} p' docs/wip/K4_MOD02_ScaleViewUp_draft.c >> src/_ACC.C
awk '/^void MakeAndMaskTable/{p=1} p' docs/wip/K4_MOD02_MakeAndMaskTable.c >> src/_ACC.C

sed "s/BC31/$UVER/g" tools/dos.sh > tools/_acc_dos.sh && chmod +x tools/_acc_dos.sh
tools/_acc_dos.sh -d src "bcc -c -mm -G -O -Z -f- -IC:\\WORK\\TC\\$UVER\\INCLUDE -I..\\SRC -o..\\BUILD\\_ACC.OBJ _ACC.C > O.TXT" >/dev/null 2>&1 || true
ERR="$(tr -d '\r' < src/O.TXT 2>/dev/null | grep -cE 'Error ' || true)"
if [ "${ERR:-1}" != "0" ]; then echo "[$VER] COMPILE FAILED ($ERR errors):"; tr -d '\r'<src/O.TXT|grep -iE 'error'|head -4; exit 1; fi

"$PY" - "$VER" <<'EOF'
import sys; sys.path.insert(0,'tools'); import omf
img=open('work/keen4.bin','rb').read(); ver=sys.argv[1]
mod=omf.read('build/_ACC.OBJ')[0]
t=[s for s in mod.segs if s and 'TEXT' in (s.name or '').upper()][0]
data=bytes(t.data); mask=bytes(t.mask) if t.mask else bytes(len(data))
pubs={n[1:]:o for n,(sn,o,_) in mod.publics.items() if sn and 'TEXT' in sn.upper()}
def frange(name):
    o=pubs[name]; nxt=[v for v in pubs.values() if v>o]; return o,(min(nxt) if nxt else len(data))
# (1) MakeAndMaskTable byte-exact
o,e=frange('MakeAndMaskTable')
mm=sum(1 for j in range(o,e) if not(mask[j]&1) and data[j]!=img[0x57CB+(j-o)])
p1 = (e-o==110 and mm==0)
# (2) ScaleViewUp size + double-store
o,e=frange('ScaleViewUp'); sz=e-o
# double-store: image has two identical `mov word [bp-0xa],imm` near the start;
# detect by counting 0xC7 0x46 0xF6 (mov word [bp-0xa],imm16) in first 0x60 bytes
import re
head=data[o:o+0x60]
ds=len(re.findall(b'\xc7\x46\xf6', head))
p2 = (sz==733 and ds>=2)
print(f"[{ver}] MakeAndMaskTable: size={e-o} diffs={mm} -> {'PASS' if p1 else 'FAIL'}")
print(f"[{ver}] ScaleViewUp:      size={sz} (want 733) double-store x{ds} (want >=2) -> {'PASS' if p2 else 'FAIL'}")
print(f"[{ver}] VERDICT: {'*** MATCH-CAPABLE COMPILER ***' if (p1 and p2) else 'not the shipping compiler'}")
sys.exit(0 if (p1 and p2) else 3)
EOF
