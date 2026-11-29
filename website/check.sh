#!/bin/sh
set -eu

site=$1
summary=$2
work=$(mktemp -d "$(dirname "$site")/orgspec-links.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
find "$site" -type f | sed "s|^$site/||" > "$work/files"
sed -n 's/^[[:space:]]*- \[.*\](\(.*\)\.md)$/\1.html/p' "$summary" |
    sed 's|/README.html$|/index.html|' | LC_ALL=C sort -u > "$work/chapters"
xmllint --nonet --html --xpath '//ol[contains(@class,"chapter")]//a/@href' "$site/toc.html" 2>/dev/null |
    sed -n 's/^ href="\(.*\)"$/\1/p' | LC_ALL=C sort -u > "$work/sidebar"
test -s "$work/chapters"
diff -u "$work/chapters" "$work/sidebar"

: > "$work/attributes"
while IFS= read -r page; do
    case "$page" in *.html) ;; *) continue ;; esac
    printf '@page %s\n' "$page" >> "$work/attributes"
    xmllint --html --nonet --xpath '//@id | //@href | //@src' "$site/$page" 2>/dev/null >> "$work/attributes"
done < "$work/files"
awk -v inventory="$work/files" -f website/links.awk "$work/attributes"
printf 'Site check passed: %s sidebar chapters.\n' "$(wc -l < "$work/chapters" | tr -d ' ')"
