import Foundation
@main struct LocalWireGuardProfileTest {
    static func main() throws {
        let profile=LocalWireGuardProfile(serverPrivate:Data(repeating:17,count:32),clientPrivate:Data(repeating:31,count:32))
        let text=String(decoding:try profile.configuration(),as:UTF8.self)
        let lines=text.split(separator:"\n")
        precondition(lines.filter{$0=="AllowedIPs = 10.7.0.1/32"}.count == 1)
        precondition(lines.contains("Address = 10.7.1.1/32"))
        precondition(lines.contains("Endpoint = 127.0.0.1:51821"))
        precondition(!text.contains("DNS") && !text.contains("0.0.0.0/0") && !text.contains("::/0"))
        precondition(!text.contains(profile.serverPrivate.base64EncodedString()))
        precondition(lines.filter{$0.hasPrefix("PrivateKey = ")}.count == 1)
        print("Exact local-only configuration serializer passed")
    }
}
