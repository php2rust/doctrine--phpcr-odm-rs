#!/usr/bin/env bash
# Record test vectors from the pinned upstream source in the PHP oracle.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
export MSYS_NO_PATHCONV=1
[[ -d upstream/doctrine/phpcr-odm ]] || { echo "Fetch upstream first" >&2; exit 1; }
mkdir -p oracle/out
tmp=$(mktemp -p oracle/out)
trap 'rm -f "$tmp"' EXIT
for name in models reference odm; do
    docker compose -f oracle/compose.yaml run --rm -T php "oracle/recorders/$name.php" > "$tmp"
    python -c 'import json,sys; json.load(open(sys.argv[1], encoding="utf-8"))' "$tmp"
    cp "$tmp" "tests/data/$name.json"
done
python scripts/reference.py
