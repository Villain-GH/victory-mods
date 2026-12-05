#!/bin/bash
# Apply victory-mods to the VIctory fork checked out in the current directory.
#   apply.sh [first-person|speedometer|manual-6|all]     (default: all)
# Each set is skipped if the tree already has it. The speedometer's first
# patch (VICTORY_PANEL_SCALE) is skipped if the tree already has the panel scale.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
panel=crates/victory-gpu/src/host/panel.rs
git rev-parse --show-toplevel >/dev/null
[ -f "$panel" ] || { echo "run from the fork's source root ($panel not found)"; exit 1; }

am() {
  if ! git -c user.name="${GIT_AUTHOR_NAME:-victory-mods}" -c user.email="${GIT_AUTHOR_EMAIL:-victory-mods@localhost}" am -3 -q "$@"; then
    git am --abort || true
    echo "patch does not apply to this tree; nothing was changed" >&2
    exit 1
  fi
}

first_person() {
  if git grep -q VICTORY_FIRST_PERSON -- crates; then echo "first-person: already in this tree"; return; fi
  am "$here"/first-person/*.patch
  echo "first-person: applied"
}

speedometer() {
  if [ -f crates/victory-gpu/src/host/panel/speedometer.rs ]; then echo "speedometer: already in this tree"; return; fi
  local patches=("$here"/speedometer/*.patch)
  if grep -q VICTORY_PANEL_SCALE "$panel"; then patches=("${patches[@]:1}"); fi
  am "${patches[@]}"
  echo "speedometer: applied"
}

# Manual 6 changes the speedometer (gear, rpm), so the speedometer goes first.
manual_6() {
  if git grep -q manual_gearbox -- crates; then echo "manual-6: already in this tree"; return; fi
  speedometer
  am "$here"/manual-6/*.patch
  echo "manual-6: applied"
}

case "${1:-all}" in
  first-person) first_person ;;
  speedometer) speedometer ;;
  manual-6) manual_6 ;;
  all) first_person; manual_6 ;;
  *) echo "usage: $0 [first-person|speedometer|manual-6|all]"; exit 2 ;;
esac
