use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use meomeo_core::{AudioSourceKind, AudioSyncMode, AudioTelemetry};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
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

fn query_smtc_playing(
    manager: &mut Option<GlobalSystemMediaTransportControlsSessionManager>,
) -> Result<bool, ()> {
    if manager.is_none() {
        let op =
            GlobalSystemMediaTransportControlsSessionManager::RequestAsync().map_err(|_| ())?;
        let mgr = op.get().map_err(|_| ())?;
        *manager = Some(mgr);
    }
    let Some(mgr) = manager.as_ref() else {
        return Err(());
    };
    let Ok(sessions) = mgr.GetSessions() else {
        *manager = None;
        return Err(());
    };
    let Ok(count) = sessions.Size() else {
        *manager = None;
        return Err(());
    };
    for idx in 0..count {
        if let Ok(session) = sessions.GetAt(idx) {
            if let Ok(info) = session.GetPlaybackInfo() {
                if let Ok(status) = info.PlaybackStatus() {
                    if status == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing {
                        return Ok(true);
                    }
                }
            }
        }
    }
    Ok(false)
}

#[derive(Debug, Default)]
pub(crate) struct SmtcBackoff {
    retry_after: Option<Instant>,
    fail_count: u32,
}

impl SmtcBackoff {
    pub(crate) fn can_poll(&self, now: Instant) -> bool {
        self.retry_after.is_none_or(|t| now >= t)
    }

    pub(crate) fn record_success(&mut self) {
        self.fail_count = 0;
        self.retry_after = None;
    }

    pub(crate) fn record_failure(&mut self, now: Instant) {
        self.fail_count = self.fail_count.saturating_add(1);
        let delay_secs = match self.fail_count {
            1 => 5,
            2 => 15,
            _ => 60,
        };
        self.retry_after = Some(now + Duration::from_secs(delay_secs));
    }

    pub(crate) fn reset(&mut self) {
        self.fail_count = 0;
        self.retry_after = None;
    }
}

#[derive(Clone)]
pub struct AudioMonitorHandle {
    is_active: Arc<AtomicBool>,
    smtc_playing: Arc<AtomicBool>,
    peak_bits: Arc<AtomicU32>,
    source_kind: Arc<AtomicU8>,
    seq: Arc<AtomicU32>,
    mode: Arc<AtomicU8>,
    notifier: Arc<(Mutex<()>, Condvar)>,
}

impl AudioMonitorHandle {
    pub fn set_mode(&self, mode: AudioSyncMode) {
        self.mode.store(mode.to_u8(), Ordering::Relaxed);
        let (_, cvar) = &*self.notifier;
        cvar.notify_all();
    }

    pub fn telemetry(&self) -> AudioTelemetry {
        AudioTelemetry {
            is_active: self.is_active.load(Ordering::Relaxed),
            smtc_playing: self.smtc_playing.load(Ordering::Relaxed),
            peak_level: f32::from_bits(self.peak_bits.load(Ordering::Relaxed)),
            source_kind: AudioSourceKind::from_u8(self.source_kind.load(Ordering::Relaxed)),
            seq: self.seq.load(Ordering::Relaxed),
        }
    }
}

pub fn spawn_audio_monitor(initial_mode: AudioSyncMode) -> AudioMonitorHandle {
    let active = Arc::new(AtomicBool::new(false));
    let smtc_playing = Arc::new(AtomicBool::new(false));
    let peak_bits = Arc::new(AtomicU32::new(0.0f32.to_bits()));
    let source_kind = Arc::new(AtomicU8::new(AudioSourceKind::Unknown as u8));
    let seq = Arc::new(AtomicU32::new(0));
    let mode_atom = Arc::new(AtomicU8::new(initial_mode.to_u8()));
    let notifier = Arc::new((Mutex::new(()), Condvar::new()));

    let active_bg = Arc::clone(&active);
    let smtc_bg = Arc::clone(&smtc_playing);
    let peak_bg = Arc::clone(&peak_bits);
    let kind_bg = Arc::clone(&source_kind);
    let seq_bg = Arc::clone(&seq);
    let mode_bg = Arc::clone(&mode_atom);
    let notifier_bg = Arc::clone(&notifier);

    std::thread::spawn(move || {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || unsafe {
            let _com_guard = ComGuard(CoInitializeEx(None, COINIT_MULTITHREADED).is_ok());
            let mut meter: Option<IAudioMeterInformation> = None;
            let mut smtc_mgr: Option<GlobalSystemMediaTransportControlsSessionManager> = None;
            let mut smtc_backoff = SmtcBackoff::default();
            let mut prev_mode = AudioSyncMode::Off;
            let mut last_meter_refresh = Instant::now() - Duration::from_secs(15);
            let mut last_smtc_poll = Instant::now() - Duration::from_secs(2);
            let mut cached_smtc_playing = false;

            let mut is_active_state = false;
            let mut above_since: Option<Instant> = None;
            let mut peak_below_since: Option<Instant> = None;
            let mut smtc_below_since: Option<Instant> = None;

            loop {
                let mode = AudioSyncMode::from_u8(mode_bg.load(Ordering::Relaxed));
                if mode != prev_mode {
                    if mode == AudioSyncMode::MediaOnly {
                        smtc_backoff.reset();
                        last_smtc_poll = Instant::now() - Duration::from_secs(2);
                    }
                    prev_mode = mode;
                }
                if mode == AudioSyncMode::Off {
                    is_active_state = false;
                    above_since = None;
                    peak_below_since = None;
                    smtc_below_since = None;
                    cached_smtc_playing = false;
                    meter = None;
                    smtc_mgr = None;
                    smtc_backoff.reset();

                    active_bg.store(false, Ordering::Relaxed);
                    smtc_bg.store(false, Ordering::Relaxed);
                    peak_bg.store(0.0f32.to_bits(), Ordering::Relaxed);
                    kind_bg.store(AudioSourceKind::Unknown as u8, Ordering::Relaxed);

                    let (lock, cvar) = &*notifier_bg;
                    if let Ok(guard) = lock.lock() {
                        let _ = cvar.wait_timeout(guard, Duration::from_millis(500));
                    }
                    continue;
                }

                let now = Instant::now();
                if meter.is_none()
                    || now.duration_since(last_meter_refresh) >= Duration::from_secs(10)
                {
                    meter = acquire_meter();
                    last_meter_refresh = now;
                }

                let (peak, has_meter) = match meter.as_ref().and_then(|m| m.GetPeakValue().ok()) {
                    Some(v) => (v.clamp(0.0, 1.0), true),
                    None => {
                        meter = None;
                        (0.0, false)
                    }
                };

                if mode == AudioSyncMode::MediaOnly {
                    if smtc_backoff.can_poll(now)
                        && now.duration_since(last_smtc_poll) >= Duration::from_millis(500)
                    {
                        last_smtc_poll = now;
                        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            query_smtc_playing(&mut smtc_mgr)
                        }));
                        match res {
                            Ok(Ok(playing)) => {
                                cached_smtc_playing = playing;
                                smtc_backoff.record_success();
                            }
                            Ok(Err(())) => {
                                cached_smtc_playing = false;
                                if smtc_mgr.is_none() {
                                    smtc_backoff.record_failure(now);
                                }
                            }
                            Err(_) => {
                                cached_smtc_playing = false;
                                smtc_mgr = None;
                                smtc_backoff.record_failure(now);
                            }
                        }
                    }
                } else {
                    cached_smtc_playing = false;
                    smtc_below_since = None;
                }

                // Wall-clock hysteresis so dynamic polling (250ms vs 33ms) stays consistent.
                match mode {
                    AudioSyncMode::Off => {}
                    AudioSyncMode::MediaOnly => {
                        let can_activate = cached_smtc_playing && peak > 0.005;
                        if can_activate {
                            let start = *above_since.get_or_insert(now);
                            if now.duration_since(start) >= Duration::from_millis(1000) {
                                is_active_state = true;
                            }
                        } else {
                            above_since = None;
                        }

                        if !cached_smtc_playing {
                            let start = *smtc_below_since.get_or_insert(now);
                            if now.duration_since(start) >= Duration::from_millis(1500) {
                                is_active_state = false;
                            }
                        } else {
                            smtc_below_since = None;
                        }

                        if peak <= 0.002 {
                            let start = *peak_below_since.get_or_insert(now);
                            if now.duration_since(start) >= Duration::from_millis(3000) {
                                is_active_state = false;
                            }
                        } else {
                            peak_below_since = None;
                        }
                    }
                    AudioSyncMode::AnyAudio => {
                        if peak > 0.005 {
                            let start = *above_since.get_or_insert(now);
                            peak_below_since = None;
                            if now.duration_since(start) >= Duration::from_millis(1000) {
                                is_active_state = true;
                            }
                        } else {
                            above_since = None;
                            if peak <= 0.002 {
                                let start = *peak_below_since.get_or_insert(now);
                                if now.duration_since(start) >= Duration::from_millis(3000) {
                                    is_active_state = false;
                                }
                            } else {
                                peak_below_since = None;
                            }
                        }
                    }
                }

                let kind = if mode == AudioSyncMode::MediaOnly && cached_smtc_playing {
                    AudioSourceKind::SmtcMedia
                } else if has_meter {
                    AudioSourceKind::PeakMeter
                } else {
                    AudioSourceKind::Unknown
                };

                active_bg.store(is_active_state, Ordering::Relaxed);
                smtc_bg.store(cached_smtc_playing, Ordering::Relaxed);
                peak_bg.store(peak.to_bits(), Ordering::Relaxed);
                kind_bg.store(kind as u8, Ordering::Relaxed);
                seq_bg.fetch_add(1, Ordering::Relaxed);

                let sleep_ms = if is_active_state { 33 } else { 250 };
                let (lock, cvar) = &*notifier_bg;
                if let Ok(guard) = lock.lock() {
                    let _ = cvar.wait_timeout(guard, Duration::from_millis(sleep_ms));
                }
            }
        }));
    });

    AudioMonitorHandle {
        is_active: active,
        smtc_playing,
        peak_bits,
        source_kind,
        seq,
        mode: mode_atom,
        notifier,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smtc_backoff_schedules_and_recovers() {
        let t0 = Instant::now();
        let mut b = SmtcBackoff::default();
        assert!(b.can_poll(t0));

        b.record_failure(t0);
        assert!(!b.can_poll(t0 + Duration::from_secs(4)));
        assert!(b.can_poll(t0 + Duration::from_secs(5)));

        let t1 = t0 + Duration::from_secs(5);
        b.record_failure(t1);
        assert!(!b.can_poll(t1 + Duration::from_secs(14)));
        assert!(b.can_poll(t1 + Duration::from_secs(15)));

        let t2 = t1 + Duration::from_secs(15);
        b.record_failure(t2);
        assert!(!b.can_poll(t2 + Duration::from_secs(59)));
        assert!(b.can_poll(t2 + Duration::from_secs(60)));

        // Reset restores immediate polling (e.g. mode toggled back to MediaOnly)
        b.record_failure(t2 + Duration::from_secs(60));
        b.reset();
        assert!(b.can_poll(t2 + Duration::from_secs(60)));
    }

    #[test]
    fn smtc_backoff_caps_at_sixty_seconds_and_clears_on_recovery() {
        let t0 = Instant::now();
        let mut b = SmtcBackoff::default();
        assert!(b.can_poll(t0), "a fresh backoff must poll immediately");
        assert_eq!((b.fail_count, b.retry_after), (0, None));

        // 5 s -> 15 s -> 60 s, then the cap holds for every further failure.
        let mut now = t0;
        for (attempt, delay) in [5u64, 15, 60, 60, 60, 60].into_iter().enumerate() {
            b.record_failure(now);
            assert_eq!(b.fail_count, attempt as u32 + 1);
            assert_eq!(
                b.retry_after,
                Some(now + Duration::from_secs(delay)),
                "attempt {attempt} scheduled the wrong delay"
            );
            assert!(
                !b.can_poll(now),
                "attempt {attempt} polls right after failing"
            );
            assert!(
                !b.can_poll(now + Duration::from_millis(delay * 1_000 - 1)),
                "attempt {attempt} unblocked 1 ms early"
            );
            assert!(
                b.can_poll(now + Duration::from_secs(delay)),
                "attempt {attempt} still blocked at +{delay}s"
            );
            now += Duration::from_secs(delay);
        }

        // The cap is stable and never drifts, however long the outage lasts.
        b.record_failure(now);
        assert_eq!(b.fail_count, 7);
        assert_eq!(b.retry_after, Some(now + Duration::from_secs(60)));
        b.record_failure(now);
        assert_eq!(b.fail_count, 8);
        assert_eq!(b.retry_after, Some(now + Duration::from_secs(60)));

        // Switching back to MediaOnly (or Off) calls reset(): polling resumes at once.
        b.reset();
        assert_eq!((b.fail_count, b.retry_after), (0, None));
        assert!(b.can_poll(now));
        // A failure after the reset restarts the ladder at 5 s, not at the cap.
        b.record_failure(now);
        assert_eq!(b.retry_after, Some(now + Duration::from_secs(5)));
        assert!(!b.can_poll(now + Duration::from_secs(4)));

        // A successful poll clears a pending delay without waiting it out.
        b.record_failure(now);
        b.record_success();
        assert_eq!((b.fail_count, b.retry_after), (0, None));
        assert!(b.can_poll(now));
    }

    #[test]
    fn telemetry_atomic_slots_round_trip_their_wire_format() {
        // Peak level is published as raw f32 bits through an AtomicU32.
        let peak = AtomicU32::new(0.0f32.to_bits());
        for level in [0.0f32, 0.125, 0.5, 0.999, 1.0] {
            peak.store(level.to_bits(), Ordering::Relaxed);
            let read = f32::from_bits(peak.load(Ordering::Relaxed));
            assert_eq!(read, level, "peak {level} lost in the atomic round trip");
        }
        // The untouched slot decodes to silence, and the encoding is IEEE-754.
        assert_eq!(
            f32::from_bits(AtomicU32::new(0).load(Ordering::Relaxed)),
            0.0
        );
        peak.store(0.5f32.to_bits(), Ordering::Relaxed);
        assert_eq!(peak.load(Ordering::Relaxed), 0x3f00_0000);
        peak.store(1.0f32.to_bits(), Ordering::Relaxed);
        assert_eq!(peak.load(Ordering::Relaxed), 0x3f80_0000);

        // Source kind is a u8 tag; stale or garbage tags degrade to Unknown.
        let kind = AtomicU8::new(AudioSourceKind::Unknown as u8);
        for (tag, expected) in [
            (0u8, AudioSourceKind::Unknown),
            (1, AudioSourceKind::PeakMeter),
            (2, AudioSourceKind::SmtcMedia),
            (3, AudioSourceKind::Unknown),
            (u8::MAX, AudioSourceKind::Unknown),
        ] {
            kind.store(tag, Ordering::Relaxed);
            assert_eq!(
                AudioSourceKind::from_u8(kind.load(Ordering::Relaxed)),
                expected,
                "tag {tag} mapped to the wrong source kind"
            );
        }
        assert_eq!(
            [
                AudioSourceKind::Unknown as u8,
                AudioSourceKind::PeakMeter as u8,
                AudioSourceKind::SmtcMedia as u8,
            ],
            [0, 1, 2]
        );

        // AudioSyncMode round-trips through the shared mode atomic for every variant.
        let mode = AtomicU8::new(AudioSyncMode::Off.to_u8());
        for expected in [
            AudioSyncMode::Off,
            AudioSyncMode::MediaOnly,
            AudioSyncMode::AnyAudio,
        ] {
            mode.store(expected.to_u8(), Ordering::Relaxed);
            assert_eq!(
                AudioSyncMode::from_u8(mode.load(Ordering::Relaxed)),
                expected
            );
        }
        assert_eq!(
            [
                AudioSyncMode::Off.to_u8(),
                AudioSyncMode::MediaOnly.to_u8(),
                AudioSyncMode::AnyAudio.to_u8(),
            ],
            [0, 1, 2]
        );
        // Unknown mode bytes fall back to Off rather than enabling monitoring.
        assert_eq!(AudioSyncMode::from_u8(3), AudioSyncMode::Off);
        assert_eq!(AudioSyncMode::from_u8(u8::MAX), AudioSyncMode::Off);
    }
}
