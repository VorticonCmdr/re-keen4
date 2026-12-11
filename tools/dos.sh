#!/bin/sh
# Run DOS commands in a headless DOSBox, with the repository mounted as C:
# and Borland C++ 3.1 (work/tc/bc31) on the PATH.
#
# Usage: tools/dos.sh [-d DIR] "COMMAND" ["COMMAND"...]
#   -d DIR   directory to start in, relative to the repository (default: top)
#
# Each COMMAND is one DOS command line. Screen output is lost, so redirect
# what you need into a file (for example "bcc -c x.c > out.txt").
# Set DOSBOX to use another DOSBox binary, DOS_DEBUG=1 to print the arguments.
set -e
ROOT=$(cd "$(dirname "$0")/.." && pwd)
DOSBOX=${DOSBOX:-/Users/valentin/projects/emulator/dosbox-automation/build/dosbox}
DIR=.
if [ "$1" = "-d" ]; then
    DIR=$2
    shift 2
fi
DOSDIR=$(printf '%s' "$DIR" | tr '/' '\\')

# Prefix every user command with -c, after the setup commands.
n=$#
set -- "$@" -c "mount c \"$ROOT\"" -c "c:" -c "cd \\$DOSDIR" \
    -c "set PATH=C:\\WORK\\TC\\BC31\\BIN;Z:\\"
i=0
while [ $i -lt $n ]; do
    cmd=$1
    shift
    set -- "$@" -c "$cmd"
    i=$((i + 1))
done

[ -n "$DOS_DEBUG" ] && printf '[%s]\n' "$@"
SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy "$DOSBOX" --noprimaryconf --nolocalconf \
    --set output=texture --set cpu_cycles=max --set startup_verbosity=quiet \
    --set memsize=16 "$@" --exit >/dev/null 2>&1
