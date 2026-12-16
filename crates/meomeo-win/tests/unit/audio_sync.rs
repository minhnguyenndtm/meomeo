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
