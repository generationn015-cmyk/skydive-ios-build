# Bonjour recovery candidate

Installed base: 290b948d3df20c5c226f7aa447ecfd343626a288; DeviceHub pin unchanged. The reported deviceOffline at locating maps to a DNS-SD/NetService browse start or runtime error, excluding known policyDenied. A resolved candidate still requires authenticated Pair Verify before native RSD. No evidence permits widening the WireGuard route or inventing service identity.

The existing Bonjour stream restarts only on explicit transient browse errors, with 300ms/900ms delays and three attempts maximum. Old browser stops, stale reachability is invalidated, authenticated matching remains intact. Denied/not permitted, unknown errors and cancellation stop. OSLog category bonjour-discovery records only stage, start/runtime phase, numeric code, attempt and retry decision. No VPN, DNS, endpoint, route, keychain, packet logging or pairing changes.

Apple DNS-SD error source: https://github.com/apple-oss-distributions/mDNSResponder/blob/main/mDNSShared/dns_sd.h
Foundation names: https://developer.apple.com/documentation/foundation/netservice/errorcode-swift.enum

Local verification: pinned source patch SHA and all before/after hashes checked twice in a fresh LF worktree; bootstrap tests 4/4 passed. Swift integration cases cover transient recovery, denial, retry count and no false reachability; Mac build must execute before install. Not verified on iOS. No device action performed.

Follow-up: no new persisted error after the first deviceOffline and no scoped
system-log reproduction. A live quiet browse remains possible; the app now
permits one additional foreground restart in the explicit 25-second wait at
8–16 seconds, only if the stream is still active, no device is reachable and
no Pair Verify has been attempted. The same existing stream is cancelled and
awaited; the user stop and run generation are checked before reopening. No
terminal failure is retried by this layer. No background poll or long-running
retry. The safe direct fallback does not exist: pinned DeviceHub requires an
observed service identifier/auth-tag match and Pair Verify before reachability.
No synthetic endpoints, tags, IDs, records or authentication shortcuts.
Local aggregate-only SkydiveDiscoveryProgress.json in Application Support
records 24 newest progress milestones and two-second foreground samples;
only timestamp, phase, counts, booleans and verify attempts/successes. Excluded
from backup, first-unlock protection, no remote output. Existing fail-closed
reachability remains, even after a retry. Core Swift tests included (must run
on macOS). No phone or build action done.
