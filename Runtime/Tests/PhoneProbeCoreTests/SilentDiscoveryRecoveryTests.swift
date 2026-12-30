import Testing
@testable import PhoneProbeCore

@Test func silentDiscoveryRestartsOnceOnly() {
    var recovery = SilentDiscoveryRecovery()
    let tooEarly = recovery.shouldRestart(elapsedSeconds: 7.99, active: true, foreground: true, waitingForConnection: true, verificationAttempts: 0, reachableCount: 0)
    #expect(!tooEarly)
    let firstRestart = recovery.shouldRestart(elapsedSeconds: 8, active: true, foreground: true, waitingForConnection: true, verificationAttempts: 0, reachableCount: 0)
    #expect(firstRestart)
    let alreadyRestarted = recovery.shouldRestart(elapsedSeconds: 12, active: true, foreground: true, waitingForConnection: true, verificationAttempts: 0, reachableCount: 0)
    #expect(!alreadyRestarted)
}
@Test func silentDiscoveryNeverRetriesTerminalAuthOrKnownTarget() {
    for (active, foreground, waiting, attempts, reachable) in [(false,true,true,0,0),(true,false,true,0,0),(true,true,false,0,0),(true,true,true,1,0),(true,true,true,0,1)] {
        var recovery = SilentDiscoveryRecovery()
        let blocked = recovery.shouldRestart(elapsedSeconds: 10, active: active, foreground: foreground, waitingForConnection: waiting, verificationAttempts: attempts, reachableCount: reachable)
        #expect(!blocked)
        #expect(!recovery.restarted)
    }
    var expired = SilentDiscoveryRecovery()
    let tooLate = expired.shouldRestart(elapsedSeconds: 16, active: true, foreground: true, waitingForConnection: true, verificationAttempts: 0, reachableCount: 0)
    #expect(!tooLate)
}
