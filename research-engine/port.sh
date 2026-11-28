#!/usr/bin/env bash
# Copy the staged solvability engine into a lupine-rhizo checkout.
#
#   research-engine/port.sh <rhizo-checkout>            # dry run
#   research-engine/port.sh <rhizo-checkout> --apply    # copy
#   research-engine/port.sh <rhizo-checkout> --apply --force   # overwrite differing files
#
# Only the paths listed in PORTING.md are copied. The target must look like
# lupine-rhizo (registry/claims, campaigns/v1 and data/candidates present).
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
target="${1:-}"
apply=0
force=0
for arg in "${@:2}"; do
  case "$arg" in
    --apply) apply=1 ;;
    --force) force=1 ;;
    *) echo "unknown option: $arg" >&2; exit 2 ;;
  esac
done

if [ -z "$target" ]; then
  echo "usage: $0 <rhizo-checkout> [--apply] [--force]" >&2
  exit 2
fi
for marker in registry/claims campaigns/v1 data/candidates; do
  if [ ! -e "$target/$marker" ]; then
    echo "refusing: $target has no $marker, so it is not a lupine-rhizo checkout" >&2
    exit 2
  fi
done

cd "$here"
files=()
while IFS= read -r -d '' f; do files+=("${f#./}"); done < <(
  find ./tools/solvability -type f -name '*.py' -print0
  find ./data/solvability -maxdepth 1 -type f -name '*.v1.json' -print0
  find ./docs/solvability -type f -print0
  find ./schemas -maxdepth 1 -type f -name 'solvability-*.v1.schema.json' -print0
  find ./python/tests -maxdepth 1 -type f -name 'test_solvability_*.py' -print0
)
IFS=$'\n' files=($(printf '%s\n' "${files[@]}" | LC_ALL=C sort))
unset IFS

conflicts=0
for f in "${files[@]}"; do
  dest="$target/$f"
  if [ -e "$dest" ] && ! cmp -s "$f" "$dest"; then
    if [ "$force" -eq 1 ]; then
      echo "overwrite $f"
    else
      echo "conflict  $f (exists with different content; use --force)"
      conflicts=$((conflicts + 1))
      continue
    fi
  elif [ -e "$dest" ]; then
    echo "same      $f"
    continue
  else
    echo "add       $f"
  fi
  if [ "$apply" -eq 1 ]; then
    mkdir -p "$(dirname "$dest")"
    cp "$f" "$dest"
  fi
done

if [ "$conflicts" -gt 0 ]; then
  echo "$conflicts conflict(s); nothing was overwritten" >&2
  exit 1
fi
if [ "$apply" -eq 0 ]; then
  echo "dry run: pass --apply to copy ${#files[@]} file(s)"
else
  echo "copied. Next: regenerate the report inside Rhizo and follow PORTING.md steps 2-4."
fi
