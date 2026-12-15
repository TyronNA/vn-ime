import Carbon
import Cocoa
import InputMethodKit

// Login agent: macOS can come back on ABC after a reboot, and IMK only launches a selected input
// method. Must exit before IMKServer so it never competes with the real instance for the connection.
if CommandLine.arguments.dropFirst().first == "--select" {
    let id = "com.tyron.inputmethod.VnIme"
    let filter = [kTISPropertyInputSourceID as String: id] as CFDictionary
    for _ in 0..<10 {
        if let src = (TISCreateInputSourceList(filter, false)?.takeRetainedValue() as? [TISInputSource])?.first,
           TISSelectInputSource(src) == noErr {
            exit(0)
        }
        sleep(1)
    }
    FileHandle.standardError.write("VnIme --select: \(id) not enabled\n".data(using: .utf8)!)
    exit(1)
}

// IMK registers <bundle id>_Connection; Info.plist InputMethodConnectionName must match it or the source shows greyed out.
let server = IMKServer(name: "com.tyron.inputmethod.VnIme_Connection", bundleIdentifier: Bundle.main.bundleIdentifier)
_ = NSApplication.shared
_ = Mode.shared // menu bar V / E
NSApplication.shared.run()
