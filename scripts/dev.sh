#!/usr/bin/env sh
# Dev build: console, F3 debug overlay, click logging. Run from anywhere; extra args go to the game.
set -e
cd "$(dirname "$0")/.."
exec cargo run -p saecula --features dev -- "$@"
