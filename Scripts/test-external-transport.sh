#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# Use the production route parser, controller, and reconnect tests; supply
# only deterministic route detection in place of the phone's routing table.
swiftc -swift-version 6 -emit-module -emit-library -module-name PhoneProbeCore   Runtime/Sources/PhoneProbeCore/ConnectionRoute.swift   -emit-module-path "$tmp/PhoneProbeCore.swiftmodule" -o "$tmp/libPhoneProbeCore.dylib"
cat > "$tmp/RouteStub.swift" <<'SWIFT'
import PhoneProbeCore
enum VPNRouteStatus: Equatable { case direct, tunnel, localAddress, otherInterface, unavailable }
enum VPNRouteCheck {
    static func status(for route: ConnectionRoute) -> VPNRouteStatus { .unavailable }
}
SWIFT
cat > "$tmp/Tests.swift" <<'SWIFT'
import PhoneProbeCore
@main struct Tests {
    @MainActor static func main() async throws {
        for path in [VPNRouteStatus.direct, .localAddress, .otherInterface, .unavailable] {
            let connection = ExternalLocalConnection(check: { _ in path })
            precondition(connection.status == .disconnected)
            do { try await connection.connect(displayName: "test"); fatalError("accepted invalid route") }
            catch ExternalLocalConnection.Failure.externalRouteUnavailable {}
        }
        let connection = ExternalLocalConnection(check: { route in
            precondition(route.mode == .localVPN && route.peerHost == "10.7.0.1")
            precondition(route.port(advertised: 1234) == 49152)
            return .tunnel
        })
        try await connection.connect(displayName: "test")
        precondition(connection.status == .connected)
        connection.disconnect()
        precondition(connection.status == .connected)
        let task = Task { @MainActor in
            try await connection.connect(displayName: "test")
        }
        task.cancel()
        do { try await task.value; fatalError("ignored cancellation") }
        catch is CancellationError {}
        print("External route validation, no VPN ownership, and cancellation passed")
    }
}
SWIFT
swiftc -swift-version 6 -D SKYDIVE_EXTERNAL_TUNNEL -I "$tmp" -L "$tmp" -lPhoneProbeCore   Examples/CellUseDemo/ExternalLocalConnection.swift "$tmp/RouteStub.swift" "$tmp/Tests.swift" -o "$tmp/tests"
DYLD_LIBRARY_PATH="$tmp" "$tmp/tests"
bash Scripts/test-reconnect.sh
