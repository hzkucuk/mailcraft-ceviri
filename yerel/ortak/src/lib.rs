//! Yerel modellerin dosyaları: adları, boyları, nereden indikleri ve bu bilgisayardaki yerleri.

use std::path::PathBuf;

/// İndirilen bir dosya. Adresi bir sürüme sabittir; boyu ve özeti tutmayan dosya kullanılmaz.
pub struct Dosya {
    pub ad: &'static str,
    pub adres: &'static str,
    pub boy: u64,
    pub sha256: &'static str,
}

/// Hy-MT3-1.8B (Tencent, Apache-2.0).
pub const CEVIRI: &[Dosya] = &[Dosya {
    ad: "ceviri-hy-mt3-q8.gguf",
    adres: "https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/resolve/02969629feae5b30a9c084179517a5de188f8862/Hy-MT3-1.8B-Q8_0.gguf",
    boy: 1_908_528_448,
    sha256: "03e246991a57d31fe01ac203331e032eabd327ffd0098e570411b811f6119af8",
}];

macro_rules! nemotron {
    ($ad:literal) => {
        concat!(
            "https://huggingface.co/csukuangfj2/sherpa-onnx-nemotron-3.5-asr-streaming-0.6b-560ms-int8-2026-06-11/resolve/ab43d895f5985b1bbab8b6eac8607fcdc05343f3/",
            $ad
        )
    };
}

/// Nemotron 3.5 ASR (NVIDIA, OpenMDW-1.1) ve Whisper large-v3-turbo (OpenAI, MIT).
pub const DIKTE: &[Dosya] = &[
    Dosya {
        ad: "tokens.txt",
        adres: nemotron!("tokens.txt"),
        boy: 131_440,
        sha256: "729cc103155bafa785f9cd45746cd41cabe97eab7182fc04d594129587958f8a",
    },
    Dosya {
        ad: "joiner.int8.onnx",
        adres: nemotron!("joiner.int8.onnx"),
        boy: 9_504_438,
        sha256: "4101c7c679a0bc30483794b27a059e34e79232aa2068d78d51231a22c8b0d7ce",
    },
    Dosya {
        ad: "decoder.int8.onnx",
        adres: nemotron!("decoder.int8.onnx"),
        boy: 14_978_075,
        sha256: "19f9c98fc6d0a2c33a65a43b36fdb2e914c26c0aa9764be3aebc502a1e982fb0",
    },
    Dosya {
        ad: "encoder.int8.onnx",
        adres: nemotron!("encoder.int8.onnx"),
        boy: 657_601_403,
        sha256: "012e9321373af99021415e0b0eb3ec827b4be3153be6f30d9b448fe65e896e68",
    },
    Dosya {
        ad: "whisper-turbo-q5.bin",
        adres: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-large-v3-turbo-q5_0.bin",
        boy: 574_041_195,
        sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
    },
];

/// Modellerin klasörü: Windows'ta `%LOCALAPPDATA%`, diğerlerinde `~/.local/share` altında.
/// `MAILCRAFT_MODELLER` başka bir yer gösterir.
pub fn klasor() -> Option<PathBuf> {
    let dolu = |ad: &str| std::env::var_os(ad).filter(|x| !x.is_empty()).map(PathBuf::from);
    if let Some(k) = dolu("MAILCRAFT_MODELLER") {
        return Some(k);
    }
    let kok = if cfg!(windows) {
        dolu("LOCALAPPDATA")?
    } else {
        dolu("XDG_DATA_HOME").or_else(|| Some(dolu("HOME")?.join(".local/share")))?
    };
    Some(kok.join("mailcraft-ceviri").join("modeller"))
}

/// `dosyalar`ın hepsi yerindeyse yerleri, aynı sırayla.
pub fn yerleri(dosyalar: &[Dosya]) -> Option<Vec<PathBuf>> {
    let k = klasor()?;
    dosyalar
        .iter()
        .map(|d| {
            let yol = k.join(d.ad);
            // Adını yalnız doğrulanınca alır (`indir`); boyu, sonradan bozulmuşsa ele verir.
            yol.metadata().is_ok_and(|m| m.is_file() && m.len() == d.boy).then_some(yol)
        })
        .collect()
}
/// Bir modelin kaç iş parçacığıyla çalışacağı. Bilgisayarda biri boş bırakılır: hepsi
/// doluyken parçacıklar birbirini bekler ve iş uzar. `MAILCRAFT_CEKIRDEK` başka bir sayı verir
/// (deneme için).
pub fn cekirdek() -> i32 {
    let istenen = std::env::var("MAILCRAFT_CEKIRDEK").ok().and_then(|s| s.parse().ok());
    istenen.unwrap_or_else(|| cekirdekten(std::thread::available_parallelism().map_or(4, |n| n.get())))
}

fn cekirdekten(var: usize) -> i32 {
    let n = if var > 3 { var - 1 } else { var };
    n.clamp(1, 8) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bir_cekirdek_bos_kalir() {
        assert_eq!([1, 2, 4, 6, 8, 32].map(cekirdekten), [1, 2, 3, 5, 7, 8]);
    }
}
