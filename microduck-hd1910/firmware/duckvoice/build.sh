#!/usr/bin/env bash
# 交叉编译 duckvoice（主机需要 rust + cargo-zigbuild + zig）。
set -euo pipefail
cd "$(dirname "$0")"
exec cargo zigbuild --release --target aarch64-unknown-linux-gnu "$@"
