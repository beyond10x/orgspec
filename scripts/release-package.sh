#!/bin/sh
# Build and verify the standalone archives of a checked-out OrgSpec release.
set -eu
umask 022
export LC_ALL=C TZ=UTC

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
targets='x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-unknown-linux-musl aarch64-unknown-linux-musl aarch64-apple-darwin x86_64-pc-windows-msvc'

refuse() {
  echo "release-package: $1" >&2
  exit 1
}

usage() {
  echo "usage: release-package.sh version | targets | assets <version> | notes <version>" >&2
  echo "       release-package.sh archive|smoke <version> <target> <binary> <directory>" >&2
  echo "       release-package.sh smoke-extracted <version> <target> <package directory>" >&2
  echo "       release-package.sh sums|verify <version> <directory>" >&2
  exit 2
}

is_version() {
  case $1 in ''|*[!0-9.]*) return 1 ;; esac
  printf '%s\n' "$1" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$'
}

archive_name() {
  case $2 in
    *-windows-*) echo "orgspec-$1-$2.zip" ;;
    *) echo "orgspec-$1-$2.tar.gz" ;;
  esac
}

binary_name() {
  case $1 in
    *-windows-*) echo orgspec.exe ;;
    *) echo orgspec ;;
  esac
}

documents() {
  printf '%s\n' LICENSE README.md
  if git -C "$root" rev-parse --is-inside-work-tree > /dev/null 2>&1; then
    git -C "$root" ls-files --deduplicate -- ':(top,glob)types/*.yaml' \
      ':(top,glob)organizations/*.yaml' ':(top,glob)organizations/broken/*.yaml'
  else
    (
      cd "$root"
      for path in types/*.yaml organizations/*.yaml organizations/broken/*.yaml; do
        [ -e "$path" ] && printf '%s\n' "$path"
      done | LC_ALL=C sort
    )
  fi
}

valid_input() {
  is_version "$1" || refuse "expected a bare version"
  case $2 in ''|*[!A-Za-z0-9_-]*) refuse "unsupported release target" ;; esac
  case " $targets " in
    *" $2 "*) ;;
    *) refuse "unsupported release target" ;;
  esac
  [ -f "$3" ] && [ ! -L "$3" ] || refuse "the binary must be a regular file"
}

make_work() {
  mkdir -p "$1"
  work=$(mktemp -d "$1/.orgspec-release.XXXXXX")
  work=$(CDPATH= cd -- "$work" && pwd)
  trap 'rm -rf -- "$work"' EXIT
  trap 'exit 1' HUP INT TERM
}

stage() {
  name=orgspec-$1-$2
  file=$(binary_name "$2")
  mkdir -p "$work/$name/types" "$work/$name/organizations/broken"
  install -m 755 -- "$3" "$work/$name/$file"
  documents > "$work/documents"
  grep -q '^types/' "$work/documents" && grep -q '^organizations/' "$work/documents" \
    || refuse "the release needs public types and example organizations"
  while IFS= read -r path; do
    [ -f "$root/$path" ] && [ ! -L "$root/$path" ] || refuse "invalid package document: $path"
    case $path in
      *.yaml)
        printf '%s\n' "$path" | grep -Eq '^(types|organizations|organizations/broken)/[a-zA-Z0-9][a-zA-Z0-9_.-]*\.yaml$' \
          || refuse "invalid package document name"
        grep -qx 'origin: invented' "$root/$path" || refuse "example without invented origin: $path"
        ;;
    esac
    install -m 644 -- "$root/$path" "$work/$name/$path"
  done < "$work/documents"
}

smoke() (
  cd "$1"
  unset ORGSPEC_TYPE_PATH
  version=$("./$2" --version) || refuse "could not read the packaged binary version"
  version=$(printf '%s' "$version" | tr -d '\r')
  [ "$version" = "orgspec $3" ] || refuse "the packaged binary version differs from $3"
  "./$2" type check types/*.yaml
  "./$2" check organizations/*.yaml
  status=0
  report=$("./$2" check --type-path types organizations/broken/agent_without_accountable_human.yaml) || status=$?
  [ "$status" = 1 ] && printf '%s\n' "$report" | grep -Fq 'agent_without_accountable_human' \
    || refuse "the negative example did not report its expected rule"
)

check_members() {
  # Match only permission rows from either tar or ZipInfo. Symlinks, hard links and other
  # special members are counted as errors before extraction.
  awk -v files="$1" '
    $1 ~ /^[-dlhcbps][rwxstST-]/ {
      kind = substr($1, 1, 1)
      if (kind == "d") dirs++
      else if (kind == "-") regular++
      else other++
    }
    END { exit (dirs == 4 && regular == files && other == 0) ? 0 : 1 }
  '
}

digest() (
  version=$1
  cd "$2"
  set --
  for target in $targets; do
    name=$(archive_name "$version" "$target")
    [ -f "$name" ] && [ ! -L "$name" ] || refuse "missing archive: $name"
    set -- "$@" "$name"
  done
  sha256sum "$@"
)

case ${1-} in
  version)
    [ "$#" = 1 ] || usage
    version=$(awk '
      /^\[/ { section = $0; next }
      section == "[workspace.package]" && /^version[ \t]*=/ {
        sub(/^version[ \t]*=[ \t]*"/, ""); sub(/".*$/, ""); print; exit
      }' "$root/Cargo.toml")
    is_version "$version" || refuse "Cargo.toml has no bare workspace version"
    printf '%s\n' "$version"
    ;;

  targets)
    [ "$#" = 1 ] || usage
    printf '%s\n' $targets
    ;;

  assets)
    [ "$#" = 2 ] || usage
    is_version "$2" || refuse "expected a bare version"
    for target in $targets; do archive_name "$2" "$target"; done
    echo SHA256SUMS
    ;;

  notes)
    [ "$#" = 2 ] || usage
    is_version "$2" || refuse "expected a bare version"
    awk -v prefix="## [$2] - " '
      inside && /^## / { exit }
      inside { print; if (/^- /) changes++; next }
      index($0, prefix) == 1 && substr($0, length(prefix) + 1) ~ /^[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]$/ { inside = 1 }
      END { exit changes ? 0 : 1 }
    ' "$root/CHANGELOG.md" || refuse "CHANGELOG.md has no dated changes for $2"
    ;;

  smoke|archive)
    [ "$#" = 5 ] || usage
    valid_input "$2" "$3" "$4"
    make_work "$5"
    stage "$2" "$3" "$4"
    if [ "$1" = smoke ]; then
      smoke "$work/$name" "$file" "$2"
      exit
    fi
    archive=$(archive_name "$2" "$3")
    epoch=${SOURCE_DATE_EPOCH:-$(git -C "$root" log -1 --format=%ct)}
    case $epoch in ''|*[!0-9]*) refuse "SOURCE_DATE_EPOCH must be a Unix timestamp" ;; esac
    [ "$epoch" -ge 315532800 ] || epoch=315532800
    case $archive in
      *.zip)
        (
          cd "$work"
          find "$name" -exec touch -d "@$epoch" -- {} +
          find "$name" -type d -printf '%p/\n' > dirs
          find "$name" -type f -print > files
          sort dirs files > members
          zip -X -q "$archive" -@ < members
        )
        ;;
      *)
        tar -C "$work" --sort=name --format=ustar --owner=0 --group=0 --numeric-owner \
          --mtime="@$epoch" -cf "$work/package.tar" "$name"
        gzip -n < "$work/package.tar" > "$work/$archive"
        ;;
    esac
    mv -f -- "$work/$archive" "$5/$archive"
    printf '%s\n' "$archive"
    ;;

  smoke-extracted)
    [ "$#" = 4 ] || usage
    file=$(binary_name "$3")
    valid_input "$2" "$3" "$4/$file"
    smoke "$4" "$file" "$2"
    ;;

  sums)
    [ "$#" = 3 ] || usage
    is_version "$2" || refuse "expected a bare version"
    [ -d "$3" ] || refuse "missing archive directory"
    make_work "$3"
    digest "$2" "$3" > "$work/SHA256SUMS"
    mv -f -- "$work/SHA256SUMS" "$3/SHA256SUMS"
    ;;

  verify)
    [ "$#" = 3 ] || usage
    is_version "$2" || refuse "expected a bare version"
    [ -d "$3" ] || refuse "missing archive directory"
    make_work "$3"
    digest "$2" "$3" > "$work/SHA256SUMS"
    cmp -s "$work/SHA256SUMS" "$3/SHA256SUMS" || refuse "SHA256SUMS differs from the six archives"
    documents > "$work/documents"
    files=$(( $(wc -l < "$work/documents") + 1 ))
    mkdir "$work/unpacked"
    for target in $targets; do
      archive=$(archive_name "$2" "$target")
      name=orgspec-$2-$target
      {
        printf '%s\n' "$name/" "$name/types/" "$name/organizations/" \
          "$name/organizations/broken/" "$name/$(binary_name "$target")"
        sed "s,^,$name/," "$work/documents"
      } | sort > "$work/expected"
      case $archive in
        *.zip)
          unzip -Z1 "$3/$archive" > "$work/actual"
          unzip -Z -l "$3/$archive" > "$work/metadata"
          ;;
        *)
          tar -tzf "$3/$archive" > "$work/actual"
          tar -tvzf "$3/$archive" > "$work/metadata"
          ;;
      esac
      sort -o "$work/actual" "$work/actual"
      cmp -s "$work/actual" "$work/expected" || refuse "unexpected archive inventory: $archive"
      check_members "$files" < "$work/metadata" || refuse "irregular archive members: $archive"
      case $archive in
        *.zip) unzip -q "$3/$archive" -d "$work/unpacked" ;;
        *) tar --no-same-owner --no-same-permissions -xzf "$3/$archive" -C "$work/unpacked" ;;
      esac
      while IFS= read -r path; do
        cmp -s "$root/$path" "$work/unpacked/$name/$path" || refuse "$archive altered $path"
      done < "$work/documents"
    done
    echo "release-package: verified six archives and SHA256SUMS"
    ;;

  *) usage ;;
esac
