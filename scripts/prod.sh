#!/usr/bin/env sh
# Prod build: optimised, logs to saecula.log. Packages into dist/saecula/.
set -e
cd "$(dirname "$0")/.."
cargo build --release -p saecula
mkdir -p dist/saecula
cp target/release/saecula saecula.toml dist/saecula/
echo "Packaged to dist/saecula. Run dist/saecula/saecula"
