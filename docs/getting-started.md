# Getting started

Download the orgspec release binary, check an invented design, and then point the checker at
your own design and types.

## Choose an archive

Open the [latest release](https://github.com/beyond10x/orgspec/releases/latest) and download
the archive for your platform and `SHA256SUMS` from that same release. These are the asset
names for version 0.6.0.

| Platform | Archive |
| --- | --- |
| Linux x86_64, static | `orgspec-0.6.0-x86_64-unknown-linux-musl.tar.gz` |
| Linux ARM64, static | `orgspec-0.6.0-aarch64-unknown-linux-musl.tar.gz` |
| Linux x86_64, glibc | `orgspec-0.6.0-x86_64-unknown-linux-gnu.tar.gz` |
| Linux ARM64, glibc | `orgspec-0.6.0-aarch64-unknown-linux-gnu.tar.gz` |
| macOS, Apple silicon | `orgspec-0.6.0-aarch64-apple-darwin.tar.gz` |
| Windows x86_64 | `orgspec-0.6.0-x86_64-pc-windows-msvc.zip` |

Each archive unpacks into a directory containing the binary, `types/`, and `organizations/`.
The binary runs locally and uses the supplied YAML files.

### Linux

This example uses the x86_64 static archive. Set `target` to the suffix for your platform
and `version` to the release you choose.

~~~sh
cd "$(mktemp -d)"
version=0.6.0
target=x86_64-unknown-linux-musl
bundle="orgspec-$version-$target"
archive="$bundle.tar.gz"
release="https://github.com/beyond10x/orgspec/releases/download/$version"

curl --fail-early -fLO "$release/$archive" -fLO "$release/SHA256SUMS" &&
awk -v archive="$archive" '$2 == archive' SHA256SUMS | sha256sum --check --strict - &&
  tar -xzf "$archive" &&
  cd "$bundle" &&
  ./orgspec --version
~~~

### macOS

~~~sh
cd "$(mktemp -d)"
version=0.6.0
bundle="orgspec-$version-aarch64-apple-darwin"
archive="$bundle.tar.gz"
release="https://github.com/beyond10x/orgspec/releases/download/$version"

curl --fail-early -fLO "$release/$archive" -fLO "$release/SHA256SUMS" &&
awk -v archive="$archive" '$2 == archive' SHA256SUMS | shasum -a 256 -c - &&
  tar -xzf "$archive" &&
  cd "$bundle" &&
  ./orgspec --version
~~~

### Windows (PowerShell)

~~~powershell
$folder = Join-Path ([IO.Path]::GetTempPath()) ("orgspec-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $folder | Out-Null
Set-Location $folder
$version = '0.6.0'
$bundle = "orgspec-${version}-x86_64-pc-windows-msvc"
$archive = "$bundle.zip"
$release = "https://github.com/beyond10x/orgspec/releases/download/$version"

Invoke-WebRequest "$release/$archive" -OutFile $archive
Invoke-WebRequest "$release/SHA256SUMS" -OutFile SHA256SUMS
$entry = Get-Content SHA256SUMS | Where-Object { ($_ -split '\s+', 2)[1] -eq $archive }
$actual = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash
if (!$entry -or $actual -ne ($entry -split '\s+')[0]) {
    throw "Checksum verification failed for $archive"
}
Expand-Archive -LiteralPath $archive -DestinationPath .
Set-Location $bundle
.\orgspec.exe --version
~~~

## Check a design

Run from the unpacked directory. On Windows use `.\orgspec.exe` in place of `./orgspec`.

~~~console
$ ./orgspec check organizations/studio.yaml
orgspec check: organizations/studio.yaml: type base, 12 parts, 11 links, 0 violation(s) in 0 gate(s), 0 not gated
$ ./orgspec type check types/agent-operated.yaml
orgspec type check: types/agent-operated.yaml: type agent-operated, set base+agent-operated, 3 kinds, 0 links, 6 rules, 1 defaults, 2 kpis, 0 refusals
$ ./orgspec check organizations/broken/agent_without_accountable_human.yaml
agent_without_accountable_human hand no chain of `answers_to` links ends at a position held by humans
orgspec check: organizations/broken/agent_without_accountable_human.yaml: type base, 8 parts, 5 links, 1 violation(s) in 1 gate(s), 0 not gated
~~~

`orgspec check` accepts one or more design files. It exits 0 when all pass, 1 when a rule
marked as a gate is violated or a type is refused, and 2 when a document cannot be read.
`orgspec type check` uses the same codes for accepted, refused, and unreadable type documents.
Add `--json` to either command for an array with one result per file. With several inputs,
the exit code is the highest of the individual results.

## Check your own design and types

Keep the unpacked directory somewhere you can reuse. From that directory, save its path,
add the binary to your shell's `PATH`, and check a design from another working directory.

~~~sh
orgspec_dir=$PWD
export PATH="$orgspec_dir:$PATH"
cd /path/to/your/organization-designs
orgspec check --type-path "$orgspec_dir/types" organizations/design.yaml
~~~

The checker reads types from `./types`, paths named by `--type-path` and `ORGSPEC_TYPE_PATH`,
and the `types/` directory beside the design's directory when present. For
`orgspec type check`, it also searches beside the checked type file. Use
`--type-path` more than once for separate directories and keep each type ID in one file.
A private type can extend a public type by name. Keep your own designs and types in your
organization's repository. [Organization types](../design/organization-types.md)

## Render a design into a site

`orgspec render` draws designs into a directory of static pages that open offline and load
nothing from elsewhere, so a private repository can publish the directory as it is.

~~~sh
orgspec render --type-path "$orgspec_dir/types" organizations/design.yaml --out site
orgspec change --json organizations/design.yaml organizations/design-next.yaml > change.json
orgspec render organizations/design.yaml --transition change.json --simulate --out site
~~~

Each design gets a page with its parts and links as a graph, coloured by who holds each
position, the findings of the check marked on the parts they name, and the KPI catalogue of its
types. `--transition` adds one page per step of the change with a slider, `--simulate` the
readings of `orgspec simulate` side by side, `--today` the day exceptions are read on. The
command exits 0 when the site is written and 2 when an input cannot be read.
[Rendering a design](../design/building-blocks.md#rendering-a-design)

## Use the binary in GitHub Actions

Add these steps to an x86_64 Linux job after checkout. They pin the archive version,
verify it before unpacking, and check a bundled design from the release directory.

~~~yaml
- name: Install orgspec
  shell: bash
  env:
    ORGSPEC_VERSION: '0.6.0'
  run: |
    set -euo pipefail
    bundle="orgspec-$ORGSPEC_VERSION-x86_64-unknown-linux-musl"
    archive="$bundle.tar.gz"
    release="https://github.com/beyond10x/orgspec/releases/download/$ORGSPEC_VERSION"
    cd "$(mktemp -d "$RUNNER_TEMP/orgspec.XXXXXXXX")"
    curl --fail-early -fLO "$release/$archive" -fLO "$release/SHA256SUMS"
    awk -v archive="$archive" '$2 == archive' SHA256SUMS | sha256sum --check --strict -
    tar -xzf "$archive"
    printf '%s\n' "$PWD/$bundle" >> "$GITHUB_PATH"
    printf 'ORGSPEC_DIR=%s\n' "$PWD/$bundle" >> "$GITHUB_ENV"

- name: Check a design
  shell: bash
  run: |
    cd "$ORGSPEC_DIR"
    orgspec check organizations/studio.yaml
~~~

To check a file from your repository, run that step from the checkout and pass its path
to `orgspec check`. If the design extends a bundled public type, add
`--type-path "$ORGSPEC_DIR/types"` when your repository does not already hold that type.
