#!/bin/sh
# Regenerates faust/gen/*.cpp from faust/dsp/*.dsp and the Faust standard library
# (needs `faust`; the generated C++ is committed so the build does not).
set -e
cd "$(dirname "$0")"
faust --version | head -1 > gen/FAUST_VERSION
rm -f gen/*.cpp
for f in dsp/*.dsp; do
  name=$(basename "$f" .dsp)
  faust -double -cn "faust_$name" -a arch.cpp "$f" -o "gen/$name.cpp"
done
