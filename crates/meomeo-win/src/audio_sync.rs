use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::Arc;
use std::time::Duration;

use meomeo_core::{AudioSourceKind, AudioTelemetry};

use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};

struct ComGuard(bool);

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                CoUninitialize();
            }
        }
    }
}

unsafe fn acquire_meter() -> Option<IAudioMeterInformation> {
    let enumerator: IMMDeviceEnumerator =
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
    let device = enumerator
        .GetDefaultAudioEndpoint(eRender, eMultimedia)
        .ok()?;
    device
        .Activate::<IAudioMeterInformation>(CLSCTX_ALL, None)
        .ok()
}

#[derive(Clone)]
pub struct AudioMonitorHandle {
    is_active: Arc<AtomicBool>,
    peak_bits: Arc<AtomicU32>,
    source_kind: Arc<AtomicU8>,
}

impl AudioMonitorHandle {
    pub fn telemetry(&self) -> AudioTelemetry {
        AudioTelemetry {
            is_active: self.is_active.load(Ordering::Relaxed),
            peak_level: f32::from_bits(self.peak_bits.load(Ordering::Relaxed)),
            source_kind: AudioSourceKind::from_u8(self.source_kind.load(Ordering::Relaxed)),
        }
    }
}

pub fn spawn_audio_monitor(enabled: Arc<AtomicBool>) -> AudioMonitorHandle {
    let active = Arc::new(AtomicBool::new(false));
    let peak_bits = Arc::new(AtomicU32::new(0.0f32.to_bits()));
    let source_kind = Arc::new(AtomicU8::new(AudioSourceKind::Unknown as u8));

    let active_bg = Arc::clone(&active);
    let peak_bg = Arc::clone(&peak_bits);
    let kind_bg = Arc::clone(&source_kind);

    std::thread::spawn(move || {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || unsafe {
            let _com_guard = ComGuard(CoInitializeEx(None, COINIT_MULTITHREADED).is_ok());
            let mut meter: Option<IAudioMeterInformation> = None;
            let mut refresh_ticks: u32 = 0;
            let mut above_count: u32 = 0;
            let mut below_count: u32 = 0;

            loop {
                std::thread::sleep(Duration::from_millis(250));
                if !enabled.load(Ordering::Relaxed) {
                    active_bg.store(false, Ordering::Relaxed);
                    peak_bg.store(0.0f32.to_bits(), Ordering::Relaxed);
                    kind_bg.store(AudioSourceKind::Unknown as u8, Ordering::Relaxed);
                    meter = None;
                    above_count = 0;
                    below_count = 0;
                    continue;
                }

                refresh_ticks = refresh_ticks.wrapping_add(1);
                if meter.is_none() || refresh_ticks.is_multiple_of(40) {
                    meter = acquire_meter();
                }

                let (peak, has_meter) = match meter.as_ref().and_then(|m| m.GetPeakValue().ok()) {
                    Some(v) => (v.clamp(0.0, 1.0), true),
                    None => {
                        meter = None;
                        (0.0, false)
                    }
                };
                peak_bg.store(peak.to_bits(), Ordering::Relaxed);
                kind_bg.store(
                    if has_meter {
                        AudioSourceKind::PeakMeter as u8
                    } else {
                        AudioSourceKind::Unknown as u8
                    },
                    Ordering::Relaxed,
                );

                if peak > 0.005 {
                    above_count = above_count.saturating_add(1);
                    below_count = 0;
                    if above_count >= 4 {
                        active_bg.store(true, Ordering::Relaxed);
                    }
                } else if peak <= 0.002 {
                    below_count = below_count.saturating_add(1);
                    above_count = 0;
                    if below_count >= 12 {
                        active_bg.store(false, Ordering::Relaxed);
                    }
                }
            }
        }));
    });

    AudioMonitorHandle {
        is_active: active,
        peak_bits,
        source_kind,
    }
}
