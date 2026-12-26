#!/usr/bin/env bash
# No Gradle daemon or third-party Android libraries required.
set -euo pipefail
cd "$(dirname "$0")/.."
SDK="${ANDROID_SDK_ROOT:-${ANDROID_HOME:?Set ANDROID_HOME to installed SDK}}"
NDK="${ANDROID_NDK_LATEST_HOME:?Set ANDROID_NDK_LATEST_HOME to installed NDK 30}"
TOOLS="$SDK/build-tools/37.0.0"
PLATFORM="$SDK/platforms/android-37.0/android.jar"
[[ -f "$PLATFORM" ]] || PLATFORM="$SDK/platforms/android-37/android.jar"
[[ -f "$PLATFORM" && -x "$TOOLS/aapt2" && -x "$TOOLS/zipalign" ]]
case "$(uname -s)" in Linux) host=linux-x86_64;; Darwin) host=darwin-x86_64;; *) exit 1;; esac
CCBIN="$NDK/toolchains/llvm/prebuilt/$host/bin"
prepared="${STORYLOOM_MOBILE_GAME:-}"
out="${STORYLOOM_ANDROID_OUT:-$PWD/target/android}"
manifest=mobile/android/AndroidManifest.xml
resources=()
if [[ -n "$prepared" ]]; then
  prepared="$(realpath "$prepared")"
  out="${STORYLOOM_ANDROID_OUT:-$PWD/target/android-standalone}"
  [[ ! -e "$out" ]]
  mkdir -p "$out/assets"
  python3 - "$prepared" "$out/assets" <<'PYCODE'
import pathlib,json,hashlib,shutil,sys
p=pathlib.Path(sys.argv[1]);out=pathlib.Path(sys.argv[2]);m=json.loads((p/"game-info.json").read_text())
name=m["game"];assert name in ("game.json","game.slb")
with (p/name).open("rb") as stream:assert hashlib.file_digest(stream,"sha256").hexdigest()==m["sha256"]
for name in ("game-info.json",name,"LICENSE"):shutil.copyfile(p/name,out/name)
PYCODE
  manifest="$prepared/AndroidManifest.xml"
  "$TOOLS/aapt2" compile --dir "$prepared/res" -o "$out/compiled.zip"
  resources=(-A "$out/assets" "$out/compiled.zip")
fi
mkdir -p "$out"/{dex,lib/arm64-v8a,lib/x86_64}
for pair in 'aarch64-linux-android arm64-v8a' 'x86_64-linux-android x86_64'; do
  read -r target abi <<<"$pair"
  compiler="$CCBIN/${target}28-clang"
  rustup target add "$target"
  linker="CARGO_TARGET_$(tr '[:lower:]-' '[:upper:]_' <<<"$target")_LINKER"
  env "$linker=$compiler" cargo build --locked --release -p storyloom-mobile --target "$target"
  "$compiler" -Wall -Wextra -Werror -shared -fPIC -Icrates/storyloom-mobile/include \
    mobile/android/native/storyloom_jni.c "target/$target/release/libstoryloom_mobile.a" \
    -Wl,--gc-sections,-z,max-page-size=16384 -ldl -lm -llog -o "$out/lib/$abi/libstoryloom_jni.so"
  "$CCBIN/llvm-strip" --strip-unneeded "$out/lib/$abi/libstoryloom_jni.so"
  "$CCBIN/llvm-readelf" -lW "$out/lib/$abi/libstoryloom_jni.so" | python3 -c 'import sys; loads=[int(row.split()[-1],0) for row in sys.stdin if row.strip().startswith("LOAD")]; assert loads and min(loads)>=16384, "ELF LOAD alignment below 16 KiB"; print("Verified ELF LOAD alignment:",loads)'
done
kotlinc -jvm-target 1.8 -classpath "$PLATFORM" -include-runtime \
  mobile/android/src/main/java/com/intrepion/storyloom/*.kt -d "$out/classes.jar"
"$TOOLS/d8" --min-api 28 --lib "$PLATFORM" --output "$out/dex" "$out/classes.jar"
"$TOOLS/aapt2" link -I "$PLATFORM" --manifest "$manifest" -o "$out/unsigned.apk" "${resources[@]}"
(cd "$out"; zip -q -0 unsigned.apk lib/*/*.so; cd dex; zip -q -9 ../unsigned.apk classes*.dex)
"$TOOLS/zipalign" -P 16 -f 4 "$out/unsigned.apk" "$out/aligned.apk"
# Ephemeral development signing only; never use this key for a public release.
if [[ ! -f "$out/debug.keystore" ]]; then
  keytool -genkeypair -keystore "$out/debug.keystore" -storepass android -keypass android -alias storyloom \
    -dname 'CN=Storyloom local development' -keyalg RSA -keysize 2048 -validity 365
fi
"$TOOLS/apksigner" sign --ks "$out/debug.keystore" --ks-pass pass:android --key-pass pass:android \
  --out "$out/storyloom-debug.apk" "$out/aligned.apk"
"$TOOLS/apksigner" verify "$out/storyloom-debug.apk"
"$TOOLS/zipalign" -c -P 16 4 "$out/storyloom-debug.apk"
wc -c "$out/storyloom-debug.apk"

if [[ -n "$prepared" ]]; then
  python3 scripts/android-bundle.py --prepared "$prepared" --out "$out" --platform-jar "$PLATFORM" \
    --tools "$PWD/target/mobile-tools" --zipalign "$TOOLS/zipalign"
fi
