import Foundation
import NetworkExtension

/// Sees the destination of every new connection from every app and browser,
/// and drops it when the shared engine says the name is blocked.
final class FilterDataProvider: NEFilterDataProvider {
    private var engine: Engine?
    private var lastCheck = Date.distantPast
    private var lastStamp: Date?

    override func startFilter(completionHandler: @escaping (Error?) -> Void) {
        engine = Engine()
        lastStamp = stamp()
        completionHandler(nil)
    }

    override func stopFilter(with reason: NEProviderStopReason, completionHandler: @escaping () -> Void) {
        completionHandler()
    }

    override func handleNewFlow(_ flow: NEFilterFlow) -> NEFilterNewFlowVerdict {
        reloadIfChanged()
        guard let engine, let host = hostname(of: flow) else { return .allow() }
        switch engine.decide(host) {
        case 1, 3: return .drop()
        default: return .allow()
        }
    }

    private func hostname(of flow: NEFilterFlow) -> String? {
        if let browser = flow as? NEFilterBrowserFlow, let host = browser.url?.host {
            return host
        }
        if let socket = flow as? NEFilterSocketFlow {
            if let name = socket.remoteHostname, !name.isEmpty { return name }
            return flow.url?.host
        }
        return flow.url?.host
    }

    /// The app saved new sites or a new list: pick them up within 30 seconds.
    private func reloadIfChanged() {
        guard Date().timeIntervalSince(lastCheck) > 30 else { return }
        lastCheck = Date()
        let now = stamp()
        if now != lastStamp {
            lastStamp = now
            engine?.reload()
        }
    }

    private func stamp() -> Date? {
        guard let folder = engine?.folder else { return nil }
        let fm = FileManager.default
        let dates = ["state.txt", "blocklist.txt"].compactMap {
            (try? fm.attributesOfItem(atPath: folder.appendingPathComponent($0).path))?[.modificationDate] as? Date
        }
        return dates.max()
    }
}
