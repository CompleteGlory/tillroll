#!/usr/bin/env bash
# Runs the example on this computer, prints to a stand-in printer, and builds
# the release app: flutter/tool/check_example.sh linux|windows|macos
set -euo pipefail
device=$1
cd "$(dirname "$0")/../example"
python=$(command -v python3 || command -v python)
work=$(mktemp -d)
trap 'kill "${printer:-}" 2>/dev/null || true; rm -rf "$work"' EXIT

cat > "$work/printer.py" <<'P'
import hashlib, socket
server = socket.create_server(("127.0.0.1", 19100))
print("ready", flush=True)
while True:
    link, _ = server.accept()
    job = b""
    while part := link.recv(65536):
        job += part
    if job:
        print("printed", len(job), hashlib.sha256(job).hexdigest()[:16], flush=True)
P
"$python" "$work/printer.py" > "$work/printer.log" 2>&1 &
printer=$!
for _ in $(seq 20); do grep -q ready "$work/printer.log" && break; sleep 0.5; done

run=()
[ "$device" = linux ] && run=(xvfb-run -a)
PRINTER=127.0.0.1:19100 ${run[@]+"${run[@]}"} flutter drive -d "$device" \
  --driver test_driver/app_test.dart -t test_driver/app.dart
cat "$work/printer.log"
# The receipt, then the photo. Each is tens of thousands of bytes when drawn, so
# a short job is a broken one.
awk '$1 == "printed" && $2 > 10000 { n++ } END { exit n != 2 }' "$work/printer.log"

flutter build "$device" --release

# The app must carry the file this plugin pins, not one built here. (A Mac app
# signs its copy, so the file differs there.)
if [ "$device" != macos ] && ! grep -q 'build_from_source: true' pubspec.yaml; then
  carried=$(find build -type f -name '*tillroll_flutter*' -exec sha256sum {} + | sed 's/^\\//' | cut -c1-64 | sort -u)
  for sum in $carried; do
    if grep -q "$sum" ../lib/src/hook/prebuilt_files.dart; then
      echo "the app carries the pinned file $sum"
      exit 0
    fi
  done
  echo "no pinned file in the app; found: $carried" >&2
  exit 1
fi
