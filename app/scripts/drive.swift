import CoreGraphics
import Foundation

let keyCodes: [Character: CGKeyCode] = [
    "a": 0x00, "s": 0x01, "d": 0x02, "f": 0x03, "h": 0x04, "g": 0x05, "z": 0x06, "x": 0x07,
    "c": 0x08, "v": 0x09, "b": 0x0B, "q": 0x0C, "w": 0x0D, "e": 0x0E, "r": 0x0F, "y": 0x10,
    "t": 0x11, "1": 0x12, "2": 0x13, "3": 0x14, "4": 0x15, "6": 0x16, "5": 0x17, "9": 0x19,
    "7": 0x1A, "8": 0x1C, "0": 0x1D, "o": 0x1F, "u": 0x20, "i": 0x22, "p": 0x23, "l": 0x25,
    "j": 0x26, "k": 0x28, "n": 0x2D, "m": 0x2E, " ": 0x31,
]
let namedKeys: [String: CGKeyCode] = ["return": 0x24, "escape": 0x35, "backspace": 0x33]

func fail(_ message: String) -> Never {
    FileHandle.standardError.write((message + "\n").data(using: .utf8)!)
    exit(1)
}

func windowID(_ pid: pid_t) -> CGWindowID? {
    let info = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    return info.first {
        $0[kCGWindowOwnerPID as String] as? pid_t == pid && $0[kCGWindowLayer as String] as? Int == 0
    }?[kCGWindowNumber as String] as? CGWindowID
}

func press(_ pid: pid_t, _ code: CGKeyCode, _ flags: CGEventFlags = []) {
    for down in [true, false] {
        guard let event = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down) else {
            fail("could not create a key event")
        }
        event.flags = flags
        event.postToPid(pid)
        usleep(15_000)
    }
}

let args = CommandLine.arguments
guard args.count >= 3, let pid = pid_t(args[1]) else {
    fail("usage: drive <pid> window-id | type <text> | key <name> [cmd]")
}

switch args[2] {
case "window-id":
    for _ in 0..<100 {
        if let id = windowID(pid) {
            print(id)
            exit(0)
        }
        usleep(100_000)
    }
    fail("no on-screen window for pid \(pid) after 10s")
case "type":
    guard args.count == 4 else { fail("usage: drive <pid> type <text>") }
    for char in args[3].lowercased() {
        guard let code = keyCodes[char] else { fail("no key code for \(char)") }
        press(pid, code)
    }
case "key":
    guard args.count >= 4 else { fail("usage: drive <pid> key <name> [cmd]") }
    let name = args[3]
    guard let code = namedKeys[name] ?? (name.count == 1 ? keyCodes[Character(name)] : nil) else {
        fail("unknown key \(name)")
    }
    press(pid, code, args.count == 5 && args[4] == "cmd" ? .maskCommand : [])
default:
    fail("unknown command \(args[2])")
}
