//! Kesin yazıyı veren model (Whisper), ayrı bir iş parçacığında: o çalışırken dinleme sürer.

use std::sync::mpsc::{Receiver, Sender, channel};

use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState};

use crate::modeller::Yollar;

/// Sırayla verilen ses parçaları ve aynı sırayla yazıları; `None`: yazamadı.
pub struct Kesin {
    pub ver: Sender<Vec<f32>>,
    pub al: Receiver<Option<String>>,
}

pub fn baslat(y: &Yollar, dil: &str) -> Option<Kesin> {
    let yol = y.kesin.clone()?;
    let dil = dil.split(['-', '_']).next().unwrap_or("tr").to_string();
    let (ver, gelen) = channel::<Vec<f32>>();
    let (yazildi, al) = channel();
    std::thread::Builder::new()
        .name("kesin".into())
        .spawn(move || {
            whisper_rs::install_logging_hooks();
            let durum = WhisperContext::new_with_params(&yol, WhisperContextParameters::default()).and_then(|c| c.create_state());
            let mut durum = durum.ok();
            for ses in gelen {
                let yazi = durum.as_mut().and_then(|d| bir(d, &dil, &ses));
                if yazildi.send(yazi).is_err() {
                    break;
                }
            }
        })
        .ok()?;
    Some(Kesin { ver, al })
}

fn bir(durum: &mut WhisperState, dil: &str, ses: &[f32]) -> Option<String> {
    let mut ayar = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    ayar.set_language(Some(dil));
    ayar.set_n_threads(std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 8) as i32);
    ayar.set_no_context(true);
    ayar.set_suppress_blank(true);
    ayar.set_print_special(false);
    ayar.set_print_progress(false);
    ayar.set_print_realtime(false);
    ayar.set_print_timestamps(false);
    durum.full(ayar, ses).ok()?;
    let yazi: Vec<String> = durum
        .as_iter()
        .filter_map(|s| s.to_str_lossy().ok().map(|t| t.trim().to_string()))
        .collect();
    Some(yazi.join(" ").trim().to_string())
}
