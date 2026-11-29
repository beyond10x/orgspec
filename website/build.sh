#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
mkdir -p target
stage=$(mktemp -d "$root/target/orgspec-book.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
src=$stage/src
site=$root/target/site
mkdir -p "$src/docs" "$src/design" "$src/kpis"
cp website/book.toml website/style.css "$stage/"
for guide in docs/index.md docs/getting-started.md; do
    sed 's|](../kpis/README.md)|](../kpis/index.md)|g' "$guide" > "$src/$guide"
done
cp design/building-blocks.md design/organization-types.md "$src/design/"
cp kpis/catalogue.yaml "$src/kpis/"

summary=$src/SUMMARY.md
cat > "$summary" <<'CHAPTERS'
# Summary

# Guides

- [Overview](docs/index.md)
- [Getting started](docs/getting-started.md)

# Design references

- [Building blocks](design/building-blocks.md)
- [Organization types](design/organization-types.md)
- [KPI catalogue](kpis/index.md)

# Organization types

CHAPTERS

reference() {
    file=$1
    kind=$2
    mkdir -p "$src/$(dirname "$file")"
    cp "$file" "$src/$file"
    yq -o=json '.' "$file" > "$stage/record.json"
    jq -er --arg kind "$kind" --arg filename "$(basename "$file")" -f website/reference.jq "$stage/record.json" > "$src/${file%.yaml}.md"
}
chapter() {
    printf '%s- [%s](%s)\n' "$1" "$2" "$3" >> "$summary"
}

for file in types/*.yaml; do
    reference "$file" type
    chapter '' "$(jq -er '.type' "$stage/record.json")" "${file%.yaml}.md"
done
printf '\n# Invented designs\n\n' >> "$summary"
for file in organizations/*.yaml; do
    reference "$file" example
    chapter '' "$(jq -er '.organization' "$stage/record.json")" "${file%.yaml}.md"
done

printf '\n# ESS domains\n\n' >> "$summary"
for layer in blocks/[0-9]*; do printf '%s\n' "${layer#blocks/}"; done | sort -n > "$stage/layers"
while IFS= read -r layer; do
    label="$(printf '%s' "${layer#*-}" | tr - ' ')"
    chapter '' "Layer ${layer%%-*} · $label" "blocks/$layer/index.md"
    mkdir -p "$src/blocks/$layer"
    index="$src/blocks/$layer/index.md"
    printf '# Layer %s · %s\n\n' "${layer%%-*}" "$label" > "$index"
    for file in "blocks/$layer"/*.yaml; do
        reference "$file" domain
        domain=$(jq -er '.domain' "$stage/record.json")
        chapter '  ' "$domain" "${file%.yaml}.md"
        printf -- '- [%s](%s.md) — %s\n' "$domain" "$(basename "$file" .yaml)" "$(jq -er '.summary' "$stage/record.json")" >> "$index"
    done
done < "$stage/layers"

cat kpis/README.md > "$src/kpis/index.md"
yq -o=json '.' kpis/catalogue.yaml > "$stage/record.json"
jq -er --arg kind kpi --arg filename catalogue.yaml -f website/reference.jq "$stage/record.json" >> "$src/kpis/index.md"
mdbook build "$stage" --dest-dir "$site"
# The first chapter lives under docs/. Keep its asset and article links
# relative to that directory when the same page is served at the project root.
sed 's|<head>|<head><base href="./docs/">|' "$site/docs/index.html" > "$site/index.html"
sh website/check.sh "$site" "$summary"
