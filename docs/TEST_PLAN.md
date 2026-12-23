# Kế hoạch Kiểm thử (Test Plan) — MeoMeo Desktop Pet

Tài liệu này mô tả bộ kiểm thử tự động được bổ sung cho toàn bộ workspace MeoMeo: mỗi
tính năng trong [`.ai-workflow/FEATURE_TREE.md`](../.ai-workflow/FEATURE_TREE.md) có một
suite riêng, liệt kê đầy đủ từng test case và điều nó kiểm chứng.

- **Tổng số test toàn workspace hiện tại (`v1.3` / `feat/v1.3-mega`):** **432** = **427** Rust tests (`277` `meomeo-core` [100 unit + 177 integration] + `73` `meomeo-render` [31 unit + 42 integration] + `3` `meomeo-preview` [3 unit] + `74` `meomeo-win` [74 unit trong 10 file]) + **5** Python QA CLI tests (`scripts/test_process_frame_pack.py`).
- **Tính chất thay đổi:** bổ sung `f11_fuzz_properties`, `f11_png_fuzz`, `meomeo-preview`, `scripts/test_process_frame_pack.py`, regression tests `layered`/`main`/`settings_ui`/`config_io`/`updater`/`input`/`f06`, không thêm dependency Cargo mới.

---

## 1. Cách chạy

```powershell
# Nếu %TEMP% bị giới hạn quyền ghi trên Windows:
New-Item -ItemType Directory -Force -Path 'target\tmp' | Out-Null
$env:TEMP = (Resolve-Path 'target\tmp').Path
$env:TMP = $env:TEMP

# Toàn bộ (khuyến nghị trước khi commit)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -j 1 -- -D warnings
cargo test --workspace --locked

# Các crate thuần Rust (chạy được cả khi máy local thiếu linker MSVC/MinGW)
cargo test -p meomeo-core -p meomeo-render -p meomeo-preview --locked -j 1

# Từng suite tính năng
cargo test -p meomeo-core  --test f01_desk_keyboard
cargo test -p meomeo-core  --test f01b_desk_brain_behaviors   # Batch 1
cargo test -p meomeo-core  --test f02_roam_perch_laser
cargo test -p meomeo-core  --test f02b_roam_companion_lifecycle  # Batch 2
cargo test -p meomeo-core  --test f03_audio_sync
cargo test -p meomeo-core  --test f04_pomodoro
cargo test -p meomeo-core  --test f05_config_skins_packs
cargo test -p meomeo-core  --test f08_i18n
cargo test -p meomeo-core  --test f10_privacy
cargo test -p meomeo-core  --test f11_fuzz_properties         # v1.3 fuzz/property
cargo test -p meomeo-render --test f05b_frame_pack_and_renderer  # Batch 3
cargo test -p meomeo-render --test f06_render_props_chart
cargo test -p meomeo-render --test f11_png_fuzz               # v1.3 PNG fuzz
cargo test -p meomeo-preview --locked                         # v1.3 preview invariants
cargo test -p meomeo-win                 # gồm F07 Settings UI + F09 hotkeys/updater (yêu cầu linker)
cargo test -p meomeo-win config_io::tests   # Batch 4B-2
cargo test -p meomeo-win tray::tests        # Batch 4B-1

# Python QA CLI (Pillow frame pack post-processor)
python -m unittest discover -s scripts -p "test_*.py" -v
```

> **Lưu ý khi đọc kết quả trên Windows:** `cargo test` đôi khi thoát với mã `1` dù mọi
> target đều in `test result: ok`. Hãy đánh giá theo từng dòng `test result:` và sự
> xuất hiện của `FAILED`, không chỉ theo exit code.

Thời gian chạy tham khảo (máy debug, `--workspace`): ~40 s; riêng target `meomeo-win`
~20 s vì có kiểm tra vòng đời cửa sổ/GDI thật.

---

## 2. Ánh xạ suite ↔ cây tính năng

Tên file test dùng đánh số riêng F01–F10 (theo *khu vực code*), không trùng hoàn toàn
với đánh số F01–F10 của `FEATURE_TREE.md`. Bảng dưới là cầu nối giữa hai cách đánh số:
hậu tố `b` (`f01b`, `f02b`) là các suite **bổ sung của chiến dịch tăng coverage**
(Batch 1, Batch 2) — chúng mở rộng F01/F02 chứ không thay thế suite gốc.

| Suite (file test) | Crate | Phủ nhóm tính năng trong `FEATURE_TREE.md` |
| :--- | :--- | :--- |
| `f01_desk_keyboard` | `meomeo-core` | **F01** Desk Mode: raw input, keycap/popup, KPM/Turbo, vuốt ve |
| `f01b_desk_brain_behaviors` | `meomeo-core` | **F01** Desk Mode (Batch 1): Daily Rhythm, Gentle Nudge, bubble priority, Turbo hysteresis, Hunting |
| `f02_roam_perch_laser` | `meomeo-core` | **F02** Roam Mode: nhảy xuống/dạo/đậu cửa sổ/laser |
| `f02b_roam_companion_lifecycle` | `meomeo-core` | **F02** Roam Mode (Batch 2): manual music, roam heart, hành trình về nhà, perch, taskbar band, repertoire |
| `f03_audio_sync` | `meomeo-core` | **F03** Smart Audio Sync: beat, BPM, sensitivity |
| `f04_pomodoro` | `meomeo-core` | **F04** Pomodoro + thống kê 7 ngày, streak |
| `f05_config_skins_packs` | `meomeo-core` | **F09.1–F09.3** config/sanitize/migration + **F05.2–F05.4** skin/palette/frame pack |
| `f05b_frame_pack_and_renderer` | `meomeo-render` | **F05.1–F05.6** (Batch 3): custom frame pack, ảnh indexed/16-bit, accessory, flip, fallback Desk/Roam |
| `f06_render_props_chart` | `meomeo-render` | **F05.1–F05.6** sprite/bubble/đồ thị/chart PNG & scale |
| `f07_*` (trong `tests/unit/settings_ui.rs`) | `meomeo-win` | **F06.1–F06.4** Settings UI, preview, thông báo lỗi skin |
| `f08_i18n` | `meomeo-core` | **i18n** Vi/En dùng xuyên suốt F01–F09 |
| `f09_*` (trong `tests/unit/hotkeys.rs`, `tests/unit/updater.rs`) | `meomeo-win` | **F07** Global Hotkeys, **F09.4** Auto-update |
| `f10_privacy` | `meomeo-core` | **A.2 Auth & Privacy** — không mạng, không dấu vết máy |
| `f11_fuzz_properties` | `meomeo-core` | **v1.3 Fuzz / Property** — `CatBrain` 100k ticks, `Config` TOML fuzz, lịch 2000–2100 |
| `f11_png_fuzz` | `meomeo-render` | **v1.3 PNG Fuzz** — `decode_png_rgba` 500 mẫu lỗi/cắt cụt & guard tràn số |
| `meomeo-preview` (unit) | `meomeo-preview` | **F10.1** Preview invariants, `unpremultiply`, icon `.ico` `16..256` |
| `layered` (unit) | `meomeo-win` | **F02/F09** Fullscreen heuristic & `LayeredSurface` P1 null/unallocated guards |
| `scripts/test_process_frame_pack.py` | `scripts/` | **F10.3** Python QA CLI: chroma-key, despill, 1x/2x/4x HiDPI, `qa_report`, Unicode/space paths |

Toàn bộ unit test của cả workspace đều đã được tách khỏi `src/` sang `tests/unit/` và gắn
lại bằng shim `#[cfg(test)] #[path = "../tests/unit/<module>.rs"] mod tests;` (sau Tier 2 refactor:
`brain.rs` → `brain/{mod,desk,perch,roam}.rs`, `meomeo-win/src/main.rs` → `{main,app_state,render_loop,commands,wnd_procs}.rs`,
`settings_ui/pages.rs` → `settings_ui/pages/{mod,general,appearance,frame_pack,audio,pomodoro,hotkeys}.rs`):

- `meomeo-core` (`crates/meomeo-core/tests/unit/*.rs`, 7 file / 100 unit test) và
  `meomeo-render` (`crates/meomeo-render/tests/unit/lib.rs`, 31 unit test) có `lib.rs`,
  còn các integration suite nằm ở `crates/*/tests/f*.rs`.
- `meomeo-win` là crate **binary-only** (không có `lib.rs`), nên test của nó **không** dùng
  được `crates/meomeo-win/tests/*.rs` như integration test thông thường (mỗi file ở đó sẽ
  thành một binary riêng và không thấy được `crate::`). Vì vậy toàn bộ test nằm ở
  `crates/meomeo-win/tests/unit/*.rs` (10 file, 74 test, gồm `layered.rs` và `../../tests/unit/settings_ui.rs`
  cho `settings_ui/mod.rs`). Crate đặt `autotests = false` trong `Cargo.toml` để Cargo
  không tự phát hiện `tests/unit/main.rs` thành integration test target thừa (xem mục 4).
- `meomeo-preview` có 3 unit test trực tiếp trong `crates/meomeo-preview/src/main.rs`.

---

## 3. Chi tiết từng suite

### 3.1. `f01_desk_keyboard` — Desk Mode: bàn phím, keycap, KPM, vuốt ve

**File:** `crates/meomeo-core/tests/f01_desk_keyboard.rs` — **31 test**
**Nguồn:** `input.rs` (`PhysicalKey`, `KeycapSpec`, `PawZone`, `KpmTracker`,
`PettingDetector`, `InputSnapshot`), `brain.rs` (turbo typing, paw depth).

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `layout_keycaps_never_overlap_within_a_row` | Không có hai keycap nào chồng lấn trong cùng hàng (kể cả cap rộng như `Space`, `Shift`). |
| 2 | `layout_rows_are_normalized_and_cover_the_full_keyboard_width` | 5 hàng (14/14/13/13/9) chuẩn hoá `u_x`/`u_w` về `[0,1]` và phủ kín bề ngang bàn phím. |
| 3 | `keycap_centres_stay_inside_the_desk_canvas` | Mọi tâm keycap nằm trong canvas Desk 360×320 sau khi chiếu. |
| 4 | `desk_projection_is_rotated_180_degrees` | Phép chiếu Desk lật 180° đúng như bàn phím nhìn từ phía mèo. |
| 5 | `space_is_one_wide_cap_in_the_centre_zone` | `Space` là **một** cap rộng 6.25u duy nhất, thuộc vùng `Center`. |
| 6 | `paw_zones_band_the_keyboard_from_outer_to_inner` | 5 vùng tay xếp đúng thứ tự `LeftOuter → LeftInner → Center → RightInner → RightOuter`. |
| 7 | `paw_zones_match_the_documented_hand_map` | Bản đồ tay đúng tài liệu (mỗi vùng gồm các phím kỳ vọng). |
| 8 | `only_physical_modifier_keys_are_flagged_as_modifiers` | Chỉ Ctrl/Alt/Shift/Win được đánh dấu modifier, không có phím thường lọt vào. |
| 9 | `raw_scancodes_decode_to_the_expected_physical_keys` | Bảng scancode Set-1 → `PhysicalKey` ánh xạ đúng cho các phím đại diện (chữ, số, dấu, F-key, phím điều hướng). |
| 10 | `vk_fallback_handles_keyboards_without_scancodes` | Fallback VK (bàn phím không gửi scancode) vẫn decode đúng. |
| 11 | `extra_keys_are_redirected_onto_drawn_keycaps` | Phím không được vẽ (num pad, media…) được quy về keycap gần nhất thay vì biến mất. |
| 12 | `a_keystroke_opens_one_popup_at_the_keycap_centre` | Một lần gõ mở đúng một popup, toạ độ tâm trùng tâm keycap. |
| 13 | `popups_expire_after_065_seconds` | Popup tự tắt sau 0.65 s. |
| 14 | `popups_are_capped_at_six_so_fast_typing_cannot_flood_the_screen` | Gõ nhanh liên tục không bao giờ vượt quá 6 popup. |
| 15 | `holding_a_modifier_then_a_letter_merges_into_one_chord_popup` | Giữ modifier rồi gõ phím → gộp thành **một** popup tổ hợp `CTRL+K` thay vì hai popup rời. |
| 16 | `stacked_modifiers_show_the_full_prefix` | Nhiều modifier cùng lúc hiển thị đủ tiền tố theo thứ tự chuẩn. |
| 17 | `repeated_keydown_without_keyup_is_not_a_new_keystroke` | Auto-repeat của OS (keydown lặp) không tính là phím mới. |
| 18 | `stuck_modifiers_are_released_by_the_timeout` | Modifier "kẹt" (mất sự kiện keyup) được nhả sau `MODIFIER_STUCK_TIMEOUT_SECS = 2.5 s`. |
| 19 | `kpm_counts_presses_inside_the_rolling_minute` | KPM đếm đúng số lần nhấn trong cửa sổ trượt 60 s. |
| 20 | `kpm_buckets_age_out_one_second_at_a_time` | Bucket KPM già đi theo từng giây và bị loại khỏi tổng. |
| 21 | `snapshot_exposes_input_and_clears_per_tick_state` | `InputSnapshot` trả state trong tick hiện tại rồi tự xoá phần "một lần" cho tick sau. |
| 22 | `held_paw_depth_follows_the_most_recent_key_of_each_hand` | Độ sâu bàn tay mỗi bên bám theo phím gần nhất của tay đó (hai tay độc lập). |
| 23 | `unmapped_keys_still_wake_the_cat_and_stroke_the_centre` | Phím không map được vẫn đánh thức mèo và tính vào nhịp gõ giữa bàn phím. |
| 24 | `mouse_buttons_only_wake_the_cat_on_press` | Chuột chỉ đánh thức lúc nhấn, không đánh thức khi nhả. |
| 25 | `petting_needs_a_full_140px_stroke_before_reacting` | Vuốt ve chỉ kích hoạt khi tích luỹ đủ 140 px trong hitbox đầu. |
| 26 | `heart_is_rate_limited_but_the_pose_stays_petted` | Bong bóng `Heart` bị giới hạn tần suất nhưng pose "được vuốt" vẫn giữ. |
| 27 | `stopping_the_stroke_lets_the_pet_reaction_fade` | Ngừng vuốt → phản ứng mờ dần rồi về idle. |
| 28 | `fast_cursor_shakes_do_not_count_as_petting` | Lắc chuột nhanh (> 1400 px/s) không tính là vuốt ve. |
| 29 | `slow_drags_and_outside_hitbox_do_not_count_as_petting` | Di chuyển quá chậm (< 60 px/s) hoặc ngoài hitbox không kích hoạt. |
| 30 | `disabling_petting_stops_the_reaction_immediately` | Tắt `petting_enabled` dừng phản ứng ngay lập tức. |
| 31 | `diagonal_strokes_use_euclidean_distance` | Vuốt chéo dùng khoảng cách Euclid (không phải tổng |dx|+|dy|). |

### 3.2. `f02_roam_perch_laser` — Roam Mode, đậu cửa sổ, laser

**File:** `crates/meomeo-core/tests/f02_roam_perch_laser.rs` — **34 test**
**Nguồn:** `brain.rs` (`Rect`, `clamp_window_pos`, leaving arc, auto-roam, laser chase,
perch sync), hằng số canvas/zone.

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `rect_center_is_the_midpoint_of_the_rectangle` | `Rect::center()` trả trung điểm chính xác. |
| 2 | `clamp_window_pos_keeps_the_window_fully_inside_the_work_area` | Cửa sổ luôn nằm trọn trong work area sau khi clamp. |
| 3 | `clamp_window_pos_supports_negative_monitor_origins` | Hỗ trợ màn hình phụ có gốc toạ độ âm. |
| 4 | `clamp_window_pos_pins_to_the_origin_when_the_window_is_larger_than_the_area` | Cửa sổ lớn hơn vùng làm việc bị ghim về gốc. |
| 5 | `clamp_window_pos_treats_a_zero_sized_window_as_one_pixel` | Kích thước 0 được xử lý như 1 px (không chia cho 0, không panic). |
| 6 | `send_roaming_moves_the_cat_into_the_roam_window` | Lệnh roam chuyển mèo sang cửa sổ Roam 200×200. |
| 7 | `the_leaving_arc_lifts_the_cat_above_its_straight_path` | Cú nhảy xuống bàn có vòng cung nâng lên trên đường thẳng nối. |
| 8 | `the_cat_lands_inside_the_work_area_after_hopping_off_the_desk` | Điểm hạ cánh luôn nằm trong work area. |
| 9 | `send_roaming_is_a_no_op_while_already_away` | Gọi roam khi đã ở ngoài là no-op (không reset vị trí). |
| 10 | `auto_roam_waits_for_the_configured_idle_minutes` | Tự roam chỉ sau đúng `idle_minutes`. |
| 11 | `idle_minutes_zero_disables_automatic_roaming` | `idle_minutes = 0` tắt hoàn toàn auto-roam. |
| 12 | `suppress_auto_roam_keeps_a_focusing_cat_at_the_desk` | Khi Pomodoro đang Focus, mèo không tự bỏ bàn. |
| 13 | `taskbar_roam_zone_lands_on_the_bottom_edge` | Roam zone "taskbar" hạ cánh ở mép dưới màn hình. |
| 14 | `wake_input_runs_the_cat_home_to_the_desk` | Có input bàn phím/chuột → mèo chạy về bàn. |
| 15 | `call_back_aborts_the_leaving_hop` | Gọi về giữa lúc đang nhảy xuống thì huỷ cú nhảy. |
| 16 | `home_position_is_restored_after_a_full_round_trip` | Đi rồi về thì toạ độ Desk khôi phục đúng. |
| 17 | `walk_moves_toward_the_target_at_ninety_five_pixels_per_second` | Tốc độ đi bộ đúng `ROAM_WALK_SPEED_PX_S = 95`. |
| 18 | `walking_facing_follows_the_target` | Hướng mặt (`Facing`) lật theo hướng mục tiêu. |
| 19 | `idle_roam_actions_do_not_drift` | Các pose idle khi roam không tự trôi vị trí theo thời gian. |
| 20 | `drag_roam_clamps_to_the_work_area` | Kéo thả mèo bị clamp trong work area. |
| 21 | `drag_roam_pins_to_the_taskbar_edge` | Thả gần taskbar thì dính vào mép. |
| 22 | `ending_a_drag_hands_control_back_to_the_brain` | Kết thúc kéo trả quyền điều khiển về state machine. |
| 23 | `suppress_roam_wake_ignores_input_for_the_grace_window` | Trong "grace window" sau khi roam, input không gọi mèo về. |
| 24 | `input_right_after_being_sent_roaming_does_not_recall_the_cat` | Input ngay sau lệnh roam không kéo mèo về tức thì. |
| 25 | `laser_pointer_pulls_the_cat_out_of_the_desk` | Bật laser kéo mèo rời bàn. |
| 26 | `laser_pointer_off_settles_the_cat_without_waking` | Tắt laser để mèo ổn định lại mà không bị coi là "bị đánh thức". |
| 27 | `laser_chase_ignores_wake_input` | Đang đuổi laser thì input không chen ngang gọi về. |
| 28 | `the_cat_pounces_when_the_laser_comes_close` | Laser tới gần `POUNCE_TRIGGER_DIST_PX = 55` thì mèo vồ. |
| 29 | `pounce_cooldown_prevents_immediate_repeats` | Cooldown `1.2 s` chặn vồ liên tiếp. |
| 30 | `perch_sync_keeps_a_cat_on_a_still_valid_window` | Cửa sổ đích còn hợp lệ → mèo giữ nguyên chỗ đậu. |
| 31 | `perch_sync_drops_a_cat_whose_window_disappeared` | Cửa sổ đóng → mèo rời chỗ đậu. |
| 32 | `syncing_a_different_perch_set_releases_the_old_window` | Đổi tập cửa sổ → nhả cửa sổ cũ. |
| 33 | `disabling_window_perching_takes_the_cat_off_its_perch` | Tắt `roam_window_perching` gỡ mèo khỏi perch. |
| 34 | `narrow_windows_are_not_used_as_perches` | Cửa sổ quá hẹp không được dùng làm chỗ đậu. |

### 3.3. `f03_audio_sync` — Đồng bộ nhạc (beat/BPM/sensitivity)

**File:** `crates/meomeo-core/tests/f03_audio_sync.rs` — **12 test**
**Nguồn:** `audio.rs` (`AudioReactiveState`, `AudioSourceKind`, envelope tau 0.060/0.180,
dải BPM 75–165).

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `output_defaults_to_silence_at_the_fallback_tempo` | Trạng thái mặc định = im lặng + BPM fallback `110`. |
| 2 | `telemetry_defaults_to_inactive` | `AudioTelemetry` mặc định không hoạt động. ⚠️ *Đây là type dữ liệu cục bộ, không phải telemetry mạng — xem F10.* |
| 3 | `source_kind_decodes_the_persisted_integers` | `AudioSourceKind` decode đúng `0/1/2` từ config đã lưu. |
| 4 | `a_constant_loud_signal_builds_energy_without_fake_beats` | Tín hiệu to đều → năng lượng tăng nhưng **không** sinh beat giả. |
| 5 | `pulses_are_detected_as_beats_and_reported_as_a_tempo` | Chuỗi xung đúng nhịp → nhận beat và ước lượng BPM. |
| 6 | `bpm_estimate_never_leaves_the_supported_range` | BPM luôn kẹp trong `[75, 165]`. |
| 7 | `silence_pulls_every_reactive_field_back_to_idle` | Im lặng kéo mọi trường phản ứng về 0/idle. |
| 8 | `out_of_range_peak_levels_are_clamped` | Peak level ngoài `[0,1]` bị kẹp. |
| 9 | `non_finite_inputs_are_ignored_instead_of_poisoning_the_state` | `NaN`/`inf` bị bỏ qua, không làm hỏng state. |
| 10 | `oversized_timesteps_are_clamped_to_one_hundred_milliseconds` | `dt` lớn bị kẹp về 100 ms (chống nhảy cóc khi app bị treo). |
| 11 | `higher_sensitivity_reacts_at_least_as_strongly` | `High` phản ứng mạnh ≥ `Low` với cùng input. |
| 12 | `beat_pulse_spikes_then_decays_between_beats` | Xung beat tăng vọt rồi tắt dần giữa hai beat. |

### 3.4. `f04_pomodoro` — Pomodoro & thống kê 7 ngày

**File:** `crates/meomeo-core/tests/f04_pomodoro.rs` — **28 test**
**Nguồn:** `pomodoro.rs` (date math, `PomodoroTimer`, `PomodoroHud`, `PomodoroChartBar`).

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `ymd_conversion_round_trips` | `parse_ymd_to_days` ↔ `days_to_ymd` khứ hồi chính xác. |
| 2 | `epoch_and_neighbouring_days_are_anchored` | Mốc ngày và các ngày kề đúng. |
| 3 | `leap_year_rules_are_respected` | Quy tắc năm nhuận (29/02). |
| 4 | `invalid_dates_are_rejected_instead_of_guessed` | Ngày sai (`2024-02-31`, rỗng…) bị từ chối, không đoán bừa. |
| 5 | `weekday_indices_match_known_anchors` | `weekday_from_days` khớp mốc thứ đã biết (`(days+3) mod 7`). |
| 6 | `seven_day_bars_end_on_today_and_leave_gaps_empty` | 7 cột kết thúc ở hôm nay, ngày thiếu = 0. |
| 7 | `seven_day_bars_survive_an_unparsable_today` | `today` không parse được vẫn trả mảng 7 phần tử hợp lệ. |
| 8 | `seven_day_bars_handle_a_month_boundary` | Băng qua ranh giới tháng vẫn đúng thứ tự ngày. |
| 9 | `streak_line_is_formatted_for_both_languages` | Chuỗi streak định dạng đúng cho Vi và En. |
| 10 | `presets_report_their_durations` | `Classic/DeepWork/Sprint` = (25,5,15)/(50,10,20)/(15,3,10). |
| 11 | `preset_lookup_matches_the_configured_durations` | Tra preset theo bộ thời lượng cấu hình đúng. |
| 12 | `the_timer_starts_off_and_hides_the_hud` | Mặc định `Off`, HUD ẩn. |
| 13 | `start_enters_focus_and_the_hud_counts_down` | Start → `Focus`, HUD đếm lùi. |
| 14 | `pause_freezes_the_countdown_and_resume_continues_it` | Pause đóng băng, resume chạy tiếp đúng chỗ. |
| 15 | `completing_focus_moves_to_a_short_break_and_reports_it` | Hết Focus → ShortBreak + phát event. |
| 16 | `every_fourth_focus_leads_to_a_long_break_and_resets_the_cycle` | Phiên thứ 4 → LongBreak và reset chu kỳ. |
| 17 | `auto_repeat_off_stops_the_timer_after_the_break` | `auto_repeat = false` dừng sau break. |
| 18 | `skipping_focus_does_not_count_toward_the_cycle` | Skip Focus không tính vào chu kỳ 4 phiên. |
| 19 | `skipping_from_off_is_a_no_op` | Skip khi đang Off không làm gì. |
| 20 | `stop_clears_phase_state_and_hud` | Stop xoá phase + ẩn HUD. |
| 21 | `bad_timesteps_never_advance_the_timer` | `dt` âm/NaN/0 không đẩy đồng hồ. |
| 22 | `durations_are_clamped_when_syncing_from_config` | `sync_config` kẹp 1–120 / 1–60 / 1–90 / 1–12. |
| 23 | `hud_labels_cover_every_phase` | Mọi phase đều có nhãn HUD. |
| 24 | `tray_summary_reports_daily_totals_and_the_live_phase` | Tooltip tray gộp tổng trong ngày + phase đang chạy. |
| 25 | `daily_counters_reset_when_the_date_rolls_over` | Sang ngày mới reset bộ đếm ngày. |
| 26 | `today_counters_are_backfilled_into_an_empty_history` | Hôm nay được ghi bù vào history rỗng. |
| 27 | `the_streak_breaks_after_a_missed_day` | Bỏ lỡ một ngày → streak về 0 (best streak giữ). |
| 28 | `history_is_pruned_to_the_chart_window` | History cắt còn đúng cửa sổ 7 ngày của biểu đồ. |

### 3.5. `f05_config_skins_packs` — Config, sanitize, skin, palette, frame pack

**File:** `crates/meomeo-core/tests/f05_config_skins_packs.rs` — **39 test**
**Nguồn:** `config.rs` (`Config`, `sanitize`, TOML round-trip, hotkey binding, `SkinId`,
`validate_custom_skin_name`, `FramePackManifest`, `CustomPalette`, `MonitorGeometry`).

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `sanitize_clamps_scale_and_opacity` | `scale` kẹp ≥ 0.6, `opacity` kẹp 0.4–1.0. |
| 2 | `sanitize_clamps_every_bounded_range` | Mọi khoảng số (idle, KPM, nudge, pomodoro…) kẹp đúng cả cận dưới và trên. |
| 3 | `sanitize_upgrades_a_legacy_schema_version` | `schema_version = 0` được nâng lên bản hiện tại, version tương lai giữ nguyên. |
| 4 | `sanitize_normalizes_and_dedupes_hotkeys` | Hotkey được chuẩn hoá bit và loại bỏ tổ hợp trùng. |
| 5 | `sanitize_clears_unsafe_paths` | `custom_skin`/`active_frame_pack` chứa `..` hoặc `/` bị xoá; tên hợp lệ được trim. |
| 6 | `sanitize_repairs_the_history_list` | History: bỏ ngày rác, gộp trùng theo max, sắp xếp tăng dần. |
| 7 | `sanitize_keeps_the_best_streak_at_least_as_high_as_the_current` | `best_streak ≥ current_streak` sau sanitize. |
| 8 | `an_empty_document_yields_working_defaults` | TOML rỗng → `Config::default()` dùng được. |
| 9 | `partial_documents_keep_the_missing_defaults` | File thiếu field vẫn giữ default cho field thiếu (`#[serde(default)]`). |
| 10 | `unknown_fields_are_tolerated` | Field lạ (từ bản cũ/mới) không làm hỏng parse. |
| 11 | `malformed_documents_surface_an_error` | TOML hỏng trả `Err`, không panic. |
| 12 | `config_survives_a_toml_round_trip` | Serialize → parse lại giữ nguyên toàn bộ field đã set (so sánh từng field vì `Config` không có `PartialEq`). |
| 13 | `hotkey_validation_rejects_unsafe_bindings` | Binding thiếu modifier / phím reserved bị coi là không hợp lệ. |
| 14 | `hotkey_labels_are_human_readable` | Nhãn hotkey đọc được (`Ctrl+Shift+R`). |
| 15 | `hotkey_normalization_masks_stray_bits` | Bit rác trong `modifiers` bị mask bằng `MOD_MASK`. |
| 16 | `hotkey_config_set_get_and_duplicate_lookup` | `set`/`get`/tra trùng hoạt động đúng. |
| 17 | `every_hotkey_action_round_trips_through_its_index` | `HotkeyAction::index()` ↔ `ALL[index]` khứ hồi cho cả 4 action. |
| 18 | `skin_name_validation_covers_every_error_kind` | 8 loại `SkinNameError` đều có ca kiểm thử tương ứng. |
| 19 | `skin_name_validation_accepts_and_trims_good_names` | Tên hợp lệ được chấp nhận và trim khoảng trắng. |
| 20 | `skin_name_validation_enforces_the_custom_skin_cap` | Chặn vượt `MAX_CUSTOM_SKINS = 16`. |
| 21 | `single_segment_safety_matrix` | Ma trận an toàn đường dẫn: chỉ 1 segment, chặn traversal (kể cả tiếng Việt/`.` ẩn). |
| 22 | `pack_names_are_slugified_for_the_filesystem` | Tên pack được slug hoá an toàn cho filesystem. |
| 23 | `pack_ids_are_made_unique_against_existing_ones` | ID pack mới không trùng ID đã có. |
| 24 | `pack_name_validation_rejects_bad_input` | Tên pack rỗng/quá dài/ký tự lạ bị từ chối. |
| 25 | `pack_manifest_reports_its_grid_shape` | Manifest báo đúng số ô lưới (desk/roam, smooth hay không). |
| 26 | `pack_manifest_keeps_the_id_and_falls_back_to_it_as_a_name` | Thiếu `name` → dùng `id` làm tên hiển thị. |
| 27 | `pack_manifest_filters_unsafe_and_excess_accessories` | Accessory lạ hoặc vượt `MAX_PACK_ACCESSORIES = 16` bị lọc. |
| 28 | `pack_manifest_round_trips_through_toml` | Manifest serialize/parse khứ hồi. |
| 29 | `pack_manifest_rejects_invalid_toml` | Manifest TOML hỏng trả `Err`. |
| 30 | `accessory_lookup_mutates_the_right_mode` | Tra cứu accessory chỉ đụng đúng mode (Desk vs Roam). |
| 31 | `custom_palette_round_trips_and_round_trips_through_toml` | Palette 7×RGB khứ hồi qua struct và qua TOML. |
| 32 | `palette_colors_are_addressable_by_index` | Truy cập 7 màu theo index đúng thứ tự. |
| 33 | `malformed_palettes_are_rejected` | Palette sai số màu/giá trị màu bị reject. |
| 34 | `builtin_palettes_are_distinct_across_skins` | Các `SkinId` tích hợp có bảng màu phân biệt. |
| 35 | `a_custom_palette_overrides_the_builtin_skin` | Custom palette ghi đè màu skin built-in. |
| 36 | `static_accent_falls_back_to_a_light_blue_on_dark_eyes` | Accent tĩnh fallback xanh nhạt khi mắt tối. |
| 37 | `topology_hash_is_stable_and_order_independent` | `hash_display_topology` ổn định, không phụ thuộc thứ tự màn hình. |
| 38 | `art_prompt_spec_covers_each_mode` | `frame_pack_prompt_spec` mô tả đúng lưới cho cả Desk và Roam. |
| 39 | `missing_skin_directories_load_as_empty` | Thiếu thư mục skin/pack → danh sách rỗng, không panic. |

### 3.6. `f06_render_props_chart` — Renderer, sprite, chart, PNG, frame pack

**File:** `crates/meomeo-render/tests/f06_render_props_chart.rs` — **26 test**
**Nguồn:** `chart.rs`, `props.rs`, `sprites.rs`, `font.rs`, `frame_pack.rs`.

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `chart_buffer_matches_the_requested_canvas` | Buffer BGRA dài đúng `w*h*4` theo canvas yêu cầu. |
| 2 | `chart_layout_slots_stay_inside_the_canvas_and_in_order` | 7 slot bar nằm trong canvas và đúng thứ tự trái→phải. |
| 3 | `chart_bars_grow_with_the_session_count` | Cột cao dần theo số session (đơn điệu). |
| 4 | `chart_paints_white_panel_ink_border_and_bgra_bar_colours` | Màu đúng spec: nền panel trắng, ink `#141414`, today `[44,157,232]`, past `[62,122,38]`. |
| 5 | `chart_is_deterministic_for_identical_input` | Cùng input → cùng pixel từng byte. |
| 6 | `chart_day_labels_follow_the_language` | Nhãn thứ đổi theo `Lang::Vi/En`. |
| 7 | `chart_can_skip_bitmap_labels_without_moving_the_bars` | Tắt nhãn không làm cột xê dịch. |
| 8 | `chart_handles_degenerate_canvases` | Canvas `0×0`/1 px trả rỗng, không panic. |
| 9 | `chart_agrees_with_the_core_7day_bar_builder` | Chart renderer khớp dữ liệu từ `build_pomodoro_7day_bars` của core. |
| 10 | `every_desk_prop_has_a_unique_atlas_cell` | Mỗi `DeskProp` chiếm ô atlas riêng, không trùng. |
| 11 | `every_head_accessory_maps_to_the_head_layer` | Mọi `HeadAccessory` map vào layer đầu (không lạc sang layer khác). |
| 12 | `path_builders_reject_degenerate_geometry` | Path builder từ chối toạ độ suy biến (không panic). |
| 13 | `bubbles_draw_ink_only_when_requested` | Bubble chỉ vẽ nét chữ khi được bật, nếu không thì chỉ nền. |
| 14 | `text_width_is_linear_in_glyphs_and_pixel_size` | Bề rộng text (font bitmap 5×7) tuyến tính theo số glyph và cỡ pixel. |
| 15 | `continuation_glyph_renders_text_inside_the_pixmap` | Glyph `…` vẽ được trong pixmap (không tràn biên). |
| 16 | `png_round_trip_preserves_every_pixel` | Decode → encode lại giữ nguyên từng pixel. |
| 17 | `png_decoder_and_encoder_reject_invalid_input` | PNG rác/dung lượng sai bị từ chối (giới hạn `MAX_FRAME_PNG_BYTES`, `MAX_FRAME_PNG_DIM`). |
| 18 | `nearest_scaling_keeps_flat_colours_and_handles_empty_input` | Scale nearest giữ màu phẳng; input rỗng trả rỗng. |
| 19 | `cutting_and_recomposing_a_sheet_is_lossless` | Cắt ô rồi ghép lại sheet không mất pixel. |
| 20 | `cell_visibility_tracks_the_alpha_channel` | Ô được coi là "có hình" theo alpha, không theo RGB. |
| 21 | `premultiply_layer_scales_colour_by_alpha` | Premultiply nhân màu theo alpha đúng công thức. |
| 22 | `template_grids_match_the_pack_geometry` | Lưới template khớp hình học pack (Desk 5×5, Roam 6×4, smooth thêm hàng). |
| 23 | `pack_prompt_spec_describes_the_same_grids` | Spec prompt cho AI vẽ khớp cùng lưới. |
| 24 | `pack_cell_selection_prefers_the_pose_cell_when_present` | Chọn ô theo pose ưu tiên ô chuyên biệt nếu có. |
| 25 | `smooth_packs_use_the_extra_intermediate_row` | Pack `desk_smooth` dùng thêm hàng trung gian. |
| 26 | `roam_poses_map_into_the_6x4_atlas` | Mọi pose Roam map vào atlas 6×4. |

### 3.7. F07 — Settings UI (in-crate, `meomeo-win`)

**File:** `crates/meomeo-win/tests/unit/settings_ui.rs` — **5 test mới** (nối tiếp các test
vòng đời/GDI đã có).

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `test_spec_preview_is_opaque_and_deterministic` | Preview trong Settings là ảnh BGRA 360×320, **không** có pixel trong suốt, và render lặp lại cho cùng kết quả. |
| 2 | `test_spec_preview_reacts_to_palette_skin_and_flip` | Đổi palette override / skin / `desk_flip_horizontal` đều làm pixel preview thay đổi. |
| 3 | `test_preview_visual_key_tracks_every_visual_input` | `PreviewVisualKey` băm **mọi** input thị giác (skin, palette, pose, prop, accessory, flip…) — đổi bất kỳ thành phần nào cũng ra key khác. |
| 4 | `test_skin_name_errors_have_distinct_localized_messages` | 7 thông báo lỗi tên skin khác nhau, có bản Vi và En, không chuỗi nào rỗng. |
| 5 | `test_active_pack_is_smooth_follows_the_manifest` | `active_pack_is_smooth` trả đúng theo manifest đang active (kể cả pack không tồn tại). |

### 3.8. `f08_i18n` — Đa ngôn ngữ Vi/En

**File:** `crates/meomeo-core/tests/f08_i18n.rs` — **9 test**
**Nguồn:** `i18n.rs` (241 `Key`, `Lang`, `t()`, `weekday_short()`).

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `every_key_is_listed_exactly_once` | Liệt kê `Key` qua `match` exhaustive — không thiếu, không lặp. |
| 2 | `every_key_has_text_in_both_languages` | Cả 241 key đều có chuỗi khác rỗng ở Vi và En. |
| 3 | `vietnamese_strings_are_actually_translated` | Chỉ 13/241 cặp Vi == En được phép (danh sách cho phép tường minh). |
| 4 | `vietnamese_copy_uses_vietnamese_characters` | Chuỗi Vi có dấu tiếng Việt (không phải ASCII hoá). |
| 5 | `no_string_uses_unresolved_placeholders` | Không lọt `TODO`, `{}` chưa điền, `\u{...}` thô. |
| 6 | `lookups_are_pure_and_stable` | `t()` là hàm thuần: gọi lặp lại cho cùng kết quả (không đọc state). |
| 7 | `weekday_labels_cover_the_whole_week` | `weekday_short` phủ đủ 7 thứ ở cả hai ngôn ngữ, có nhãn ngắn gọn. |
| 8 | `language_persists_as_lowercase_strings` | `Lang` serialize thành `"vi"`/`"en"` lowercase đúng như file config cũ. |
| 9 | `language_round_trips_through_the_config_file` | `Lang` khứ hồi qua TOML của `Config`. |

### 3.9. F09 — Global Hotkeys & Auto-update (in-crate, `meomeo-win`)

**Hotkeys** — `crates/meomeo-win/tests/unit/hotkeys.rs` — **4 test**

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `test_hotkey_ids_round_trip_for_every_action` | `hotkey_id_for_action` ↔ `action_for_hotkey_id` khứ hồi cho cả 4 action và ID lạ trả `None`. |
| 2 | `test_to_win32_mods_maps_every_modifier_bit` | `MOD_ALT/CTRL/SHIFT/WIN` → đúng bit `HOT_KEY_MODIFIERS` của Win32. |
| 3 | `test_slots_to_config_copies_each_slot` | `slots_to_config` chép đúng từng slot vào `HotkeyConfig` theo đúng action. |
| 4 | `test_current_effective_starts_unbound` | Trạng thái ban đầu chưa đăng ký phím nào (không giữ hotkey toàn cục thật trong test). |

**Auto-update** — `crates/meomeo-win/tests/unit/updater.rs` — **5 test mới**

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 5 | `test_hex_lower_formats_like_a_sha256_digest` | `hex_lower` sinh chuỗi 64 ký tự hex thường (định dạng SHA-256). |
| 6 | `test_update_download_asset_name_is_the_windows_build` | Tên asset tải về đúng `MeoMeo-Windows-x64.exe`. |
| 7 | `test_user_agent_never_leaks_machine_identity` | `User-Agent` chỉ là `MeoMeo/<version>`, không chứa username/máy. |
| 8 | `test_updater_contacts_only_the_project_release_api` | Quét source `updater.rs`: **đúng 1** URL GitHub Releases, không có HTTP thường. |
| 9 | `test_today_epoch_days_is_a_plausible_day_counter` | `today_epoch_days()` nằm trong khoảng hợp lý (dùng cho "kiểm tra cập nhật mỗi N ngày"). |

### 3.10. `f10_privacy` — Không mạng, không dấu vết máy

**File:** `crates/meomeo-core/tests/f10_privacy.rs` — **5 test**
**Phạm vi:** toàn bộ 9 file `meomeo-core/src/*.rs` (nhúng bằng `include_str!`).

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `core_crate_contains_no_network_or_tracking_code` | Không có `http://`, `https://`, `TcpStream`, `UdpSocket`, `ureq::`, `reqwest::`, `WinHttp`, `getaddrinfo`, MAC/IP. Token được ghép lúc runtime để chính file test không tự chứa URL. |
| 2 | `default_config_never_stores_machine_identity` | Config mặc định sau serialize không chứa `USERNAME`/`USERPROFILE`/`COMPUTERNAME`/`HOSTNAME`/`APPDATA`, không chứa đường dẫn tuyệt đối kiểu `C:\` hay `/home/`. |
| 3 | `config_keys_are_user_facing_settings_only` | Duyệt đệ quy mọi key TOML (≥ 40 key) và chặn các key nhạy cảm (`username`, `hostname`, `uuid`, `email`, `account`, `telemetry`, `endpoint`, `password`, `token`, `fingerprint`…). |
| 4 | `hostile_paths_never_reach_the_serialized_config` | Nạp `custom_skin`/`active_frame_pack` là đường dẫn độc hại → sau `sanitize()` file TOML không còn `\`, `/`, `..`; reload về `None`. |
| 5 | `pomodoro_history_stores_only_dates_and_counts` | Mỗi bản ghi history chỉ có đúng 3 key `date`/`sessions`/`focus_minutes`; `date` đúng định dạng `YYYY-MM-DD`; hai bộ đếm là số nguyên. |

---

### 3.11. `f01b_desk_brain_behaviors` — Batch 1: Daily Rhythm, Gentle Nudge, bubble, Turbo, Hunting

**File:** `crates/meomeo-core/tests/f01b_desk_brain_behaviors.rs` — **9 test**
**Nguồn:** `brain.rs` (`CatBrain` công khai: `tick`, `DeskSubPose`, `BubbleKind`,
`DeskIdleMode`, cờ `turbo_typing`), `input.rs` (`InputSnapshot`, KPM).
**Bổ sung cho:** §3.1 — Batch 1 của chiến dịch tăng coverage, không lặp lại test nào
trong `f01_desk_keyboard` hay trong `crates/meomeo-core/tests/unit/brain.rs`.

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `morning_stretch_once_per_date_between_0500_and_1059` | Vươn vai buổi sáng đúng **1 lần/ngày**, chỉ trong khung 05:00–10:59; đã vươn hôm nay thì không vươn lại. |
| 2 | `morning_stretch_cancels_on_keystroke_hunting_or_manual_music` | Đang vươn vai thì gõ phím / vào Hunting / bật manual music đều **huỷ ngay** (sub-pose trở lại `Idle`/`Typing`, không treo animation). |
| 3 | `late_night_yawn_respects_cooldown_and_never_at_noon` | Ngáp chỉ trong 23:00–04:59, tôn trọng cooldown 90 s, **không bao giờ** xuất hiện buổi trưa. |
| 4 | `gentle_nudge_flag_pomodoro_and_pause_accumulation` | Tắt cờ → 950 s làm việc liên tục vẫn **0** lần nhắc; Pomodoro đang chạy cũng chặn; pause 100 s (< 120 s) **giữ** bộ tích luỹ 600 s và vượt 15 phút thì kích hoạt; nghỉ 130 s **reset**; rời Desk cũng reset. |
| 5 | `bubble_priority_heart_over_waterdrop_over_music_note` | Thứ tự ưu tiên bubble: `Heart` > `WaterDrop` > `MusicNote` khi nhiều nguồn cùng lúc. |
| 6 | `turbo_typing_disabled_never_activates_and_ramps_up_after_four_seconds` | `turbo_typing_enabled = false` → 6 s gõ 260 KPM vẫn **không** bật; khi bật, 3.5 s chưa đủ, phải vượt **4.0 s** (frame 36–41 với `DT = 0.1`) mới ramp-up. |
| 7 | `turbo_typing_hysteresis_band_holds_and_idle_exits_after_two_seconds` | Dải trễ 75 %: tụt KPM nhưng còn trong dải thì **giữ** turbo; không gõ 2.0 s thì thoát hẳn. |
| 8 | `hunting_interrupts_listening_music_faces_cursor_and_releases_after_shake` | Hunting ngắt `ListeningMusic`, mèo **quay mặt về con trỏ** (`Facing` theo `dx`), và chỉ nhả sau khi lắc chuột đủ biên độ. |
| 9 | `desk_idle_modes_doze_only_skips_music_and_music_only_never_dozes` | `DeskIdleMode::DozeOnly` bỏ qua nhạc (không bao giờ `ListeningMusic`), `MusicOnly` **không bao giờ** doze. |

### 3.12. `f02b_roam_companion_lifecycle` — Batch 2: vòng đời companion khi Roam

**File:** `crates/meomeo-core/tests/f02b_roam_companion_lifecycle.rs` — **7 test**
**Nguồn:** `brain.rs` (`CatBrain::{send_roaming, call_back, start_drag_roam,
move_drag_roam, end_drag_roam, on_roam_clicked, on_desk_petted, sync_perch_surfaces,
toggle_manual_music, roam_pos}`, `ReturnPhase`, `PerchSurface`, `RoamAction`).
**Bổ sung cho:** §3.2 — Batch 2 của chiến dịch tăng coverage (hành vi vòng đời
companion), không lặp lại suite laser/perch gốc.

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `manual_music_survives_the_menu_click_and_drags_the_cat_home_from_roam` | Bật manual music lúc đang roam: mèo **đi về nhà**, về tới Desk đúng `ListeningMusic`, `roam_pos == HOME`; tắt đi thì về `Idle`. |
| 2 | `roam_click_heart_overrides_sleep_zzz_then_fades_back` | Click khi đang `Sleep` → bubble `Heart` + `high_activity` nhưng **giữ** pose `Sleep`; heart tồn tại ~1.6 s (30–32 frame 0.05 s) rồi trả lại `Zzz`; click khi ở Desk và vuốt ve khi ở Roam đều **không** sinh `Heart`. |
| 3 | `return_journey_runs_home_at_210_px_s_then_hops_up_with_an_arc` | Chạy về đúng **210 px/s** (10.5 px mỗi bước 0.05 s, sai số 0.2), dừng ở điểm hạ cánh `HOME + (0, 46)`, rồi nhảy 7–9 frame (~0.38 s) với **cung parabol** cao hơn đường thẳng ≥ 10 px và ≤ 34 px, kết thúc ở `HOME`/`Desk`/`Typing`. |
| 4 | `leaving_hop_launches_from_the_seat_and_lands_on_the_open_side` | Cú nhảy rời Desk: `roam_pos().y` theo đúng công thức `lerp - 4·t·(1-t)·34` (sai số 0.01), `action_progress == t`, `roam_sub == Jump`; Desk sát mép phải (`x = 1400`) → nhảy sang trái từ `(1484, 158)` tới `(1412, 212)` với `Facing::Left`; Desk mặc định → điểm rơi `HOME + (72, 54)` và `Facing::Right`. |
| 5 | `cat_walks_onto_a_perch_and_dwells_with_its_feet_on_the_window_top` | Đi bộ tới perch: `anchor_y == top`, `anchor_x == roam_x + 100` (tâm sprite = tâm perch), `roam_pos` đứng yên **không trôi** trong suốt thời gian dwell 5–11 s, `Zzz` ⇔ `PerchSubAction::Sleep`; cửa sổ dịch > 12 px thì mèo **bước xuống** (`Walk`) thay vì dính lại. |
| 6 | `taskbar_zone_never_lifts_the_cat_off_the_bottom_band` | `RoamZone::TaskbarEdge`: cú nhảy xuống kết thúc ở `end_y == 840` (`ROAM_MAX_Y`) và 60 s dạo (1200 frame) **không** frame nào rời dải đáy. |
| 7 | `roam_repertoire_visits_every_pose_and_zzz_only_sleeps` | Chạy dài: repertoire phủ **đủ** `Sit/Loaf/Groom/Sleep/Dragged/Jump/Pounce`, `Zzz` chỉ xuất hiện khi `Sleep`, và **không** có `Heart` khi không ai vuốt ve. |

### 3.13. `f05b_frame_pack_and_renderer` — Batch 3: custom frame pack & biên renderer

**File:** `crates/meomeo-render/tests/f05b_frame_pack_and_renderer.rs` — **6 test**
**Nguồn:** API public `meomeo_render` (`Renderer`, `LoadedFramePack`, layer/atlas đã giải mã)
và `meomeo_core` (`Pose`, kích thước cell). Pack được dựng từ **PNG giải mã thật** hoặc atlas
tự vẽ, và mọi assertion đọc **byte canvas** sau khi render — không phụ thuộc helper chọn cell
nội bộ.
**Bổ sung cho:** §3.6 — Batch 3 của chiến dịch tăng coverage (custom pack + biên decoder).

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `png_decode_expands_indexed_and_sixteen_bit_and_enforces_safety_limits` | PNG indexed + `tRNS` giải nén đúng RGBA (alpha theo palette), bản không `tRNS` giữ opaque; mẫu 16-bit cắt về byte cao (`STRIP_16`); input rỗng bị từ chối **trước** khi chạm decoder; payload > 8 MiB bị chặn bởi hạn mức; ảnh "dimension bomb" bị từ chối còn đúng ngưỡng vẫn decode được; PNG 1×1 palette dùng làm nội dung pack thì được scale thành sheet 5×3 và hiện ra ở cell `Idle`. |
| 2 | `smooth_five_by_four_pack_renders_intermediate_cells_and_standard_pack_falls_back` | Pack mượt 5×4 dùng đúng hàng trung gian: half-blink lấy cell (0,3), paw trái giơ-giữa lấy (1,3), pose nhạc ở pha beat 0 lấy (4,3); pack chuẩn 5×3 **không** có hàng đó nên mọi trạng thái fallback về cell gốc mà pack thật sự có. |
| 3 | `desk_away_cell_and_independent_desk_roam_pack_fallbacks` | Cell 14 (away) chỉ được dùng khi pack **khai báo** away frame: có pixel nhưng thiếu khai báo thì bỏ qua, và khi vẽ cat sprite thì không bao giờ dùng; pack chỉ-Desk không ảnh hưởng renderer Roam (vẫn atlas built-in) và ngược lại pack chỉ-Roam không đổi cảnh Desk. |
| 4 | `desk_flip_mirrors_custom_pack_scene_but_keeps_hud_upright` | Flip lật ngang **scene** của pack (cột canvas `x` ← cột native `(x − 30) / 2` đảo), trong khi overlay/HUD (key popup pill, HUD) vẽ không lật nên đứng yên ở cả hai chế độ; frame chỉ-scene tách sạch khỏi overlay, và không truyền hud thì HUD biến mất nhưng pill vẫn còn. |
| 5 | `head_accessories_hide_in_music_and_sleep_poses` | `Beanie`/`Crown` xung đột với headphone của pose nhạc nên bị ẩn; pose `Idle` vẽ **đủ** mọi head accessory (đối chứng dương); ở Roam, mèo đang ngủ ẩn head accessory còn mèo đang đi thì hiện. |
| 6 | `custom_pack_accessory_layers_toggle_and_follow_the_selected_cell` | Accessory dạng full-sheet: mỗi cell mang patch riêng và layer **theo cell đang chọn**; accessory 1-cell luôn vẽ đè lên toạ độ cục bộ của cell (0,0); sample canvas tại (55, 90) và (235, 230) xác nhận đúng patch native `10..30` / `100..120`; tắt accessory thì layer biến mất khỏi canvas. |

### 3.14. Batch 4A — `meomeo-win` in-crate: `audio_sync`, `chime`, `display`

**File:** `crates/meomeo-win/tests/unit/audio_sync.rs`, `chime.rs`, `display.rs` — **6 test**
(2 test mỗi module; mỗi module hiện có 3 test, gồm 1 test cũ + 2 test của batch này).
**Nguồn:** API nội bộ crate `meomeo-win` — `SmtcBackoff`, telemetry `AtomicU32` slot, synth
WAV của `chime`, `clamp_window_pos` / `hash_display_topology` của `display`.
**Bổ sung cho:** F03 (Smart Audio Sync), F04 (Pomodoro chime), F07 (cửa sổ & đa màn hình).

`meomeo-win` là binary-only nên các test này nằm ngoài `src/` (trong `tests/unit/`), được
module gắn vào qua `#[path]`, và chạy bằng `cargo test -p meomeo-win`.

| # | Module / Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `audio_sync::smtc_backoff_caps_at_sixty_seconds_and_clears_on_recovery` | Thang backoff khi SMTC lỗi: 5 s → 15 s → 60 s rồi **giữ trần 60 s** cho mọi lần lỗi tiếp theo (`fail_count` vẫn tăng, `retry_after` không trôi); đổi về `MediaOnly`/`Off` gọi reset → poll lại ngay và lỗi kế tiếp khởi động lại từ 5 s; một lần poll thành công xoá delay đang chờ mà không phải đợi hết. |
| 2 | `audio_sync::telemetry_atomic_slots_round_trip_their_wire_format` | Peak level phát qua `AtomicU32` dạng **bit thô của f32** round-trip không mất mát, đúng IEEE-754 (`0x3f00_0000` = 0.5, `0x3f80_0000` = 1.0), slot chưa ghi decode ra im lặng; source-kind là tag `u8`, tag rác/lạ hạ về `Unknown`; `AudioSyncMode` round-trip qua atomic cho **mọi** variant và byte lạ fallback `Off` (không bật monitoring). |
| 3 | `chime::wav_container_and_pcm_payload_are_well_formed_for_every_kind` | Mọi `ChimeKind` cho WAV đúng chuẩn: `RIFF/WAVE/fmt /data`, `riff_size = 36 + data`, `fmt` PCM 22 050 Hz mono 16-bit, `block_align = 2`, số mẫu = `SAMPLE_RATE * duration_ms / 1000`; payload là audio thật (peak > 1 000, < 12 000 để còn headroom) và fade đầu/cuối về sát im lặng (|mẫu| < 32) để không "click". |
| 4 | `chime::chime_kinds_are_distinct_and_render_deterministically` | Build lặp lại cho **byte giống hệt**, bất kể thứ tự build; ba kind khác nhau về độ dài (`9_260 / 8_378 / 7_056` word) và về dạng sóng; purr là rumble trầm-êm (ít zero-crossing hơn, mean level thấp hơn); hai chime hai-nốt có đúng khoảng lặng **25 ms (551 frame)**. |
| 5 | `display::clamp_window_pos_handles_off_origin_and_oversized_windows` | Màn hình phụ bên **trái** (x ∈ [−1920, −360]) và phía **trên** (y ∈ [−1080, −360]): cửa sổ lọt ra ngoài bị kéo về biên, cửa sổ đã nằm trong thì giữ nguyên; đúng góc dưới-phải vẫn tính là trong, lố 1 px thì snap lại; cửa sổ **to hơn** work area fallback về gốc work area. |
| 6 | `display::topology_hash_is_order_invariant_and_detects_layout_changes` | Hash topology là digest hex thường 16 ký tự; **không** đổi theo thứ tự enumerate monitor; đổi độ phân giải, đổi origin, hay đổi cờ primary đều đổi hash; đổi **số lượng** monitor cũng đổi hash. |

### 3.15. Batch 4B-1 — `meomeo-win` in-crate: `tray.rs`

**File:** `crates/meomeo-win/tests/unit/tray.rs` — **2 test** (module hiện có 4 test: 2 test cũ +
2 test của batch này).
**Nguồn:** helper `copy_utf16_null` — bộ ghi chuỗi UTF-16 vào buffer cố định của Win32
(`NOTIFYICONDATAW.szTip`, menu text…).

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `copy_utf16_null_boundary_matrix` | Ma trận biên: input rỗng chỉ ghi terminator và **không** chạm phần còn lại; buffer 1 unit chỉ chứa được terminator; ASCII vừa khít (`len - 1`) copy nguyên văn, thừa 1 ký tự thì bỏ **cả** ký tự đó; tiếng Việt dấu BMP (1 unit/ký tự) round-trip và cắt đúng biên ký tự ("Tiếng"); surrogate pair (🐱) phải vừa **trọn** hoặc bị bỏ trọn — không bao giờ để lại high surrogate lẻ; mọi capacity 1..=5 của `"a🐱b"` đều cho prefix UTF-16 hợp lệ, có terminator và phần dư giữ nguyên `0xFFFF`. |
| 2 | `copy_utf16_null_always_terminates_and_avoids_surrogate_split` | Tính chất tổng quát đi kèm: chuỗi dài tuỳ ý luôn được NUL-terminate trong giới hạn buffer, không split surrogate, và mọi giá trị capacity đều không ghi tràn. |

### 3.16. Batch 4B-2 — `meomeo-win` in-crate: `config_io.rs`

**File:** `crates/meomeo-win/tests/unit/config_io.rs` — **4 test** (module hiện có 13 test: 9 test
cũ + 4 test của batch này).
**Nguồn:** `resolve_data_paths_with`, `save_custom_skin` / `delete_custom_skin`,
`create_frame_pack` / `import_pack_sheet` / `load_pack_manifest` /
`load_frame_pack_assets` / `export_frame_pack_templates`, `run_value_matches_exe`.

| # | Test | Kiểm chứng |
| :-- | :--- | :--- |
| 1 | `run_value_matches_exe_real_path_and_lookalike_edges` | Giá trị `Run` trong registry khớp với đường dẫn exe thật (có/không quote, có tham số), và **không** khớp với các đường dẫn "gần giống": khác thư mục, khác tên file, tiền tố trùng (`meomeo.exe.bak`), path traversal, chuỗi rỗng. |
| 2 | `custom_skin_save_delete_rejects_unsafe_names_without_side_effects` | Mọi tên skin không an toàn bị từ chối kèm **lý do chính xác** (`Empty`, `TooLong`, `StartsWithUnderscore`, `PathTraversal`, `InvalidChars`, `ReservedDeviceName`, `DuplicateName`) và **không** để lại file/tmp; skin hợp lệ lưu rồi đọc lại đúng byte; xoá skin không tồn tại báo `custom skin file not found`, xoá tên không an toàn báo `invalid skin name` mà không chạm đĩa; xoá hợp lệ thì file biến mất. |
| 3 | `frame_pack_import_rejects_bad_png_and_unsafe_ids_preserving_pack` | Import sheet Roam hợp lệ trước (504×384); sau đó PNG rác / rỗng / quá `MAX_FRAME_PNG_BYTES` đều bị từ chối, **không** tạo `desk.png`, không viết lại `pack.toml`, không hỏng `roam.png`; pack id không an toàn (`../escape`, `_hidden`, `nested/pack`, `nested\pack`, rỗng) bị chặn trước khi chạm path; import Desk sau đó vẫn giữ Roam, metadata và `has_desk_away = false`. |
| 4 | `export_frame_pack_templates_writes_decodable_pngs_with_expected_dims` | Export template ghi ra PNG **decode lại được**, đúng kích thước cell×số cột/hàng cho từng mode (Desk/Roam/away), và nội dung là pixel hợp lệ chứ không phải file rỗng. |

---

## 4. Nguyên tắc & giới hạn của bộ test

- **Chỉ dùng API public** của `meomeo-core`/`meomeo-render` trong `tests/`; không sửa
  visibility hay thêm `pub` chỉ để test.
- **Không làm gì ảnh hưởng hệ thống thật:**
  - Không gọi `RegisterHotKey` (sẽ chiếm hotkey của người dùng) — chỉ test hàm mapping thuần.
  - Không gọi GitHub API thật; test updater chỉ kiểm tra hằng số/định dạng/URL trong source.
  - Không đọc/ghi `%APPDATA%` thật: mọi test config dùng chuỗi TOML trong RAM.
  - Test có file I/O (skin, frame pack, export template) chỉ ghi trong thư mục riêng dưới
    `std::env::temp_dir()`, tên chứa `std::process::id()` + tên test, và xoá sạch ở cuối.
  - Test Win32 không mở hộp thoại modal chặn; không giữ `RefCell::borrow_mut()` xuyên qua
    lời gọi Win32; GDI object và file tạm phải được giải phóng (0 rò rỉ GDI).
  - Các test Win32 cũ (vòng đời HWND/GDI) vẫn giữ nguyên và đã kiểm tra **0 rò rỉ GDI**.
- **Không nhân bản** test đã có sẵn trong crate (chart bounds, frame-pack decode/scale,
  palette cache, flip, keyboard strip, paw mirror, tray id mapping, settings lifecycle…).
- **Test phải nhanh và tất định:** toàn bộ suite mới chạy < 2 s (trừ nhóm Win32 lifecycle
  ~30 s vốn có); mọi test dùng seed/thời gian giả lập, không `sleep`.
- **Ràng buộc của crate test:**
  - `meomeo-core`/`meomeo-render` có `lib.rs` → integration suite nằm ở `crates/*/tests/f*.rs`,
    còn unit test nằm ở `crates/*/tests/unit/*.rs` (gắn qua
    `#[cfg(test)] #[path = "../tests/unit/<module>.rs"] mod tests;`).
  - `meomeo-win` là **binary-only** (`[[bin]] meomeo`, không `lib`) → test không thể là
    integration test độc lập; chúng nằm ở `crates/meomeo-win/tests/unit/*.rs` và được
    module gắn vào bằng `#[cfg(test)] #[path = "../tests/unit/<module>.rs"] mod tests;`
    (hoặc `../../tests/unit/settings_ui.rs` trong `settings_ui/mod.rs`). Crate khai báo
    `autotests = false` để Cargo không tự phát hiện `tests/unit/main.rs` thành một
    integration test target thừa (không resolve được `crate::`), nhờ vậy
    `cargo test -p meomeo-win` chỉ chạy **một** test binary.
  - `Config` không có `PartialEq` → so sánh từng field; `PreviewVisualKey` không có
    `Debug` → dùng helper so sánh `PartialEq` thay vì `assert_eq!`.

## 5. Ma trận phủ (tóm tắt)

| Suite | Số test | Crate | Trạng thái |
| :--- | --: | :--- | :--- |
| `f01_desk_keyboard` | 31 | `meomeo-core` | ✅ xanh |
| `f01b_desk_brain_behaviors` (Batch 1) | 9 | `meomeo-core` | ✅ xanh |
| `f02_roam_perch_laser` | 34 | `meomeo-core` | ✅ xanh |
| `f02b_roam_companion_lifecycle` (Batch 2) | 7 | `meomeo-core` | ✅ xanh |
| `f03_audio_sync` | 12 | `meomeo-core` | ✅ xanh |
| `f04_pomodoro` | 28 | `meomeo-core` | ✅ xanh |
| `f05_config_skins_packs` | 39 | `meomeo-core` | ✅ xanh |
| `f08_i18n` | 9 | `meomeo-core` | ✅ xanh |
| `f10_privacy` | 5 | `meomeo-core` | ✅ xanh |
| `f11_fuzz_properties` (v1.3) | 3 | `meomeo-core` | ✅ xanh |
| Unit tests (`crates/meomeo-core/tests/unit/*.rs`) | 100 | `meomeo-core` | ✅ xanh |
| `f05b_frame_pack_and_renderer` (Batch 3 + v1.3 HiDPI/diag) | 9 | `meomeo-render` | ✅ xanh |
| `f06_render_props_chart` (+ v1.3 hot path / flip reuse) | 31 | `meomeo-render` | ✅ xanh |
| `f11_png_fuzz` (v1.3) | 2 | `meomeo-render` | ✅ xanh |
| Unit tests (`crates/meomeo-render/tests/unit/lib.rs`) | 31 | `meomeo-render` | ✅ xanh |
| `meomeo-preview` unit tests (`src/main.rs`) | 3 | `meomeo-preview` | ✅ xanh |
| F07 Settings UI (`settings_ui`) | 20 | `meomeo-win` | ✅ clippy-checked (MSVC CI run) |
| F09 Hotkeys (`hotkeys`) | 4 | `meomeo-win` | ✅ clippy-checked (MSVC CI run) |
| F09 Updater (`updater`) | 10 | `meomeo-win` | ✅ clippy-checked (MSVC CI run) |
| F03 Audio Sync (`audio_sync`, Batch 4A) | 3 | `meomeo-win` | ✅ clippy-checked (MSVC CI run) |
| F04 Chime (`chime`, Batch 4A) | 3 | `meomeo-win` | ✅ clippy-checked (MSVC CI run) |
| F07 Display (`display`, Batch 4A) | 3 | `meomeo-win` | ✅ clippy-checked (MSVC CI run) |
| F09 Tray (`tray`, Batch 4B-1) | 4 | `meomeo-win` | ✅ clippy-checked (MSVC CI run) |
| F09 Config IO (`config_io`, Batch 4B-2 + v1.3 rename/dup) | 14 | `meomeo-win` | ✅ clippy-checked (MSVC CI run) |
| `layered` (fullscreen + P1 guards) | 7 | `meomeo-win` | ✅ clippy-checked (MSVC CI run) |
| Vòng đời Win32 & scruff offset (`tests/unit/main.rs`) | 6 | `meomeo-win` | ✅ clippy-checked (MSVC CI run) |
| Python QA CLI (`scripts/test_process_frame_pack.py`) | 5 | `scripts/` | ✅ xanh |
| **Tổng test tự động (`v1.3`)** | **432** | | ✅ |

Kết quả xác minh local gần nhất trên `feat/v1.3-mega`:
- `meomeo-core`: **277/277 PASS** (`100` unit + `177` integration).
- `meomeo-render`: **73/73 PASS** (`31` unit + `42` integration).
- `meomeo-preview`: **3/3 PASS**.
- Tổng Rust chạy local: **353 passed, 0 failed, 0 ignored**.
- `scripts/test_process_frame_pack.py`: **5 passed, 0 failed**.
- `meomeo-win`: **74** unit tests đã được `cargo clippy --workspace --all-targets --locked -j 1 -- -D warnings` type-check & lint sạch; khi máy local thiếu MinGW `dlltool.exe`, bước link & chạy `meomeo-win` thực thi đầy đủ trên GitHub Actions `windows-latest` MSVC CI.
- `cargo fmt --all -- --check`: sạch (`0` diff).
