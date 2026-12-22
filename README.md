<img src="belge/resimler/simge.svg" width="72" alt="MailCraft Çeviri'nin simgesi: turuncu konuşma balonunda Ç harfi">

# MailCraft Çeviri

[MailCraft](https://github.com/ZIDAN44/mailcraft) için eklemeler: postayı yerinde Türkçeye
çevirme, dikte, emoji ve takvimde iki kolaylık. Çeviri de dikte de bilgisayarın kendisinde yapılır; posta metni ve ses
hiçbir yere gönderilmez.

## MailCraft kimin?

MailCraft, **Zinadin Zidan ve MailCraft'a katkıda bulunanların** projesidir. Posta programının
kendisi, adı ve simgesi onlara aittir. Yukarıdaki turuncu simge yalnız bizim eklemelerimizindir.

Bu depo MailCraft'ın resmî sürümü değildir, onlar tarafından hazırlanmaz ve desteklenmez. Burada
yalnızca bizim eklemelerimiz durur; asıl projeye bir değişiklik gönderilmez. Bu sürümde gördüğünüz
bir sorunu önce buraya bildirin, MailCraft'ın kendi sayfasına değil.

Yalnızca posta programını istiyorsanız aslını kurun: <https://github.com/ZIDAN44/mailcraft/releases>

## Neler ekliyor?

- **Çevir:** açık postanın Türkçesi üstte, aslı altta görünür. Posta değişmez.
- **Dikte:** mikrofon düğmesine basıp konuşun; sözler imlecin yerine yazılır, noktalama kendiliğinden konur. Enter bitirir.
- **Emoji:** seçme listesi.
- **Takvim:** 2 haftalık görünüm; bir kaydı soldaki küçük takvimin gününe sürükleyip bırakma.

İndirme, kurma ve kullanma: **[resimli kullanım belgesi](belge/KULLANIM.md)**

## Durum

MailCraft 0.46.0 üzerine kuruludur. Yeni sürümü program kendisi bulur ve kurar.

| Sistem | Çeviri ve dikte |
|---|---|
| macOS 26 ve sonrası (Apple silicon) | Mac'in kendi hizmetleri |
| Windows 10 ve 11 (x64, ARM) | Bilgisayara inen modeller |
| Linux (x86_64) | Bilgisayara inen modeller |

## Depoda ne var?

- `yama/`: MailCraft'ın kaynağına uygulanan değişiklikler
- `cevirici/`, `dikteci/`: Mac'teki çeviri ve dikte yardımcıları
- `yerel/`: Windows ve Linux'taki yardımcılar
- `derle.sh`: Mac sürümünü derler
- `paket/`: kurulum dosyaları ve güncellemelerin imzasını denetleyen açık anahtar
- `yayinla.sh`: sürümü imzalar ve yayımlar
- `PROJE.md`: proje notları ve kaynaktan kurma

## Lisans

MailCraft [MIT](https://github.com/ZIDAN44/mailcraft/blob/main/LICENSE-MIT) ya da
[Apache-2.0](https://github.com/ZIDAN44/mailcraft/blob/main/LICENSE-APACHE) lisanslıdır:
Copyright (c) 2026 Zinadin Zidan and the MailCraft contributors. Eklemelerimiz de aynı iki
lisansla sunulur.
