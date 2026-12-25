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
out="$PWD/target/android"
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
done
kotlinc -jvm-target 1.8 -classpath "$PLATFORM" -include-runtime \
  mobile/android/src/main/java/com/intrepion/storyloom/*.kt -d "$out/classes.jar"
"$TOOLS/d8" --min-api 28 --lib "$PLATFORM" --output "$out/dex" "$out/classes.jar"
"$TOOLS/aapt2" link -I "$PLATFORM" --manifest mobile/android/AndroidManifest.xml -o "$out/unsigned.apk"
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
