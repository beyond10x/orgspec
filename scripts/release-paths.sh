#!/bin/sh
# Refuse a binary that records a home directory of its build machine.
set -eu
[ "$#" = 1 ] || { echo "usage: release-paths.sh <binary>" >&2; exit 2; }
[ -f "$1" ] || { echo "release-paths: no such binary" >&2; exit 2; }
if LC_ALL=C grep -a -q -E '/(home|Users)/[A-Za-z0-9_.-]+/|[A-Za-z]:[\\/]Users[\\/][A-Za-z0-9_.-]+[\\/]' "$1"; then
  echo "release-paths: binary records a build machine home directory" >&2
  exit 1
fi
