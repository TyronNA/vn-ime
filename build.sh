#!/bin/zsh
# Builds build/VnIme.app; `./build.sh install` also copies it into ~/Library/Input Methods.
set -euo pipefail
cd "${0:A:h}"
cargo build --release -q
APP=build/VnIme.app
rm -rf "$APP" && mkdir -p "$APP/Contents/MacOS"
cp macos/Info.plist "$APP/Contents/"
swiftc -O -import-objc-header macos/vn_ime.h macos/main.swift macos/Controller.swift macos/Mode.swift \
  target/release/libvn_ime_engine.a -framework Cocoa -framework InputMethodKit \
  -o "$APP/Contents/MacOS/VnIme"
# A real identity keeps the Accessibility grant across rebuilds; macOS ties an ad-hoc
# signature's grant to the build's hash, so every rebuild would lose it.
SIGN="${VNIME_SIGN:-B3DF0E02E590DEEA06CD72DCB9B6BEF11D70718F}"
codesign --force -s "$SIGN" "$APP" 2>/dev/null || codesign --force -s - "$APP"
if [[ "${1:-}" == install ]]; then
  pkill -x VnIme || true # the old binary keeps running until killed
  rm -rf ~/Library/Input\ Methods/VnIme.app
  cp -R "$APP" ~/Library/Input\ Methods/
  echo "installed"
fi
echo "OK $APP"
