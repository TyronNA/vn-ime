import Carbon
import Cocoa

/// The Vietnamese/English switch, shared by every app and window like GoTiengViet, shown as
/// V / E in the menu bar. Left click toggles; right click opens the menu (ABC, restart, quit),
/// which is the only way back once the system input menu is hidden.
final class Mode: NSObject {
    static let shared = Mode()

    private let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)

    var vietnamese = true {
        didSet { render() }
    }

    /// False while another input source (ABC…) is selected: the process keeps running and
    /// its status item stays, so it must say A instead of a stale V.
    private var active = true {
        didSet { if active != oldValue { render() } }
    }

    private static let ownID = Bundle.main.bundleIdentifier ?? "com.tyron.inputmethod.VnIme"

    private override init() {
        super.init()
        item.button?.target = self
        item.button?.action = #selector(clicked)
        item.button?.sendAction(on: [.leftMouseUp, .rightMouseUp])
        item.button?.toolTip = "VnIme: ⌘⇧ hoặc click để đổi Việt / Anh, chuột phải để mở menu"
        DistributedNotificationCenter.default().addObserver(
            self, selector: #selector(sourceChanged),
            name: NSNotification.Name(kTISNotifySelectedKeyboardInputSourceChanged as String), object: nil)
        sourceChanged()
    }

    @objc private func sourceChanged() {
        guard let src = TISCopyCurrentKeyboardInputSource()?.takeRetainedValue(),
              let raw = TISGetInputSourceProperty(src, kTISPropertyInputSourceID) else { return }
        let id = Unmanaged<CFString>.fromOpaque(raw).takeUnretainedValue() as String
        active = id == Self.ownID
    }

    @objc private func clicked() {
        let right = NSApp.currentEvent?.type == .rightMouseUp
            || NSApp.currentEvent?.modifierFlags.contains(.control) == true
        guard right else {
            if active { vietnamese.toggle() } else { select(Self.ownID) }
            return
        }
        let menu = NSMenu()
        menu.addItem(withTitle: vietnamese ? "Chuyển sang tiếng Anh (E)" : "Chuyển sang tiếng Việt (V)",
                     action: #selector(toggleFromMenu), keyEquivalent: "").target = self
        menu.addItem(.separator())
        if active {
            menu.addItem(withTitle: "Dùng bàn phím ABC", action: #selector(switchToABC), keyEquivalent: "").target = self
        } else {
            menu.addItem(withTitle: "Dùng VnIme", action: #selector(useVnIme), keyEquivalent: "").target = self
        }
        menu.addItem(withTitle: "Khởi động lại VnIme", action: #selector(restart), keyEquivalent: "").target = self
        menu.addItem(withTitle: "Thoát VnIme (về ABC)", action: #selector(quit), keyEquivalent: "").target = self
        // Attach just for this click so a left click keeps toggling instead of opening it.
        item.menu = menu
        item.button?.performClick(nil)
        item.menu = nil
    }

    @objc private func useVnIme() {
        select(Self.ownID)
    }

    @objc private func toggleFromMenu() {
        vietnamese.toggle()
    }

    @objc private func switchToABC() {
        select("com.apple.keylayout.ABC")
    }

    private func select(_ id: String) {
        let filter = [kTISPropertyInputSourceID as String: id] as CFDictionary
        if let list = TISCreateInputSourceList(filter, false)?.takeRetainedValue() as? [TISInputSource],
           let src = list.first {
            TISSelectInputSource(src)
        }
    }

    @objc private func restart() {
        // A detached shell outlives us and relaunches the bundle once we are gone.
        let path = Bundle.main.bundlePath
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/bin/sh")
        p.arguments = ["-c", "sleep 0.5; open -g \"$0\"", path]
        try? p.run()
        NSApp.terminate(nil)
    }

    @objc private func quit() {
        switchToABC()
        NSApp.terminate(nil)
    }

    private func render() {
        // Negative stroke width = fill plus outline.
        let font = NSFont.systemFont(ofSize: 20, weight: .black)
        let text = NSAttributedString(
            string: !active ? "A" : vietnamese ? "V" : "E",
            attributes: [
                .font: font,
                .foregroundColor: !active ? NSColor.systemGray : vietnamese ? NSColor.systemRed : NSColor.white,
                .strokeColor: NSColor.black,
                .strokeWidth: -4.0,
            ])
        let image = Mode.badge(text, font: font)
        item.button?.title = ""
        item.button?.image = image
    }

    /// The letter centred by cap height (draw(at:) puts the descender line at the point),
    /// plus 1pt: measured on the notch menu bar against the Slack/AirPlay icons, centring
    /// the cap height alone leaves the stroked capital ~1pt high.
    static func badge(_ text: NSAttributedString, font: NSFont) -> NSImage {
        let height: CGFloat = 22
        let width = ceil(text.size().width) + 4
        let drop: CGFloat = 1
        return NSImage(size: NSSize(width: width, height: height), flipped: false) { rect in
            let baseline = (rect.height - font.capHeight) / 2 - drop
            text.draw(at: NSPoint(x: 2, y: baseline + font.descender))
            return true
        }
    }
}
