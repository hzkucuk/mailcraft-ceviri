#!/bin/bash
# "Çevir" ve "Dikte et" düğmeli MailCraft kopyasını derler: cikti/MailCraft Çeviri.app
# Başka klasöre derlemek için: ./derle.sh <klasör> (cikti/ içindeki açıkken gerekir).
# /Applications'daki MailCraft'a dokunmaz.
set -euo pipefail
KOK="$(cd "$(dirname "$0")" && pwd)"
SRC="$KOK/kaynak"
APP="${1:-$KOK/cikti}/MailCraft Çeviri.app"
# pgrep değil: "Ç" harfi yüzünden açık kopyayı bulamıyor.
if lsof -t "$APP/Contents/MacOS/MailCraft" >/dev/null 2>&1; then
  echo "Bu kopya şu anda açık, önce kapat ya da başka klasöre derle: $APP" >&2
  exit 1
fi
SURUM="$(awk '/^\[/{p=($0=="[workspace.package]")} p&&$1=="version"{gsub(/[" ]/,"",$3);print $3;exit}' "$SRC/Cargo.toml")"

# Güncellemeler ve Hakkında sayfası asıl projeye değil buraya bakar.
export MAILCRAFT_REPO=hzkucuk/mailcraft-ceviri
# Program yeni sürümü kendisi bulup kurar; yalnız bizim anahtarımızla imzalananı.
export MAILCRAFT_UPDATE_CHANNEL=stable
MAILCRAFT_UPDATE_PUBKEY="$(tail -n 1 "$KOK/paket/guncelleme.pub")"; export MAILCRAFT_UPDATE_PUBKEY
# Microsoft'la giriş (Outlook, Hotmail, Microsoft 365). Gizli değil: giriş sayfasının adresinde de görünür.
MAILCRAFT_MICROSOFT_CLIENT_ID="$(tr -d '[:space:]' <"$KOK/paket/microsoft-uygulama.txt")"; export MAILCRAFT_MICROSOFT_CLIENT_ID
(cd "$SRC" && cargo build --release --locked -p mailcraft)
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$SRC/target/release/mailcraft" "$APP/Contents/MacOS/MailCraft"
xcrun swiftc -O "$KOK/cevirici/main.swift" -o "$APP/Contents/MacOS/mailcraft-ceviri"
xcrun swiftc -O "$KOK/dikteci/main.swift" "$KOK/dikteci/noktalama.swift" -o "$APP/Contents/MacOS/mailcraft-dikte"
cp "$SRC/assets/app-icon/mailcraft.icns" "$APP/Contents/Resources/MailCraft.icns"
cp "$SRC"/LICENSE-* "$SRC/README.md" "$SRC/ATTRIBUTION.md" "$APP/Contents/Resources/"
sed -e "s/@VERSION@/$SURUM/g" -e "s/@SHORT_VERSION@/${SURUM%%-*}/g" -e "s/@BUILD_SHA@/ceviri/g" \
  "$SRC/packaging/macos/Info.plist.in" >"$APP/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string "io.github.zidan44.MailCraft.ceviri" "$APP/Contents/Info.plist"
plutil -replace CFBundleName -string "MailCraft Çeviri" "$APP/Contents/Info.plist"
plutil -replace CFBundleDisplayName -string "MailCraft Çeviri" "$APP/Contents/Info.plist"
plutil -replace NSMicrophoneUsageDescription -string "Dikte ettiğiniz iletiyi yazıya çevirmek için. Ses bu Mac'ten çıkmaz." "$APP/Contents/Info.plist"
plutil -replace NSSpeechRecognitionUsageDescription -string "Dikte ettiğiniz iletiyi bu Mac'te yazıya çevirmek için." "$APP/Contents/Info.plist"
printf 'APPL????' >"$APP/Contents/PkgInfo"
xattr -cr "$APP"
codesign --force --sign - "$APP/Contents/MacOS/mailcraft-ceviri"
codesign --force --sign - "$APP/Contents/MacOS/mailcraft-dikte"
codesign --force --sign - "$APP"
codesign --verify --strict --deep "$APP"
echo "Hazır: $APP"
