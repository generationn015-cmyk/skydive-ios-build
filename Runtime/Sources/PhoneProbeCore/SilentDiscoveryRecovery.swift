import Foundation

/// One bounded restart only while an explicit user connection is still waiting
/// on an active but silent discovery stream. Terminal errors, candidate/auth
/// attempts, foreground loss and cancellation are never retried here.
public struct SilentDiscoveryRecovery: Sendable {
    public private(set) var restarted = false
    public init() {}
    public mutating func shouldRestart(elapsedSeconds: Double, active: Bool,
        foreground: Bool, waitingForConnection: Bool, verificationAttempts: Int,
        reachableCount: Int) -> Bool {
        guard !restarted, elapsedSeconds >= 8, elapsedSeconds < 16, active,
              foreground, waitingForConnection, verificationAttempts == 0,
              reachableCount == 0 else { return false }
        restarted = true
        return true
    }
}
