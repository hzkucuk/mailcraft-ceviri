#!/bin/bash
# Derlenmiş uygulamadan Mac'in kurulum dosyasını (dmg) yapar. Program bununla güncellenir.
#   paketle.sh <MailCraft Çeviri.app> <çıktı klasörü>
set -euo pipefail
APP="$1"; mkdir -p "$2"; CIKTI="$(cd "$2" && pwd)"
SURUM="$(plutil -extract CFBundleShortVersionString raw "$APP/Contents/Info.plist")"
DMG="$CIKTI/MailCraft-Ceviri-$SURUM-macos-arm64.dmg"
IS="$(mktemp -d)"; trap 'rm -rf "$IS"' EXIT
codesign --verify --strict --deep "$APP"
# Güncelleyici uygulamayı dmg'de bu adla arar (self_update/install.rs, IN_DMG).
ditto "$APP" "$IS/MailCraft Çeviri.app"
ln -s /Applications "$IS/Applications"
rm -f "$DMG"
hdiutil create -quiet -volname "MailCraft Çeviri" -srcfolder "$IS" -fs HFS+ -format UDZO "$DMG"
hdiutil verify -quiet "$DMG"
echo "$DMG"
