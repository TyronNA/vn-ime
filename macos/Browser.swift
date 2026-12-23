import Carbon
import Cocoa

/// Asks a Chromium browser for the address of its front tab over Apple Events. Needs the Automation
/// permission for that one browser; it is optional and only ever requested from the menu.
/// Not Accessibility: macOS 27 keeps that for assistive tools and offers other apps full control only.
enum Browser {
    static let ids: Set<String> = [
        "com.google.Chrome", "org.chromium.Chromium", "com.microsoft.edgemac", "com.brave.Browser", "com.vivaldi.Vivaldi",
    ]

    /// `ask` shows the system prompt and blocks until it is answered: never on the main thread.
    static func permission(_ bid: String, ask: Bool = false) -> OSStatus {
        let target = NSAppleEventDescriptor(bundleIdentifier: bid)
        return withExtendedLifetime(target) {
            AEDeterminePermissionToAutomateTarget(target.aeDesc, typeWildCard, typeWildCard, ask)
        }
    }

    /// `URL of active tab of window 1`, as a raw event: compiling AppleScript is too slow for a key press.
    static func tabHost(_ bid: String) -> String? {
        guard let window = specifier("cwin", "indx", .init(int32: 1), of: .null()),
              let tab = specifier("prop", "prop", .init(typeCode: code("acTa")), of: window),
              let url = specifier("prop", "prop", .init(typeCode: code("URL ")), of: tab) else { return nil }
        let get = NSAppleEventDescriptor(eventClass: code("core"), eventID: code("getd"),
                                         targetDescriptor: .init(bundleIdentifier: bid),
                                         returnID: AEReturnID(kAutoGenerateReturnID),
                                         transactionID: AETransactionID(kAnyTransactionID))
        get.setParam(url, forKeyword: code("----"))
        let reply = try? get.sendEvent(options: [.waitForReply, .neverInteract], timeout: 1)
        return reply?.paramDescriptor(forKeyword: code("----"))?.stringValue.flatMap { URL(string: $0)?.host }
    }

    private static func specifier(_ want: String, _ form: String, _ seld: NSAppleEventDescriptor,
                                  of from: NSAppleEventDescriptor) -> NSAppleEventDescriptor? {
        let r = NSAppleEventDescriptor.record()
        r.setDescriptor(.init(typeCode: code(want)), forKeyword: code("want"))
        r.setDescriptor(.init(enumCode: code(form)), forKeyword: code("form"))
        r.setDescriptor(seld, forKeyword: code("seld"))
        r.setDescriptor(from, forKeyword: code("from"))
        return r.coerce(toDescriptorType: code("obj "))
    }

    private static func code(_ s: String) -> OSType { s.utf8.reduce(0) { $0 << 8 | OSType($1) } }
}
