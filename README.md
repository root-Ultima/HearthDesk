![HearthDesk — remote desktop for your home network](docs/images/hearthdesk.svg)

<p align="center">
  <strong><a href="https://github.com/root-Ultima/HearthDesk/releases/latest/download/HearthDesk.exe">Download for Windows</a></strong>
  &nbsp; · &nbsp; <a href="https://github.com/root-Ultima/HearthDesk/releases/latest">All platforms</a>
  &nbsp; · &nbsp; <a href="CHANGELOG.md">Changelog</a>
  &nbsp; · &nbsp; <a href="#build-from-source">Build from source</a>
</p>

**HearthDesk shares a desktop over your home network.** Control a computer from another desktop or watch its screen from a phone. Both ends verify a fresh code before each connection. No account or cloud relay is involved.

<p align="center">
  <img src="docs/images/nearby.png" width="49%" alt="Studio computer discovering a nearby computer called Den">
  <img src="docs/images/approve.png" width="49%" alt="HearthDesk confirmation screen with a one-time verification code">
  <br><sub>Nearby devices and incoming requests, shown with sample addresses.</sub>
</p>

> [!IMPORTANT]
> **Update both ends together.** Close all older copies before opening 0.3.0. Versions 0.2 and 0.3 use different discovery and streaming protocols. Keep [0.2.0](https://github.com/root-Ultima/HearthDesk/releases/tag/v0.2.0) on both PCs if you need to roll back.

## Choose your device

| Platform | Share a desktop | View | Control | Distribution |
| --- | --- | --- | --- | --- |
| Windows 10/11 x64 | Yes | Yes | Yes | Portable unsigned EXE |
| macOS | Yes | Yes | Yes | Experimental app bundle, ad hoc signed |
| Linux x64 | Single X11 monitor | X11 or Wayland | Yes | Experimental Ubuntu 24.04 build |
| Android ARM64 | — | Yes | — | Test APK |
| iOS ARM64 | — | Yes | — | Developer build, Apple signing required |

Desktop and mobile builds beyond Windows are preview targets. Consult the [release notes](https://github.com/root-Ultima/HearthDesk/releases/latest) for the exact artifacts and checks completed. The mobile apps only receive video. The host rejects control messages during a view-only session.

## Start a session

1. **Open HearthDesk on the shared computer** and keep it unlocked. Connect both devices to the same trusted private IPv4 subnet.
2. **Choose the computer.** On another desktop, click **Connect** beside its name. On a phone, or if discovery is unavailable, enter the IPv4 address under **This computer** on the host.
3. **Compare all five groups** on both screens. Decline unexpected requests or mismatched codes. If they match and you trust the other person, confirm on both devices within 60 seconds. Check whether the host is allowing viewing only or full mouse and keyboard control.
4. **View the desktop.** Press <kbd>F11</kbd> on a desktop viewer to toggle full screen. On a phone, pinch to zoom and drag to pan.
5. **Stop sharing** with the host’s red button or **Disconnect** on the viewer. <kbd>F12</kbd> stops a focused desktop session and works globally on the Windows host. Every new session needs fresh approval.

> [!WARNING]
> Anyone granted control can operate the computer with your desktop permissions. Stay present and keep private information off screen. Close the app on untrusted networks.

## Picture quality and speed

The stream sends changes in 160-pixel tiles. Small changes use lossless compression. During larger changes, the encoder can use JPEG, then restore the original pixels as regions settle. Mouse and keyboard events travel independently of frame delivery.

The desktop viewer reports resolution, changed frames per second and network throughput. **Still** is normal on an idle desktop. Full screen gives fine text more room. The 60 Hz target depends on capture speed, display, network and the amount of movement. Full-screen video can consume significantly more bandwidth than ordinary desktop work.

<details>
<summary><strong>Platform setup and troubleshooting</strong></summary>

- **Windows** uses Desktop Duplication on compatible GPUs and falls back to GDI. An OpenGL-capable driver is required. Optional sign-in startup opens the normal window and never grants access. Uncheck it before moving the EXE. The entry is under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
- **macOS** needs Screen Recording permission to host and Accessibility permission for control. Restart after granting permissions. The app is not notarized.
- **Linux** hosting requires a single X11 monitor, XRandR and a 32-bit pixel layout. Use manual IP entry when viewing from Wayland.
- **Mobile** uses a manual IP address. Allow local network access when prompted. Disconnect before switching networks. Backgrounding ends the session. Test APKs use a temporary signing identity, so a later test build might require uninstalling the previous one.
- **Missing host** — check that both devices run the same version. Guest Wi-Fi can isolate clients. Manual IP skips discovery only.
- **Hosting off** — close duplicate instances and check whether another application uses port 48572.
- **Expired request** — reconnect and compare the new code. The previous code is invalid.
- **Keyboard input** — focus the viewer. Some system shortcuts stay local. Matching US layouts work best.

</details>

<details>
<summary><strong>Network and limitations</strong></summary>

HearthDesk broadcasts desktop names in plaintext on UDP 48572. Session traffic uses TCP 48572 with Noise XX (25519, ChaChaPoly, BLAKE2s) via Rust’s `snow` library. The displayed code represents 80 bits of the handshake hash. Compare every group. Device names alone are unverified.

The address check accepts directly connected RFC 1918 IPv4 subnets. Private VPNs and virtual adapters can qualify. Do not forward either port to the internet. The app does not modify firewall rules. It has not been independently audited.

One session and one desktop display at a time. The stream supports up to 4096 pixels on either axis and 8,847,360 pixels total. The Windows fallback scales to fit 2560 × 1600. Protected content may be blank. No audio, clipboard sync, file transfer, unattended access, elevation prompts or lock-screen control.

</details>

## Build from source

Use stable Rust and the native build tools for your desktop OS. Windows builds use the MSVC toolchain, Visual Studio C++ tools and Windows SDK. Put `rc.exe` on PATH for the icon. See the [platform workflow](.github/workflows/platforms.yml) for Linux packages and macOS packaging. For Flutter and signing, see the [mobile build guide](mobile/README.md).

```sh
cargo build --release --locked --bin HearthDesk
cargo test --release --locked --lib
```

The binary is in `target/release`. The Windows test suite mocks input injection. The optional desktop tests process the current screen in memory. Run them in a private session.

```sh
cargo test --release --locked --lib -- --include-ignored --nocapture --test-threads=1
```

For physical validation, decline one request, then reconnect and verify the code. Use a disposable document to test typing, dragging and scrolling. Verify that stop ends both video and input, and that reconnecting requires fresh consent. On mobile, verify that gestures pan the local image without moving the host pointer.

---

Created by [root-Ultima](https://github.com/root-Ultima) · [Report an issue](https://github.com/root-Ultima/HearthDesk/issues)
