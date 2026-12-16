//! mailcraft-modeller: yerel modelleri indirir. Argüman: `ceviri` ya da `dikte`.
//! stdin kapanınca durur; inen kısım durur, sonraki sefer oradan sürer.
//! stdout'a satır satır JSON: `{"done":bayt,"total":bayt}`, sonunda `{"ready":true}` ya da
//! `{"error":"network"|"space"|"failed"}`.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::Path;
use std::time::{Duration, Instant};

use mailcraft_yerel_ortak::{CEVIRI, DIKTE, Dosya, klasor};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[derive(Debug, PartialEq, Eq)]
enum Hata {
    Ag,
    Yer,
    Baska,
}

fn yaz(v: &Value) {
    let mut cikis = std::io::stdout().lock();
    let _ = writeln!(cikis, "{v}");
    let _ = cikis.flush();
}

fn main() {
    let dosyalar = match std::env::args().nth(1).as_deref() {
        Some("ceviri") => CEVIRI,
        Some("dikte") => DIKTE,
        _ => return yaz(&json!({ "error": "failed" })),
    };
    // MailCraft durdurunca ya da kapanınca: yarım dosya olduğu gibi kalır.
    std::thread::spawn(|| {
        let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
        std::process::exit(0);
    });
    let mut son: Option<Instant> = None;
    let sonuc = klasor().ok_or(Hata::Baska).and_then(|k| {
        hepsi(&k, dosyalar, &mut |inen, toplam| {
            if son.is_none_or(|s| s.elapsed() >= Duration::from_millis(250)) {
                son = Some(Instant::now());
                yaz(&json!({ "done": inen, "total": toplam }));
            }
        })
    });
    yaz(&match sonuc {
        Ok(()) => json!({ "ready": true }),
        Err(Hata::Ag) => json!({ "error": "network" }),
        Err(Hata::Yer) => json!({ "error": "space" }),
        Err(Hata::Baska) => json!({ "error": "failed" }),
    });
}

/// Bağlantı koptuğunda, hiç ilerlemeden üst üste en çok bu kadar yeniden denenir; arada beklenir.
const DENEME: u32 = 5;
const ARA: Duration = Duration::from_secs(3);

/// Koptukça `dene`r; `dene` bir şey indirebildiyse bunu bildirir, sayaç baştan başlar.
fn israrla(deneme: u32, ara: Duration, dene: &mut dyn FnMut(&mut bool) -> Result<(), Hata>) -> Result<(), Hata> {
    let mut kalan = deneme;
    loop {
        let mut ilerledi = false;
        match dene(&mut ilerledi) {
            Err(Hata::Ag) if ilerledi => kalan = deneme,
            Err(Hata::Ag) if kalan > 0 => kalan -= 1,
            sonuc => return sonuc,
        }
        std::thread::sleep(ara);
    }
}

fn hepsi(klasor: &Path, dosyalar: &[Dosya], ilerle: &mut dyn FnMut(u64, u64)) -> Result<(), Hata> {
    std::fs::create_dir_all(klasor).map_err(disk)?;
    let toplam = dosyalar.iter().map(|d| d.boy).sum();
    let mut once = 0;
    for d in dosyalar {
        ilerle(once, toplam);
        israrla(DENEME, ARA, &mut |ilerledi| {
            bir(klasor, d, &mut |n| {
                *ilerledi = true;
                ilerle(once + n, toplam);
            })
        })?;
        once += d.boy;
    }
    Ok(())
}

fn disk(e: std::io::Error) -> Hata {
    if matches!(e.kind(), ErrorKind::StorageFull | ErrorKind::QuotaExceeded) {
        Hata::Yer
    } else {
        Hata::Baska
    }
}

/// `d` yerindeyse dokunmaz; değilse `.yarim` dosyasını kaldığı yerden tamamlar, doğrular ve adını
/// verir.
fn bir(klasor: &Path, d: &Dosya, ilerle: &mut dyn FnMut(u64)) -> Result<(), Hata> {
    let (yol, yarim) = (klasor.join(d.ad), klasor.join(format!("{}.yarim", d.ad)));
    if yol.metadata().is_ok_and(|m| m.len() == d.boy) {
        return Ok(());
    }
    let mut var = yarim.metadata().map_or(0, |m| m.len());
    if var > d.boy {
        std::fs::remove_file(&yarim).map_err(disk)?;
        var = 0;
    }
    if var < d.boy {
        getir(&yarim, d, var, ilerle)?;
    }
    if ozet(&yarim).map_err(disk)? != d.sha256 {
        // Bozuk: bir sonraki deneme baştan başlasın.
        std::fs::remove_file(&yarim).map_err(disk)?;
        return Err(Hata::Baska);
    }
    std::fs::rename(&yarim, &yol).map_err(disk)
}

fn getir(yarim: &Path, d: &Dosya, var: u64, ilerle: &mut dyn FnMut(u64)) -> Result<(), Hata> {
    let ayar = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(30)))
        .timeout_recv_response(Some(Duration::from_secs(60)))
        .build();
    let mut istek = ureq::Agent::new_with_config(ayar).get(d.adres);
    if var > 0 {
        istek = istek.header("Range", format!("bytes={var}-"));
    }
    let cevap = istek.call().map_err(|_| Hata::Ag)?;
    // Sunucu kaldığı yerden vermediyse baştan yazılır.
    let mut inen = if cevap.status().as_u16() == 206 { var } else { 0 };
    let mut f = OpenOptions::new()
        .create(true)
        .write(true)
        .append(inen > 0)
        .truncate(inen == 0)
        .open(yarim)
        .map_err(disk)?;
    // Beklenenden uzunu okunmaz.
    let mut gelen = cevap.into_body().into_reader().take(d.boy.saturating_sub(inen));
    let mut tampon = vec![0; 256 * 1024];
    while inen < d.boy {
        match gelen.read(&mut tampon) {
            Ok(0) => return Err(Hata::Ag),
            Ok(n) => {
                f.write_all(tampon.get(..n).unwrap_or_default()).map_err(disk)?;
                inen += n as u64;
                ilerle(inen);
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return Err(Hata::Ag),
        }
    }
    f.sync_all().map_err(disk)
}

fn ozet(yol: &Path) -> std::io::Result<String> {
    let (mut f, mut h, mut tampon) = (File::open(yol)?, Sha256::new(), vec![0; 1024 * 1024]);
    loop {
        match f.read(&mut tampon)? {
            0 => return Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect()),
            n => h.update(tampon.get(..n).unwrap_or_default()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::path::PathBuf;

    use super::*;

    const METIN: &[u8] = b"0123456789abcdef";
    const OZET: &str = "9f9f5111f7b27a781f1f1ddde5ebc2dd2b796bfc7365c9c28b548e564176929f";

    fn klasor(ad: &str) -> PathBuf {
        let k = std::env::temp_dir().join(format!("mailcraft-indir-{ad}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&k);
        std::fs::create_dir_all(&k).unwrap();
        k
    }

    /// Bir istek karşılayan sunucu; `surdurur`: `Range`e uyar, `ver`: en çok bu kadar bayt yollar.
    fn sunucu(surdurur: bool, ver: usize) -> &'static str {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let adres = format!("http://{}/m", l.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut bas = 0;
            for satir in BufReader::new(s.try_clone().unwrap()).lines().map_while(Result::ok) {
                if satir.is_empty() {
                    break;
                }
                if let Some(r) = satir.to_lowercase().strip_prefix("range: bytes=") {
                    bas = r.trim_end_matches('-').parse().unwrap();
                }
            }
            let (durum, govde) = if surdurur && bas > 0 {
                ("206 Partial Content", &METIN[bas..])
            } else {
                ("200 OK", METIN)
            };
            let _ = write!(
                s,
                "HTTP/1.1 {durum}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                govde.len()
            );
            let _ = s.write_all(&govde[..govde.len().min(ver)]);
        });
        adres.leak()
    }

    fn dosya(adres: &'static str, sha256: &'static str) -> Dosya {
        Dosya {
            ad: "m",
            adres,
            boy: METIN.len() as u64,
            sha256,
        }
    }

    #[test]
    fn yarida_kalan_kaldigi_yerden_surer() {
        let k = klasor("yarim");
        assert_eq!(bir(&k, &dosya(sunucu(true, 6), OZET), &mut |_| {}), Err(Hata::Ag), "bağlantı koptu");
        assert_eq!(std::fs::read(k.join("m.yarim")).unwrap(), &METIN[..6]);
        assert!(!k.join("m").exists(), "yarım dosya model sayılmaz");
        let mut ilk = None;
        assert_eq!(bir(&k, &dosya(sunucu(true, 99), OZET), &mut |n| _ = ilk.get_or_insert(n)), Ok(()));
        assert!(ilk > Some(6));
        assert_eq!(std::fs::read(k.join("m")).unwrap(), METIN);
        // Yerindeyse ağa çıkılmaz.
        assert_eq!(bir(&k, &dosya("http://127.0.0.1:1/", OZET), &mut |_| {}), Ok(()));
        std::fs::remove_dir_all(k).unwrap();
    }

    #[test]
    fn kopunca_yeniden_denenir() {
        let mut sonuclar = vec![
            (false, Ok(())),
            (false, Err(Hata::Ag)),
            (true, Err(Hata::Ag)),
            (false, Err(Hata::Ag)),
        ];
        let mut dene = |ilerledi: &mut bool| {
            let (i, s) = sonuclar.pop().unwrap();
            *ilerledi = i;
            s
        };
        assert_eq!(israrla(1, Duration::ZERO, &mut dene), Ok(()), "ilerleyince sayaç baştan başlar");
        let mut kac = 0;
        let mut hep = |_: &mut bool| {
            kac += 1;
            Err(Hata::Ag)
        };
        assert_eq!(israrla(2, Duration::ZERO, &mut hep), Err(Hata::Ag));
        assert_eq!(kac, 3);
        // Ağla ilgisi olmayan hata yinelenmez.
        assert_eq!(israrla(2, Duration::ZERO, &mut |_| Err(Hata::Yer)), Err(Hata::Yer));
    }

    #[test]
    fn surdurmeyen_sunucudan_bastan_iner() {
        let k = klasor("bastan");
        std::fs::write(k.join("m.yarim"), b"xxxx").unwrap();
        assert_eq!(bir(&k, &dosya(sunucu(false, 99), OZET), &mut |_| {}), Ok(()));
        assert_eq!(std::fs::read(k.join("m")).unwrap(), METIN);
        std::fs::remove_dir_all(k).unwrap();
    }

    #[test]
    fn ozeti_tutmayan_kullanilmaz() {
        let k = klasor("bozuk");
        assert_eq!(bir(&k, &dosya(sunucu(true, 99), "00"), &mut |_| {}), Err(Hata::Baska));
        assert!(!k.join("m").exists() && !k.join("m.yarim").exists());
        std::fs::remove_dir_all(k).unwrap();
    }
}
