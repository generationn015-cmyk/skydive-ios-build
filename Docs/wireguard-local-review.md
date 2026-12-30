# Local official WireGuard companion, review candidate

Base: 3c803a37d75979f46a81f1e681c03484fcb2c4dd (the installed external unsigned edition).
No Network Extension is added. The official WireGuard app supplies its own entitled VPN.
A unique profile is generated only when exported by the user; persisted in app-owned
ThisDeviceOnly Keychain. Save the generated profile to On My iPhone only; never share it
and delete the file after importing to WireGuard. No predetermined device keys are shipped.

The embedded peer uses Cloudflare BoringTun 0.7.1 (BSD-3-Clause), locked dependencies.
The UDP listener binds 127.0.0.1:51821, not a public, WLAN or default address.
WireGuard authenticates one configured peer. Only IPv4 TCP with the fixed source/destination
10.7.1.1 -> 10.7.0.1 and a source or destination port 49152 is reflected. Wrong port,
wrong host, malformed packets, IPv6, UDP, fragments and invalid IP/TCP checksums are dropped.
The peer has no upstream destinations, route forwarding, DNS handling or data/credential logging.
It exits after five minutes without eligible traffic, on explicit stop, or on application background
lease expiration; stop joins its worker and releases its socket. Existing iOS normal device pairing,
user permission, authenticated DeviceHub connection, and app account setup are unchanged.
No change to bundle identifier, app entitlements or existing embedded transport.

Proof on Windows isolated test tooling: cargo test --locked (2 tests, 0 failures).
These include an actual encrypted BoringTun-to-BoringTun handshake over loopback UDP,
a valid packet roundtrip, wrong key denial, encrypted out-of-scope packet denial, invalid
header/ports/routes/checksums, duplicate listener denial, and socket release. Python static
profile verification passed. This is not evidence of iPhone operation.

Required next: one free Codemagic Mac/Xcode 27 validation run (existing runner), including
Swift profile serialization, original transport regression tests, and full unsigned app build.
Inspect the resulting IPA identity, background task identifier and no network extension.
Only after build passes, stage it with the owner's approval in Sideloadly without replacing
the original setup file. On the owner's iPhone save/import the profile only locally,
verify one /32 route, no DNS/default route and test regular cellular/Wi-Fi connectivity,
normal pairing under official iOS approval, actual same-device connection and user-invoked
stop. Disable/delete the WireGuard profile if anything unexpected occurs; stop the app.
The iOS loopback reachability, TCP checksum offload behavior and background lifecycle
are not established by Windows tests. Do not widen the route or ports to make it pass.
No paid compute, phone deployment, live account access or new external destinations
are included in this candidate.
