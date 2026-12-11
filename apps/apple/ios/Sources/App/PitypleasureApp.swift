import BackgroundTasks
import SwiftUI

@main
struct PitypleasureApp: App {
    @StateObject private var protection = Protection()
    @Environment(\.scenePhase) private var phase
    static let tickTask = "com.pitypleasure.app.tick"

    init() {
        // The 7-day clock moves when iOS lets the app check in, several times a day.
        BGTaskScheduler.shared.register(forTaskWithIdentifier: Self.tickTask, using: nil) { task in
            let engine = Engine()
            engine.command("tick")
            Self.scheduleTick()
            task.setTaskCompleted(success: true)
        }
    }

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(protection)
        }
        .onChange(of: phase) { now in
            if now == .active {
                protection.refresh()
                protection.applyScreenTime()
                Task { await protection.refreshListIfDue() }
            }
            if now == .background { Self.scheduleTick() }
        }
    }

    static func scheduleTick() {
        let request = BGAppRefreshTaskRequest(identifier: tickTask)
        request.earliestBeginDate = Date(timeIntervalSinceNow: 2 * 3600)
        try? BGTaskScheduler.shared.submit(request)
    }
}
