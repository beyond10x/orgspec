#!/bin/sh
# Classify a change from the changed paths on standard input.
#
#   scripts/planning-only.sh --class < paths
#       prints planning, docs-site or code.
#   scripts/planning-only.sh < paths
#       exits 0 for planning only, or 1 for docs-site and code.
#
# Markdown outside the site's sources, .engineering/, design/ and research/ are planning.
# Published references and the site's sources need the site build. Other paths need both gates.

set -eu

case $#:${1-} in
  0:) print_class=0 ;;
  1:--class) print_class=1 ;;
  *) echo "usage: scripts/planning-only.sh [--class] < paths" >&2; exit 2 ;;
esac

planning=0 site=0 code=0
while IFS= read -r path || [ -n "$path" ]; do
  case "$path" in
    '') ;;
    docs/* | website/* | design/building-blocks.md | design/organization-types.md | kpis/README.md) site=1 ;;
    .engineering/* | design/* | research/*) planning=1 ;;
    blocks/* | crates/* | types/* | organizations/*) code=1 ;;
    *.md) planning=1 ;;
    *) code=1 ;;
  esac
done

if [ "$code" = 1 ] || [ "$planning$site" = 00 ]; then
  class=code
elif [ "$site" = 1 ]; then
  class=docs-site
else
  class=planning
fi
if [ "$print_class" = 1 ]; then
  printf '%s\n' "$class"
elif [ "$class" = planning ]; then
  echo planning-only
else
  echo "not planning-only: $class"
  exit 1
fi
