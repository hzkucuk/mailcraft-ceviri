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

## Asıl MailCraft'ta olmayıp bizim eklediklerimiz

| Ekleme | Ne yapar? | Sürüm |
|---|---|---|
| **Çevir** | Açık postanın Türkçesi üstte, aslı altta görünür. Dili kendisi anlar; posta değişmez. | 0.45.0 |
| **Dikte** | Mikrofona basıp konuşun; sözler imlecin yerine yazılır, noktalama kendiliğinden konur. Enter bitirir. | 0.45.0 |
| **Emoji listesi** | Posta yazarken gülen yüze basıp seçilir. | 0.45.0 |
| **Bilgisayara inen modeller** | Çeviri ve dikte Windows ve Linux'ta da bilgisayarın içinde çalışır. | 0.46.0 |
| **Takvimde 2 hafta** | İçinde bulunulan haftayla sonraki alt alta görünür. | 0.46.2 |
| **Küçük takvime sürükleme** | Takvim kaydı, soldaki küçük takvimde istenen günün üstüne bırakılarak taşınır; saati değişmez. | 0.46.2 |
| **Görevi sürükleme** | Takvimde görünen görev de küçük takvime bırakılır; son tarihi o gün olur. | 0.46.3 |
| **13 günlük hafta** | Haftalık görünüm önceki cumadan başlar, sonraki çarşambaya kadar sürer: haftanın başına ve sonuna üçer gün eklenir. | 0.46.4 |
| **İmleç başlıkta** | Yeni etkinlik ve yeni görev pencereleri imleç başlıktayken açılır; tıklamadan yazılır. | 0.46.6 |
| **Hep görünen kaydırma çubukları** | Listelerin ve bölmelerin kaydırma çubuğu fare başka yerdeyken de geniş ve belirgindir. | 0.46.6 |
| **Gönder/Al en üste döner** | Gönder/Al'a basınca posta listesi en üste, en yeni postaya döner; okunan posta açık kalır. | 0.46.6 |
| **Klasörde dosya saklama** | Bilgisayardan bir dosya ya da klasör, soldaki posta klasörünün üstüne bırakılır ve altında dosya olarak durur. Hesabın veri dosyasının içinde saklanır, sunucuya gitmez. | 0.46.7 |
| **Takvimde sağ tık menüsü** | Kaydı açmadan düzenleme, başka tarihe taşıma, başka tarihe kopyalama ve silme. Görevlerde de çalışır. | 0.46.8 |
| **Dosyalar posta listesinde** | Klasörde saklanan dosyalar, klasör açılınca postaların üstünde de listelenir. | 0.46.9 |
| **Dosya önizleme** | Saklanan dosyaya bir kez tıklanınca okuma alanında görünür: resim, PDF, Word, Excel, PowerPoint ve metin. | 0.46.9 |

Bunların dışında gördüğünüz her şey (posta, takvim, kişiler, görevler, notlar) MailCraft'ın kendisidir.
Her sürümde neyin değiştiği [sürümler sayfasında](https://github.com/hzkucuk/mailcraft-ceviri/releases) yazar.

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
