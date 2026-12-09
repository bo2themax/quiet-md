// Finder's Quick Look for the files Quiet opens (Markdown, DocxXML, boards, data tables; space bar,
// the preview column): the app's Quick Look extension. It hands the system one HTML page, made by
// crates/quicklook the way the app reads the file, in the document theme chosen in the app.
// Built into Quiet.app/Contents/PlugIns by scripts/quicklook-macos.sh, once for each kind of file
// (the user switches them one by one in System Settings); no Xcode project.
import Cocoa
import QuickLookUI
import UniformTypeIdentifiers

@_silgen_name("quiet_ql_html") private func quiet_ql_html(_ path: UnsafePointer<CChar>, _ len: UnsafeMutablePointer<Int>) -> UnsafeMutablePointer<UInt8>?
@_silgen_name("quiet_ql_free") private func quiet_ql_free(_ page: UnsafeMutablePointer<UInt8>?, _ len: Int)

final class PreviewProvider: QLPreviewProvider, QLPreviewingController {
    func providePreview(for request: QLFilePreviewRequest) async throws -> QLPreviewReply {
        var len = 0
        // No page (unreadable, or too long): Quick Look shows the file's icon.
        guard let page = request.fileURL.withUnsafeFileSystemRepresentation({ path in path.flatMap { quiet_ql_html($0, &len) } }) else { throw CocoaError(.fileReadCorruptFile) }
        let data = Data(bytesNoCopy: page, count: len, deallocator: .custom { p, n in quiet_ql_free(p.assumingMemoryBound(to: UInt8.self), n) })
        return QLPreviewReply(dataOfContentType: .html, contentSize: CGSize(width: 900, height: 800)) { reply in
            reply.stringEncoding = .utf8
            return data
        }
    }
}
