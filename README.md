# MailCraft Çeviri

[MailCraft](https://github.com/ZIDAN44/mailcraft) için üç ekleme: postayı yerinde Türkçeye
çevirme, dikte ve emoji. Çeviri de dikte de bilgisayarın kendisinde yapılır; posta metni ve ses
hiçbir yere gönderilmez.

## MailCraft kimin?

MailCraft, **Zinadin Zidan ve MailCraft'a katkıda bulunanların** projesidir. Posta programının
kendisi, adı ve simgesi onlara aittir.

Bu depo MailCraft'ın resmî sürümü değildir, onlar tarafından hazırlanmaz ve desteklenmez. Burada
yalnızca bizim eklemelerimiz durur; asıl projeye bir değişiklik gönderilmez. Bu sürümde gördüğünüz
bir sorunu önce buraya bildirin, MailCraft'ın kendi sayfasına değil.

Yalnızca posta programını istiyorsanız aslını kurun: <https://github.com/ZIDAN44/mailcraft/releases>

## Neler ekliyor?

- **Çevir:** açık postanın Türkçesi üstte, aslı altta görünür. Posta değişmez.
- **Dikte:** mikrofon düğmesine basıp konuşun; sözler imlecin yerine yazılır, noktalama kendiliğinden konur. Enter bitirir.
- **Emoji:** seçme listesi ve renkli görünüm.

İndirme, kurma ve kullanma: **[resimli kullanım belgesi](belge/KULLANIM.md)**

## Durum

| Sistem | Durum | Çeviri ve dikte |
|---|---|---|
| macOS 26 ve sonrası (Apple silicon) | Kullanılıyor | Mac'in kendi hizmetleri |
| Windows 10 ve 11 | Hazırlanıyor | Yerel modeller (`yerel/`) |
| Linux | Hazırlanıyor | Yerel modeller (`yerel/`) |

## Depoda ne var?

- `yama/`: MailCraft'ın kaynağına uygulanan değişiklikler
- `cevirici/`, `dikteci/`: Mac'teki çeviri ve dikte yardımcıları
- `yerel/`: Windows ve Linux'taki yardımcılar
- `derle.sh`: Mac sürümünü derler
- `PROJE.md`: proje notları ve kaynaktan kurma

## Lisans

MailCraft [MIT](https://github.com/ZIDAN44/mailcraft/blob/main/LICENSE-MIT) ya da
[Apache-2.0](https://github.com/ZIDAN44/mailcraft/blob/main/LICENSE-APACHE) lisanslıdır:
Copyright (c) 2026 Zinadin Zidan and the MailCraft contributors. Eklemelerimiz de aynı iki
lisansla sunulur.
