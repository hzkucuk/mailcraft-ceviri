//! Yerel çeviri modeli: nerede durduğu ve bir metnin ona çevirtilmesi.

use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

use llama_cpp_2::context::LlamaContext;
use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::model::{LlamaChatMessage, LlamaChatTemplate, LlamaModel};
use llama_cpp_2::sampling::LlamaSampler;

use crate::metin;

/// Modelin dosya adı, `modeller` klasöründe.
const DOSYA: &str = "ceviri.gguf";
/// Modelin bir seferde gördüğü en çok sözcük parçası (soru ve cevap birlikte).
const PENCERE: u32 = 4096;
/// Bir seferde çevrilen en çok harf: cevabı da pencereye sığar.
const PARCA: usize = 2_000;

/// Model bu bilgisayarda nerede; yoksa `None`.
pub fn yolu() -> Option<PathBuf> {
    let yol = match std::env::var_os("MAILCRAFT_CEVIRI_MODELI") {
        Some(y) => PathBuf::from(y),
        None => klasor()?.join(DOSYA),
    };
    yol.is_file().then_some(yol)
}

/// Modellerin klasörü: Windows'ta `%LOCALAPPDATA%`, diğerlerinde `~/.local/share` altında.
fn klasor() -> Option<PathBuf> {
    let kok = if cfg!(windows) {
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
    } else if let Some(x) = std::env::var_os("XDG_DATA_HOME").filter(|x| !x.is_empty()) {
        PathBuf::from(x)
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join(".local/share")
    };
    Some(kok.join("mailcraft-ceviri").join("modeller"))
}

fn yazi(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// `metinler`in Türkçesi, sırasıyla; sözü olmayanlar olduğu gibi kalır.
pub fn cevir(yol: &Path, metinler: &[String]) -> Result<Vec<String>, String> {
    let mut arka = LlamaBackend::init().map_err(yazi)?;
    arka.void_logs();
    let model = LlamaModel::load_from_file(&arka, yol, &LlamaModelParams::default()).map_err(yazi)?;
    let kalip = model.chat_template(None).map_err(yazi)?;
    let cekirdek = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 8) as i32;
    let ayar = LlamaContextParams::default()
        .with_n_ctx(NonZeroU32::new(PENCERE))
        .with_n_batch(PENCERE)
        .with_n_threads(cekirdek)
        .with_n_threads_batch(cekirdek);
    let mut baglam = model.new_context(&arka, ayar).map_err(yazi)?;
    let mut cikan = Vec::with_capacity(metinler.len());
    for t in metinler {
        let mut tr = String::new();
        for parca in metin::parcala(t, PARCA) {
            if !metin::sozlu(parca) {
                tr.push_str(parca);
                continue;
            }
            // Baştaki ve sondaki boşluk modele verilmez, yerine konur.
            let oz = parca.trim();
            let bas = parca.len() - parca.trim_start().len();
            let son = parca.trim_end().len();
            tr.push_str(parca.get(..bas).unwrap_or_default());
            tr.push_str(bir(&model, &kalip, &mut baglam, oz)?.trim());
            tr.push_str(parca.get(son..).unwrap_or_default());
        }
        cikan.push(tr);
    }
    Ok(cikan)
}

fn bir(model: &LlamaModel, kalip: &LlamaChatTemplate, baglam: &mut LlamaContext<'_>, t: &str) -> Result<String, String> {
    let istek = format!(
        "Translate the following text into Turkish. Note that you should only output the translated result without any additional explanation:\n\n{t}"
    );
    let ileti = LlamaChatMessage::new("user".into(), istek).map_err(yazi)?;
    let soru = model.apply_chat_template(kalip, &[ileti], true).map_err(yazi)?;
    let sozluk = model.vocab();
    let parcalar = sozluk.tokenize(soru.as_bytes(), true, true);
    let yer = (PENCERE as usize).saturating_sub(parcalar.len());
    if parcalar.is_empty() || yer < 64 {
        return Err("too long".into());
    }
    baglam.clear_kv_cache();
    let mut demet = LlamaBatch::new(PENCERE as usize, 1);
    demet.add_sequence(&parcalar, 0, false).map_err(yazi)?;
    baglam.decode(&mut demet).map_err(yazi)?;
    let mut secici = LlamaSampler::greedy();
    let mut baytlar: Vec<u8> = Vec::new();
    let mut sira = i32::try_from(parcalar.len()).map_err(yazi)?;
    // Bir çeviri aslının birkaç katını geçmez: geçerse model kendini yineliyordur.
    let en_cok = yer.min(parcalar.len().saturating_mul(4).saturating_add(64));
    for _ in 0..en_cok {
        let yeni = secici.sample(baglam, demet.n_tokens() - 1);
        if sozluk.is_eog(yeni) {
            return String::from_utf8(baytlar).map_err(yazi);
        }
        baytlar.extend(sozluk.token_to_piece(yeni, false, None));
        demet.clear();
        demet.add(yeni, sira, &[0], true).map_err(yazi)?;
        sira = sira.saturating_add(1);
        baglam.decode(&mut demet).map_err(yazi)?;
    }
    Err("no end".into())
}
