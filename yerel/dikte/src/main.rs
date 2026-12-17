//! mailcraft-dikte (Windows ve Linux): mikrofonu dinler, söyleneni bu bilgisayarda yazıya çevirir.
//! Ses bilgisayardan çıkmaz, dosyaya yazılmaz.
//!
//! Argüman: dil kodu (`tr`). stdin kapanınca durur; kalan sözü yazıp çıkar. `--dosya <ses.wav>`
//! mikrofon yerine ses dosyası okur, `canli` da eklenirse konuşma hızında (deneme için).
//! stdout'a, Mac'teki yardımcıyla aynı biçimde satır satır JSON: `{"ready":true}`,
//! `{"soon":"…"}` (değişebilir), `{"said":"…"}` (kesin), `{"error":"denied"|"missing"|"failed"}`.
//!
//! Konuşurken yazan model hızlıdır ama çok yanılır; susulunca o parçayı daha doğru olan ikinci
//! model yeniden dinler ve kesin yazıyı o verir.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

mod canli;
mod dinleyici;
mod kesin;
mod modeller;
mod ses;

use std::io::{Read, Write};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use dinleyici::{Dinleyici, Soz};
use serde_json::{Value, json};

/// Modellerin dinlediği hız.
pub const HIZ: u32 = 16_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hata {
    /// Mikrofona izin yok.
    Izin,
    /// Model bu bilgisayarda yok.
    Eksik,
    Baska,
}

/// Bir arada dinlenen en çok parça: her biri 10 milisaniye kadardır.
const BIRARADA: usize = 50;

/// Susulsa da mikrofondan ses akar: bu kadar hiç gelmezse aygıt durmuştur.
const SESSIZ_AYGIT: Duration = Duration::from_secs(10);

fn yaz(v: &Value) {
    let mut cikis = std::io::stdout().lock();
    let _ = writeln!(cikis, "{v}");
    let _ = cikis.flush();
}

fn main() {
    let arg: Vec<String> = std::env::args().skip(1).collect();
    let dil = arg.first().map_or("tr", String::as_str);
    let dosya = (arg.get(1).map(String::as_str) == Some("--dosya")).then(|| arg.get(2)).flatten();
    let canli = arg.last().map(String::as_str) == Some("canli");
    if let Err(h) = calis(dil, dosya.map(Path::new), canli) {
        yaz(&json!({ "error": match h { Hata::Izin => "denied", Hata::Eksik => "missing", Hata::Baska => "failed" } }));
    }
}

fn calis(dil: &str, dosya: Option<&Path>, canli: bool) -> Result<(), Hata> {
    let yollar = modeller::bul().ok_or(Hata::Eksik)?;
    let soyle = |s: Soz| match s {
        Soz::Simdilik(t) => yaz(&json!({ "soon": t })),
        Soz::Kesin(t) => yaz(&json!({ "said": t })),
    };
    // Önce konuşurken yazan model yüklenir: ikisi birden yüklenirse ilk söz geç yazılır.
    let hazirla = || canli::Canli::ac(&yollar, dil).map(|c| Dinleyici::yeni(c, kesin::baslat(&yollar, dil)));
    let (gonder, al) = channel::<Vec<f32>>();
    if let Some(yol) = dosya {
        let parca = HIZ as usize / 10;
        let hepsi = ses::dosyadan(yol).ok_or(Hata::Baska)?;
        let mut dinleyici = hazirla()?;
        yaz(&json!({ "ready": true }));
        for p in hepsi.chunks(parca) {
            dinleyici.duy(p, &mut |s| soyle(s));
            if canli {
                std::thread::sleep(Duration::from_millis(100));
            }
        }
        dinleyici.bitir(&mut |s| soyle(s));
        return Ok(());
    }
    let koptu = Arc::new(AtomicBool::new(false));
    let mikrofon = ses::mikrofon(gonder, koptu.clone())?;
    yaz(&json!({ "ready": true }));
    let dur = kapaninca();
    // Mikrofon açıldı: modeller yüklenirken söylenenler `al`da bekler, yüklenince yazılır.
    let mut dinleyici = hazirla()?;
    let mut ses_geldi = Instant::now();
    loop {
        if koptu.load(Ordering::SeqCst) || ses_geldi.elapsed() > SESSIZ_AYGIT {
            koptu.store(true, Ordering::SeqCst);
            break;
        }
        if !matches!(dur.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty)) || dinleyici.unutuldu() {
            break;
        }
        match al.recv_timeout(Duration::from_millis(200)) {
            Ok(mut p) => {
                // Geride kalındıysa bekleyenler bir arada dinlenir.
                p.extend(al.try_iter().take(BIRARADA).flatten());
                dinleyici.duy(&p, &mut |s| soyle(s));
                ses_geldi = Instant::now();
            }
            Err(RecvTimeoutError::Timeout) => dinleyici.duy(&[], &mut |s| soyle(s)),
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    drop(mikrofon);
    let kalan: Vec<f32> = al.try_iter().flatten().collect();
    for p in kalan.chunks(HIZ as usize / 2) {
        dinleyici.duy(p, &mut |s| soyle(s));
    }
    dinleyici.bitir(&mut |s| soyle(s));
    // O ana kadar söylenen yazıldı; mikrofonun koptuğu da söylenir.
    if koptu.load(Ordering::SeqCst) { Err(Hata::Baska) } else { Ok(()) }
}

/// stdin kapanınca haber veren kanal: MailCraft durdurmuş ya da kapanmıştır.
fn kapaninca() -> std::sync::mpsc::Receiver<()> {
    let (haber, al) = channel();
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut std::io::stdin().lock().take(u64::MAX), &mut std::io::sink());
        let _ = haber.send(());
    });
    al
}
