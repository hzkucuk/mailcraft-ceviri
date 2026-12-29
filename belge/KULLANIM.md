<img src="resimler/simge.svg" width="72" alt="MailCraft Çeviri'nin simgesi: turuncu konuşma balonunda Ç harfi">

# MailCraft Çeviri nasıl kullanılır?

MailCraft Çeviri bir e-posta programıdır. Yabancı dildeki postayı Türkçeye çevirir, söylediğinizi
yazıya döker. İkisi de kendi bilgisayarınızda yapılır: postanız ve sesiniz çeviri ya da dikte için
internete gönderilmez.

Bu, [MailCraft](https://github.com/ZIDAN44/mailcraft)'ın resmî sürümü değildir. Posta programını
Zinadin Zidan ve MailCraft'a katkıda bulunanlar yazdı; biz çeviriyi, dikteyi ve emoji listesini
ekledik.

1. [Bilgisayarınız uygun mu?](#1-bilgisayarınız-uygun-mu)
2. [Dosyayı indirin](#2-dosyayı-indirin)
3. [Kurun](#3-kurun)
4. [E-posta hesabınızı ekleyin](#4-e-posta-hesabınızı-ekleyin)
5. [Bir postayı çevirin](#5-bir-postayı-çevirin)
6. [Konuşarak yazın](#6-konuşarak-yazın)
7. [Emoji ekleyin](#7-emoji-ekleyin)
8. [Takvimi kullanın](#8-takvimi-kullanın)
9. [Klasörde dosya saklayın](#9-klasörde-dosya-saklayın)
10. [Güncelleyin](#10-güncelleyin)
11. [Bir sorun mu var?](#11-bir-sorun-mu-var)

## 1. Bilgisayarınız uygun mu?

| Sistem | Gereken |
|---|---|
| Windows | Windows 10 ya da 11 |
| Mac | Apple silicon işlemci (M1 ve sonrası), macOS 26 ya da yenisi |
| Linux | 64 bit Intel ya da AMD işlemci |

Windows ve Linux'ta çeviri ile dikte, ilk kullanımda birer dil modeli indirir. Diskte çeviri için
yaklaşık 1,9 GB, dikte için yaklaşık 1,3 GB boş yer olmalı. Mac'te bunlar gerekmez; Mac'in kendi
çevirisi ve diktesi kullanılır.

## 2. Dosyayı indirin

[Sürümler sayfasını](../../../releases/latest) açın ve sisteminize uyan dosyayı indirin:

| Sisteminiz | Dosya adının sonu |
|---|---|
| Windows, çoğu bilgisayar | `windows-x64.msi` |
| Windows, ARM işlemcili (Snapdragon) | `windows-arm64.msi` |
| Mac | `macos-arm64.dmg` |
| Ubuntu, Debian, Mint | `linux-x86_64.deb` |
| Fedora, openSUSE | `linux-x86_64.rpm` |
| Başka bir Linux | `linux-x86_64.AppImage` |

Windows'ta işlemcinizi bilmiyorsanız **Ayarlar › Sistem › Hakkında** sayfasında **Sistem türü**
satırına bakın. "ARM tabanlı" yazıyorsa `arm64` dosyasını indirin; `x64` dosyası orada çok yavaş
çalışır.

## 3. Kurun

### Windows

1. İndirdiğiniz `.msi` dosyasına çift tıklayın.
2. Windows mavi bir pencerede "Windows bilgisayarınızı korudu" derse **Ek bilgi**'ye, sonra
   **Yine de çalıştır**'a basın. Bu uyarı, dosyada ücretli bir yayıncı imzası olmadığı için çıkar.
   Dosyayı yalnızca yukarıdaki sayfadan indirdiyseniz devam edin.
3. **Kur**'a basın. Windows yönetici izni ister, onaylayın.
4. **Bitir**'e basın. Programı sonra Başlat menüsünden, **MailCraft Çeviri** adıyla açarsınız.

![Kurulum penceresi: Kur ve Vazgeç düğmeleri](resimler/windows-kurulum.png)

Kurmadan kullanmak isterseniz adı `portable.zip` ile biten dosyayı indirip bir klasöre açın,
içindeki `mailcraft.exe` dosyasını çalıştırın. Bu kopya her açılışta parolanızı sorar; sorduğu
pencerede hatırlamasını da isteyebilirsiniz.

### Mac

1. İndirdiğiniz `.dmg` dosyasına çift tıklayın, açılan pencerede **MailCraft Çeviri**'yi yanındaki
   **Applications** klasörünün üstüne sürükleyin.
2. Açın. Mac, uygulamayı doğrulayamadığını söylerse pencereyi kapatın.
3. **Sistem Ayarları › Gizlilik ve Güvenlik** sayfasının altında **Yine de Aç**'a basın. Bu, yalnızca
   ilk açılışta gerekir.

### Linux

Ubuntu, Debian ve Mint'te, dosyanın indiği klasörde:

```bash
sudo apt install ./MailCraft-Ceviri-*-linux-x86_64.deb
```

Fedora'da:

```bash
sudo dnf install ./MailCraft-Ceviri-*-linux-x86_64.rpm
```

AppImage kurulmaz. Çalıştırma izni verip açın:

```bash
chmod +x MailCraft-Ceviri-*-linux-x86_64.AppImage
./MailCraft-Ceviri-*-linux-x86_64.AppImage
```

## 4. E-posta hesabınızı ekleyin

1. **Dosya**'ya, sonra **Hesap ekle…**'ye basın. Henüz hesap yoksa açılıştaki karşılama sayfasından da
   ekleyebilirsiniz.
2. E-posta adresinizi, adınızı ve parolanızı yazın. Adınız, gönderdiğiniz postalarda görünür.
3. **Bağlan**'a basın. Program posta hizmetinizin sunucu ayarlarını kendisi arar; bulamazsa
   **Sunucu ayarları** bölümünü hizmetinizin verdiği bilgilerle doldurun.

![E-posta adresi, ad ve parola alanlarıyla hesap ekleme penceresi](resimler/hesap-ekle.png)

**Gmail:** Google, posta programlarında her zamanki parolanızı kabul etmez. Önce Google hesabınızda
2 Adımlı Doğrulama'yı açın, sonra <https://myaccount.google.com/apppasswords> adresinde bir uygulama
şifresi oluşturun. Parola yerine onu yazın.

**Outlook.com, Hotmail, Live ve Microsoft 365:** Adresinizi yazın ve **Microsoft ile oturum aç**'a
basın. Tarayıcıda Microsoft'un kendi sayfası açılır; parolanızı oraya yazın. İzin isteyen uygulamanın adı
**MailCraft için Çeviri ve Dikte**'dir; kabul edip programa dönün. İş ya da okul hesabınızda yönetici onayı
istenirse kurumunuzun izin vermesi gerekir. Bunun için 0.46.1 ya da daha yenisi gerekir.

Parolanız bilgisayarınızın kendi parola kasasında tutulur ve yalnızca posta sunucunuza gönderilir.

## 5. Bir postayı çevirin

1. Yabancı dildeki postayı açın.
2. Postanın üstündeki **Çevir**'e basın.
3. Windows ya da Linux'ta ilk kez çeviriyorsanız program dil modelini indirmeniz gerektiğini söyler.
   **İndir**'e basın. Yaklaşık 1,9 GB'tır ve bir kez iner; bağlantı kesilirse kaldığı yerden sürer.

Çeviri sürerken **Çevriliyor…** yazar:

![Açık bir postanın üstünde "Çevriliyor…" yazısı](resimler/cevriliyor.png)

Bitince Türkçesi üstte, aslı **Orijinal ileti** başlığıyla altta görünür:

![Üstte postanın Türkçesi, altta İngilizce aslı](resimler/ceviri.png)

Kapatmak için **Çeviriyi gizle**'ye basın. Çeviri yalnızca ekranınızdadır; postanın kendisi
değişmez.

Windows ve Linux'ta sıradan bir iletinin çevirisi yarım dakika kadar, yavaş bir bilgisayarda bir
dakikadan uzun sürebilir.

> Çeviriyi bir makine yapar ve yanılabilir. Tarih, tutar ya da sözleşme gibi önemli bilgileri alttaki
> asıl metinden denetleyin.

## 6. Konuşarak yazın

1. **Yeni posta**'ya basın ya da bir postayı yanıtlayın.
2. Yazının gireceği yere tıklayın.
3. Yazı alanının sağ üst köşesindeki **mikrofona** basın. Windows ya da Linux'ta ilk seferde ses
   modellerini indirmeniz istenir (yaklaşık 1,3 GB, bir kez).
4. Bilgisayar mikrofon için izin isterse verin.
5. Konuşun. Sözleriniz imlecin olduğu yere yazılır, noktalama kendiliğinden konur.
6. Bitirmek için **Enter**'a ya da yeniden mikrofona basın. Son sözlerin yazılması biraz sürebilir.

![Dikte sürerken mikrofon renkli, sözler kabaca yazılıyor](resimler/dikte.png)

Windows ve Linux'ta konuşurken çıkan yazı kabadır, yanlışlar içerir. Cümle bitince program onu yeniden dinleyip
düzeltir:

![Aynı metin düzelmiş ve noktalanmış hâliyle](resimler/dikte-bitti.png)

Bu düzeltme yavaş bir bilgisayarda yarım dakikadan uzun sürebilir; o sırada iletiyi kapatmayın. Bir dakika
kadar hiç konuşmazsanız dikte kendiliğinden kapanır. Beğenmediğiniz dikteyi **Ctrl+Z** ile (Mac'te
**⌘Z**) tek adımda geri alabilirsiniz.

## 7. Emoji ekleyin

Mikrofonun altındaki gülen yüze basın ve listeden seçin. Emoji, imlecin olduğu yere girer.

![Gülen yüze basınca açılan emoji listesi](resimler/emoji.png)

## 8. Takvimi kullanın

- **Hafta** görünümü 13 gün gösterir: pazartesiden önceki cuma, cumartesi ve pazarla başlar, sonraki haftanın çarşambasında biter. Oklar yine birer hafta ilerler. Birden çok takvimi yan yana açtığınızda yalnız haftanın yedi günü görünür.
- Yeni etkinlik ya da yeni görev penceresi açılınca imleç başlıktadır, doğrudan yazmaya başlayın.
- **2 hafta** düğmesi, içinde bulunduğunuz haftayla sonrakini alt alta gösterir. Oklar ikişer hafta ilerler.
- Bir kaydı başka güne almak için tutup soldaki küçük takvimde o günün üstüne bırakın. Saati değişmez. Vazgeçmek için bırakmadan **Esc**'ye basın.
- Başka bir aya taşıyacaksanız önce küçük takvimin okuyla o aya geçin.
- Takvimde görünen bir görevi de böyle taşıyabilirsiniz: son tarihi bıraktığınız gün olur, başlangıcı ve hatırlatması da aynı gün sayısı kadar kayar. Görevler yalnız küçük takvime bırakılır.
- Bir kayda ya da göreve sağ tıklayınca, onu açmadan şunları yapabilirsiniz:
  - **Düzenle:** kaydın penceresini açar.
  - **Şu tarihe taşı…** ve **Şu tarihe kopyala…:** tarihi yazın ya da yanındaki takvimden seçin. Saati değişmez. Kopyaladığınız toplantıya kimse davet edilmez.
  - **Sil:** önce sorar, çünkü geri alınamaz. Tekrarlayan kayıtta yalnız o günü ya da bütün seriyi silebilirsiniz.

Başkasının düzenlediği toplantılar sürüklenmez.

![Takvimin 2 haftalık görünümü, solda küçük takvim](resimler/takvim.png)

## 9. Klasörde dosya saklayın

Bilgisayarınızdaki bir dosyayı ya da klasörü soldaki posta klasörlerinden birinin üstüne bırakın.
Dosya o klasörün altında durur; çift tıklayınca açılır, yazdığınız iletiye ya da başka bir klasöre
sürüklenir, sağ tıklayınca kopyalanır ya da silinir. Kopyala ve yapıştır da aynı işi yapar.

Klasörü açtığınızda dosyalar posta listesinin en üstünde, **Dosyalar** başlığının altında da görünür;
başlığa basınca katlanır. Dosyaya bir kez tıklayınca okuma alanında önizlenir: resim, PDF, Word, Excel,
PowerPoint ve metin dosyaları. Önizlemesi olmayanı **Aç** ile kendi programında açın.

- Arama yaparken, bir süzgeç seçiliyken ve bütün gelen kutuları birlikte açıkken listede dosyalar görünmez.
- 40 MB'tan büyük dosyalar önizlenmez.
- Dosyalar yalnız bu bilgisayarda, hesabın veri dosyasının içinde saklanır; telefonda ya da web'de görünmez.
- Açılan dosya salt okunur bir kopyadır. Değiştirirseniz başka yere kaydedip yeniden bırakın.
- Silinen dosya geri gelmez.

## 10. Güncelleyin

Program yeni sürümü kendisi arar ve arka planda indirir. Hazır olunca pencerede bir çubuk çıkar:

- **Şimdi yeniden başlat**'a basarsanız hemen kurulur.
- Beklerseniz programı kapatırken kurmayı önerir.

Windows kurulum için yönetici izni, Linux'ta `.deb` ve `.rpm` paketleri parolanızı ister. Mac'te
programın **Uygulamalar** klasöründe olması gerekir; güncellemeden sonra Mac, kayıtlı parolalar için bir
kez izin sorabilir, **Her Zaman İzin Ver**'i seçin.

Postalarınız, hesaplarınız ve ayarlarınız olduğu gibi kalır; dil modelleri yeniden inmez.

Beklemeden denetlemek için **Dosya › Hakkında** sayfasında **Güncellemeleri denetle**'ye basın:

![Dosya › Hakkında sayfasında Güncellemeleri denetle düğmesi](resimler/hakkinda.png)

Kendiliğinden güncelleme 0.46.0 ile geldi. Sizdeki daha eskiyse yeni sürümü bir kez
[2. adımdaki](#2-dosyayı-indirin) gibi kendiniz indirip kurun.

## 11. Bir sorun mu var?

| Gördüğünüz | Yapmanız gereken |
|---|---|
| "İndirme durdu" | İnternetinizi denetleyip yeniden deneyin. Kaldığı yerden sürer. |
| "Bu diskte yeterli boş alan yok" | Yer açıp yeniden deneyin. |
| "Bu ileti çevrilemedi" | **Yeniden dene**'ye basın. Bilgisayar çok doluysa önce öteki programları kapatın. |
| "MailCraft'ın mikrofonu kullanma izni yok" | Windows'ta **Ayarlar › Gizlilik ve güvenlik › Mikrofon**, Mac'te **Sistem Ayarları › Gizlilik ve Güvenlik › Mikrofon** sayfasından izin verin. |
| Dikte çok yavaş | Windows'ta ARM işlemcili bir bilgisayara `x64` dosyası kurulmuş olabilir. [2. adıma](#2-dosyayı-indirin) bakın. |

Başka bir sorun için [bu projenin sorun sayfasına](../../../issues) yazın. Postanızın içeriğini ya da
parolanızı oraya yazmayın. MailCraft'ın kendi sayfasına bildirmeyin; bu sürümü onlar hazırlamıyor.
