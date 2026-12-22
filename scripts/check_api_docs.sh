#!/bin/sh
# Step 7 F: every public callable in the library sources
# (src/lib.prr entry + src/clap/*.prr modules, CL52 split) must
# be named in docs/API.md. Public = impl methods (indented
# kaj/কাজ) + top-level free functions not prefixed cl_
# (internal helpers). No Python; awk/grep only.
set -eu
cd "$(dirname "$0")/.."
names=$(awk '
  FNR == 1 { inimpl = 0 }
  /^bastobayon / { inimpl = 1 }
  /^\}/ { inimpl = 0 }
  inimpl && /^[[:space:]]+(kaj|কাজ) / {
    line = $0
    sub(/^[[:space:]]+(kaj|কাজ) /, "", line)
    sub(/\(.*/, "", line)
    print line
  }
  /^(kaj|কাজ) / {
    line = $0
    sub(/^(kaj|কাজ) /, "", line)
    sub(/\(.*/, "", line)
    if (line !~ /^cl_/) print line
  }
' src/lib.prr src/clap/*.prr | sort -u)
missing=0
total=0
for n in $names; do
  total=$((total + 1))
  if ! grep -qF -- "$n" docs/API.md; then
    echo "MISSING in docs/API.md: $n"
    missing=$((missing + 1))
  fi
done
echo "api-docs names=$total missing=$missing"
[ "$missing" = 0 ]
