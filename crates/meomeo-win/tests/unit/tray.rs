use super::*;

#[test]
fn copy_utf16_null_always_terminates_and_avoids_surrogate_split() {
    let mut exact = [0xFFFFu16; 5];
    copy_utf16_null(&mut exact, "abcd");
    assert_eq!(
        exact,
        [b'a' as u16, b'b' as u16, b'c' as u16, b'd' as u16, 0]
    );

    let mut over = [0xFFFFu16; 5];
    copy_utf16_null(&mut over, "abcdef");
    assert_eq!(over[4], 0);
    assert_eq!(String::from_utf16(&over[..4]).unwrap(), "abcd");

    // Emoji takes 2 UTF-16 code units; slot 4 can hold 3 + NUL, so emoji at index 2..4 must not split
    let mut surr = [0xFFFFu16; 4];
    copy_utf16_null(&mut surr, "ab🐱cd");
    assert_eq!(surr[2], 0);
    assert_eq!(String::from_utf16(&surr[..2]).unwrap(), "ab");
}

#[test]
fn from_menu_id_maps_active_and_rejects_removed_legacy_ids() {
    assert_eq!(
        AppCommand::from_menu_id(CMD_OPEN_SETTINGS),
        Some(AppCommand::OpenSettings)
    );
    assert_eq!(AppCommand::from_menu_id(CMD_QUIT), Some(AppCommand::Quit));
    for legacy_id in [1010, 1020, 1040, 1051, 1060, 1075, 1080] {
        assert_eq!(AppCommand::from_menu_id(legacy_id), None);
    }
}

/// Boundary matrix for the UTF-16 tray-string writer: empty input, exact fit, Vietnamese
/// BMP diacritics, and surrogate-pair truncation right at the terminator slot.
#[test]
fn copy_utf16_null_boundary_matrix() {
    // (1) Empty input writes only the terminator and leaves the rest of the buffer untouched.
    let mut empty = [0xFFFFu16; 4];
    copy_utf16_null(&mut empty, "");
    assert_eq!(empty, [0, 0xFFFF, 0xFFFF, 0xFFFF]);

    // A one-unit buffer can hold the terminator only, never text.
    let mut one_unit = [0xFFFFu16; 1];
    copy_utf16_null(&mut one_unit, "cat");
    assert_eq!(one_unit, [0]);

    // (2) Exact-fit ASCII: char count == dst.len() - 1 is copied verbatim.
    let mut ascii_exact = [0xFFFFu16; 5];
    copy_utf16_null(&mut ascii_exact, "abcd");
    assert_eq!(ascii_exact, [0x0061, 0x0062, 0x0063, 0x0064, 0]);
    assert_eq!(String::from_utf16(&ascii_exact[..4]).unwrap(), "abcd");

    // One character too many is dropped whole; the stored prefix stays "abcd".
    let mut ascii_over = [0xFFFFu16; 5];
    copy_utf16_null(&mut ascii_over, "abcde");
    assert_eq!(ascii_over, [0x0061, 0x0062, 0x0063, 0x0064, 0]);

    // (3) Vietnamese diacritics are BMP code points: one UTF-16 unit each, so the exact-fit
    // buffer round-trips and truncation lands on a character boundary.
    let vietnamese = "Ti\u{1EBF}ng Vi\u{1EC7}t"; // "Tiếng Việt" (10 UTF-16 units)
    let units: Vec<u16> = vietnamese.encode_utf16().collect();
    assert_eq!(units.len(), 10, "Vietnamese sample must stay in the BMP");
    assert_eq!(units[2], 0x1EBF, "U+1EBF must be a single UTF-16 unit");
    assert_eq!(units[8], 0x1EC7, "U+1EC7 must be a single UTF-16 unit");

    let mut vi_exact = [0xFFFFu16; 11];
    copy_utf16_null(&mut vi_exact, vietnamese);
    assert_eq!(vi_exact[10], 0);
    assert_eq!(&vi_exact[..10], units.as_slice());

    let mut vi_trunc = [0xFFFFu16; 6]; // 5 usable units -> "Tiếng"
    copy_utf16_null(&mut vi_trunc, vietnamese);
    assert_eq!(vi_trunc[5], 0);
    assert_eq!(String::from_utf16(&vi_trunc[..5]).unwrap(), "Ti\u{1EBF}ng");

    // (4) Surrogate pairs must fit completely or be rejected completely, so the writer can
    // never leave an unpaired high surrogate behind. "a🐱" is 1 + 2 = 3 UTF-16 units.
    let mut pair_fits = [0xFFFFu16; 4];
    copy_utf16_null(&mut pair_fits, "a\u{1F431}");
    assert_eq!(pair_fits, [0x0061, 0xD83D, 0xDC31, 0]);
    assert_eq!(String::from_utf16(&pair_fits[..3]).unwrap(), "a\u{1F431}");

    // One unit short: the emoji is dropped entirely and only "a" plus the terminator remains.
    let mut pair_split = [0xFFFFu16; 3];
    copy_utf16_null(&mut pair_split, "a\u{1F431}");
    assert_eq!(pair_split, [0x0061, 0, 0xFFFF]);

    // The pair does not even fit at slot 0: only the terminator is written.
    let mut pair_no_room = [0xFFFFu16; 2];
    copy_utf16_null(&mut pair_no_room, "\u{1F431}!");
    assert_eq!(pair_no_room, [0, 0xFFFF]);

    // Every capacity yields a NUL-terminated, valid UTF-16 prefix of "a🐱b"; from_utf16
    // rejects lone surrogates, so this also proves no pair is ever split.
    let expected = ["", "a", "a", "a\u{1F431}", "a\u{1F431}b"];
    for len in 1..=5usize {
        let mut buf = vec![0xFFFFu16; len];
        copy_utf16_null(&mut buf, "a\u{1F431}b");
        let nul = buf.iter().position(|unit| *unit == 0).expect("terminator");
        assert!(
            nul < len,
            "buffer of {len} units must keep a terminator slot"
        );
        assert!(
            buf[nul + 1..].iter().all(|unit| *unit == 0xFFFF),
            "units after the terminator must stay untouched for len {len}"
        );
        assert_eq!(
            String::from_utf16(&buf[..nul]).expect("prefix must be valid UTF-16"),
            expected[len - 1],
            "truncation at capacity {len}"
        );
    }
}

/// Static command coverage, the dynamic custom-skin / frame-pack index ranges, and the
/// retired legacy ids that must stay unmapped.
#[test]
fn from_menu_id_dynamic_ranges_and_retired_legacy_ids() {
    // Active static commands keep a one-to-one mapping.
    let active = [
        (CMD_OPEN_SETTINGS, AppCommand::OpenSettings),
        (CMD_TOGGLE_ROAM, AppCommand::ToggleRoam),
        (CMD_TOGGLE_MUSIC, AppCommand::ToggleMusic),
        (CMD_TOGGLE_LASER, AppCommand::ToggleLaserPointer),
        (
            CMD_AUDIO_OFF,
            AppCommand::SetAudioSyncMode(AudioSyncMode::Off),
        ),
        (
            CMD_AUDIO_ANY,
            AppCommand::SetAudioSyncMode(AudioSyncMode::AnyAudio),
        ),
        (
            CMD_BEAT_SENS_LOW,
            AppCommand::SetBeatSensitivity(BeatSensitivity::Low),
        ),
        (
            CMD_POMO_START_OR_PAUSE,
            AppCommand::PomodoroStartOrTogglePause,
        ),
        (CMD_SKIN_CALICO, AppCommand::SetSkin(SkinId::Calico)),
        (
            CMD_ACC_CROWN,
            AppCommand::SetHeadAccessory(HeadAccessory::Crown),
        ),
        (CMD_OPEN_SKINS_FOLDER, AppCommand::OpenSkinsFolder),
        (CMD_RESET_POSITION, AppCommand::ResetPosition),
        (CMD_MUTE_ALL_SOUNDS, AppCommand::ToggleMuteAllSounds),
        (CMD_FULL_CLICK_THROUGH, AppCommand::ToggleFullClickThrough),
        (CMD_CHECK_UPDATES, AppCommand::CheckUpdates),
        (CMD_QUIT, AppCommand::Quit),
    ];
    for (id, expected) in active {
        assert_eq!(
            AppCommand::from_menu_id(id),
            Some(expected),
            "static menu id {id}"
        );
    }

    // The pomodoro status row is display-only (added with MF_GRAYED), so it never dispatches.
    assert_eq!(AppCommand::from_menu_id(CMD_POMO_STATUS), None);

    // Custom skins: CMD_CUSTOM_SKIN_BASE .. +16 -> indices 0..=15, covering start/middle/end.
    for index in 0..16u16 {
        let id = CMD_CUSTOM_SKIN_BASE + index;
        assert_eq!(
            AppCommand::from_menu_id(id),
            Some(AppCommand::SelectCustomSkin(usize::from(index))),
            "custom skin menu id {id}"
        );
    }
    // Boundaries: the NONE sentinel sits directly below the range and keeps its own command,
    // while ids past the 16 rendered slots are unmapped.
    assert_eq!(
        AppCommand::from_menu_id(CMD_CUSTOM_SKIN_BASE - 1),
        Some(AppCommand::ClearCustomSkin)
    );
    assert_eq!(AppCommand::from_menu_id(CMD_CUSTOM_SKIN_BASE + 16), None);
    assert_eq!(AppCommand::from_menu_id(CMD_CUSTOM_SKIN_BASE + 17), None);

    // Frame packs: CMD_FRAME_PACK_BASE .. +16 -> indices 0..=15, covering start/middle/end.
    for index in 0..16u16 {
        let id = CMD_FRAME_PACK_BASE + index;
        assert_eq!(
            AppCommand::from_menu_id(id),
            Some(AppCommand::SelectFramePackIndex(usize::from(index))),
            "frame pack menu id {id}"
        );
    }
    assert_eq!(
        AppCommand::from_menu_id(CMD_FRAME_PACK_BASE - 1),
        Some(AppCommand::SelectFramePack(None))
    );
    assert_eq!(AppCommand::from_menu_id(CMD_FRAME_PACK_BASE + 16), None);

    // Retired legacy ids no longer have CMD_* constants and must not be re-claimed by the
    // dynamic ranges; ids just outside those ranges must stay unmapped as well.
    for legacy_id in [
        0u16,
        1,
        1010,
        1020,
        1040,
        1051,
        1060,
        1075,
        1080,
        1098,
        1117,
        1118,
        1119,
        1129,
        1147,
        1148,
        u16::MAX,
    ] {
        assert_eq!(
            AppCommand::from_menu_id(legacy_id),
            None,
            "retired legacy id {legacy_id}"
        );
    }

    // Full sweep: only the 16 rendered slots per dynamic range can ever be produced, because
    // the menu builder renders at most 16 custom skins / frame packs.
    for id in 0..=u16::MAX {
        if let Some(AppCommand::SelectCustomSkin(index) | AppCommand::SelectFramePackIndex(index)) =
            AppCommand::from_menu_id(id)
        {
            assert!(
                index < 16,
                "menu id {id} produced unreachable dynamic index {index}"
            );
        }
    }
}
