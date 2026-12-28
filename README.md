# HearthDesk 0.2.0

**Update both computers.** Close all old copies before replacing the EXE, especially on the computer you want to control. Check for v0.2.0 in both windows. This release fixes a Windows socket timing problem that could cause “failed to fill whole buffer” before verification.

Portable desktop sharing for Windows 10/11 x64. Run the same HearthDesk.exe on both computers as a regular user. No account or installer is needed. Use only on a trusted home network.

1. Open HearthDesk on both computers. Keep the shared PC unlocked and the app open.
2. On the viewing PC under Control another PC choose Connect beside the other computer. If it does not appear after a few seconds, enter the private IPv4 address shown under This PC on the other machine.
3. Compare **all five groups** of the fresh code directly on the two screens or by speaking with the other person. A computer name alone proves nothing. Decline unexpected requests or mismatches. Both people must check the box and confirm within 60 seconds.
4. Allow screen and control shares the primary display and lets the viewer use your mouse and keyboard. They can do anything your normal desktop session allows, including opening apps and changing files. Stay present. Keep private information off screen.
5. Resize or maximize the viewer. Focus the viewer to send keys. Press **F12** to stop, use the host's red Stop sharing button, choose Disconnect, or close the app. The host bar stays on top. Drag its title bar to move it.

Open HearthDesk at Windows sign-in is optional. It opens the normal window for the current user and never approves a connection. Uncheck before moving or deleting the EXE. The only startup entry is HearthDesk under HKCU\Software\Microsoft\Windows\CurrentVersion\Run.

## Network and limits

- The app accepts peers on directly attached RFC 1918 IPv4 subnets. Private-address VPNs and virtual adapters can also qualify. This is an address check, not a Windows network-profile check. Close the app on untrusted networks.
- Discovery broadcasts the PC name in plaintext over UDP 48572. Session traffic uses TCP 48572 and Noise XX (25519, ChaChaPoly, BLAKE2s) via snow. The displayed code represents 80 bits of the handshake hash. No saved pairing, relay, account or cloud. Manual code comparison is essential.
- Guest Wi-Fi isolation or firewalls may block connections. Manual IP skips discovery only. HearthDesk changes no firewall rules. Do not expose or forward ports. Run only one instance per PC.
- One session at a time. CPU JPEG streaming up to 1600 x 1000 and roughly 30 fps, depending on hardware and network. High-motion video can use substantial bandwidth. Requires an OpenGL-capable graphics driver.
- No audio, clipboard sync, file transfer, secure desktop, elevation, lock-screen control or background service. Protected content may be blank. Some Windows shortcuts stay local. Keyboard mapping works best with matching US layouts. F12 is reserved for stopping. No independent security audit. Unsigned build.

## Build and test

With stable Rust x86_64-pc-windows-msvc, Visual Studio C++ build tools and Windows SDK, run these in the extracted folder. Use a Developer PowerShell with rc.exe in PATH for the Explorer icon, or set RC to its full path.

    cargo build --release --locked
    cargo test --release --locked

Output is target\release\HearthDesk.exe. The .cargo configuration selects static CRT linking. Dependencies are fetched from crates.io on first build. The input test mocks SendInput. The optional desktop test captures the current primary screen in memory over local loopback for 1.2 seconds without saving images.

    cargo test --release --locked desktop_loopback -- --ignored --nocapture

For a two-PC check, first decline and confirm no image appears. Then reconnect and verify matching codes, type into a blank disposable document, drag its window, scroll, and press F12 on the host. Check that input and video stop and reconnection requires new approval.

