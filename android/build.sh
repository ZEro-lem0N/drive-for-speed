#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/android-sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$HOME/android-ndk/android-ndk-r26d}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
export CARGO_TARGET_DIR="$PWD/target"
tools="$ANDROID_HOME/build-tools/34.0.0"
mkdir -p target ../release
python3 check.py
rustc --edition=2021 --test src/controls.rs -o target/controls
target/controls

if [[ -z "${CARGO_APK_RELEASE_KEYSTORE:-}" ]]; then
    export CARGO_APK_RELEASE_KEYSTORE="$PWD/target/prototype.keystore"
    export CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
    if [[ ! -f "$CARGO_APK_RELEASE_KEYSTORE" ]]; then
        keytool -genkeypair -keystore "$CARGO_APK_RELEASE_KEYSTORE" -alias prototype \
          -storepass android -keypass android -keyalg RSA -keysize 2048 \
          -validity 3650 -dname "CN=Drive for Speed Prototype"
    fi
fi
cargo apk build --lib --release --features android
apk=target/release/apk/drive-for-speed.apk
"$tools/apksigner" verify --verbose "$apk"
"$tools/zipalign" -c 4 "$apk"
"$tools/aapt" dump badging "$apk" > target/badging.txt
grep "package: name='com.zerolemon.driveforspeed'" target/badging.txt
grep "launchable-activity: name='android.app.NativeActivity'" target/badging.txt
unzip -tq "$apk"
unzip -p "$apk" lib/arm64-v8a/libdrive_for_speed.so > target/packaged.so
readelf --dyn-syms --wide target/packaged.so > target/symbols.txt
grep ' ANativeActivity_onCreate$' target/symbols.txt
readelf -lW target/packaged.so | awk '$1 == "LOAD" {count++; if ($NF != "0x4000") exit 1} END {if (!count) exit 1}'
install -m 644 "$apk" ../release/dfs-v0.10.apk
(
    cd ../release
    sha256sum dfs-v0.10.apk | tee dfs-v0.10.apk.sha256
)
