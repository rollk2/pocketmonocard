#!/usr/bin/env bash
# Pocket Monocard (§753): the engine for the phone, its Kotlin, the app.
#   scripts/android.sh            build the debug APK
#   scripts/android.sh install    and install it on the phone adb sees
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

cd "$app"
./gradlew --quiet assembleDebug
apk="$app/app/build/outputs/apk/debug/app-debug.apk"
echo "built $apk"
if [ "${1:-}" = "install" ]; then
    adb install -r "$apk"
fi
