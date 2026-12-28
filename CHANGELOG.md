# Changelog

[Download the latest release](https://github.com/root-Ultima/HearthDesk/releases/latest) · [Setup and troubleshooting](README.md)

## Unreleased

- Added a separate Intel Mac build check for desktop and iOS packaging.

- Added animated connection feedback, a new illustrated home screen, reduced motion, live stream statistics and an F11 fullscreen toggle.
- Enforced viewer-only permissions on the host for mobile requests. Linux hosting requires one X11 monitor. Wayland supports viewing only.

- Added 4K desktop tiles, a 60 Hz capture target, lossless detail refresh, independent input delivery and Windows Desktop Duplication with a GDI fallback.
- Added macOS and Linux X11 desktop builds and view-only Android and iOS clients for testing. The new protocol requires matching 0.3 builds on both devices.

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

