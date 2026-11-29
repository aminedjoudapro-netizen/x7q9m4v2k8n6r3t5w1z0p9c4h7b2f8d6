#!/usr/bin/env bash
# Run the local, portable suites from any directory. Optional GNU cross-build uses installed tools.
set -euo pipefail
cd "$(dirname "$0")/.."
if (( $# > 1 )) || [[ ${1:-} != "" && ${1:-} != "--windows-gnu" ]]; then
  echo "Usage: tools/validate-cloud.sh [--windows-gnu]" >&2
  exit 2
fi
python3 -B tools/ipc-contract/check_ipc_contract.py . --require-maintenance
python3 -B tools/ipc-contract/test_ipc_contract.py
python3 -B tools/package-audit/check_package.py .
python3 -B tools/package-audit/test_package.py
python3 -B coordination/design/test_contract.py
python3 -B -m unittest discover -s commercial/sandbox
SYSTEMWORKS_REQUIRE_EDITION_CONTRACT=1 node --test tests/editions/*.test.mjs
cargo test --locked --manifest-path crates/correlation/Cargo.toml
cargo test --locked --manifest-path crates/report-export/Cargo.toml
npm test --prefix tests/ui -- --workers=2
node --test tests/visual/dashboard.test.mjs
if [[ ${1:-} == "--windows-gnu" ]]; then
  cargo build --locked --release --target x86_64-pc-windows-gnu
  cargo test --locked --release --no-run --target x86_64-pc-windows-gnu
fi
