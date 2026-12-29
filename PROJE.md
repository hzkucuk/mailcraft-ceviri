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

- `cikti/MailCraft Çeviri.app`: "Çevir" düğmeli kopya. Çeviri yalnızca ekranda; posta, veri dosyası ve sunucu değişmez.
- `kaynak/`: MailCraft 0.46.0 kaynağı + değişiklik (dal: `ceviri-0.46`, yalnız yerelde; depoya girmez). `yama/cevir-0.46.0.patch`: aynı değişiklik yama olarak.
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
git clone --branch v0.46.0 https://github.com/ZIDAN44/mailcraft.git kaynak
(cd kaynak && git apply ../yama/cevir-0.46.0.patch)
./derle.sh
```

macOS 26 ya da yenisi, Xcode ve Rust gerekir.

## Yeni sürüm çıkınca

Yeni etiketin kaynağını `kaynak/` yerine al, yamayı `git apply` ile uygula, `./derle.sh` çalıştır, `cikti/` içindeki uygulamayı Uygulamalar'a kopyala.

## Eskisine dönmek

MailCraft Çeviri'yi kapat, `yedek/MailCraft.app`'i Uygulamalar'a geri taşı. İkisi aynı posta verisini kullanır. Dock'un önceki ayarı: `yedek/dock-onceki.plist`.

## Windows ve Linux (16 Aralık 2026, kullanıcı istedi)

- Başlangıç: 16 Aralık 2026. Bitiş: en geç 18 Aralık 2026.
- Kararlar (kullanıcı): sürümler herkese açık depoda; MailCraft'a açık atıf; MailCraft'ın simgesi değişmez, asıl projeye bir şey gönderilmez; model 1–2 GB olabilir; resimli kullanım belgesi yazılacak.
- `yerel/`: üç yardımcı, Mac'tekilerle aynı JSON biçimiyle konuşur. `mailcraft-ceviri` (llama.cpp + Hy-MT3-1.8B Q8, 1,9 GB), `mailcraft-dikte` (canlı yazı Nemotron 3.5, kesin yazı Whisper large-v3-turbo; 1,26 GB), `mailcraft-modeller` (indirir, kaldığı yerden sürer, SHA-256 ile doğrular). Modellerin yeri: Windows'ta `%LOCALAPPDATA%\mailcraft-ceviri\modeller`, Linux'ta `~/.local/share/mailcraft-ceviri/modeller`.
- Model yoksa program boyutunu söyleyip "İndir" düğmesi gösterir; istenmeden bir şey inmez. Mac'te bu düğme yoktur, sistemin kendi çevirisi ve diktesi kullanılır.
- Çeviri seçimi (15 uydurma metin): Hy-MT3 Q8'de gün, tutar ve olumsuzluklar doğru çıktı; arada yazım kusuru görüldü ("araabilir"). Elenenler: Hy-MT2 ve Hy-MT3 Q4 (anlam hatası), TranslateGemma 4B (gün ve anlam hatası), Gemma 4 E2B (gün hatası, bir metinde döngü), Hy-MT3 7B (doğru ama 3–4 kat yavaş, 5,1 GB).
- Dikte ölçümü (20 gerçek FLEURS kaydı): kelime hatası Nemotron'da %19, Whisper'da %12.

## 0.46.0 ve otomatik güncelleme (17 Aralık 2026, kullanıcı istedi)

- MailCraft 0.46.0 beş güvenlik açığını kapatıyor; eklemeler onun üstüne taşındı. Renkli emoji artık MailCraft'ın kendisinde, bizim `color_emoji.rs` çıkarıldı.
- Otomatik güncelleme MailCraft'ın kendi güncelleyicisiyle: `MAILCRAFT_REPO`, `MAILCRAFT_UPDATE_CHANNEL=stable` ve `MAILCRAFT_UPDATE_PUBKEY` ile derlenir, yalnız bizim anahtarımızla imzalanan sürümü kurar.
- Açık anahtar `paket/guncelleme.pub`. Gizlisi yalnız geliştiricinin bilgisayarında (`~/.mailcraft-ceviri/guncelleme.key`), depoya ve GitHub'a konmaz; minisign 2 ile `-G -E -W` (Ed25519; programın okuduğu biçim).
- Yayımlama: GitHub'da "Derle", Mac'te `./derle.sh` ve `paket/mac/paketle.sh`, sonra `./yayinla.sh <sürüm> <klasör> <not.md> <Derle çalışmasının numarası>` (büyük dosyalar GitHub'ın içinden aktarılır).
- Word/Excel'den dosya gönderme (0.46'nın Windows DLL'i) bizim kurulumda yok.
- 0.46.1 (17 Aralık 2026): Microsoft ile giriş. Uygulama numarası `paket/microsoft-uygulama.txt` (gizli değil), kaydı geliştiricinin kendi Microsoft hesabında: "MailCraft için Çeviri ve Dikte", gizli anahtarı yok. Dönüş adresleri `http://localhost`, `http://127.0.0.1`, `http://127.0.0.1/`.
- Bizim sürüm numaramız yamanın içindeki `Cargo.toml`'dadır; yamanın adı dayandığı MailCraft sürümüdür.

## Takvim (22 Aralık 2026, kullanıcı istedi)

- 2 haftalık görünüm (`CalMode::TwoWeeks`): aylık görünümün çizimiyle iki satır; oklar 14 gün gider.
- Kaydı soldaki küçük takvimin gününe sürükleyip bırakma (`panes/calendar/moving.rs`, `onto_small_month`); saati korunur. Başkasının toplantıları sürüklenmez.
- Görevler de küçük takvime bırakılır (0.46.3): son tarih, başlangıç ve hatırlatma birlikte kayar (`task_moved`, `task.update` ile); büyük takvimde başka güne bırakılınca yerinde kalır.
- Haftalık görünüm 13 gün (0.46.4): önceki cumadan sonraki çarşambaya (`WEEK_MARGIN`, `week_margin()`); takvimler yan yanayken 7 gün. Yazdırma ve boş saat arama yalnız asıl haftayı kullanır (`cal_days_proper()`).
- Yeni etkinlik ve yeni görev pencereleri imleç başlıktayken açılır (0.46.5): `EventForm` ve `TaskForm` içinde `focus_title`, yalnız bir kez.
- Kayda sağ tık menüsü (0.46.8, kullanıcı istedi): Düzenle, Şu tarihe taşı, Şu tarihe kopyala, Sil; bütün görünümlerde ve görevlerde (`panes/calendar/menu.rs`, pencereleri `dialogs/pim_dialogs/entry.rs`). Silme geri alınmadığı için sorar. Tekrarlayan kayıtta taşıma ve kopyalama yalnız o güne uygulanır, silmede tek gün ya da seri seçilir. Kopyaya kimse davet edilmez. Başkasının toplantısı taşınmaz; salt okunur takvimdeki kayıt yalnız açılır ve kopyalanır.
- Sürümler: 0.46.2, 0.46.3, 0.46.4. 0.46.5 ayrıca yayımlanmadı, 0.46.6'nın içinde.

## Kaydırma (28 Aralık 2026, kullanıcı istedi)

- Kaydırma çubukları hep geniş ve belirgin (`look/theme.rs`, `BAR_ROOM`); yalnız düğme şeridininki ince. Çubuk kendi yerinde durur, yazının üstüne binmez.
- Gönder/Al ve "Klasörü güncelle" posta listesini en üste alır (`list_to_top`); okunan posta açık kalır.

## Klasörde dosya saklama (28 Aralık 2026, kullanıcı istedi)

- Posta klasörüne bırakılan ya da yapıştırılan dosya ve klasörler iletiye dönüşmez, sunucuya gitmez: hesabın `.mailcraft` veri dosyasında durur (`crates/store/src/kept_files.rs`; liste `files.json`, içerik `files/<no>/<parça>`). Boyut sınırı yok. `.eml` ve `.msg` eskisi gibi ileti olarak girer.
- Sol ağaçta klasörün altında görünür (`panes/nav/kept.rs`, `app/files/kept.rs`): açma (salt okunur kopya), kopyalama, sürükleme (başka klasöre, yazılan iletiye, pencere dışına), silme (sorar, geri alınmaz).
- Posta klasörü yeniden adlandırılınca dosyalar da gider; klasör silinirse dosyalar hesabın altında eski adıyla görünmeye devam eder.
- Yalnız çevrimiçi kullanılan hesap dosya almaz: kapanınca kaybolurdu.
- Posta listesinde de görünür (0.46.9, 29 Aralık 2026, kullanıcı istedi): postaların üstünde, katlanan "Dosyalar" başlığıyla (`Listed`, `panes/nav/kept.rs`; `panes/list.rs`). Aramada, süzgeçte ve birleşik gelen kutusunda görünmez.
- Tek tık okuma alanında önizler (0.46.9, kullanıcı istedi): `reading/attachments/kept.rs`, eklerin önizlemesiyle aynı çizim; en çok 40 MB. Posta seçimini kaldırır ki "Sil" görünmeyen bir postayı silmesin. UTF-8 olmayan metin Windows-1254 sayılır.

## Durum: rafta (29 Aralık 2026)

- Son sürüm: v0.46.9 (Windows x64 ve ARM, Mac, Linux). Yalnız bir sorun çıkarsa ya da kullanıcı isterse dokunulur.
- Denendi: 0.46.0'dan 0.46.1'e kendiliğinden güncelleme (Mac; Windows ARM, taşınabilir kopya), Windows'ta hazır ses kaydıyla dikte, Mac'te Hotmail girişi.
- Denenmedi: Windows'ta gerçek mikrofonla dikte; `.msi` ve Linux paketlerinin kendiliğinden güncellenmesi; x64 Windows sürümü gerçek bilgisayarda.
- Eklemelerimizin simgesi: `belge/resimler/simge.svg` (README ve belgede). Programın Hakkında sayfasında yok; sonraki sürüm çıkarsa eklenebilir.
