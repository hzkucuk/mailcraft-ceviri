#!/bin/bash
# Bir sürümün dosyalarını imzalar ve GitHub'da yayımlar. Kurulu programlar onu kendileri bulur.
#   ./yayinla.sh <sürüm> <dosyaların klasörü> <sürüm notu.md> <GitHub'daki Derle çalışmasının numarası>
# Mac dosyası ve imza buradan, Windows ve Linux dosyaları GitHub'daki derlemeden yüklenir.
# İmza anahtarı yalnız bu bilgisayardadır: ~/.mailcraft-ceviri/guncelleme.key. Kaybolursa kurulu
# programlar bir daha kendiliğinden güncellenemez; yedeği olmalı, depoya konmaz.
set -euo pipefail
SURUM="$1"; DERLEME="$4"; KLASOR="$(cd "$2" && pwd)"; NOT="$(cd "$(dirname "$3")" && pwd)/$(basename "$3")"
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
gh release view "$ETIKET" -R "$DEPO" >/dev/null 2>&1 ||
  gh release create "$ETIKET" -R "$DEPO" --verify-tag --draft --title "MailCraft Çeviri $SURUM" --notes-file "$NOT"
gh release upload "$ETIKET" -R "$DEPO" --clobber "$AD-macos-arm64.dmg" SHA256SUMS.txt SHA256SUMS.txt.minisig
ONCEKI="$(gh run list -R "$DEPO" -w yayinla.yml -L 1 --json databaseId --jq '.[0].databaseId // 0')"
gh workflow run yayinla.yml -R "$DEPO" -f etiket="$ETIKET" -f derleme="$DERLEME"
KOSU="$ONCEKI"
while [ "$KOSU" = "$ONCEKI" ]; do sleep 5; KOSU="$(gh run list -R "$DEPO" -w yayinla.yml -L 1 --json databaseId --jq '.[0].databaseId // 0')"; done
gh run watch "$KOSU" -R "$DEPO" --exit-status --interval 10 >/dev/null
# GitHub'ın kaydettiği özetler bizim imzaladıklarımızla aynı olmalı.
gh release view "$ETIKET" -R "$DEPO" --json assets --jq '.assets[]|select(.name|startswith("MailCraft-Ceviri-"))|"\(.digest|ltrimstr("sha256:"))  \(.name)"' | sort | diff - <(sort SHA256SUMS.txt)
gh release edit "$ETIKET" -R "$DEPO" --draft=false --latest
