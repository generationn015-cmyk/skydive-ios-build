#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -s)" == Darwin ]] || { echo "The iOS relay integration requires macOS/Xcode."; exit 1; }
export RUSTUP_TOOLCHAIN=1.95.0
export CARGO_TARGET_DIR="$PWD/.build/skydive-wireguard/cargo"
mkdir -p "$PWD/.build/skydive-wireguard"
cargo test --locked --manifest-path Runtime/WireGuardLocal/Cargo.toml
for target in aarch64-apple-ios aarch64-apple-ios-sim; do
    cargo build --locked --release --target "$target" --manifest-path Runtime/WireGuardLocal/Cargo.toml
done
framework="$PWD/.build/skydive-wireguard/SkydiveWireGuard.xcframework"
if [[ -e "$framework" ]]; then echo "Existing XCFramework found. Use a fresh build directory."; exit 1; fi
xcodebuild -create-xcframework \
  -library "$CARGO_TARGET_DIR/aarch64-apple-ios/release/libskydive_wireguard_local.a" -headers Runtime/WireGuardLocal/include \
  -library "$CARGO_TARGET_DIR/aarch64-apple-ios-sim/release/libskydive_wireguard_local.a" -headers Runtime/WireGuardLocal/include \
  -output "$framework"
# Exact Swift profile serializer test on the host; use synthetic keys only.
swiftc -swift-version 6 -D SKYDIVE_WIREGUARD_RELAY Examples/CellUseDemo/LocalWireGuardProfile.swift Tests/LocalWireGuardProfileTest.swift -o "$PWD/.build/skydive-wireguard/profile-test"
"$PWD/.build/skydive-wireguard/profile-test"
python3 Scripts/test-wireguard-profile.py
