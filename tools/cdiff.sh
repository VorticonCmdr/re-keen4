#!/bin/bash
# cdiff.sh -- compile one src/*.C with the exact Keen-4 flags and diff a function.
# Usage: tools/cdiff.sh <BASENAME_no_ext> <FUNCNAME> <IMG_START_HEX> <IMG_END_HEX>
#   e.g. tools/cdiff.sh M7_C105 F_C105 0xC105 0xC1CC
# The .C file must already exist at src/<BASENAME>.C and declare the function
# as a public (non-static) symbol. Compiles to build/<BASENAME>.OBJ.
set -e
cd "$(dirname "$0")/.."
BASE="$1"; FN="$2"; A="$3"; B="$4"
PY=/Users/valentin/projects/dosgames/Reachfor/compiler/venv/bin/python
tools/dos.sh -d src "bcc -c -mm -G -O -Z -f- -IC:\\WORK\\TC\\BC31\\INCLUDE -I..\\SRC -o..\\BUILD\\${BASE}.OBJ ${BASE}.C > O.TXT" >/dev/null 2>&1 || true
ERR=$(tr -d '\r' < src/O.TXT | grep -cE 'Error ' || true)
if [ "$ERR" != "0" ]; then
  echo "COMPILE ERRORS ($ERR):"
  tr -d '\r' < src/O.TXT | grep -iE 'error|warning' | head -20
  rm -f src/O.TXT
  exit 1
fi
rm -f src/O.TXT
$PY tools/fdiff.py build/${BASE}.OBJ "$FN" "$A" "$B"
