#!/usr/bin/env bash
# Build the Zebra-ZCL node binary (`zcld`).
#
# The bundled RocksDB's C++ needs <cstdint> included explicitly on modern toolchains
# (GCC 13+/Clang), so we inject it via CXXFLAGS. Pass extra cargo args through, e.g.
#   ./build.sh                 # release build
#   ./build.sh --no-default-features --features default-release-binaries
set -euo pipefail

PROFILE_ARGS=("--release")
# If the caller passes their own args, use those instead of the default release build.
if [ "$#" -gt 0 ]; then
    PROFILE_ARGS=("$@")
fi

env CXXFLAGS="${CXXFLAGS:-} -include cstdint" cargo build "${PROFILE_ARGS[@]}"

echo
echo "Built zcld -> target/release/zcld (pass args to ./build.sh to override the profile)."
