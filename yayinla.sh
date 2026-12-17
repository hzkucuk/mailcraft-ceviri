#!/bin/bash
# Bir sürümün dosyalarını imzalar ve GitHub'da yayımlar. Kurulu programlar onu kendileri bulur.
#   ./yayinla.sh <sürüm> <dosyaların klasörü> <sürüm notu.md>
# İmza anahtarı yalnız bu bilgisayardadır: ~/.mailcraft-ceviri/guncelleme.key. Kaybolursa kurulu
# programlar bir daha kendiliğinden güncellenemez; yedeği olmalı, depoya konmaz.
set -euo pipefail
SURUM="$1"; KLASOR="$(cd "$2" && pwd)"; NOT="$(cd "$(dirname "$3")" && pwd)/$(basename "$3")"
KOK="$(cd "$(dirname "$0")" && pwd)"; DEPO=hzkucuk/mailcraft-ceviri; ETIKET="v$SURUM"
ANAHTAR="${MAILCRAFT_GUNCELLEME_ANAHTARI:-$HOME/.mailcraft-ceviri/guncelleme.key}"
AD="MailCraft-Ceviri-$SURUM"
cd "$KLASOR"
# Eksik dosya, o sistemdekilerin güncellenememesi demektir.
for son in windows-x64.msi windows-x64-portable.zip windows-arm64.msi windows-arm64-portable.zip macos-arm64.dmg \
  linux-x86_64.AppImage linux-x86_64.AppImage.zsync linux-x86_64.deb linux-x86_64.rpm linux-x86_64.tar.gz; do
  [ -s "$AD-$son" ] || { echo "eksik: $AD-$son" >&2; exit 1; }
done
rm -f SHA256SUMS.txt SHA256SUMS.txt.minisig
shasum -a 256 "$AD"-* >SHA256SUMS.txt
# Programın aradığı açıklama: "MailCraft <etiket>".
minisign -S -s "$ANAHTAR" -t "MailCraft $ETIKET" -x SHA256SUMS.txt.minisig -m SHA256SUMS.txt >/dev/null
minisign -V -p "$KOK/paket/guncelleme.pub" -x SHA256SUMS.txt.minisig -m SHA256SUMS.txt
[ -z "$(git -C "$KOK" status --porcelain)" ] || { echo "depoda kaydedilmemiş değişiklik var" >&2; exit 1; }
git -C "$KOK" rev-parse -q --verify "refs/tags/$ETIKET" >/dev/null || git -C "$KOK" tag -a "$ETIKET" -m "MailCraft Çeviri $SURUM"
git -C "$KOK" push origin "$ETIKET"
# Önce taslak: dosyaların hepsi yüklenmeden kimse görmesin.
gh release create "$ETIKET" -R "$DEPO" --verify-tag --draft --title "MailCraft Çeviri $SURUM" --notes-file "$NOT" "$AD"-* SHA256SUMS.txt SHA256SUMS.txt.minisig
gh release edit "$ETIKET" -R "$DEPO" --draft=false --latest
