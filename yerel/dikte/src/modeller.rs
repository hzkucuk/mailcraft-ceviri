//! Ses modellerinin dosyaları.

use std::path::PathBuf;

use mailcraft_yerel_ortak::{DIKTE, yerleri};

pub struct Yollar {
    /// Konuşurken yazan model.
    pub kodlayici: PathBuf,
    pub cozucu: PathBuf,
    pub birlestirici: PathBuf,
    pub sozcukler: PathBuf,
    /// Kesin yazıyı veren model.
    pub kesin: PathBuf,
}

/// Modeller bu bilgisayarda varsa yerleri.
pub fn bul() -> Option<Yollar> {
    // `DIKTE`nin sırasıyla.
    let [sozcukler, birlestirici, cozucu, kodlayici, kesin] = yerleri(DIKTE)?.try_into().ok()?;
    Some(Yollar {
        kodlayici,
        cozucu,
        birlestirici,
        sozcukler,
        kesin,
    })
}
