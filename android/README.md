# Drive for Speed for Android

The v0.10 prototype targets ARM64 Android 7.0 or later with Vulkan and multitouch. The app uses Bevy 0.14, Rapier 0.27 and the Android NDK sensor API.

## Build and install

Use a Linux host with Rust stable, cargo-apk 0.10, JDK 17, Python 3, unzip, binutils, Android SDK platform 34, build-tools 34.0.0, platform-tools and NDK r26d. Run from this directory.

```sh
rustup target add aarch64-linux-android
cargo install cargo-apk --version 0.10.0 --locked
export ANDROID_HOME="$HOME/android-sdk"
export ANDROID_NDK_HOME="$HOME/android-ndk/android-ndk-r26d"
./build.sh
"$ANDROID_HOME/platform-tools/adb" install -r ../release/dfs-v0.10.apk
```

The script validates both configuration files, runs the control tests and builds the Android library with the `android` feature. It checks the APK signature, launcher, native entry point and alignment before writing the APK and checksum to `../release/`. Cargo.toml supplies NativeActivity packaging metadata. AndroidManifest.xml is a reference copy. The generated manifest is in target/release/apk. A local prototype key in target signs the APK by default. Preserve the key for compatible updates. To use an existing key, export CARGO_APK_RELEASE_KEYSTORE and CARGO_APK_RELEASE_KEYSTORE_PASSWORD. Keep `target/`, `../release/` and signing credentials out of version control.

For quick checks without an SDK, run these commands.

```sh
python3 check.py
mkdir -p target
rustc --edition=2021 --test src/controls.rs -o target/controls
target/controls
```

## Drive

Use Settings to pause. Tap a row to cycle values and Resume to return. Changes save to app-private prefs.json. Camera toggles chase and overhead views. Reset returns to the starting lane. Hold the brake past a stop to reverse and press gas to return to forward drive. The HUD shows D or R and km/h. Handbrake reduces grip.

- Analog starts when the accelerometer is available. Hold the device level in landscape and tap Calibrate. Tilt right to turn right. Touch the left brake or right gas strip near the bottom for low input and slide upward to increase it. Labels show applied percentages.
- Classic uses left and right steering buttons and two full-pressure pedals on the right. Lift each finger to release its control. Classic remains available without a sensor.
- Sensitivity changes steering in both modes. Deadzone and calibration apply to tilt only. The FPS cap cycles from 30 to 240 in steps of 30. Display refresh and available processing time can lower actual FPS. Physics runs on its own 240 Hz fixed schedule.

## Tune

Edit config/swift.json for RGB paint (0–1), acceleration (m/s²), maximum speed (m/s) and turn rate (rad/s). Edit config/yard.json for half-size, road width, grass RGB and building triples [x, z, height] in metres. Rebuild after edits. These files are compiled into the library. The procedural hatchback and driver are simplified models. The arcade simulation constrains motion to a level plane.

## Device checklist

1. Install, launch, background and resume. Check the yard, seated driver, HUD and both cameras. Test barrier collisions, reset and automatic reverse.
2. Hold steering, a pedal and handbrake together. Release independently. Test partial pedal input, tilt direction and calibration. Check Classic fallback on a device without tilt.
3. Change settings, force-stop and relaunch. Check persistence, pause and speed at 30, 60 and 240 FPS caps.
4. Capture frame timing with Perfetto and sample RAM with adb shell dumpsys meminfo com.zerolemon.driveforspeed during sustained drives. Record device model, thermal state, refresh rate and results for each test run. Verify 60 FPS on low-end hardware and 240 on capable high-end hardware separately.
