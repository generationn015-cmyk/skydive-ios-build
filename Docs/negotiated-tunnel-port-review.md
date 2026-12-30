# Authenticated negotiated tunnel-port repair

Base installed build abe33c7. Physical iPhone evidence: genuine WireGuard handshake,
normal saved Pair Verify succeeded, pre-session reachability true. Native pinned
DeviceHub then returns a new TCP listener port from its authenticated Pair Verify
channel and opens TLS-PSK to that port. The previous fixed 49152 relay drops this
required connection. RSD and later services are inside the authenticated
userspace tunnel, not extra outer port destinations.

The fix registers one in-process C ABI guard only after the app's own loopback
relay starts. Native code calls it only after saved-peer identity validation
and authenticated create_tcp_listener response, on the fixed private endpoint.
The guard accepts one non-system TCP port at a time, with one unique token and
one client ephemeral port bound from the SYN. No arbitrary port scanning,
range, other address, DNS, default route, unauthenticated fallback or TLS-PSK
change. Initial lease 30 seconds; active flow idle expiry five minutes. RAII
release on native teardown/cancellation/error; relay stop also clears the
lease. Fixed 49152 and all earlier validation rules remain. Failed explicit
setup/reconnect now closes the observer and relay even if no session opened,
preventing continued background verification after an unsuccessful attempt.

Proof: real encrypted loopback Rust cargo test --locked 3/3; dynamic authorized
flow, unrelated ports/flows, token mismatch, initial/idle expiry, revocation,
untrusted peer and listener lifecycle covered. Extracted exact native lease
code compiled and RAII test 1/1 passed (only PublicFailure stub; not full
DeviceHub compilation). Exact pinned dependency patch before/after SHA256 and
repeat application verified, bootstrap 4/4, fixed-profile static contract
passed. Mac/Xcode full iOS compile and original tests still required; then
physical iPhone must complete authenticated TLS-PSK/RSD/screenshot/HID. No
additional device action, build, push, credentials or purchase performed.

CI also gates the native lease unit test on the actual disposable patched
Glide build copy (not the original dependency checkout, whose lock has not
been transformed): cargo test --manifest-path .build/glide-pairing/Rust/Cargo.toml
--package device-hub-ffi --locked --lib local_port_lease_tests. Pinned upstream
Scripts/test-rust.sh already runs the same package's host-side Rust tests.
