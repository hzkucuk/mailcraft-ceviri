#!/usr/bin/env bash
# Derlenmiş programdan Linux paketlerini yapar: AppImage, deb, rpm, tar.gz.
#   paketle.sh <sürüm> <dosyaların klasörü> <çıktı klasörü> <sahip/ad>
# MailCraft'ın packaging/linux/package.sh betiğinden uyarlandı (Zinadin Zidan ve MailCraft'a
# katkıda bulunanlar, MIT OR Apache-2.0). Gerekir: nfpm, curl; zsyncmake varsa AppImage
# farkla güncellenebilir.
set -euo pipefail
SURUM="$1"; DOSYALAR="$(cd "$2" && pwd)"; mkdir -p "$3"; CIKTI="$(cd "$3" && pwd)"; DEPO="$4"
BURASI="$(cd "$(dirname "$0")" && pwd)"; KAYNAK="$BURASI/../../kaynak"
KIMLIK=io.github.zidan44.MailCraft
ISLEMCI=x86_64
AD="MailCraft-Ceviri-$SURUM-linux-$ISLEMCI"
IS="$(mktemp -d)"; trap 'rm -rf "$IS"' EXIT
AGAC="$IS/agac"

for p in mailcraft mailcraft-cli mailcraft-ceviri mailcraft-dikte mailcraft-modeller; do
  install -Dm755 "$DOSYALAR/$p" "$AGAC/usr/bin/$p"
  strip "$AGAC/usr/bin/$p"
done
# Masaüstü kaydının adı programın pencere kimliğiyle aynı kalır; görünen ad bizimkidir.
install -d "$AGAC/usr/share/applications" "$AGAC/usr/share/metainfo" "$AGAC/usr/share/icons" "$AGAC/usr/share/doc/mailcraft-ceviri"
sed -e 's/^Name=MailCraft$/Name=MailCraft Çeviri/' \
  -e 's/^Comment=.*/Comment=Read, write and organise your email, with translation and dictation\nComment[tr]=E-postalarınızı okuyun, yazın; çeviri ve dikte bu bilgisayarda/' \
  -e 's/^GenericName=.*/&\nGenericName[tr]=E-posta/' \
  "$KAYNAK/packaging/linux/$KIMLIK.desktop" >"$AGAC/usr/share/applications/$KIMLIK.desktop"
sed -e "s/@VERSION@/${SURUM}/g" -e "s/@DATE@/$(date -u +%F)/g" -e "s#@DEPO@#$DEPO#g" \
  "$BURASI/$KIMLIK.metainfo.xml.in" >"$AGAC/usr/share/metainfo/$KIMLIK.metainfo.xml"
cp -R "$KAYNAK/assets/app-icon/hicolor" "$AGAC/usr/share/icons/"
cp "$DOSYALAR"/{README.md,LICENSE-MIT,LICENSE-APACHE,ATTRIBUTION.md,UCUNCU-TARAF.md} "$AGAC/usr/share/doc/mailcraft-ceviri/"
if command -v desktop-file-validate >/dev/null; then desktop-file-validate "$AGAC/usr/share/applications/$KIMLIK.desktop"; fi
if command -v appstreamcli >/dev/null; then appstreamcli validate --no-net --explain "$AGAC/usr/share/metainfo/$KIMLIK.metainfo.xml"; fi

mkdir "$IS/tar" && cp -R "$AGAC/usr" "$IS/tar/$AD"
tar -C "$IS/tar" -czf "$CIKTI/$AD.tar.gz" "$AD"

sed -e "s|@AGAC@|$AGAC|g" -e "s|@SURUM@|$SURUM|g" -e "s|@DEPO@|$DEPO|g" -e "s|@KAYNAK@|$KAYNAK|g" "$BURASI/nfpm.yaml" >"$IS/nfpm.yaml"
for b in deb rpm; do nfpm package -f "$IS/nfpm.yaml" -p "$b" -t "$CIKTI/$AD.$b"; done

# AppImage: araçların sürümü ve özeti MailCraft'ın betiğindekilerle aynı.
indir() {
  curl --proto '=https' -fsSL -o "$3" "$1"
  printf '%s  %s\n' "$2" "$3" | sha256sum -c -
  chmod 755 "$3"
}
indir "https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-$ISLEMCI.AppImage" \
  ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0 "$IS/appimagetool"
indir "https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-$ISLEMCI" \
  2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d "$IS/runtime"
A="$IS/MailCraft.AppDir"
cp -R "$AGAC" "$A"
ln -s usr/bin/mailcraft "$A/AppRun"
cp "$AGAC/usr/share/applications/$KIMLIK.desktop" "$A/"
cp "$KAYNAK/assets/app-icon/hicolor/256x256/apps/$KIMLIK.png" "$A/"
ln -s "$KIMLIK.png" "$A/.DirIcon"
(cd "$CIKTI" && ARCH="$ISLEMCI" APPIMAGE_EXTRACT_AND_RUN=1 "$IS/appimagetool" --no-appstream --runtime-file "$IS/runtime" \
  -u "gh-releases-zsync|${DEPO%%/*}|${DEPO#*/}|latest|MailCraft-Ceviri-*-linux-$ISLEMCI.AppImage.zsync" "$A" "$CIKTI/$AD.AppImage")
ls -lh "$CIKTI"
