#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release -p storyloom-mobile
mkdir -p target/mobile-host
python3 scripts/media-fixture.py target/mobile-host/library.slb --tracks 6
python3 scripts/rig-fixture.py target/mobile-host/rig.json
python3 scripts/video-library-fixture.py target/mobile-host/video.slb
package_stage="$(mktemp -d "$PWD/target/mobile-host/packaged.XXXXXX")"
python3 scripts/prepare-mobile-game.py --project examples/standalone-project.json --out "$package_stage/json" --title "Standalone JSON" --id com.intrepion.storyloom.fixture
python3 scripts/prepare-mobile-game.py --project target/mobile-host/video.slb --out "$package_stage/media" --title "Standalone Media" --id com.intrepion.storyloom.media
case "$(uname -s)" in
 Linux)
   clang -Wall -Wextra -Werror -shared -fPIC -I"${JAVA_HOME:?}/include" -I"$JAVA_HOME/include/linux" \
     -Icrates/storyloom-mobile/include mobile/android/native/storyloom_jni.c \
     -Ltarget/release -lstoryloom_mobile -Wl,-rpath,'$ORIGIN/../release' -o target/mobile-host/libstoryloom_jni.so
   kotlinc mobile/android/src/main/java/com/intrepion/storyloom/NativeEngine.kt mobile/android/HostTest.kt \
     -include-runtime -d target/mobile-host/kotlin-test.jar
   java --enable-native-access=ALL-UNNAMED -Djava.library.path=target/mobile-host \
     -jar target/mobile-host/kotlin-test.jar target/mobile-host/kotlin-checkpoint.json target/mobile-host/library.slb examples/scripted-logic.loom examples/custom-ui.loom target/mobile-host/rig.json target/mobile-host/video.slb examples/typography.loom "$package_stage"
   swiftc -I crates/storyloom-mobile/include -L target/release -lstoryloom_mobile \
     mobile/ios/StoryEngine.swift mobile/ios/HostTest.swift -o target/mobile-host/swift-test
   LD_LIBRARY_PATH=target/release target/mobile-host/swift-test target/mobile-host/swift-checkpoint.json target/mobile-host/library.slb examples/scripted-logic.loom examples/custom-ui.loom target/mobile-host/rig.json target/mobile-host/video.slb examples/typography.loom "$package_stage"
   cmp target/mobile-host/{swift,kotlin}-checkpoint.json
   cmp target/mobile-host/{swift,kotlin}-checkpoint.json.media
   cmp target/mobile-host/{swift,kotlin}-checkpoint.json.script
   cmp target/mobile-host/{swift,kotlin}-checkpoint.json.ui
   cmp target/mobile-host/{swift,kotlin}-checkpoint.json.rig
   cmp target/mobile-host/{swift,kotlin}-checkpoint.json.video
   cmp target/mobile-host/{swift,kotlin}-checkpoint.json.typography
   cmp target/mobile-host/{swift,kotlin}-checkpoint.json.packaged
   cmp target/mobile-host/{swift,kotlin}-checkpoint.json.packaged-media
   cmp target/mobile-host/{swift,kotlin}-checkpoint.json.memory
   cmp target/mobile-host/{swift,kotlin}-checkpoint.json.profile
   ;;
 Darwin)
   swiftc -I crates/storyloom-mobile/include -L target/release -lstoryloom_mobile \
     mobile/ios/StoryEngine.swift mobile/ios/HostTest.swift -o target/mobile-host/swift-test
   DYLD_LIBRARY_PATH=target/release target/mobile-host/swift-test target/mobile-host/swift-checkpoint.json target/mobile-host/library.slb examples/scripted-logic.loom examples/custom-ui.loom target/mobile-host/rig.json target/mobile-host/video.slb examples/typography.loom "$package_stage"
   ;;
 *) echo 'Unsupported host' >&2; exit 1;;
esac
wc -c target/mobile-host/*checkpoint.json
