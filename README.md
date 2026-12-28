![HearthDesk — Remote desktop for your home network on Windows x64](docs/images/hearthdesk.svg)

<p align="center">
  <strong><a href="https://github.com/root-Ultima/HearthDesk/releases/latest/download/HearthDesk.exe">Download for Windows</a></strong>
  &nbsp; · &nbsp; <a href="https://github.com/root-Ultima/HearthDesk/releases/latest">All downloads</a>
  &nbsp; · &nbsp; <a href="CHANGELOG.md">Changelog</a>
  &nbsp; · &nbsp; <a href="#build-from-source">Build from source</a>
</p>

**HearthDesk lets you see and control another Windows PC on your home network.** Open the same portable app on both computers, compare a one-time code, and approve the connection. There’s no account, installer, or cloud relay.

<p align="center">
  <img src="docs/images/nearby.png" width="49%" alt="HearthDesk on STUDIO showing the nearby DEN computer and its Connect button">
  <img src="docs/images/approve.png" width="49%" alt="Incoming request with a verification code, countdown, and approval controls">
  <br><sub>Find a nearby computer and verify a request. Both previews use sample network details.</sub>
</p>

> [!TIP]
> **Upgrading from 0.1.0?** Close the old app on **both** PCs and replace both copies. [Version 0.2.0](CHANGELOG.md) fixes a Windows connection error that could appear before the verification code.

## Start a session

Windows 10 or 11, x64 · OpenGL graphics driver · Both PCs on the same trusted private IPv4 subnet

1. **Open** [HearthDesk.exe](https://github.com/root-Ultima/HearthDesk/releases/latest/download/HearthDesk.exe) on both PCs as a regular user. Keep the PC you want to control unlocked.
2. **Connect** from the viewing PC. Under **Control another PC**, choose the other computer. If it’s missing, enter the address shown beside **This PC** on the other screen and select **Connect by IP**.
3. **Compare all five code groups** on the two screens. If they match and you trust the other person, check the box on both PCs. Choose **Confirm and connect** on the viewer and **Allow screen and control** on the shared PC within 60 seconds.
4. **Stop** with <kbd>F12</kbd> or the red **Stop sharing** button. Every new session needs fresh approval.

> [!WARNING]
> The viewer can see your primary display and use your mouse and keyboard with your desktop permissions. Stay present and decline unexpected requests, even if you recognize the computer name.

## Troubleshooting

| What you see | What to check |
| --- | --- |
| No nearby computers | Check that both PCs are on the same home network. Guest Wi-Fi can isolate devices. Try the private IP address. |
| Hosting off | Close duplicate copies of HearthDesk and reopen one copy. Check whether another app is using port 48572. |
| Connection closes before verification | Check for v0.2.0 or later on **both** PCs, especially the shared PC. End any other session and choose **Try again**. |
| Approval expired | Reconnect and compare the **new** code on both screens. |
| Keys stay on the viewing PC | Focus the viewer window. Some Windows shortcuts stay local. Matching US keyboard layouts work best. |

<details>
<summary><strong>Network, privacy and startup</strong></summary>

HearthDesk broadcasts the computer name in plaintext on UDP 48572. The session uses TCP 48572 and Noise XX (25519, ChaChaPoly, BLAKE2s) through Rust’s `snow` library. The code shows 80 bits of the handshake hash. Always compare it with the other person.

The address filter accepts directly connected RFC 1918 IPv4 subnets, including some VPNs and virtual adapters. Close HearthDesk on untrusted networks. Manual IP entry skips discovery only. HearthDesk leaves firewall rules unchanged. Do not forward these ports to the internet.

**Open HearthDesk at Windows sign-in** opens the normal window for the current user. It never approves a session. Uncheck it before moving or deleting the EXE. The startup entry is `HearthDesk` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

The portable build is unsigned. HearthDesk has not had an independent security audit.

</details>

<details>
<summary><strong>Streaming and current limits</strong></summary>

HearthDesk supports one session and one primary display at a time. CPU-encoded JPEG frames can reach 1600 × 1000 at roughly 30 fps, depending on hardware and network conditions. Fast motion increases bandwidth use.

Audio, clipboard sync, file transfer, unattended access, lock-screen control and elevation prompts are unsupported. Protected content may appear blank.

</details>

## Build from source

Use stable Rust for `x86_64-pc-windows-msvc`, Visual Studio C++ Build Tools and the Windows SDK. Open Developer PowerShell in the project root so the Windows resource compiler (`rc.exe`) can embed the Explorer icon.

```powershell
cargo build --release --locked
cargo test --release --locked
```

The executable is `target\release\HearthDesk.exe`. The first build fetches dependencies from crates.io. The project links the C runtime statically.

<details>
<summary><strong>Test screen capture and remote controls</strong></summary>

The input tests mock Windows `SendInput`. The optional loopback test captures the current primary screen in memory for 1.2 seconds and saves no images.

```powershell
cargo test --release --locked desktop_loopback -- --ignored --nocapture
```

For a two-PC check, decline a request and confirm that no image appears. Reconnect, verify the code, type into a disposable document, drag its window and scroll. Press F12 on the host and confirm that video and input stop. Reconnecting should require approval again.

</details>

---

Created by [root-Ultima](https://github.com/root-Ultima) · [Report an issue](https://github.com/root-Ultima/HearthDesk/issues)
