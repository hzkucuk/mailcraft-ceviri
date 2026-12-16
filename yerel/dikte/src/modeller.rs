//! Ses modellerinin dosyaları.

use std::path::PathBuf;

pub struct Yollar {
    /// Konuşurken yazan model.
    pub kodlayici: PathBuf,
    pub cozucu: PathBuf,
    pub birlestirici: PathBuf,
    pub sozcukler: PathBuf,
    /// Kesin yazıyı veren model; yoksa canlı yazı kesin sayılır.
    pub kesin: Option<PathBuf>,
}

/// Modeller bu bilgisayarda varsa yerleri.
pub fn bul() -> Option<Yollar> {
    let k = klasor()?;
    let dosya = |ad: &str| Some(k.join(ad)).filter(|y| y.is_file());
    Some(Yollar {
        kodlayici: dosya("encoder.int8.onnx")?,
        cozucu: dosya("decoder.int8.onnx")?,
        birlestirici: dosya("joiner.int8.onnx")?,
        sozcukler: dosya("tokens.txt")?,
        kesin: dosya("whisper.bin"),
    })
}

/// `modeller/dikte` klasörü: Windows'ta `%LOCALAPPDATA%`, diğerlerinde `~/.local/share` altında.
fn klasor() -> Option<PathBuf> {
    if let Some(k) = std::env::var_os("MAILCRAFT_DIKTE_MODELI") {
        return Some(PathBuf::from(k));
    }
    let kok = if cfg!(windows) {
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
    } else if let Some(x) = std::env::var_os("XDG_DATA_HOME").filter(|x| !x.is_empty()) {
        PathBuf::from(x)
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join(".local/share")
    };
    Some(kok.join("mailcraft-ceviri").join("modeller").join("dikte"))
}
