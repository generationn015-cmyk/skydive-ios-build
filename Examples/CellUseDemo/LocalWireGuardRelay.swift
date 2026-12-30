#if SKYDIVE_WIREGUARD_RELAY
import Foundation

@MainActor final class LocalWireGuardRelay {
    enum Failure: Error { case listenerUnavailable }
    private var handle: UnsafeMutableRawPointer?
    func startIfConfigured() throws {
        if let active=handle,skydive_wg_running(active){return}
        stop()
        guard let profile=try LocalWireGuardProfileStore.load() else {return}
        let publicKey=try profile.publicKey(profile.clientPrivate)
        let started=profile.serverPrivate.withUnsafeBytes { server in
            publicKey.withUnsafeBytes { client in
                skydive_wg_start(server.bindMemory(to:UInt8.self).baseAddress,
                                 client.bindMemory(to:UInt8.self).baseAddress)
            }
        }
        guard let started else {throw Failure.listenerUnavailable}
        handle=started
        skydive_wg_register_tunnel_guard()
    }
    func stop() {
        if let active=handle {skydive_wg_stop(active);handle=nil}
    }
}
#endif
