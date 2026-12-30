#if SKYDIVE_EXTERNAL_TUNNEL
import Foundation
import PhoneProbeCore

/// Uses the documented external tunnel route without owning any VPN profile.
/// The actual developer-service authentication stays in RoutedNativeClient.
@MainActor final class ExternalLocalConnection {
    static let deviceIP = "10.7.0.1"
    enum Status: Equatable { case disconnected, connected }
    enum Failure: Error { case externalRouteUnavailable }
    private let check: (ConnectionRoute) -> VPNRouteStatus
    #if SKYDIVE_WIREGUARD_RELAY
    private let relay = LocalWireGuardRelay()
    #endif

    init(check: @escaping (ConnectionRoute) -> VPNRouteStatus = VPNRouteCheck.status) {
        self.check = check
    }

    var status: Status {
        guard let route = try? ConnectionRoute(mode: .localVPN, peer: Self.deviceIP),
              check(route) == .tunnel else { return .disconnected }
        return .connected
    }

    func connect(displayName: String) async throws {
        try Task.checkCancellation()
        guard status == .connected else { throw Failure.externalRouteUnavailable }
        #if SKYDIVE_WIREGUARD_RELAY
        try relay.startIfConfigured()
        if Task.isCancelled { relay.stop() }
        #endif
        try Task.checkCancellation()
    }

    // The caller stops its own session separately. Never change another app's VPN.
    func disconnect() {
        #if SKYDIVE_WIREGUARD_RELAY
        relay.stop()
        #endif
    }
}
#endif
