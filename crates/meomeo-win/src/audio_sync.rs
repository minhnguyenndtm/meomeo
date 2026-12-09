use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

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

pub fn spawn_audio_monitor(enabled: Arc<AtomicBool>) -> Arc<AtomicBool> {
    let active = Arc::new(AtomicBool::new(false));
    let active_bg = Arc::clone(&active);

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
                    meter = None;
                    above_count = 0;
                    below_count = 0;
                    continue;
                }

                refresh_ticks = refresh_ticks.wrapping_add(1);
                if meter.is_none() || refresh_ticks.is_multiple_of(40) {
                    meter = acquire_meter();
                }

                let peak = match meter.as_ref().and_then(|m| m.GetPeakValue().ok()) {
                    Some(v) => v,
                    None => {
                        meter = None;
                        0.0
                    }
                };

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

    active
}
