//! Metnin dili ve modele verilecek parçaları.

use whatlang::Lang;

#[derive(Debug, PartialEq, Eq)]
pub enum Dil {
    Turkce,
    /// Modelin çevirdiği bir dil: kodu ve Türkçe adı.
    Yabanci(&'static str, &'static str),
    /// Tanınan ama modelin çevirmediği bir dilin adı.
    Bilinmeyen(&'static str),
}

/// Modelin çevirdiği diller (Hy-MT2/Hy-MT3'ün listesinden, algılanabilenler).
fn dil(l: Lang) -> Dil {
    let (kod, ad) = match l {
        Lang::Tur => return Dil::Turkce,
        Lang::Eng => ("en", "İngilizce"),
        Lang::Deu => ("de", "Almanca"),
        Lang::Fra => ("fr", "Fransızca"),
        Lang::Spa => ("es", "İspanyolca"),
        Lang::Ita => ("it", "İtalyanca"),
        Lang::Por => ("pt", "Portekizce"),
        Lang::Nld => ("nl", "Felemenkçe"),
        Lang::Pol => ("pl", "Lehçe"),
        Lang::Ces => ("cs", "Çekçe"),
        Lang::Rus => ("ru", "Rusça"),
        Lang::Ukr => ("uk", "Ukraynaca"),
        Lang::Ara => ("ar", "Arapça"),
        Lang::Pes => ("fa", "Farsça"),
        Lang::Heb => ("he", "İbranice"),
        Lang::Cmn => ("zh", "Çince"),
        Lang::Jpn => ("ja", "Japonca"),
        Lang::Kor => ("ko", "Korece"),
        Lang::Hin => ("hi", "Hintçe"),
        Lang::Vie => ("vi", "Vietnamca"),
        Lang::Tha => ("th", "Tayca"),
        Lang::Ind => ("id", "Endonezce"),
        _ => return Dil::Bilinmeyen(l.eng_name()),
    };
    Dil::Yabanci(kod, ad)
}

/// Metinlerin dili; adresler yanıltmasın diye sayılmaz.
pub fn algila(metinler: &[String]) -> Option<Dil> {
    let ornek: String = metinler
        .iter()
        .flat_map(|t| t.split_whitespace())
        .filter(|s| !(s.contains("://") || s.contains('@') || s.starts_with("www.")))
        .flat_map(|s| [s, " "])
        .collect::<String>()
        .chars()
        .take(20_000)
        .collect();
    whatlang::detect_lang(&ornek).map(dil)
}

/// Çevrilecek sözü olan bir metin mi?
pub fn sozlu(t: &str) -> bool {
    t.chars().any(char::is_alphabetic)
}

/// `t`, her biri en çok `n` harflik parçalara bölünür: önce satır, sonra cümle, en son boşluk
/// sonunda. Parçalar arka arkaya `t`nin kendisidir.
pub fn parcala(t: &str, n: usize) -> Vec<&str> {
    let mut cikan = Vec::new();
    let mut kalan = t;
    while let Some((sinir, _)) = kalan.char_indices().nth(n) {
        let bas = kalan.get(..sinir).unwrap_or(kalan);
        let yer = bas
            .rfind('\n')
            .map(|i| i + 1)
            .or_else(|| {
                [". ", "! ", "? ", "。"]
                    .iter()
                    .filter_map(|s| bas.rfind(s).map(|i| i + s.len()))
                    .max()
            })
            .or_else(|| bas.rfind(' ').map(|i| i + 1))
            .filter(|i| *i > 0)
            .unwrap_or(sinir);
        let (once, sonra) = kalan.split_at(yer);
        cikan.push(once);
        kalan = sonra;
    }
    if !kalan.is_empty() {
        cikan.push(kalan);
    }
    cikan
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bir(t: &str) -> Option<Dil> {
        algila(&[t.to_string()])
    }

    #[test]
    fn diller_algilanir() {
        assert_eq!(
            bir("Yarınki toplantıya katılabilecek misiniz? Teklifi bugün göndereceğim."),
            Some(Dil::Turkce)
        );
        assert_eq!(
            bir("Could you let me know by Friday whether it has been processed?"),
            Some(Dil::Yabanci("en", "İngilizce"))
        );
        assert_eq!(
            bir("Anbei erhalten Sie das überarbeitete Angebot. Die Lieferzeit beträgt acht Wochen."),
            Some(Dil::Yabanci("de", "Almanca"))
        );
        assert_eq!(bir("12345 https://example.com/path"), None, "adres dil değildir");
    }

    #[test]
    fn parcalar_metnin_kendisidir() {
        let t = "Bir cümle. İkinci cümle! Üçüncü\nsatır çok uzun ve noktasız devam ediyor şöyle böyle";
        for n in 1..90 {
            let p = parcala(t, n);
            assert_eq!(p.concat(), t, "{n}");
            assert!(p.iter().all(|x| x.chars().count() <= n && !x.is_empty()), "{n}");
        }
        assert!(parcala("", 5).is_empty());
        assert_eq!(parcala("Bir. İki uzun", 7), ["Bir. ", "İki ", "uzun"]);
    }
}
