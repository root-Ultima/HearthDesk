![HearthDesk — remote desktop for your home network](docs/images/hearthdesk.svg)

<p align="center">
  <strong><a href="https://github.com/root-Ultima/HearthDesk/releases/latest/download/HearthDesk.exe">Download for Windows</a></strong>
  &nbsp; · &nbsp; <a href="https://github.com/root-Ultima/HearthDesk/releases/latest">All platforms</a>
  &nbsp; · &nbsp; <a href="CHANGELOG.md">Changelog</a>
  &nbsp; · &nbsp; <a href="#build-from-source">Build from source</a>
</p>

**Link a device once. Reconnect with one click.** HearthDesk streams your desktop over a private home network. Control it from another computer or watch from a phone. No account, cloud relay or per-session code.

<p align="center">
  <img src="docs/images/nearby.png" width="49%" alt="Studio computer discovering a nearby computer called Den">
  <img src="docs/images/link.png" width="49%" alt="Trusted devices panel with a new desktop viewer">
  <br><sub>Discovery and first-time device setup, shown with sample addresses.</sub>
</p>

> [!IMPORTANT]
> **Update both desktops to 0.4.2 for control recovery.** Existing 0.4.0 viewers and device permissions still work. Leave HearthDesk running on the host. Keep the computer awake, signed in and unlocked on your trusted home network.

## Choose your device

| Platform | Share a desktop | View | Control | Distribution |
| --- | --- | --- | --- | --- |
| Windows 10/11 x64 | Yes | Yes | Yes | Portable unsigned EXE |
| macOS | Yes | Yes | Yes | Experimental app bundle, ad hoc signed |
| Linux x64 | Single X11 monitor | X11 or Wayland | Yes | Experimental Ubuntu 24.04 build |
| Android ARM64 | — | Yes | — | Test APK |
| iOS ARM64 | — | Yes | — | Developer build, Apple signing required |

Desktop and mobile builds beyond Windows are preview targets. Consult the [release notes](https://github.com/root-Ultima/HearthDesk/releases/latest) for the exact artifacts and checks completed. The mobile apps only receive video. The host rejects control messages during a view-only session.

## Link a device once

1. **On the host**, open HearthDesk on the computer you want to share. Keep it unlocked. Both devices must be on the same trusted private IPv4 subnet.
2. **On the viewer**, select **Connect** beside the host or enter its private IP. Phones use IP entry. This first attempt registers the device and closes without sharing the screen.
3. **On the host**, expand **Trusted devices** within 60 seconds. Check the new address against the viewer’s own network settings. Select **Link for screen and control** for a desktop or **Link for viewing only** for mobile. Dismiss unexpected devices.
4. **On the viewer**, connect again. From now on, select **Connect** to open the session directly. Use F11 for full screen or pinch and drag on a phone.

## Manage access

| Action | Result |
| --- | --- |
| Disconnect on the viewer | Ends the session. Linked devices can reconnect immediately. |
| End session on the host or press F12 there | Stops video and input immediately. Hosting stays ready for the next linked connection. F12 works globally on the Windows host. |
| Pause hosting | Blocks incoming sessions while you use HearthDesk as a viewer. This setting resets at launch. |
| Trusted devices → Remove access | Revokes the saved permission. Reconnecting requires linking again. |

> [!WARNING]
> A linked desktop can see your screen and use your keyboard and mouse whenever HearthDesk is hosting. This includes launches at Windows sign-in if enabled. Remove access before transferring a device. Close HearthDesk on untrusted networks.

## Picture quality## Picture quality and speed

The stream sends changes in 160-pixel tiles. Small changes use lossless compression. During larger changes, the encoder can use JPEG, then restore the original pixels as regions settle. Mouse and keyboard events travel independently of frame delivery.

The desktop viewer reports resolution, changed frames per second and network throughput. **Still** is normal on an idle desktop. Full screen gives fine text more room. The 60 Hz target depends on capture speed, display, network and the amount of movement. Full-screen video can consume significantly more bandwidth than ordinary desktop work.

<details>
<summary><strong>Platform setup and troubleshooting</strong></summary>

- **Windows** uses Desktop Duplication on compatible GPUs and falls back to GDI. An OpenGL-capable driver is required. Optional sign-in startup opens the normal window with existing device permissions. Uncheck it before moving the EXE. The entry is under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
- **macOS** needs Screen Recording permission to host and Accessibility permission for control. Restart after granting permissions. The app is not notarized.
- **Linux** hosting requires a single X11 monitor, XRandR and a 32-bit pixel layout. Use manual IP entry when viewing from Wayland.
- **Mobile** uses a manual IP address. Allow local network access when prompted. Disconnect before switching networks. Backgrounding ends the session. Test APKs use a temporary signing identity, so a later test build might require uninstalling the previous one.
- **Missing host** — check that both devices run the same version. Guest Wi-Fi can isolate clients. Manual IP skips discovery only.
- **Hosting off** — close duplicate instances and check whether another application uses port 48572.
- **Missing device** — resume hosting, dismiss any older candidate and try connecting again. One new device is shown at a time.
- **Display interrupted** — a Windows host retries temporary capture errors for up to 45 seconds. The picture goes blank and input is discarded until a fresh frame is acknowledged. If the session times out, reconnect after the display returns.
- **Windows blocked input** — return to a regular window on the host. [Windows restricts input to higher-privilege windows](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput). The warning reports failed input delivery and cannot identify the exact reason. Respond to [User Account Control prompts](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/user-account-control/how-it-works) directly on the host. If an installer stays elevated, finish that part locally. Return to a regular app and move the pointer in the viewer to resume control. HearthDesk never elevates itself.
- **Keyboard input** — focus the viewer. Some system shortcuts stay local. Matching US layouts work best.

</details>

<details>
<summary><strong>Network and limitations</strong></summary>

HearthDesk broadcasts desktop names in plaintext on UDP 48572. Session traffic uses TCP 48572 with Noise XX (25519, ChaChaPoly, BLAKE2s) via Rust’s `snow` library. The host checks the remote static public key against its local access list before starting a stream. The IP in the list records where the device was linked. Later connections follow the key across address changes.

Link only on a network you control. First contact relies on the local network and your choice of device. Names and IPs can be impersonated, and the viewer does not pin the host identity. Protect the private key like a password. Anyone with a copy can impersonate the viewer.

Device keys and grants are local to the user profile. Windows uses `%LOCALAPPDATA%\HearthDesk`, macOS and Linux use `~/.hearthdesk`, and mobile uses app support storage. The keys are files protected by the operating system’s file permissions. Keep them out of synced folders and shared backups.

The address check accepts directly connected RFC 1918 IPv4 subnets. Private VPNs and virtual adapters can qualify. Do not forward either port to the internet. The app does not modify firewall rules. It has not been independently audited.

One session and one desktop display at a time. The stream supports up to 4096 pixels on either axis and 8,847,360 pixels total. The Windows fallback scales to fit 2560 × 1600. Protected content may be blank. No audio, clipboard sync, file transfer, elevation prompts or lock-screen control.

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

For physical validation, try an unlinked device first and check that no screen appears. Link once and reconnect twice. Test typing and dragging in a disposable document. End the session on the host, reconnect, then pause hosting and verify that reconnecting is blocked. Remove access, resume hosting and verify that the device needs linking again. On mobile, verify that gestures only move the local image.

---

Created by [root-Ultima](https://github.com/root-Ultima) · [Report an issue](https://github.com/root-Ultima/HearthDesk/issues)
