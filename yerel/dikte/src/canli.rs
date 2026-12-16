//! Konuşurken yazan model (Nemotron, sherpa-onnx ile).

use sherpa_onnx::{OnlineRecognizer, OnlineRecognizerConfig, OnlineStream};

use crate::modeller::Yollar;
use crate::{HIZ, Hata};

pub struct Canli {
    model: OnlineRecognizer,
    akis: OnlineStream,
    dil: String,
}

/// Dikte diline modelin verdiği ad.
fn model_dili(dil: &str) -> &str {
    match dil.split(['-', '_']).next().unwrap_or_default() {
        "tr" => "tr-TR",
        _ => "auto",
    }
}

impl Canli {
    pub fn ac(y: &Yollar, dil: &str) -> Result<Canli, Hata> {
        let yol = |p: &std::path::Path| p.to_str().map(str::to_string);
        let mut ayar = OnlineRecognizerConfig::default();
        ayar.model_config.transducer.encoder = yol(&y.kodlayici);
        ayar.model_config.transducer.decoder = yol(&y.cozucu);
        ayar.model_config.transducer.joiner = yol(&y.birlestirici);
        ayar.model_config.tokens = yol(&y.sozcukler);
        ayar.model_config.num_threads = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 4) as i32;
        ayar.model_config.provider = Some("cpu".into());
        ayar.decoding_method = Some("greedy_search".into());
        let model = OnlineRecognizer::create(&ayar).ok_or(Hata::Baska)?;
        let dil = model_dili(dil).to_string();
        let akis = ac(&model, &dil);
        Ok(Canli { model, akis, dil })
    }
}

fn ac(model: &OnlineRecognizer, dil: &str) -> OnlineStream {
    let akis = model.create_stream();
    akis.set_option("language", dil);
    // Söz kaydın ilk anında başlarsa model ilk kelimeyi kaçırıyor: önünde kısa bir sessizlik olur.
    akis.accept_waveform(HIZ as i32, &[0.0; HIZ as usize / 2]);
    akis
}

impl crate::dinleyici::CanliYazan for Canli {
    fn duy(&mut self, ses: &[f32]) -> String {
        self.akis.accept_waveform(HIZ as i32, ses);
        while self.model.is_ready(&self.akis) {
            self.model.decode(&self.akis);
        }
        self.model
            .get_result(&self.akis)
            .map(|r| r.text.trim().to_string())
            .unwrap_or_default()
    }

    fn bitir(&mut self) -> String {
        let son = self.duy(&[0.0; HIZ as usize]);
        self.akis = ac(&self.model, &self.dil);
        son
    }
}
