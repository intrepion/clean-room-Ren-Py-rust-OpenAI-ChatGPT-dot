#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -s)" == Darwin && "$(uname -m)" == arm64 ]]
rustup target add aarch64-apple-ios-sim
sdk=$(xcrun --sdk iphonesimulator --show-sdk-path)
SDKROOT="$sdk" cargo build --locked --release -p storyloom-mobile --target aarch64-apple-ios-sim
out="$PWD/target/ios-simulator/Storyloom.app"
mkdir -p "$out"
xcrun --sdk iphonesimulator swiftc -target arm64-apple-ios18.0-simulator -sdk "$sdk" \
  -I crates/storyloom-mobile/include \
  mobile/ios/StoryEngine.swift mobile/ios/MetalStage.swift mobile/ios/StoryloomApp.swift \
  target/aarch64-apple-ios-sim/release/libstoryloom_mobile.a \
  -O -o "$out/Storyloom"
cat >"$out/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>com.intrepion.storyloom</string>
<key>CFBundleName</key><string>Storyloom</string>
<key>CFBundleExecutable</key><string>Storyloom</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>CFBundleVersion</key><string>1</string>
<key>MinimumOSVersion</key><string>18.0</string>
<key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
<key>UILaunchScreen</key><dict/>
</dict></plist>
PLIST
codesign --force --sign - "$out"
codesign --verify --strict "$out"
wc -c "$out/Storyloom"
