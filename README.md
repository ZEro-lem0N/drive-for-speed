# Drive for Speed

Drive for Speed is an Android driving prototype built with Rust, Bevy and Rapier. Drive a hatchback through a test yard, switch between chase and overhead cameras, and try button steering or tilt controls.

## Build for Android

Use an ARM64 Android device with Android 7.0 or later, Vulkan and multitouch. The accelerometer is optional.

Follow the [Android toolchain setup](android/README.md#build-and-install), then run these commands from the repository root.

```sh
./android/build.sh
"$ANDROID_HOME/platform-tools/adb" install -r release/dfs-v0.10.apk
```

The build creates a locally signed APK and SHA-256 checksum in `release/`. This repository distributes source code only.

## Controls

| Mode | Steering | Pedals |
| --- | --- | --- |
| Classic | Left and right buttons | Press for full input, release to coast |
| Analog | Tilt the device | Slide up for more pressure, down for less |

Open **Settings** to pause, change modes, calibrate tilt or adjust the frame cap. Hold the brake after stopping to reverse. Tap **Reset** to return to the starting lane.

[Android source](android/) · [Build, tuning and testing guide](android/README.md)
