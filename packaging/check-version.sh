#!/bin/sh
# Fails unless every crate has the version of the given tag.
# Usage: packaging/check-version.sh v0.1.0
set -eu

cd "$(dirname "$0")/.."
cargo metadata --no-deps --format-version 1 |
    jq --exit-status --raw-output --arg tag "$1" '
        [.packages[] | select("v" + .version != $tag)]
        | (.[] | "\(.name) has version \(.version), which is not \($tag)\n" | stderr | empty),
          length == 0' > /dev/null
