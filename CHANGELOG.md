# Changelog

[Download the latest release](https://github.com/root-Ultima/HearthDesk/releases/latest) · [Setup and troubleshooting](README.md)

## [0.4.2](https://github.com/root-Ultima/HearthDesk/releases/tag/v0.4.2) · 2026-12-28

### Control recovery during display changes

- Keep the encrypted session open for up to 45 seconds when Windows temporarily loses screen capture. HearthDesk blanks the picture, discards input and waits for the viewer to acknowledge a fresh frame before accepting controls again.
- Pause capture and remote input when the regular Windows desktop becomes inaccessible. Secure prompts require a local response.
- Retry hardware capture after a display switch. Report rejected Windows input in the desktop viewer and retry pending key or button releases without replaying rejected clicks.
- Preserve modifier timing for fast shortcuts and prevent keyboard activation of the viewer’s Disconnect and Full screen buttons during remote typing.
- Update both desktops for the full fix. Existing device permissions and 0.4.0 mobile viewers still work. Protected desktops and higher-privilege windows can still block control.

## [0.4.1](https://github.com/root-Ultima/HearthDesk/releases/tag/v0.4.1) · 2026-12-28

### Reconnect without returning to the host

- **End session** and F12 stop the current stream and remote input. The host stays available to linked devices. Choose **Pause hosting** separately to block incoming sessions.
- A minimized host can restore its sharing bar when a linked viewer connects. The stream waits until the bar is visible.
- Update the host only. Version 0.4.0 viewers, mobile downloads and existing device permissions remain compatible.

## [0.4.0](https://github.com/root-Ultima/HearthDesk/releases/tag/v0.4.0) · 2026-12-28

### One-click connections for trusted devices

- Connect directly from a linked device. HearthDesk checks its saved identity during the encrypted handshake, so reconnecting requires no code or approval prompt.
- Manage access on the host under **Trusted devices**. A first connection registers a candidate for 60 seconds and ends before sharing starts. Link it once, then reconnect.
- Separate mobile viewing from desktop control. A view-only grant cannot authorize mouse or keyboard input.
- Stop sharing on the host to pause incoming connections. Choose **Resume hosting** to accept linked devices again, or **Remove access** to revoke a device.
- Update both devices together. Version 0.4 uses a new discovery and session protocol. Only link devices on a trusted network after checking the viewer's address directly.

All 17 Windows checks passed, including separate host and viewer identities, encrypted loopback, repeated connections, revocation and view-only input rejection. Physical device tests remain outstanding.

## [0.3.0](https://github.com/root-Ultima/HearthDesk/releases/tag/v0.3.0) · 2026-12-28

**Install 0.3.0 on both ends.** This version changes discovery and encrypted frame formats. It cannot pair with 0.2.0.

### Streaming

- Raised the capture target from 30 to 60 Hz. Compatible Windows GPUs can deliver a native 3840 × 2160 primary desktop through Desktop Duplication. GDI remains available as a fallback.
- Split the screen into tiles. Unchanged regions stay off the wire, small edits use lossless compression and text returns to full detail after motion.
- Separated input delivery from video acknowledgements and limited unacknowledged frames to two. Slow frame delivery now lowers motion quality until throughput recovers.
- Added full screen with F11, live resolution, throughput and changed-frame statistics. F12 still stops the session.

### Interface and platforms

- Added an illustrated home panel, responsive button motion, incoming-request transitions, a countdown bar and a Reduce motion option.
- Added preview desktop clients for macOS and Linux. Linux hosting needs one X11 monitor. Wayland can view by IP.
- Added Android and iOS viewers with pinch zoom and panning. The desktop host shows a view-only prompt and rejects control messages for those sessions.
- Added manual GitHub builds for Linux, both Mac architectures and ARM64 mobile viewers. The iOS packaging step checks all eight native viewer functions.

### Verification

All 15 Windows checks passed. The encrypted loopback benchmark moved a synthetic panel on a 3840 × 2160 canvas at 58.7 updates per second. This measures the codec and local transport. It excludes physical capture, display latency and Wi-Fi. Device-to-device and mobile hardware performance remain unverified.

## [0.2.0](https://github.com/root-Ultima/HearthDesk/releases/tag/v0.2.0) · 2026-12-28

**Update both PCs.** Close HearthDesk before replacing the EXE. The connection fix runs on the computer accepting the request.

### Fixed

- Windows could close the connection before the verification code appeared, leaving the viewer with “failed to fill whole buffer.” The receiving PC now waits for complete messages within the socket timeout.

### Added

- An incoming request alert, a 60-second approval countdown and an indication when the other PC confirms.
- A **Try again** button and separate messages for unreachable PCs, interrupted verification, expired requests and dropped sessions.

### Changed

- The dark interface separates **This PC** from **Control another PC** and distinguishes nearby computers from manual IP entry.
- The home screen shows the app version and whether the PC is ready to receive connections.

### Verification

Nine local tests passed, including delayed client traffic, twelve successive Windows connections, rejected requests and encrypted screen streaming over loopback. Windows input calls were simulated. A physical two-PC session is still unverified.

## 0.1.0 · Initial local build

- Introduced a single portable Windows executable for sharing and viewing a desktop over a private LAN.
- Added nearby PC discovery, manual IPv4 connections, encrypted sessions and a new verification code for every connection.
- Added primary-screen viewing, keyboard and mouse controls, a visible sharing bar and F12 to stop.
- Added an optional Windows sign-in setting that opens the app and still requires approval.

This build predates the first GitHub release.
