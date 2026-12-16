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
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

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
    let mut dinleyici = Dinleyici::yeni(canli::Canli::ac(&yollar, dil)?, kesin::baslat(&yollar, dil));
    let soyle = |s: Soz| match s {
        Soz::Simdilik(t) => yaz(&json!({ "soon": t })),
        Soz::Kesin(t) => yaz(&json!({ "said": t })),
    };
    let (gonder, al) = channel::<Vec<f32>>();
    if let Some(yol) = dosya {
        let parca = HIZ as usize / 10;
        let hepsi = ses::dosyadan(yol).ok_or(Hata::Baska)?;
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
    let mikrofon = ses::mikrofon(gonder)?;
    yaz(&json!({ "ready": true }));
    let dur = kapaninca();
    loop {
        if !matches!(dur.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty)) || dinleyici.unutuldu() {
            break;
        }
        match al.recv_timeout(Duration::from_millis(200)) {
            Ok(p) => dinleyici.duy(&p, &mut |s| soyle(s)),
            Err(RecvTimeoutError::Timeout) => dinleyici.duy(&[], &mut |s| soyle(s)),
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    drop(mikrofon);
    for p in al.try_iter() {
        dinleyici.duy(&p, &mut |s| soyle(s));
    }
    dinleyici.bitir(&mut |s| soyle(s));
    Ok(())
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
