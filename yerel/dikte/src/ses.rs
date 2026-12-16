//! Ses: mikrofondan ya da (denemede) bir WAV dosyasından, tek kanal ve 16 kHz.

use std::path::Path;
use std::sync::mpsc::Sender;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, Sample, SampleFormat, SizedSample};
use sherpa_onnx::LinearResampler;

use crate::{HIZ, Hata};

/// Varsayılan mikrofonu açar; duyulan `gonder`e gider, dönen değer bırakılınca durur.
pub fn mikrofon(gonder: Sender<Vec<f32>>) -> Result<cpal::Stream, Hata> {
    let aygit = cpal::default_host().default_input_device().ok_or(Hata::Baska)?;
    let ayar = aygit.default_input_config().map_err(|e| neden(&e))?;
    let akis = match ayar.sample_format() {
        SampleFormat::I8 => ac::<i8>(&aygit, &ayar, gonder),
        SampleFormat::U8 => ac::<u8>(&aygit, &ayar, gonder),
        SampleFormat::I16 => ac::<i16>(&aygit, &ayar, gonder),
        SampleFormat::U16 => ac::<u16>(&aygit, &ayar, gonder),
        SampleFormat::I32 => ac::<i32>(&aygit, &ayar, gonder),
        SampleFormat::F32 => ac::<f32>(&aygit, &ayar, gonder),
        _ => Err(Hata::Baska),
    }?;
    akis.play().map_err(|e| neden(&e))?;
    Ok(akis)
}

fn neden(e: &cpal::Error) -> Hata {
    if e.kind() == ErrorKind::PermissionDenied {
        Hata::Izin
    } else {
        Hata::Baska
    }
}

fn ac<T>(aygit: &cpal::Device, ayar: &cpal::SupportedStreamConfig, gonder: Sender<Vec<f32>>) -> Result<cpal::Stream, Hata>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let kanal = usize::from(ayar.channels()).max(1);
    let hiz = i32::try_from(ayar.sample_rate()).map_err(|_| Hata::Baska)?;
    // Ses iş parçacığı yalnız kopyalar; hız değişimi ve dinleme başka yerdedir.
    let (ham, al) = std::sync::mpsc::channel::<Vec<f32>>();
    std::thread::spawn(move || {
        let cevirici = (hiz != HIZ as i32).then(|| LinearResampler::create(hiz, HIZ as i32)).flatten();
        for p in al {
            let p = cevirici.as_ref().map(|c| c.resample(&p, false)).unwrap_or(p);
            if gonder.send(p).is_err() {
                break;
            }
        }
    });
    aygit
        .build_input_stream(
            (*ayar).into(),
            move |veri: &[T], _: &_| {
                let tek = veri
                    .chunks(kanal)
                    .map(|k| k.iter().map(|s| f32::from_sample(*s)).sum::<f32>() / k.len() as f32)
                    .collect();
                let _ = ham.send(tek);
            },
            |_| {},
            None,
        )
        .map_err(|e| neden(&e))
}

/// Deneme için: bir WAV dosyasının sesi.
pub fn dosyadan(yol: &Path) -> Option<Vec<f32>> {
    let w = sherpa_onnx::Wave::read(yol.to_str()?)?;
    if w.sample_rate() == HIZ as i32 {
        return Some(w.samples().to_vec());
    }
    Some(LinearResampler::create(w.sample_rate(), HIZ as i32)?.resample(w.samples(), true))
}
