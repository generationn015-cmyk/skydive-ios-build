#if SKYDIVE_WIREGUARD_RELAY
import Foundation
import CryptoKit
import Security

struct LocalWireGuardProfile: Codable {
    let serverPrivate: Data
    let clientPrivate: Data

    static func generate() -> Self {
        Self(serverPrivate: Curve25519.KeyAgreement.PrivateKey().rawRepresentation,
             clientPrivate: Curve25519.KeyAgreement.PrivateKey().rawRepresentation)
    }

    func publicKey(_ raw: Data) throws -> Data {
        try Curve25519.KeyAgreement.PrivateKey(rawRepresentation: raw).publicKey.rawRepresentation
    }

    // The only routed destination is the paired device's fixed private peer.
    // No DNS setting, default route, remote endpoint or general network relay.
    func configuration() throws -> Data {
        let serverPublic = try publicKey(serverPrivate).base64EncodedString()
        _ = try publicKey(clientPrivate)
        let config = """
        [Interface]
        PrivateKey = \(clientPrivate.base64EncodedString())
        Address = 10.7.1.1/32
        MTU = 1280

        [Peer]
        PublicKey = \(serverPublic)
        AllowedIPs = 10.7.0.1/32
        Endpoint = 127.0.0.1:51821
        """
        return Data(config.utf8)
    }
}

// Separate app-owned Keychain item. No read of ChatGPT credentials, pairing files,
// Apple account or other applications. Never print/export server private keys.
enum LocalWireGuardProfileStore {
    enum Failure: Error { case unavailable }
    private static let service = (Bundle.main.bundleIdentifier ?? "com.example.skydive") + ".local-wireguard"
    private static let account = "local-peer-v1"
    private static var query: [String:Any] {
        [kSecClass as String:kSecClassGenericPassword,
         kSecAttrService as String:service,
         kSecAttrAccount as String:account]
    }
    static func load() throws -> LocalWireGuardProfile? {
        var q=query
        q[kSecReturnData as String]=true
        q[kSecMatchLimit as String]=kSecMatchLimitOne
        var result: CFTypeRef?
        let status=SecItemCopyMatching(q as CFDictionary,&result)
        if status==errSecItemNotFound {return nil}
        guard status==errSecSuccess, let data=result as? Data else {throw Failure.unavailable}
        let value=try JSONDecoder().decode(LocalWireGuardProfile.self,from:data)
        guard value.serverPrivate.count==32,value.clientPrivate.count==32 else {throw Failure.unavailable}
        return value
    }
    static func loadOrCreate() throws -> LocalWireGuardProfile {
        if let value=try load(){return value}
        let value=LocalWireGuardProfile.generate()
        var q=query
        q[kSecAttrAccessible as String]=kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        q[kSecValueData as String]=try JSONEncoder().encode(value)
        let status=SecItemAdd(q as CFDictionary,nil)
        if status==errSecDuplicateItem,let existing=try load(){return existing}
        guard status==errSecSuccess else {throw Failure.unavailable}
        return value
    }
}
#endif
