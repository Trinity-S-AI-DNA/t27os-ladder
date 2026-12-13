#!/bin/bash
# Chunked chipdb transfer to win11-3070 over SSH.
# Large single-stream transfers break the WSL2 ssh pipe; 2 MiB chunks survive.
set -u
SRC="/Users/playom/t27/build/fpga/openxc7/chipdb/xc7a200tfbg484-2.bin"
DEST="~/t27/build/fpga/openxc7/chipdb/xc7a200tfbg484-2.bin"
WORK="/tmp/t27_chipdb_parts"
SSH="ssh -o ServerAliveInterval=10 -o ServerAliveCountMax=60 -p 22022 t27ssh@pangolin.reactotron.ru"

rm -rf "$WORK"
mkdir -p "$WORK"
split -b 2m "$SRC" "$WORK/part_"

echo "parts: $(ls -1 "$WORK"/part_* | wc -l)"

ssh -p 22022 t27ssh@pangolin.reactotron.ru 'mkdir -p ~/t27_chipdb_parts' || { echo "mkdir failed"; exit 1; }

fail=0
for f in "$WORK"/part_*; do
  name=$(basename "$f")
  if ! $SSH "cat > ~/t27_chipdb_parts/$name" < "$f" 2>/dev/null; then
    echo "FAIL $name"
    fail=1
  fi
done

if [ "$fail" -ne 0 ]; then
  echo "TRANSFER_FAILED"
  exit 1
fi

echo "CONCATENATING"
$SSH 'cat ~/t27_chipdb_parts/part_* > '"$DEST"' && rm -rf ~/t27_chipdb_parts && sha256sum '"$DEST"''
echo "EXIT=$?"
