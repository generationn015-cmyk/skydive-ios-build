# Skydive external-tunnel build (experimental)

This variant is built from the current public Skydive source and has the same UI,
account integration, screenshot capture and authenticated pairing. It does not
embed a packet-tunnel provider and it does not create or control VPN profiles.
The upstream embedded build remains unchanged.

Build on macOS with Xcode 27: `SKYDIVE_TRANSPORT=external bash Scripts/build-macos.sh`.

Unsigned does not mean installable. Use your own signing account and compatible
signing tool, following [setup](setup.md). A free Apple ID installation and native
sessions still require device testing; this new source edition is not an upstream
release or Apple-verified. LocalDevVPN is a separately installed app.

1. Prepare developer services and enable Developer Mode.
2. Enable LocalDevVPN with Device IP 10.7.0.1/32 and Tunnel IP 10.7.1.1/32.
3. Open Skydive, allow Local Network, and use Phone setup. Pair the same iPhone.
4. Confirm an authenticated session with fresh portrait screenshots and input readiness.
5. Disconnect the Skydive session in the app. Manage LocalDevVPN separately.

The app rejects routes that do not use the tunnel interface and verifies paired
device identity over its selected route before control. This edition intentionally
uses the documented fixed peer address and port 49152. A successful route check is
not itself proof that developer services, pairing or streaming are ready.
