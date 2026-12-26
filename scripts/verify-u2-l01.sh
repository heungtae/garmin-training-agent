#!/usr/bin/env bash
set -euo pipefail

repository="$(dirname -- "${BASH_SOURCE[0]}")/.."
cd -- "$repository"

python_command="${U1_PYTHON:-python3}"
cargo fmt --all --check
cargo clippy --locked --offline -p garmin-training-agent --all-targets --features test-support -- -D warnings
cargo build --locked --offline -p garmin-training-agent --release
cargo test --locked --offline -p garmin-training-agent --features test-support
PYTHONDONTWRITEBYTECODE=1 "$python_command" -m unittest discover -s tests/u1 -q
PYTHONDONTWRITEBYTECODE=1 "$python_command" tests/u1/check_preserved_contracts.py
