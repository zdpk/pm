#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
snapshot_dir="$(mktemp -d)"

cleanup() {
  if [[ -n "${snapshot_dir:-}" && -d "$snapshot_dir" ]]; then
    rm -rf -- "$snapshot_dir"
  fi
}
trap cleanup EXIT

cp -R "$repo_root/dashboard-ui/dist" "$snapshot_dir/dist"
pnpm --dir "$repo_root/dashboard-ui" build

if ! diff -ru "$snapshot_dir/dist" "$repo_root/dashboard-ui/dist"; then
  echo "dashboard-ui/dist did not match a clean rebuild" >&2
  exit 1
fi
