# Building the HearthDesk viewer

The viewer uses the same Rust session engine as the desktop. Flutter displays the remote screen and never forwards input. The desktop also enforces the negotiated view-only mode.

The [platform workflow](../.github/workflows/platforms.yml) contains the build commands used for this release. Its generated Android and iOS projects stay outside the tracked source tree. From the repository root, with stable Rust and Flutter installed, create the shell on the appropriate development machine.

```sh
flutter create --platforms=android,ios --org com.rootultima --project-name hearthdesk viewer
cp mobile/main.dart viewer/lib/main.dart
(cd viewer && flutter pub add path_provider)
dart format viewer/lib/main.dart
(cd viewer && flutter analyze lib --no-fatal-infos)
```

## Android ARM64

Use the Android SDK and NDK. Add the Rust target `aarch64-linux-android` and set `CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER` to your NDK's `aarch64-linux-android24-clang`. Run `cargo build --release --locked --lib --target aarch64-linux-android`. Copy `libhearthdesk.so` from the release directory into `viewer/android/app/src/main/jniLibs/arm64-v8a/`. Declare the INTERNET permission in the main manifest. Build the ARM64 APK from the viewer directory as shown in the workflow.

The preview uses the generated test signing configuration. Use your own protected signing identity before distributing updates through a store.

## iOS ARM64

Use macOS and Xcode. Add the Rust target `aarch64-apple-ios`. Build the static library and apply the linker and local-network settings from the iOS workflow step. The workflow builds without signing and checks all eight native viewer functions.

For an iPhone or iPad, open the generated Runner workspace or project in Xcode. Select your own team and a unique bundle identifier. Use the Release configuration with the linked Rust library, provide an appropriate provisioning profile, and sign for your device. The unsigned archive alone cannot be installed.

## Device check

Join the same home network as a desktop running the matching version. Enter the desktop's private IP address and connect. On the host, open Trusted devices, check the phone’s IP and select Link for viewing only. Connect again from the phone. The viewer keeps its identity in the app support directory. Clearing app data may require linking again. Pinch to zoom and drag to pan. Verify that the desktop pointer stays put, then disconnect and confirm the host bar closes.
