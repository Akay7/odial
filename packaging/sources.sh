#!/bin/sh
# Packs the committed files and all dependencies for building without network.
# Usage: packaging/sources.sh <new directory>
set -eu

out=$(realpath -m "$1")
cd "$(dirname "$0")/.."
mkdir "$out"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
name=odial-$version

git archive --prefix="$name/" HEAD | tar -x -C "$out"
(
    cd "$out/$name"
    mkdir .cargo
    cargo vendor --locked > .cargo/config.toml
)
tar -C "$out" --sort=name --owner=0 --group=0 --mtime="@$(git log -1 --format=%ct)" \
    --zstd -cf "$out/$name.tar.zst" "$name"
sed "s/^Version:.*/Version:        $version/" "$out/$name/packaging/odial.spec" > "$out/odial.spec"
rm -r "${out:?}/$name"
