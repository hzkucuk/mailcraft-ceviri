# MailCraft Çeviri

MailCraft'ta açık olan postayı yerinde Türkçeye çevirme: "Çevir" denince Türkçesi postanın üstüne yazılır, orijinali altta kalır.

- Başlangıç: 15 Aralık 2026
- Bitiş: en geç 17 Aralık 2026

## Bulgular (15 Aralık 2026, MailCraft 0.45.0)

- Belgelerde eklenti (plugin/add-in) sistemi geçmiyor; kod MailCraft'ın içine takılamaz.
- Resmi yol: `mailcraft-cli mcp` ya da yerel denetim kanalı (docs/mcp.md).
  - `inspect`: pencerede hangi postanın açık olduğunu söyler.
  - `read_message` (`key`): postanın metnini verir (HTML düz metne çevrilir), postayı okundu yapmaz.
  - Kanal bilgisi veri klasöründeki `agent-connection.json` dosyasında: port ve belirteç dosyasının yolu.
- Önkoşul: File > Options > AI agents > "Let AI agents use MailCraft" açık olmalı. Yalnızca okuma yeter, komut çalıştırma izni gerekmez.
- Hazır komutlarda (416 komut) gelen postanın gövdesini değiştiren ya da çeviri ekleyen bir komut yok; `compose.update` yalnızca yazılan postayı değiştirir. Yerinde çeviri için MailCraft kaynağı (Rust, Apache-2.0/MIT) değiştirilmeli. Her sürümde yeniden uyarlama ister.
- Yer: `crates/ui-egui/src/reading.rs`, `message_text` / `message_body` (v0.45.0). Çeviri, gövdenin hemen üstünde çizilebilir.

## Kararlar (kullanıcı, 15 Aralık 2026)

- Ayrı pencere YOK.
- Çeviri postanın içinde üstte, orijinal metin altta.
- MailCraft'taki yapay zeka izni açık (kullanıcı bildirdi); kaynak değişikliği yolunda gerekmiyor.

- Motor: Mac'in kendi çevirisi; posta bilgisayardan çıkmaz. Dil otomatik algılanır.
- Ayrı kopya olarak yapıldı. Kullanıcı beğendi: kopya Uygulamalar'a kondu, eski MailCraft `yedek/` klasörüne taşındı, Dock simgesi değiştirildi (15 Aralık 2026).

## Yapılan (15 Aralık 2026)

- `cikti/MailCraft Çeviri.app`: "Çevir" düğmeli 0.45.0 kopyası. Çeviri yalnızca ekranda; posta, veri dosyası ve sunucu değişmez.
- `kaynak/`: MailCraft 0.45.0 kaynağı + değişiklik (dal: `yerinde-ceviri`, yalnız yerelde; depoya girmez). `yama/cevir-0.45.0.patch`: aynı değişiklik yama olarak.
- `cevirici/main.swift`: dili algılayıp Türkçeye çeviren küçük yardımcı (uygulamanın içine konur).
- `derle.sh`: hepsini derleyip uygulamayı `cikti/` içine koyar.
- Örnek posta kutusunda düz posta ve tablolu HTML bülten denendi. Gerçek hesaplarla denenmedi.
- Bilinen: `ctrl_a_takes_a_plain_message_whole_in_either_direction` testi tam turda kalıyor; değişikliksiz 0.45.0'da da kalıyor.
- Sınırlar: cümle içindeki kalın yazı, renk ve bağlantılar çeviride düzleşir (aslı altta); konu satırı çevrilmez.

## Dikte düğmesi (16 Aralık 2026, kullanıcı istedi)

- Posta yazma ekranında, yazı alanının sağ üst köşesinde mikrofon simgesi (kullanıcı orada istedi). Basınca simge yanıp söner, yazı alanında hiçbir şey kaymaz (kullanıcı istedi); sözler konuştukça imlecin olduğu yere yazılır (`rich_edit/dictated.rs`), tek geri alma adımıdır; Enter ya da düğmeye yeniden basmak bitirir (Enter o sırada satır atlamaz). Metnin sağ tık menüsünde de "Dikte et" var, tıklanan yerden yazar. 60 saniye söz duyulmazsa kendi kapanır.
- `dikteci/main.swift`: Mac'in kendi diktesi (DictationTranscriber), cihaz üzerinde; ses dışarı çıkmaz, dosyaya yazılmaz. Dil: MailCraft arayüzünün dili.
- Noktalama konuşurken, kendiliğinden konur (kullanıcı istedi, 16 Aralık): `dikteci/noktalama.swift`, Mac'in kendi dil modeli (FoundationModels), cihaz üzerinde, yalnız Türkçede. Modelden yalnızca noktalama ve büyük harf alınır, kelimeler hep söylenenlerdir. Model yoksa basit kurallar.
- "virgül", "nokta", "yeni satır", "ünlem işareti" diye söylemek de çalışır; sonu noktalı söylenen satıra model dokunmaz.
- Emoji (kullanıcı istedi, 16 Aralık): mikrofonun altında gülen yüz düğmesi, 120 emojilik liste, imlecin yerine girer. Dikte ederken "kalp emojisi", "kamyon emojisi" gibi söylenince de yazılır (liste `noktalama.swift` sonunda).
- Emojiler programın her yerinde Mac'in kendi renkli emojileriyle çizilir (`platform/color_emoji.rs`, core-text); önceden siyah beyazdı. Yama `Cargo.toml` ve `Cargo.lock`'u da değiştirir.
- `./derle.sh <klasör>`: başka klasöre derler; hedefteki kopya açıksa betik durur.
- Kullanıcı denedi ve onayladı; 16 Aralık 2026'da `/Applications/MailCraft Çeviri.app` bu sürümle değiştirildi. Önceki kopya: `yedek/MailCraft Çeviri (dikteden önce).app`. Aynı yapı `cikti/yeni/` içinde. Dock simgesi de Uygulamalar'dakine bağlandı (önceki ayar: `yedek/dock-16-aralik.plist`).

## Depodan yeniden kurmak

`kaynak/`, `cikti/` ve `yedek/` depoda yok. Kaynağı getirip yamayı uygula:

```bash
git clone --branch v0.45.0 https://github.com/ZIDAN44/mailcraft.git kaynak
(cd kaynak && git apply ../yama/cevir-0.45.0.patch)
./derle.sh
```

macOS 26 ya da yenisi, Xcode ve Rust gerekir.

## Yeni sürüm çıkınca

Yeni etiketin kaynağını `kaynak/` yerine al, yamayı `git apply` ile uygula, `./derle.sh` çalıştır, `cikti/` içindeki uygulamayı Uygulamalar'a kopyala.

## Eskisine dönmek

MailCraft Çeviri'yi kapat, `yedek/MailCraft.app`'i Uygulamalar'a geri taşı. İkisi aynı posta verisini kullanır. Dock'un önceki ayarı: `yedek/dock-onceki.plist`.
