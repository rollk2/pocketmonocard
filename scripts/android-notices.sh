#!/bin/sh
# Monocard Pocket's notices (§5020), into the app's assets:
#
#     scripts/android-notices.sh [assets folder]
#
# THIRD-PARTY-NOTICES.txt: android/notices/monocard-pocket.txt (the app,
# its Android libraries), Monocard's docs/monocard/THIRD-PARTY-NOTICES.md,
# Greycard's packaging/notices/ported.txt, then cargo-about over
# android-engine's tree for aarch64-linux-android with the repository's
# about.toml (its accepted licenses and clarifications, its targets put
# to the phone's), and the other notices packaging/notices/crate-notices
# names for the crates that tree builds. LICENSE beside it, the GPL's
# text. Needs cargo-about at scripts/notices.sh's version.
set -eu
cd "$(dirname "$0")/.."

out=${1:-android/app/src/main/assets}
want=$(sed -n 's/^about_version=//p' scripts/notices.sh)
if [ "$(cargo about --version 2>/dev/null)" != "cargo-about $want" ]; then
    echo "android-notices.sh: wants cargo-about $want; install it with" >&2
    echo "  cargo install cargo-about --locked --version $want --features cli" >&2
    exit 1
fi

work=crates/android-engine/target/notices
mkdir -p "$work" "$out"
config="$work/about.toml"
# The repository's configuration, the phone its one target.
awk '
    /^targets = \[/ { print "targets = [\"aarch64-linux-android\"]"; skip = 1; next }
    skip && /^\]/ { skip = 0; next }
    !skip { print }
' about.toml >"$config"

cargo fetch --locked --quiet --manifest-path crates/android-engine/Cargo.toml
esc=$(printf '\033')
about() {
    if ! cargo about --color never generate --locked --offline --fail \
        -m crates/android-engine/Cargo.toml -c "$config" \
        -o "$2" "$1" 2>"$work/log"; then
        sed "s/$esc\[[0-9;]*m//g" "$work/log" >&2
        echo "android-notices.sh: cargo-about failed; see above" >&2
        exit 1
    fi
    # A clarification whose checksum no longer matches is a warning, after
    # which the crate's sources stand in for its license: not shipped.
    if grep -q 'WARN' "$work/log"; then
        sed "s/$esc\[[0-9;]*m//g" "$work/log" >&2
        echo "android-notices.sh: cargo-about warned; see above" >&2
        exit 1
    fi
}
about android/notices/crates.hbs "$work/crates.txt"
about packaging/notices/crates.tsv.hbs "$work/crates.tsv"

# The other notices of the crates this tree builds, each checked by sum.
if command -v sha256sum >/dev/null 2>&1; then
    sha256() { sha256sum "$1" | cut -d ' ' -f 1; }
else
    sha256() { shasum -a 256 "$1" | cut -d ' ' -f 1; }
fi
tab=$(printf '\t')
extra="$work/extra.txt"
: >"$extra"
grep -v '^#' packaging/notices/crate-notices | grep . | while read -r name version file sum; do
    manifest=$(awk -F "$tab" -v n="$name" -v v="$version" \
        '$1 == n && $2 == v { print $3; exit }' "$work/crates.tsv")
    [ -n "$manifest" ] || continue
    path="${manifest%Cargo.toml}$file"
    if [ "$(sha256 "$path")" != "$sum" ]; then
        echo "android-notices.sh: $name $version's $file is not the one" \
            "packaging/notices/crate-notices names" >&2
        exit 1
    fi
    {
        echo "================================================================================"
        echo "$name $version: $file"
        echo "================================================================================"
        echo
        cat "$path"
        echo
    } >>"$extra"
done

{
    cat android/notices/monocard-pocket.txt
    echo "================================================================================"
    echo "2. MONOCARD'S NOTICES"
    echo "================================================================================"
    echo
    cat docs/monocard/THIRD-PARTY-NOTICES.md
    echo
    cat packaging/notices/ported.txt
    echo
    echo "================================================================================"
    echo "4. THE RUST CRATES"
    echo "================================================================================"
    echo
    cat "$work/crates.txt"
    cat "$extra"
} >"$out/THIRD-PARTY-NOTICES.txt"
cp LICENSE "$out/LICENSE"
echo "android-notices.sh: $out/THIRD-PARTY-NOTICES.txt ($(wc -c <"$out/THIRD-PARTY-NOTICES.txt" | tr -d ' ') bytes)"
