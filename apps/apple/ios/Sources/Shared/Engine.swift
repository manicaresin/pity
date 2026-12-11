import Foundation

/// The shared Rust engine, kept in the App Group folder that the app and its
/// content filter both open. The app changes it; the filter reads it.
final class Engine {
    static let appGroup = "group.com.pitypleasure.shared"
    let folder: URL
    private let device: OpaquePointer

    init() {
        let fm = FileManager.default
        let dir = fm.containerURL(forSecurityApplicationGroupIdentifier: Engine.appGroup)
            ?? fm.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        try? fm.createDirectory(at: dir, withIntermediateDirectories: true)
        folder = dir
        device = pity_open(dir.path)
    }

    deinit { pity_close(device) }

    /// "ok", "wait" or "err", and the words for the person.
    @discardableResult
    func command(_ line: String) -> (outcome: String, words: String) {
        guard let raw = pity_command(device, line) else { return ("err", "") }
        defer { pity_free_string(raw) }
        let reply = String(cString: raw)
        let parts = reply.split(separator: "\n", maxSplits: 1, omittingEmptySubsequences: false)
        let words = parts.count > 1 ? String(parts[1]).trimmingCharacters(in: .whitespacesAndNewlines) : ""
        return (String(parts.first ?? "err"), words)
    }

    /// 0 allow, 1 block, 2 SafeSearch name, 3 no such name.
    func decide(_ host: String) -> Int32 { pity_decide(device, host) }

    var mayRemove: Bool { pity_may_remove(device) }

    func acceptList(_ text: String) -> Bool { pity_accept_list(device, text) }

    func reload() { pity_reload(device) }

    /// The household's own sites, from the "list" command.
    var ownSites: [String] {
        command("list").words.split(separator: "\n").compactMap { $0.split(separator: "\t").first.map(String.init) }
    }
}
