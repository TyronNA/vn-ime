import Cocoa
import InputMethodKit

// IMK registers <bundle id>_Connection; Info.plist InputMethodConnectionName must match it or the source shows greyed out.
let server = IMKServer(name: "com.tyron.inputmethod.VnIme_Connection", bundleIdentifier: Bundle.main.bundleIdentifier)
_ = NSApplication.shared
_ = Mode.shared // menu bar V / E
NSApplication.shared.run()
