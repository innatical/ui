#!/bin/sh
# Publishes the patched gpui in .gpui as a tag of its own, so other repos can point [patch.crates-io] at it.
# Prints the tag. Pushing needs `origin` to be writable; pass --dry-run to only print it.
set -eu
cd "$(dirname "$0")/.."
./scripts/gpui.sh >&2
version=$(sed -n 's/^gpui = .*version = "=\([^"]*\)".*/\1/p' Cargo.toml)
tag="gpui-v$version-$(cat gpui/patches/*.patch | git hash-object --stdin | cut -c1-8)"
echo "$tag"
[ "${1:-}" = --dry-run ] && exit 0
if git ls-remote --exit-code --tags origin "refs/tags/$tag" >/dev/null; then
    exit 0
fi
commit=$(git -C .gpui -c user.name=innui -c user.email=innui@localhost commit-tree "HEAD^{tree}" -m "gpui $version with the patches in gpui/patches")
git fetch -q .gpui "$commit"
git push -q origin "$commit:refs/tags/$tag"
