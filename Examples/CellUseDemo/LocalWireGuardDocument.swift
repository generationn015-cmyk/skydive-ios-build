#if SKYDIVE_WIREGUARD_RELAY
import SwiftUI
import UniformTypeIdentifiers

struct LocalWireGuardDocument: FileDocument {
    static let profileType = UTType(filenameExtension:"conf") ?? .plainText
    static var readableContentTypes: [UTType] { [profileType] }
    let data: Data
    init(data: Data) {self.data=data}
    init(configuration: ReadConfiguration) throws {
        // This document type exports only app-generated settings; never imports third-party configurations.
        throw NSError(domain:"SkydiveLocalWireGuard",code:1)
    }
    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents:data)
    }
}
#endif
