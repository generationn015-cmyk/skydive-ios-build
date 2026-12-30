# Bonjour recovery candidate

Installed base: 290b948d3df20c5c226f7aa447ecfd343626a288; DeviceHub pin unchanged. The reported deviceOffline at locating maps to a DNS-SD/NetService browse start or runtime error, excluding known policyDenied. A resolved candidate still requires authenticated Pair Verify before native RSD. No evidence permits widening the WireGuard route or inventing service identity.

The existing Bonjour stream restarts only on explicit transient browse errors, with 300ms/900ms delays and three attempts maximum. Old browser stops, stale reachability is invalidated, authenticated matching remains intact. Denied/not permitted, unknown errors and cancellation stop. OSLog category bonjour-discovery records only stage, start/runtime phase, numeric code, attempt and retry decision. No VPN, DNS, endpoint, route, keychain, packet logging or pairing changes.

Apple DNS-SD error source: https://github.com/apple-oss-distributions/mDNSResponder/blob/main/mDNSShared/dns_sd.h
Foundation names: https://developer.apple.com/documentation/foundation/netservice/errorcode-swift.enum

Local verification: pinned source patch SHA and all before/after hashes checked twice in a fresh LF worktree; bootstrap tests 4/4 passed. Swift integration cases cover transient recovery, denial, retry count and no false reachability; Mac build must execute before install. Not verified on iOS. No device action performed.
