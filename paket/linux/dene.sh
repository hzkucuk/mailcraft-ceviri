#!/usr/bin/env bash
# Kurulu programı ve AppImage'ı görünmez bir ekranda açar, pencerenin resmini çeker.
#   dene.sh <paketlerin klasörü> <resimlerin klasörü>   (xvfb, xdotool, imagemagick)
set -euo pipefail
PAKET="$(cd "$1" && pwd)"; mkdir -p "$2"; RESIM="$(cd "$2" && pwd)"
export LANG=tr_TR.UTF-8 LC_ALL=tr_TR.UTF-8 DISPLAY=:77 MAILCRAFT_NO_AUTO_UPDATE=1
unset WAYLAND_DISPLAY
Xvfb :77 -screen 0 1440x900x24 >/dev/null 2>&1 & X=$!
trap 'kill $X 2>/dev/null || true' EXIT
sleep 2
cek() { # ad, sonra komut
  local ad="$1" w; shift
  "$@" >"$RESIM/$ad.txt" 2>&1 & local p=$!
  sleep 25
  kill -0 $p || { echo "$ad: program kapandı"; cat "$RESIM/$ad.txt"; exit 1; }
  w="$(xdotool search --onlyvisible --name MailCraft | tail -1)"
  [ -n "$w" ] || { echo "$ad: pencere yok"; cat "$RESIM/$ad.txt"; exit 1; }
  xdotool windowmove "$w" 0 0 windowsize "$w" 1440 900; sleep 6
  import -window root "$RESIM/$ad.png"
  # Boş pencere tek renk olur.
  [ "$(identify -format %k "$RESIM/$ad.png")" -gt 50 ] || { echo "$ad: pencere boş"; exit 1; }
  kill $p; wait $p 2>/dev/null || true; sleep 2
}
cek ana /usr/bin/mailcraft --sample --light
cek yaz /usr/bin/mailcraft --sample --light --cmd mail.new
cek hakkinda /usr/bin/mailcraft --sample --light --cmd ui.about
cek hesap /usr/bin/mailcraft --sample --light --cmd ui.addAccount
chmod +x "$PAKET"/*.AppImage
cek appimage env APPIMAGE_EXTRACT_AND_RUN=1 "$(echo "$PAKET"/*.AppImage)" --sample --light
ls -la "$RESIM"
