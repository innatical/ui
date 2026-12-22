#!/bin/sh
# Prepares .gpui: the gpui repo at the version Cargo.toml pins, with each patch in gpui/patches applied as a commit.
# Does nothing when that is already in place. `./scripts/gpui.sh save` writes the commits made in
# .gpui back into gpui/patches, one file per commit.
set -eu
cd "$(dirname "$0")/.."

version=$(sed -n 's/^gpui = .*version = "=\([^"]*\)".*/\1/p' Cargo.toml)
patches=gpui/patches
git="git -C .gpui -c user.name=innui -c user.email=innui@localhost"

stamp() {
    echo "$version $(cat "$patches"/*.patch | cksum)"
}

if [ "${1:-}" = save ]; then
    if [ -n "$($git status --porcelain)" ]; then
        echo "Commit your .gpui edits first: each commit becomes one patch." >&2
        exit 1
    fi
    rm -f "$patches"/*.patch
    $git format-patch -q --zero-commit --no-signature --no-numbered -o "../$patches" "v$version..HEAD"
    stamp > .gpui/.git/innui-stamp
    echo "Saved $(ls "$patches" | wc -l | tr -d ' ') patches to $patches"
    exit 0
fi

if [ -f .gpui/.git/innui-stamp ] && [ "$(cat .gpui/.git/innui-stamp)" = "$(stamp)" ]; then
    exit 0
fi

echo "Preparing gpui $version"
if [ -d .gpui/.git ] && [ "$(git -C .gpui remote get-url origin)" != https://github.com/zed-industries/gpui ]; then
    rm -rf .gpui
fi
if [ ! -d .gpui/.git ]; then
    git init -q .gpui
    git -C .gpui remote add origin https://github.com/zed-industries/gpui
fi
$git fetch -q --depth 1 --filter=blob:none origin tag "v$version"
$git -c advice.detachedHead=false checkout -q -f -B innui "v$version"
$git clean -qfdx
$git am -q --committer-date-is-author-date "$PWD/$patches"/*.patch

stamp > .gpui/.git/innui-stamp
