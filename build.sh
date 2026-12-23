#!/bin/zsh
# Builds build/VnIme.app; `./build.sh install` also copies it into ~/Library/Input Methods.
set -euo pipefail
cd "${0:A:h}"
# Must match Info.plist LSMinimumSystemVersion: unpinned, swiftc targets the newest SDK's macOS and
# LaunchServices refuses to launch the IME on the running one (-10825).
export MACOSX_DEPLOYMENT_TARGET=13.0
cargo build --release -q
APP=build/VnIme.app
rm -rf "$APP" && mkdir -p "$APP/Contents/MacOS"
cp macos/Info.plist "$APP/Contents/"
# -S: no debug map, it carries the builder's home path into the release binary.
swiftc -O -target "$(uname -m)-apple-macos$MACOSX_DEPLOYMENT_TARGET" -import-objc-header macos/vn_ime.h macos/main.swift macos/Controller.swift macos/Mode.swift macos/Browser.swift \
  target/release/libvn_ime_engine.a -framework Cocoa -framework InputMethodKit -Xlinker -S \
  -o "$APP/Contents/MacOS/VnIme"
# A real identity keeps the Accessibility grant across rebuilds; macOS ties an ad-hoc
# signature's grant to the build's hash, so every rebuild would lose it.
SIGN="${VNIME_SIGN:-B3DF0E02E590DEEA06CD72DCB9B6BEF11D70718F}"
codesign --force -s "$SIGN" "$APP" 2>/dev/null || codesign --force -s - "$APP"
if [[ "${1:-}" == install ]]; then
  pkill -x VnIme || true # the old binary keeps running until killed
  rm -rf ~/Library/Input\ Methods/VnIme.app
  cp -R "$APP" ~/Library/Input\ Methods/
  # Login agent re-selects VnIme (see main.swift --select). bootstrap runs it once now too: harmless.
  AGENT=~/Library/LaunchAgents/com.tyron.inputmethod.VnIme.select.plist
  mkdir -p ~/Library/LaunchAgents
  cat > "$AGENT" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>com.tyron.inputmethod.VnIme.select</string>
  <key>ProgramArguments</key><array>
    <string>$HOME/Library/Input Methods/VnIme.app/Contents/MacOS/VnIme</string><string>--select</string>
  </array>
  <key>RunAtLoad</key><true/>
</dict></plist>
EOF
  launchctl bootout "gui/$UID/com.tyron.inputmethod.VnIme.select" 2>/dev/null || true
  launchctl bootstrap "gui/$UID" "$AGENT"
  echo "installed"
fi
echo "OK $APP"
