import AppKit
import ApplicationServices

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(1)
}

let arguments = Array(CommandLine.arguments.dropFirst())
guard arguments.count >= 2, let pid = pid_t(arguments[0]) else {
    fail("usage: drive <pid> window-id | press <label> | select <text> | menu <item> | expect <text> | absent <text>")
}
let command = arguments[1]
let target = arguments.count > 2 ? arguments[2] : ""
let app = AXUIElementCreateApplication(pid)

guard AXIsProcessTrusted() else { fail("drive needs Accessibility access") }

func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
    var value: CFTypeRef?
    return AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success ? value : nil
}

func role(_ element: AXUIElement) -> String { attribute(element, kAXRoleAttribute) as? String ?? "" }

func labels(_ element: AXUIElement) -> [String] {
    [kAXTitleAttribute, kAXDescriptionAttribute, kAXValueAttribute].compactMap { attribute(element, $0) as? String }
}

func search(_ element: AXUIElement, depth: Int = 0, where match: (AXUIElement) -> Bool) -> AXUIElement? {
    if match(element) { return element }
    guard depth < 80 else { return nil }
    for child in attribute(element, kAXChildrenAttribute) as? [AXUIElement] ?? [] {
        if let found = search(child, depth: depth + 1, where: match) { return found }
    }
    return nil
}

func inWindows(_ match: (AXUIElement) -> Bool) -> AXUIElement? {
    for window in attribute(app, kAXWindowsAttribute) as? [AXUIElement] ?? [] {
        if let found = search(window, where: match) { return found }
    }
    return nil
}

func poll(_ find: () -> AXUIElement?) -> AXUIElement {
    let deadline = Date().addingTimeInterval(15)
    while Date() < deadline {
        if let found = find() { return found }
        usleep(200_000)
    }
    fail("\(command) \"\(target)\": not found after 15s")
}

func shows(_ element: AXUIElement) -> Bool { labels(element).contains { $0.contains(target) } }

switch command {
case "window-id":
    let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    guard let window = windows.first(where: {
        $0[kCGWindowOwnerPID as String] as? pid_t == pid && $0[kCGWindowLayer as String] as? Int == 0
    }), let number = window[kCGWindowNumber as String] as? Int else { fail("no window for pid \(pid)") }
    print(number)
case "press":
    _ = poll {
        guard let button = inWindows({ role($0) == kAXButtonRole && labels($0).contains(target) }) else { return nil }
        let result = AXUIElementPerformAction(button, kAXPressAction as CFString)
        if result != .success { FileHandle.standardError.write(Data("press \"\(target)\": \(result.rawValue), retrying\n".utf8)) }
        return result == .success ? button : nil
    }
case "select":
    let row = poll { inWindows { role($0) == kAXRowRole && search($0, where: shows) != nil } }
    AXUIElementSetAttributeValue(row, kAXSelectedAttribute as CFString, kCFBooleanTrue)
case "menu":
    let item = poll { search(app) { role($0) == kAXMenuItemRole && attribute($0, kAXTitleAttribute) as? String == target } }
    AXUIElementPerformAction(item, kAXPressAction as CFString)
case "status":
    var windowsValue: CFTypeRef?
    let axResult = AXUIElementCopyAttributeValue(app, kAXWindowsAttribute as CFString, &windowsValue)
    let cgWindows = (CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as? [[String: Any]] ?? [])
        .filter { $0[kCGWindowOwnerPID as String] as? pid_t == pid && $0[kCGWindowLayer as String] as? Int == 0 }
    print("ax windows: result \(axResult.rawValue), count \((windowsValue as? [AXUIElement])?.count ?? -1)")
    for window in cgWindows {
        print("cg window \(window[kCGWindowNumber as String] ?? "?"): onscreen \(window[kCGWindowIsOnscreen as String] ?? false)")
    }
    let start = Date()
    var title: CFTypeRef?
    let pingResult = AXUIElementCopyAttributeValue(app, kAXTitleAttribute as CFString, &title)
    print("ax ping: result \(pingResult.rawValue) in \(Int(Date().timeIntervalSince(start) * 1000)) ms")
case "expect":
    _ = poll { inWindows(shows) }
case "absent":
    if inWindows(shows) != nil { fail("absent \"\(target)\": it is on screen") }
default:
    fail("unknown command \(command)")
}
