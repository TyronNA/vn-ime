import Cocoa
import InputMethodKit

private let noRange = NSRange(location: NSNotFound, length: NSNotFound)

private func take(_ p: UnsafeMutablePointer<CChar>?) -> String? {
    guard let p else { return nil }
    defer { ime_str_free(p) }
    return String(cString: p)
}

// The word being typed is written straight into the document and its changed tail is
// rewritten with insertText(_:replacementRange:) on every key. Marked text cannot be used
// for that: since macOS 26 the system replaces an input method's marked-text attributes
// with its own accent-colour underline. Synthetic backspaces were tried and dropped too:
// from inside handle() macOS loses or reorders them.
@objc(VnImeController)
class VnImeController: IMKInputController {
    private let engine = ime_new()
    private static var vietnamese: Bool {
        get { Mode.shared.vietnamese }
        set { Mode.shared.vietnamese = newValue }
    }
    // Direct mode: the word is real text in the document; `shown` is what we put there,
    // starting at `start` (found on the first rewrite). Off means marked-text mode.
    private var direct = false
    private var shown = ""
    private var start = NSNotFound
    private var lastKeyAt: TimeInterval = 0
    private var toggleArmedAt: TimeInterval?
    private var keyDownAtArm: TimeInterval = 0

    deinit { ime_free(engine) }

    override func recognizedEvents(_ sender: Any!) -> Int {
        Int(NSEvent.EventTypeMask.keyDown.rawValue | NSEvent.EventTypeMask.flagsChanged.rawValue)
    }

    override func handle(_ event: NSEvent!, client sender: Any!) -> Bool {
        guard let client = sender as? IMKTextInput else { return false }
        if event.type == .flagsChanged {
            flagsChanged(event, client)
            return false
        }
        guard event.type == .keyDown else { return false }
        toggleArmedAt = nil // ⌘⇧4 and friends are shortcuts, not the toggle
        if !Self.vietnamese { return false }
        // Shortcuts (⌘C, ⌃A…) act on committed text, so finish the word first.
        if !event.modifierFlags.intersection([.command, .control, .option]).isEmpty {
            commit(client)
            return false
        }
        // A click since the last key moved the caret: the word is no longer where we left it.
        if direct && Self.lastEvent(.leftMouseDown) > lastKeyAt { drop() }
        lastKeyAt = ProcessInfo.processInfo.systemUptime
        if event.keyCode == 51 { // delete
            if ime_is_empty(engine) { return false }
            let s = take(ime_backspace(engine)) ?? ""
            if direct, let last = shown.last {
                // The app's own delete always runs (Chromium runs it even after a replacing
                // insert), so write the new word plus one spare letter for it to remove.
                replace(with: s + String(last), client)
                shown = s
                if s.isEmpty { drop() }
                return false
            }
            show(s, client)
            if ime_is_empty(engine) { drop() }
            return true
        }
        if let chars = event.characters, chars.unicodeScalars.count == 1,
           let sc = chars.unicodeScalars.first,
           sc.isASCII, CharacterSet.letters.contains(sc) {
            if ime_is_empty(engine) {
                let bid = client.bundleIdentifier() ?? ""
                direct = !Self.markedOnly.contains(bid) && (Self.misses[bid] ?? 0) < 2
                    && client.selectedRange().location != NSNotFound
                    && Self.onTikTok[bid] != true
                Self.refreshTikTok(bid)
            }
            show(take(ime_key(engine, sc.value)) ?? "", client)
            return true
        }
        // Space, punctuation, enter, arrows: commit, then let the app get the key.
        commit(client)
        return false
    }

    // TikTok's Draft.js boxes insert a rewrite at their old caret instead of over its range
    // (`tieengs` → `tieng ếngê`); marked text is right there. Nothing in the text client tells
    // such a box apart, so the browser is asked for its tab's address. Never from handle():
    // the browser waits for the key's answer then and cannot reply. So a word uses the last
    // answer, refreshed when a box gets focus and at every word for the next one.
    private static var onTikTok: [String: Bool] = [:]
    private static let asking = DispatchQueue(label: "VnIme.browser")

    private static func refreshTikTok(_ bid: String) {
        guard Browser.ids.contains(bid) else { return }
        asking.async {
            // No answer (busy browser) keeps the last one.
            guard Browser.permission(bid) == noErr, let host = Browser.tabHost(bid) else { return }
            let yes = host == "tiktok.com" || host.hasSuffix(".tiktok.com")
            DispatchQueue.main.async { onTikTok[bid] = yes }
        }
    }

    override func activateServer(_ sender: Any!) {
        super.activateServer(sender)
        if let bid = (sender as? IMKTextInput)?.bundleIdentifier() { Self.refreshTikTok(bid) }
    }

    // ⌘⇧ pressed and released on their own toggles Vietnamese; holding ⌘ and tapping ⇧
    // toggles on every tap. Shortcut keyDowns do not always reach an input method (⌘⇧4 is
    // swallowed by screencapture), so the session-wide last keyDown is checked too.
    private func flagsChanged(_ event: NSEvent, _ client: IMKTextInput) {
        let mods = event.modifierFlags.intersection([.command, .shift, .control, .option])
        // Chrome takes ⌘L/⌘T as menu shortcuts before handle() sees the key, so the word is
        // finished when the modifier goes down; otherwise the next word joins it.
        if !mods.isDisjoint(with: [.command, .control, .option]) { commit(client) }
        if mods == [.command, .shift] {
            if toggleArmedAt == nil {
                toggleArmedAt = event.timestamp
                keyDownAtArm = Self.lastKeyDown()
            }
        } else if mods.isSubset(of: [.command, .shift]), let t = toggleArmedAt {
            toggleArmedAt = nil
            // Compared with the value at arm time, not with t: whether modifier presses count
            // as keyDown here is not documented, and they must not cancel the toggle.
            let otherKey = Self.lastKeyDown() - keyDownAtArm > 0.005
            if event.timestamp - t < 1.0 && !otherKey {
                commit(client)
                Self.vietnamese.toggle()
                NSSound(named: Self.vietnamese ? "Tink" : "Pop")?.play()
            }
        } else if !mods.isSubset(of: [.command, .shift]) {
            toggleArmedAt = nil
        }
    }

    private static func lastKeyDown() -> TimeInterval { lastEvent(.keyDown) }

    private static func lastEvent(_ t: CGEventType) -> TimeInterval {
        ProcessInfo.processInfo.systemUptime
            - CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: t)
    }

    // Terminals report a caret but have no document to replace into, so they keep marked text.
    private static let markedOnly: Set<String> = [
        "com.apple.Terminal", "com.googlecode.iterm2", "dev.warp.Warp-Stable",
        "org.alacritty", "net.kovidgoyal.kitty", "com.mitchellh.ghostty",
    ]

    private func show(_ s: String, _ client: IMKTextInput) {
        if direct { replace(with: s, client); return }
        // A bare string gets Chrome's selected look (blue box over the word); one that states a
        // single underline gets just that thin line. Terminals draw their own.
        let terminal = Self.markedOnly.contains(client.bundleIdentifier() ?? "")
        let text: Any = terminal ? s : NSAttributedString(string: s, attributes: [
            .underlineStyle: NSUnderlineStyle.single.rawValue, .markedClauseSegment: 0,
        ])
        client.setMarkedText(text,
                             selectionRange: NSRange(location: s.utf16.count, length: 0),
                             replacementRange: noRange)
    }

    // Rewrites only the tail that changed, so appending a letter is a plain insert.
    private func replace(with s: String, _ client: IMKTextInput) {
        if s == shown { return }
        let old = Array(shown.utf16), new = Array(s.utf16)
        var p = 0
        while p < old.count && p < new.count && old[p] == new[p] { p += 1 }
        // IMK drops insertText(""), so a pure deletion also rewrites the letter before it.
        if p == new.count && p < old.count && p > 0 { p -= 1 }
        let tail = String(utf16CodeUnits: Array(new[p...]), count: new.count - p)
        if p < old.count && start == NSNotFound {
            let bid = client.bundleIdentifier() ?? ""
            if let found = locate(client) {
                start = found
                // Only consecutive misses count: Chromium's cache misses now and then, and a
                // running total sent every app to marked text after a day of uptime.
                Self.misses[bid] = 0
            } else {
                // Unverified: the app may ignore replacement ranges. Two misses in a row and it
                // keeps marked text (underlined, but never garbled) until VnIme restarts.
                Self.misses[bid, default: 0] += 1
                start = guessStart(client)
            }
        }
        // Chrome's omnibox selects its inline suggestion right after the word. A typed key
        // replaces that selection; a rewrite by range would keep it as real text (`mêet.goo…`).
        var extra = 0
        if p < old.count {
            let sel = client.selectedRange()
            if sel.location == start + old.count && sel.length != NSNotFound { extra = sel.length }
        }
        let range = p == old.count ? noRange : NSRange(location: start + p, length: old.count - p + extra)
        client.insertText(tail, replacementRange: range)
        shown = s
    }

    // Where `shown` begins: the caret minus its length, accepted once the text there reads
    // back as `shown`. Chromium answers from a cache that trails the page by a key or two,
    // and right after the page clears the box (a sent message) it still reports the old
    // caret, so the position taken when the word began can be stale. Its cache catches up
    // within milliseconds; after 50 ms the best guess is used.
    private func locate(_ client: IMKTextInput) -> Int? {
        let len = shown.utf16.count
        for _ in 0..<10 {
            let caret = client.selectedRange().location
            if caret != NSNotFound && caret >= len,
               client.attributedSubstring(from: NSRange(location: caret - len, length: len))?.string == shown {
                return caret - len
            }
            usleep(5000)
        }
        return nil
    }

    private func guessStart(_ client: IMKTextInput) -> Int {
        let caret = client.selectedRange().location
        return caret == NSNotFound ? 0 : max(0, caret - shown.utf16.count)
    }

    // Per app: consecutive rewrites whose position never read back right (see locate).
    private static var misses: [String: Int] = [:]

    private func drop() {
        if !ime_is_empty(engine) { ime_str_free(ime_commit(engine)) }
        direct = false
        shown = ""
        start = NSNotFound
    }

    private func commit(_ client: IMKTextInput) {
        guard !ime_is_empty(engine), let raw = take(ime_raw(engine)),
              var s = take(ime_commit(engine)) else { return }
        if Self.isEnglish(raw: raw, word: s) { s = raw }
        if direct { replace(with: s, client) } else { client.insertText(s, replacementRange: noRange) }
        direct = false
        shown = ""
        start = NSNotFound
    }

    // A non-Vietnamese word comes back with each doubled undo key collapsed (`ressearch` →
    // `research`), which also eats real double letters (`session`, `error`). The keys win
    // when only they are an English word; when both are (`off`/`of`), the undo stands.
    private static func isEnglish(raw: String, word: String) -> Bool {
        guard raw != word, word.allSatisfy(\.isASCII) else { return false }
        func spelled(_ w: String) -> Bool {
            NSSpellChecker.shared.checkSpelling(of: w, startingAt: 0, language: "en", wrap: false,
                                                inSpellDocumentWithTag: 0, wordCount: nil).location == NSNotFound
        }
        return spelled(raw) && !spelled(word)
    }

    override func commitComposition(_ sender: Any!) {
        if let client = sender as? IMKTextInput { commit(client) }
    }

    override func deactivateServer(_ sender: Any!) {
        // Finish the word in the window being left. IMK's commitComposition for a switch
        // arrives after the next app is already active, so the word landed there or nowhere.
        if let client = sender as? IMKTextInput { commit(client) }
        super.deactivateServer(sender)
    }
}
