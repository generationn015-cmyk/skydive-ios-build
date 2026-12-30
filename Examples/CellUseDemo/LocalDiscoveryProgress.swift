#if SKYDIVE_WIREGUARD_RELAY
import Foundation

/// Local aggregate-only progress. Separate from DeviceHub's diagnostic contexts.
/// No device identity, names, addresses, credentials, service contents or input.
@MainActor final class LocalDiscoveryProgress {
    enum Phase: String, Codable { case waitStarted, sample, silentRestart, restartCompleted, connected, timedOut, stopped, browseStarted, browseEnded }
    enum EndReason: String, Codable { case sourceFinished, cancelled }
    enum VerificationRoute: String, Codable { case direct, tunnel, localAddress, otherInterface, unavailable }
    struct Entry: Codable {
        let phase: Phase
        let timestamp: Date
        let initialized: Bool
        let active: Bool
        let foreground: Bool
        let starts: Int
        let snapshots: Int
        let paired: Int
        let reachable: Int
        let endReason: EndReason?
        let verificationRoute: VerificationRoute
        let verificationAttempts: Int
        let verificationSuccesses: Int
    }
    private var entries: [Entry] = []
    func write(_ entry: Entry) {
        entries = Array((entries + [entry]).suffix(24))
        do {
            let directory = try FileManager.default.url(for: .applicationSupportDirectory,
                in: .userDomainMask, appropriateFor:nil, create:true)
            var file = directory.appendingPathComponent("SkydiveDiscoveryProgress.json")
            let encoder = JSONEncoder()
            encoder.dateEncodingStrategy = .iso8601
            encoder.outputFormatting = [.sortedKeys]
            try encoder.encode(entries).write(to:file,options:[.atomic,.completeFileProtectionUntilFirstUserAuthentication])
            var values = URLResourceValues()
            values.isExcludedFromBackup = true
            try file.setResourceValues(values)
        } catch { /* telemetry must never affect transport */ }
    }
}
#endif
