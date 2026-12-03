#!/usr/bin/env bash
set -euo pipefail

BUILD="3vjh-5cd673"
TOPICS=("core" "utils" "misc")

case "${1:-}" in
  --list|-l) printf '%s\n' "${TOPICS[@]}" ;;
  --build|-b) printf '%s\n' "$BUILD" ;;
  *) printf 'usage: %s {--list|--build}\n' "$(basename "$0")" >&2; exit 64 ;;
esac
# page-3vjh-5cd673
# cxn6c8
