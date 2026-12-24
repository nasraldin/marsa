// Read the synthetic child's window state. Never request Accessibility permission.
import AppKit

guard CommandLine.arguments.count == 3,
    let pid = Int32(CommandLine.arguments[1]), pid > 0,
    let app = NSRunningApplication(processIdentifier: pid)
else { exit(1) }

switch CommandLine.arguments[2] {
case "status":
    break
case "hide":
    _ = app.hide()
case "minimize":
    let target = AXUIElementCreateApplication(pid)
    var value: CFTypeRef?
    if AXUIElementCopyAttributeValue(target, kAXWindowsAttribute as CFString, &value) == .success,
        let windows = value as? [AXUIElement], let window = windows.first
    {
        let key = kAXMinimizedAttribute as CFString
        let result = AXUIElementSetAttributeValue(window, key, true as CFBoolean)
        var readback: CFTypeRef?
        if result == .success,
            AXUIElementCopyAttributeValue(window, key, &readback) == .success,
            let minimized = readback as? Bool
        {
            print("minimized", minimized)
        } else {
            print("unconfirmed", result.rawValue)
        }
    } else {
        print("ax unavailable")
    }
default:
    exit(2)
}
RunLoop.current.run(until: Date().addingTimeInterval(0.4))
print("hidden", app.isHidden, "active", app.isActive)
