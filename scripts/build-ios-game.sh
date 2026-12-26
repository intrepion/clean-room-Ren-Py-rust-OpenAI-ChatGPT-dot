#!/usr/bin/env bash
# Build an unsigned device archive or local development simulator app.
# No identity, provisioning profile, store upload or production signing.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -s)" == Darwin && "$(uname -m)" == arm64 ]]
prepared="${STORYLOOM_MOBILE_GAME:?set prepared standalone game directory}"
out="${STORYLOOM_IOS_OUT:-$PWD/target/ios-game}"
[[ ! -e "$out" ]]
mode="${1:-archive}"
case "$mode" in
 archive) target=aarch64-apple-ios; sdk=iphoneos; folder=RustDevice;;
 simulator) target=aarch64-apple-ios-sim; sdk=iphonesimulator; folder=RustSimulator;;
 *) echo "usage: build-ios-game.sh [archive|simulator]" >&2;exit 1;;
esac
python3 scripts/generate-ios-project.py --prepared "$prepared" --out "$out"
rustup target add "$target"
SDKROOT="$(xcrun --sdk "$sdk" --show-sdk-path)" cargo build --locked --release -p storyloom-mobile --target "$target"
cp "target/$target/release/libstoryloom_mobile.a" "$out/$folder/"
if [[ "$mode" == archive ]]; then
 xcodebuild -project "$out/Storyloom.xcodeproj" -scheme Storyloom -configuration Release -destination "generic/platform=iOS" -archivePath "$out/Storyloom.xcarchive" CODE_SIGNING_ALLOWED=NO archive
 app="$out/Storyloom.xcarchive/Products/Applications/Storyloom.app"
else
 xcodebuild -project "$out/Storyloom.xcodeproj" -scheme Storyloom -configuration Release -destination "generic/platform=iOS Simulator" -derivedDataPath "$out/DerivedData" CODE_SIGNING_ALLOWED=NO build
 app="$out/DerivedData/Build/Products/Release-iphonesimulator/Storyloom.app"
 # Simulator-only ad hoc signing.
 codesign --force --sign - "$app"
 codesign --verify --strict "$app"
fi
python3 - "$prepared" "$app" <<'PY'
import pathlib,plistlib,json,hashlib,sys
p=pathlib.Path(sys.argv[1]);app=pathlib.Path(sys.argv[2]);m=json.loads((p/"game-info.json").read_text())
assert json.loads((app/"game-info.json").read_text())==m
with (app/m["game"]).open("rb") as stream:assert hashlib.file_digest(stream,"sha256").hexdigest()==m["sha256"]
plist=plistlib.loads((app/"Info.plist").read_bytes())
assert plist["CFBundleIdentifier"]==m["identifier"] and plist["CFBundleShortVersionString"]==m["version"] and plist["CFBundleVersion"]==str(m["build"])
assert (app/"Assets.car").is_file()
assert (app/"Storyloom").stat().st_size>0
print("Verified private standalone iOS app:",app)
PY
