//! mailcraft-ceviri (Windows ve Linux): stdin'den JSON `{"texts":[…]}` alır, dilini algılar, bu
//! bilgisayardaki yerel modelle Türkçeye çevirir. stdout'a, Mac'teki yardımcıyla aynı biçimde
//! yazar: `{"language":"en","name":"İngilizce","texts":[…]}` ya da
//! `{"error":"same"|"unknown"|"unsupported"|"missing"|"failed"}`.
//! Metin hiçbir dosyaya ya da günlüğe yazılmaz, ağa gönderilmez.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

mod metin;
mod model;

use std::io::{Read, Write};

use serde_json::{Value, json};

/// Girdinin en fazla boyu.
const EN_COK: u64 = 16 * 1024 * 1024;

fn main() {
    let cevap = cevapla();
    let mut cikis = std::io::stdout().lock();
    let _ = cikis.write_all(cevap.to_string().as_bytes());
    let _ = cikis.flush();
}

fn hata(neden: &str) -> Value {
    json!({ "error": neden })
}

fn cevapla() -> Value {
    let mut girdi = Vec::new();
    if std::io::stdin().take(EN_COK).read_to_end(&mut girdi).is_err() {
        return hata("failed");
    }
    let Some(metinler) = oku(&girdi) else { return hata("failed") };
    let Some(dil) = metin::algila(&metinler) else {
        return hata("unknown");
    };
    let (kod, ad) = match dil {
        metin::Dil::Turkce => return json!({ "language": "tr", "error": "same" }),
        metin::Dil::Bilinmeyen(ad) => return json!({ "name": ad, "error": "unsupported" }),
        metin::Dil::Yabanci(kod, ad) => (kod, ad),
    };
    let Some(yol) = model::yolu() else {
        return json!({ "language": kod, "name": ad, "error": "missing" });
    };
    match model::cevir(&yol, &metinler) {
        Ok(cevrilen) => json!({ "language": kod, "name": ad, "texts": cevrilen }),
        Err(neden) => json!({ "language": kod, "error": "failed", "detail": neden }),
    }
}

fn oku(girdi: &[u8]) -> Option<Vec<String>> {
    let v: Value = serde_json::from_slice(girdi).ok()?;
    v.get("texts")?.as_array()?.iter().map(|t| t.as_str().map(str::to_string)).collect()
}
