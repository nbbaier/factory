import AppKit
import SwiftUI

@main
struct FactoryApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    @State private var store = Store()

    var body: some Scene {
        Window("Factory", id: "main") {
            ContentView()
                .environment(store)
                .frame(minWidth: 960, minHeight: 620)
        }
        .defaultSize(width: 1180, height: 760)
        .commands {
            CommandGroup(replacing: .newItem) {
                Button("New Thread") { store.selection = .newThread }
                    .keyboardShortcut("n")
            }
            CommandMenu("Go") {
                Button("Inbox") { store.selection = .inbox }
                    .keyboardShortcut("1")
                Button("Activity") { store.selection = .activity }
                    .keyboardShortcut("2")
                Button("Policy") { store.selection = .policy }
                    .keyboardShortcut("3")
            }
        }
    }
}

final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.regular)
        NSApp.activate()
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }
}
