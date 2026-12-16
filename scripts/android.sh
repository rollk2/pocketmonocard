#!/usr/bin/env bash
# Monocard Pocket (§5002): the engine for the phone, its Kotlin, the app.
#   scripts/android.sh                    build the debug APK
#   scripts/android.sh install            and install it on the phone adb sees
#   scripts/android.sh release [install]  the signed release APK (§5020)
# The debug build is its own app (io.github.rollk2.pocketmonocard.debug),
# beside the release, with its own edits. The release is signed with the
# key ~/.gradle/gradle.properties names (POCKETMONOCARD_STORE_FILE and
# POCKETMONOCARD_STORE_PASSWORD), never kept in the repository.
# Needs cargo-ndk, the NDK ($ANDROID_NDK_HOME), and a JDK (Android
# Studio's is taken when JAVA_HOME is unset). ANDROID_SERIAL picks the
# device when adb sees more than one.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
crate="$root/crates/android-engine"
app="$root/android"

if [ -z "${JAVA_HOME:-}" ] && [ -d "/Applications/Android Studio.app/Contents/jbr/Contents/Home" ]; then
    export JAVA_HOME="/Applications/Android Studio.app/Contents/jbr/Contents/Home"
fi
if [ ! -f "$app/local.properties" ] && [ -d "$HOME/Library/Android/sdk" ]; then
    echo "sdk.dir=$HOME/Library/Android/sdk" > "$app/local.properties"
fi

cd "$crate"
cargo ndk -t arm64-v8a -P 31 -o "$app/app/src/main/jniLibs" build --release --lib
rm -rf "$app/app/src/main/uniffi"
cargo run --release --features bindgen --bin uniffi-bindgen -- generate \
    --library "$crate/target/aarch64-linux-android/release/libandroid_engine.so" \
    --language kotlin --no-format \
    --out-dir "$app/app/src/main/uniffi"

if [ "${1:-}" = "release" ]; then
    # The license and the notices a release carries (§5020).
    "$root/scripts/android-notices.sh" "$app/app/src/main/assets"
fi

cd "$app"
if [ "${1:-}" = "release" ]; then
    shift
    ./gradlew --quiet assembleRelease
    apk="$app/app/build/outputs/apk/release/app-release.apk"
    if [ ! -f "$apk" ]; then
        echo "no signed release: POCKETMONOCARD_STORE_FILE and" \
            "POCKETMONOCARD_STORE_PASSWORD are not in ~/.gradle/gradle.properties" >&2
        exit 1
    fi
else
    ./gradlew --quiet assembleDebug
    apk="$app/app/build/outputs/apk/debug/app-debug.apk"
fi
echo "built $apk"
if [ "${1:-}" = "install" ]; then
    adb install -r "$apk"
fi
