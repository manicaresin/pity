import FamilyControls
import Foundation
import ManagedSettings
import NetworkExtension

/// Everything that turns protection on and off on iPhone and iPad:
/// - the content filter (every app, every browser, the full blocklist),
/// - Screen Time's adult-website limit for Safari, plus your own sites,
/// - Screen Time's "no deleting apps" while the 7-day promise runs.
@MainActor
final class Protection: ObservableObject {
    let engine = Engine()
    private let store = ManagedSettingsStore()

    @Published var filterOn = false
    @Published var status = ""
    @Published var sites: [String] = []

    init() {
        installBundledList()
        refresh()
    }

    func refresh() {
        engine.command("tick")
        status = engine.command("status").words
        sites = engine.ownSites
        Task { filterOn = await Self.isFilterOn() }
    }

    func turnOn() async throws {
        try await AuthorizationCenter.shared.requestAuthorization(for: .individual)
        let manager = NEFilterManager.shared()
        try await manager.loadFromPreferences()
        let config = NEFilterProviderConfiguration()
        config.filterSockets = true
        config.filterBrowsers = true
        manager.providerConfiguration = config
        manager.localizedDescription = "Pitypleasure"
        manager.isEnabled = true
        try await manager.saveToPreferences()
        applyScreenTime()
        refresh()
    }

    /// Screen Time rules follow the promise: on while guarding or waiting, off once released.
    func applyScreenTime() {
        guard AuthorizationCenter.shared.authorizationStatus == .approved else { return }
        if engine.mayRemove {
            store.clearAllSettings()
            return
        }
        // Screen Time accepts a limited number of extra domains; the filter covers the rest.
        let own = Set(sites.prefix(50).map { WebDomain(domain: $0) })
        store.webContent.blockedByFilter = .auto(own)
        store.application.denyAppRemoval = true
    }

    func add(_ text: String) -> String {
        let reply = engine.command("add " + text)
        refresh()
        applyScreenTime()
        return reply.words
    }

    func unblock(_ site: String) -> String {
        let reply = engine.command("unblock " + site)
        refresh()
        return reply.words
    }

    /// Returns the words of the day, and whether removal is now allowed.
    func askToRemove() -> (words: String, allowed: Bool) {
        let reply = engine.command("remove")
        refresh()
        return (reply.words, reply.outcome == "ok")
    }

    func stay() -> String {
        let reply = engine.command("stay")
        refresh()
        applyScreenTime()
        return reply.words
    }

    /// After the 7 days: lift every rule so the app can be deleted normally.
    func release() async {
        guard engine.mayRemove else { return }
        store.clearAllSettings()
        let manager = NEFilterManager.shared()
        try? await manager.loadFromPreferences()
        try? await manager.removeFromPreferences()
        refresh()
    }

    private static func isFilterOn() async -> Bool {
        let manager = NEFilterManager.shared()
        try? await manager.loadFromPreferences()
        return manager.isEnabled
    }

    /// The list shipped inside the app goes to the shared folder on first run and after updates.
    private func installBundledList() {
        guard let bundled = Bundle.main.url(forResource: "blocklist", withExtension: "txt") else { return }
        let target = engine.folder.appendingPathComponent("blocklist.txt")
        let fm = FileManager.default
        let bundledDate = (try? fm.attributesOfItem(atPath: bundled.path))?[.modificationDate] as? Date
        let targetDate = (try? fm.attributesOfItem(atPath: target.path))?[.modificationDate] as? Date
        if targetDate == nil || (bundledDate ?? .distantPast) > (targetDate ?? .distantPast) {
            if let text = try? String(contentsOf: bundled, encoding: .utf8) {
                _ = engine.acceptList(text)
            }
        }
    }

    /// Once a day: the newest public list (kept only if it looks healthy).
    func refreshListIfDue() async {
        let file = engine.folder.appendingPathComponent("blocklist.txt")
        let age = ((try? FileManager.default.attributesOfItem(atPath: file.path))?[.modificationDate] as? Date)
            .map { Date().timeIntervalSince($0) } ?? .infinity
        guard age > 24 * 3600,
              let url = URL(string: "https://raw.githubusercontent.com/StevenBlack/hosts/master/alternates/porn-only/hosts"),
              let download = try? await URLSession.shared.data(from: url),
              let text = String(data: download.0, encoding: .utf8)
        else { return }
        _ = engine.acceptList(text)
    }
}
