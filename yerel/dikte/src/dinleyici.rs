//! Duyulanı cümlelere böler ve iki modelin yazdıklarını sıraya koyar.

use std::collections::VecDeque;
use std::time::Duration;

use crate::HIZ;
use crate::kesin::Kesin;

/// Konuşurken yazan bir model.
pub trait CanliYazan {
    /// Bu parçanın şimdiye kadarki yazısı.
    fn duy(&mut self, ses: &[f32]) -> String;
    /// Parçanın son yazısı; sonra yeni bir parça başlar.
    fn bitir(&mut self) -> String;
}

#[derive(Debug, PartialEq, Eq)]
pub enum Soz {
    Simdilik(String),
    Kesin(String),
}

/// Bu kadar yeni söz gelmezse cümle bitmiştir.
const ARA: f32 = 1.2;
/// Uzayan bir parça daha kısa bir arada bölünür: ikinci model en çok 30 saniye dinler.
const UZUN: f32 = 18.0;
const KISA_ARA: f32 = 0.5;
const EN_UZUN: f32 = 28.0;
/// Bu kadar süre söz duyulmazsa mikrofon açık unutulmuştur.
const UNUTULDU: f32 = 60.0;
/// Son sözler yazılırken bundan uzun beklenmez.
const SON: Duration = Duration::from_secs(50);

pub struct Dinleyici<C> {
    canli: C,
    kesin: Option<Kesin>,
    /// Yazılmakta olan parça: sesi, canlı yazısı, son sözünden beri geçen saniye.
    ses: Vec<f32>,
    yazi: String,
    sessiz: f32,
    /// İkinci modelde bekleyen parçaların canlı yazısı.
    bekleyen: VecDeque<String>,
    /// Son söylenen `Simdilik`.
    son: String,
    /// Hiç söz duyulmadan geçen saniye.
    bos: f32,
}

impl<C: CanliYazan> Dinleyici<C> {
    pub fn yeni(canli: C, kesin: Option<Kesin>) -> Self {
        Dinleyici {
            canli,
            kesin,
            ses: Vec::new(),
            yazi: String::new(),
            sessiz: 0.0,
            bekleyen: VecDeque::new(),
            son: String::new(),
            bos: 0.0,
        }
    }

    pub fn unutuldu(&self) -> bool {
        self.bos >= UNUTULDU
    }

    pub fn duy(&mut self, ses: &[f32], soyle: &mut dyn FnMut(Soz)) {
        if !ses.is_empty() {
            let sure = ses.len() as f32 / HIZ as f32;
            self.ses.extend_from_slice(ses);
            let yeni = self.canli.duy(ses);
            if yeni == self.yazi {
                self.sessiz += sure;
                self.bos += sure;
            } else {
                (self.yazi, self.sessiz, self.bos) = (yeni, 0.0, 0.0);
            }
            let boy = self.ses.len() as f32 / HIZ as f32;
            if self.yazi.is_empty() {
                // Sözsüz ses birikmesin; başlayan sözün başı kaçmasın diye sonu kalır.
                let fazla = self.ses.len().saturating_sub(HIZ as usize * 2);
                self.ses.drain(..fazla);
            } else if self.sessiz >= ARA || boy >= UZUN && self.sessiz >= KISA_ARA || boy >= EN_UZUN {
                self.kapat(soyle);
            }
        }
        self.topla(soyle);
        self.simdilik(soyle);
    }

    /// Kalan sözler de yazılır; ikinci model hepsini bitirene kadar beklenir.
    pub fn bitir(&mut self, soyle: &mut dyn FnMut(Soz)) {
        self.kapat(soyle);
        while !self.bekleyen.is_empty() {
            let gelen = self.kesin.as_ref().and_then(|k| k.al.recv_timeout(SON).ok());
            // Yetişmeyenin canlı yazısı kalır, söz kaybolmaz.
            self.kesinlesti(gelen.flatten(), soyle);
        }
    }

    fn kapat(&mut self, soyle: &mut dyn FnMut(Soz)) {
        let son = self.canli.bitir();
        let ses = std::mem::take(&mut self.ses);
        self.yazi.clear();
        self.sessiz = 0.0;
        if son.is_empty() {
            return;
        }
        self.bekleyen.push_back(son);
        if self.kesin.as_ref().is_none_or(|k| k.ver.send(ses).is_err()) {
            self.kesinlesti(None, soyle);
        }
    }

    fn topla(&mut self, soyle: &mut dyn FnMut(Soz)) {
        while let Some(yazi) = self.kesin.as_ref().and_then(|k| k.al.try_recv().ok()) {
            self.kesinlesti(yazi, soyle);
        }
    }

    fn kesinlesti(&mut self, yazi: Option<String>, soyle: &mut dyn FnMut(Soz)) {
        let Some(canli) = self.bekleyen.pop_front() else { return };
        soyle(Soz::Kesin(yazi.filter(|y| !y.is_empty()).unwrap_or(canli)));
        self.son.clear();
    }

    fn simdilik(&mut self, soyle: &mut dyn FnMut(Soz)) {
        let hepsi: Vec<&str> = self
            .bekleyen
            .iter()
            .map(String::as_str)
            .chain([self.yazi.as_str()])
            .filter(|y| !y.is_empty())
            .collect();
        let hepsi = hepsi.join(" ");
        if !hepsi.is_empty() && hepsi != self.son {
            soyle(Soz::Simdilik(hepsi.clone()));
            self.son = hepsi;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use super::*;

    /// Her 1.0 bir kelime, 0.0 sessizlik.
    #[derive(Default)]
    struct Sahte(Vec<String>, usize);
    impl CanliYazan for Sahte {
        fn duy(&mut self, ses: &[f32]) -> String {
            if ses.first() == Some(&1.0) {
                self.1 += 1;
                self.0.push(format!("k{}", self.1));
            }
            self.0.join(" ")
        }
        fn bitir(&mut self) -> String {
            std::mem::take(&mut self.0).join(" ")
        }
    }

    fn saniye(v: f32) -> Vec<f32> {
        vec![v; HIZ as usize]
    }

    #[test]
    fn susulunca_kesinlesir() {
        let mut d = Dinleyici::yeni(Sahte::default(), None);
        let mut cikan = Vec::new();
        for v in [0.0, 1.0, 1.0, 0.0, 0.0, 1.0] {
            d.duy(&saniye(v), &mut |s| cikan.push(s));
        }
        d.bitir(&mut |s| cikan.push(s));
        let s = |t: &str| Soz::Simdilik(t.into());
        let k = |t: &str| Soz::Kesin(t.into());
        assert_eq!(cikan, [s("k1"), s("k1 k2"), k("k1 k2"), s("k3"), k("k3")]);
    }

    /// İkinci model geç kalırsa yazılanlar ekranda kalır ve sırayla kesinleşir.
    #[test]
    fn ikinci_model_sirayla_duzeltir() {
        let (ver, gelen) = channel();
        let (yazildi, al) = channel();
        let mut d = Dinleyici::yeni(Sahte::default(), Some(Kesin { ver, al }));
        let mut cikan = Vec::new();
        for v in [1.0, 0.0, 0.0, 1.0] {
            d.duy(&saniye(v), &mut |s| cikan.push(s));
        }
        assert_eq!(cikan, [Soz::Simdilik("k1".into()), Soz::Simdilik("k1 k2".into())]);
        assert!(gelen.try_recv().is_ok());
        yazildi.send(Some("Bir.".into())).unwrap();
        d.duy(&[], &mut |s| cikan.push(s));
        assert_eq!(cikan[2..], [Soz::Kesin("Bir.".into()), Soz::Simdilik("k2".into())]);
        yazildi.send(None).unwrap();
        d.bitir(&mut |s| cikan.push(s));
        assert_eq!(cikan.last(), Some(&Soz::Kesin("k2".into())), "yazamayınca canlı yazı kalır");
    }

    #[test]
    fn hic_susmayan_da_bolunur_unutulan_kapanir() {
        let mut d = Dinleyici::yeni(Sahte::default(), None);
        let mut kesin = 0;
        for _ in 0..60 {
            d.duy(&saniye(1.0), &mut |s| kesin += usize::from(matches!(s, Soz::Kesin(_))));
        }
        assert_eq!(kesin, 2);
        assert!(!d.unutuldu());
        for _ in 0..61 {
            d.duy(&saniye(0.0), &mut |_| {});
        }
        assert!(d.unutuldu());
        assert!(d.ses.len() <= HIZ as usize * 2, "sessizlik birikmez");
    }
}
