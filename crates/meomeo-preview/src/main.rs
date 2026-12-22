use std::fs;
use std::path::Path;

use meomeo_core::pose::{
    DeskSubPose, Facing, LeftPawMode, Pose, RightPawMode, RoamSubPose, ViewMode,
};
use meomeo_core::{
    build_pomodoro_7day_bars, BubbleKind, DeskProp, HeadAccessory, InputEvent, KeyboardState,
    KeyboardTheme, Lang, PomodoroDayRecord, PomodoroHud, PomodoroPhase, RgbLedMode, SkinId,
};
use meomeo_render::{
    render_desk, render_pomodoro_chart_bgra, render_roam, DeskRenderOpts, Renderer,
};
use tiny_skia::{Pixmap, Transform};

fn unpremultiply(rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgba.len());
    for px in rgba.as_chunks::<4>().0 {
        let a = px[3];
        if a == 0 {
            out.extend_from_slice(&[0, 0, 0, 0]);
        } else if a == 255 {
            out.extend_from_slice(px);
        } else {
            let af = a as f32 / 255.0;
            let r = (px[0] as f32 / af).round().clamp(0.0, 255.0) as u8;
            let g = (px[1] as f32 / af).round().clamp(0.0, 255.0) as u8;
            let b = (px[2] as f32 / af).round().clamp(0.0, 255.0) as u8;
            out.extend_from_slice(&[r, g, b, a]);
        }
    }
    out
}

fn save_pixmap(pixmap: &Pixmap, path: &Path) {
    pixmap.save_png(path).expect("failed to save png");
}

fn generate_app_icon(out_ico: &Path) {
    // Render desk idle at 2x and crop centered around the pixel cat head
    let pose = Pose::default();
    let kb = KeyboardState::default();
    let full = render_desk(
        &pose,
        &kb,
        SkinId::Black,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &DeskRenderOpts::default(),
    )
    .expect("render head for icon");

    let mut dir = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16u32, 32, 48, 64, 256] {
        let mut icon_pm = Pixmap::new(size, size).expect("icon pixmap");
        // Crop region centered on the pixel cat head at (180, 138) with 118x118 logical size
        let crop_logical = 118.0f32;
        let scale = size as f32 / (crop_logical * 2.0);
        let cx = 180.0 * 2.0;
        let cy = 138.0 * 2.0;
        let tf = Transform::from_translate(
            (size as f32 * 0.5) - cx * scale,
            (size as f32 * 0.5) - cy * scale,
        )
        .pre_scale(scale, scale);
        let paint = tiny_skia::PixmapPaint {
            quality: tiny_skia::FilterQuality::Nearest,
            ..Default::default()
        };
        icon_pm.draw_pixmap(0, 0, full.as_ref(), &paint, tf, None);
        let rgba = unpremultiply(icon_pm.data());
        let img = ico::IconImage::from_rgba_data(size, size, rgba);
        dir.add_entry(ico::IconDirEntry::encode(&img).expect("encode icon entry"));
    }

    if let Some(parent) = out_ico.parent() {
        fs::create_dir_all(parent).ok();
    }
    let file = fs::File::create(out_ico).expect("create icon file");
    dir.write(file).expect("write ico");
}

fn run_bench() {
    use std::hint::black_box;
    use std::time::Instant;

    let mut kb = KeyboardState::default();
    kb.push_event(InputEvent::KeyDown {
        scan: 0x11,
        vk: b'W' as u16,
        extended: false,
    });
    let _ = kb.take_snapshot();

    let desk_pose = Pose {
        desk_sub: DeskSubPose::Typing,
        gaze: (0.4, 0.5),
        left_paw_mode: LeftPawMode::SlapOuter,
        right_paw_mode: RightPawMode::SlapOuter,
        ..Pose::default()
    };
    let mut desk_opts = DeskRenderOpts {
        show_key_popups: true,
        show_kpm_badge: true,
        kpm: 84,
        rgb_phase: 0.0,
        keyboard_theme: KeyboardTheme::Dark,
        rgb_led_mode: RgbLedMode::RainbowWave,
        desk_flip_horizontal: false,
        head_accessory: HeadAccessory::Glasses,
        desk_prop: DeskProp::CoffeeMug,
        custom_palette: None,
        pomodoro_hud: Some(PomodoroHud {
            phase: PomodoroPhase::Focus,
            paused: false,
            progress: 0.65,
            label: "08:45 #1/4".to_string(),
        }),
        frame_pack_hash: 0,
    };

    let mut roam_pose = Pose {
        view: ViewMode::Side(Facing::Right),
        roam_sub: RoamSubPose::Walk,
        walk_phase: 0.0,
        ..Pose::default()
    };

    const ITERS: usize = 1000;
    let mut renderer = Renderer::new();

    let t0 = Instant::now();
    for i in 0..ITERS {
        desk_opts.rgb_phase = (i as f32 * 0.05).rem_euclid(4.0);
        let pm = renderer.render_desk(
            black_box(&desk_pose),
            black_box(&kb),
            SkinId::Orange,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            black_box(&desk_opts),
        );
        black_box(pm);
    }
    let desk_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t1 = Instant::now();
    for i in 0..ITERS {
        roam_pose.walk_phase = (i as f32 * 0.1) % std::f32::consts::TAU;
        let pm = renderer.render_roam(
            black_box(&roam_pose),
            SkinId::Orange,
            None,
            HeadAccessory::Glasses,
            BubbleKind::Heart,
            (i as f32 * 0.05) % 10.0,
            1.0,
        );
        black_box(pm);
    }
    let roam_ms = t1.elapsed().as_secs_f64() * 1000.0;

    println!(
        "BENCH ({ITERS} frames @ 1.0x): desk={desk_ms:.2}ms ({:.1}us/frame), roam={roam_ms:.2}ms ({:.1}us/frame)",
        (desk_ms * 1000.0) / ITERS as f64,
        (roam_ms * 1000.0) / ITERS as f64
    );
}

fn main() {
    if std::env::args().any(|a| a == "--bench") {
        run_bench();
        return;
    }
    let out_dir = Path::new("out");
    fs::create_dir_all(out_dir).expect("create out dir");

    let mut kb = KeyboardState::default();
    let idle_pose = Pose::default();
    let default_opts = DeskRenderOpts::default();
    if let Some(pm) = render_desk(
        &idle_pose,
        &kb,
        SkinId::Black,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &default_opts,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_idle.png"));
    }

    // Typing pose (two-paw typing on keyboard + popup)
    kb.push_event(InputEvent::KeyDown {
        scan: 0x11,
        vk: b'W' as u16,
        extended: false,
    });
    let _ = kb.take_snapshot();
    let typing_pose = Pose {
        desk_sub: DeskSubPose::Typing,
        gaze: (0.4, 0.5),
        left_paw_mode: LeftPawMode::SlapOuter,
        right_paw_mode: RightPawMode::SlapOuter,
        ..Pose::default()
    };
    if let Some(pm) = render_desk(
        &typing_pose,
        &kb,
        SkinId::Black,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &default_opts,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_typing.png"));
    }
    let typing_alt_pose = Pose {
        desk_sub: DeskSubPose::Typing,
        gaze: (-0.3, 0.5),
        left_paw_mode: LeftPawMode::Raised,
        right_paw_mode: RightPawMode::SlapInner,
        ..Pose::default()
    };
    if let Some(pm) = render_desk(
        &typing_alt_pose,
        &kb,
        SkinId::Black,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &default_opts,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_typing_alt.png"));
    }
    for (fname, left_mode, right_mode) in [
        (
            "desk_typing_left_outer.png",
            LeftPawMode::SlapOuter,
            RightPawMode::Raised,
        ),
        (
            "desk_typing_left_inner.png",
            LeftPawMode::SlapInner,
            RightPawMode::Raised,
        ),
        (
            "desk_typing_right_outer.png",
            LeftPawMode::Raised,
            RightPawMode::SlapOuter,
        ),
        (
            "desk_typing_both_inner.png",
            LeftPawMode::SlapInner,
            RightPawMode::SlapInner,
        ),
    ] {
        let p = Pose {
            desk_sub: DeskSubPose::Typing,
            left_paw_mode: left_mode,
            right_paw_mode: right_mode,
            ..Pose::default()
        };
        if let Some(pm) = render_desk(
            &p,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            2.0,
            &default_opts,
        ) {
            save_pixmap(&pm, &out_dir.join(fname));
        }
    }
    let kpm_opts = DeskRenderOpts {
        show_kpm_badge: true,
        kpm: 84,
        ..DeskRenderOpts::default()
    };
    if let Some(pm) = render_desk(
        &typing_pose,
        &kb,
        SkinId::Black,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &kpm_opts,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_kpm.png"));
    }

    // Hunting poses (Left & Right)
    let kb_empty = KeyboardState::default();
    for (fname, facing, gx) in [
        ("desk_hunting_right.png", Facing::Right, 0.85f32),
        ("desk_hunting_left.png", Facing::Left, -0.85f32),
    ] {
        let hunt_pose = Pose {
            desk_sub: DeskSubPose::Hunting(facing),
            body_squash: 0.80,
            body_dy: 4.0,
            ear_perk: 1.0,
            pupil_scale: 2.15,
            gaze: (gx, 0.1),
            ..Pose::default()
        };
        if let Some(pm) = render_desk(
            &hunt_pose,
            &kb_empty,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            2.0,
            &default_opts,
        ) {
            save_pixmap(&pm, &out_dir.join(fname));
        }
    }

    // Half-blink & mid-paw transition previews
    let half_blink_pose = Pose {
        desk_sub: DeskSubPose::Idle,
        eye_open: 0.5,
        ..Pose::default()
    };
    if let Some(pm) = render_desk(
        &half_blink_pose,
        &kb_empty,
        SkinId::Black,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &default_opts,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_half_blink.png"));
    }

    let paw_mid_pose = Pose {
        desk_sub: DeskSubPose::Typing,
        left_paw_mode: LeftPawMode::Mid,
        right_paw_mode: RightPawMode::Mid,
        ..Pose::default()
    };
    if let Some(pm) = render_desk(
        &paw_mid_pose,
        &kb_empty,
        SkinId::Black,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &default_opts,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_paw_mid.png"));
    }

    // Dozing pose
    let doze_pose = Pose {
        desk_sub: DeskSubPose::Dozing,
        eye_open: 0.0,
        ..Pose::default()
    };
    if let Some(pm) = render_desk(
        &doze_pose,
        &kb_empty,
        SkinId::Black,
        true,
        BubbleKind::Zzz,
        0.3,
        2.0,
        &default_opts,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_dozing.png"));
    }

    // Roam poses (6 walk frames)
    for i in 0..6 {
        let p = Pose {
            view: ViewMode::Side(Facing::Right),
            roam_sub: RoamSubPose::Walk,
            walk_phase: (i as f32) * (std::f32::consts::TAU / 6.0) + 0.05,
            ..Pose::default()
        };
        if let Some(pm) = render_roam(
            &p,
            SkinId::Black,
            None,
            HeadAccessory::None,
            BubbleKind::None,
            0.0,
            2.0,
        ) {
            save_pixmap(&pm, &out_dir.join(format!("roam_walk_{i}.png")));
        }
    }

    for (fname, sub, prog, arc) in [
        ("roam_jump_1.png", RoamSubPose::Jump, 0.5f32, 0.0f32),
        ("roam_pounce_0.png", RoamSubPose::Pounce, 0.1f32, 0.0f32),
        ("roam_pounce_1.png", RoamSubPose::Pounce, 0.5f32, 1.0f32),
        ("roam_pounce_2.png", RoamSubPose::Pounce, 0.9f32, 0.25f32),
    ] {
        let p = Pose {
            view: ViewMode::Side(Facing::Right),
            roam_sub: sub,
            action_progress: prog,
            pounce_arc: arc,
            ..Pose::default()
        };
        if let Some(pm) = render_roam(
            &p,
            SkinId::Orange,
            None,
            HeadAccessory::None,
            BubbleKind::None,
            0.0,
            2.0,
        ) {
            save_pixmap(&pm, &out_dir.join(fname));
        }
    }

    let roam_cases = [
        ("roam_sit.png", RoamSubPose::Sit, BubbleKind::Heart, 1.0),
        ("roam_loaf.png", RoamSubPose::Loaf, BubbleKind::None, 1.0),
        ("roam_groom.png", RoamSubPose::Groom, BubbleKind::None, 0.0),
        ("roam_sleep.png", RoamSubPose::Sleep, BubbleKind::Zzz, 0.0),
        (
            "roam_dragged.png",
            RoamSubPose::Dragged,
            BubbleKind::None,
            1.0,
        ),
    ];
    for (name, sub, bubble, eye_open) in roam_cases {
        let p = Pose {
            view: ViewMode::Side(Facing::Right),
            roam_sub: sub,
            eye_open,
            ..Pose::default()
        };
        if let Some(pm) = render_roam(
            &p,
            SkinId::Orange,
            None,
            HeadAccessory::None,
            bubble,
            0.4,
            2.0,
        ) {
            save_pixmap(&pm, &out_dir.join(name));
        }
    }

    // Roam poses with head accessories
    let roam_acc_cases = [
        (
            "roam_walk_glasses.png",
            Facing::Right,
            RoamSubPose::Walk,
            HeadAccessory::Glasses,
            BubbleKind::None,
        ),
        (
            "roam_walk_left_glasses.png",
            Facing::Left,
            RoamSubPose::Walk,
            HeadAccessory::Glasses,
            BubbleKind::None,
        ),
        (
            "roam_sit_bow.png",
            Facing::Right,
            RoamSubPose::Sit,
            HeadAccessory::Bow,
            BubbleKind::Heart,
        ),
        (
            "roam_loaf_beanie.png",
            Facing::Right,
            RoamSubPose::Loaf,
            HeadAccessory::Beanie,
            BubbleKind::None,
        ),
        (
            "roam_dragged_beanie.png",
            Facing::Right,
            RoamSubPose::Dragged,
            HeadAccessory::Beanie,
            BubbleKind::None,
        ),
        (
            "roam_sleep_bow.png",
            Facing::Right,
            RoamSubPose::Sleep,
            HeadAccessory::Bow,
            BubbleKind::Zzz,
        ),
    ];
    for (name, facing, sub, acc, bubble) in roam_acc_cases {
        let p = Pose {
            view: ViewMode::Side(facing),
            roam_sub: sub,
            ..Pose::default()
        };
        if let Some(pm) = render_roam(&p, SkinId::Orange, None, acc, bubble, 0.4, 2.0) {
            save_pixmap(&pm, &out_dir.join(name));
        }
    }

    for (name, skin) in [
        ("desk_orange.png", SkinId::Orange),
        ("desk_white.png", SkinId::White),
        ("desk_grey.png", SkinId::Grey),
        ("desk_tuxedo.png", SkinId::Tuxedo),
        ("desk_siamese.png", SkinId::Siamese),
        ("desk_calico.png", SkinId::Calico),
    ] {
        if let Some(pm) = render_desk(
            &idle_pose,
            &kb_empty,
            skin,
            true,
            BubbleKind::None,
            0.0,
            2.0,
            &default_opts,
        ) {
            save_pixmap(&pm, &out_dir.join(name));
        }
    }

    // Accessories & desk props previews
    let acc_opts_1 = DeskRenderOpts {
        head_accessory: HeadAccessory::Glasses,
        desk_prop: DeskProp::CoffeeMug,
        ..DeskRenderOpts::default()
    };
    if let Some(pm) = render_desk(
        &idle_pose,
        &kb_empty,
        SkinId::Siamese,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &acc_opts_1,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_acc_glasses_coffee.png"));
    }
    let acc_opts_2 = DeskRenderOpts {
        head_accessory: HeadAccessory::Beanie,
        desk_prop: DeskProp::MiniPlant,
        ..DeskRenderOpts::default()
    };
    if let Some(pm) = render_desk(
        &idle_pose,
        &kb_empty,
        SkinId::Calico,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &acc_opts_2,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_acc_beanie_plant.png"));
    }

    let pomo_opts = DeskRenderOpts {
        pomodoro_hud: Some(PomodoroHud {
            phase: PomodoroPhase::Focus,
            paused: false,
            progress: 0.65,
            label: "08:45 #1/4".to_string(),
        }),
        ..DeskRenderOpts::default()
    };
    if let Some(pm) = render_desk(
        &idle_pose,
        &kb_empty,
        SkinId::Tuxedo,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &pomo_opts,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_pomodoro.png"));
    }

    // ListeningMusic pose across all 4 skins
    let music_pose = Pose {
        desk_sub: DeskSubPose::ListeningMusic { beat_phase: 0.9 },
        eye_open: 0.0,
        ..Pose::default()
    };
    for (name, skin) in [
        ("desk_music_black.png", SkinId::Black),
        ("desk_music_orange.png", SkinId::Orange),
        ("desk_music_white.png", SkinId::White),
        ("desk_music_grey.png", SkinId::Grey),
    ] {
        if let Some(pm) = render_desk(
            &music_pose,
            &kb_empty,
            skin,
            true,
            BubbleKind::MusicNote,
            0.4,
            2.0,
            &default_opts,
        ) {
            save_pixmap(&pm, &out_dir.join(name));
        }
    }

    for (name, theme, led) in [
        (
            "desk_theme_dark.png",
            KeyboardTheme::Dark,
            RgbLedMode::RainbowWave,
        ),
        (
            "desk_theme_retro_beige.png",
            KeyboardTheme::RetroBeige,
            RgbLedMode::Static,
        ),
        (
            "desk_theme_pastel.png",
            KeyboardTheme::Pastel,
            RgbLedMode::Breathing,
        ),
        (
            "desk_theme_mono.png",
            KeyboardTheme::Mono,
            RgbLedMode::ReactiveFlash,
        ),
    ] {
        let opts = DeskRenderOpts {
            keyboard_theme: theme,
            rgb_led_mode: led,
            ..DeskRenderOpts::default()
        };
        let flash_pose = Pose {
            reactive_flash: 0.9,
            ..idle_pose
        };
        if let Some(pm) = render_desk(
            &flash_pose,
            &kb_empty,
            SkinId::Orange,
            true,
            BubbleKind::None,
            0.0,
            2.0,
            &opts,
        ) {
            save_pixmap(&pm, &out_dir.join(name));
        }
    }

    let flipped_opts = DeskRenderOpts {
        show_key_popups: true,
        show_kpm_badge: true,
        kpm: 120,
        keyboard_theme: KeyboardTheme::Pastel,
        rgb_led_mode: RgbLedMode::RainbowWave,
        desk_flip_horizontal: true,
        head_accessory: HeadAccessory::Glasses,
        desk_prop: DeskProp::CoffeeMug,
        pomodoro_hud: Some(PomodoroHud {
            phase: PomodoroPhase::Focus,
            paused: false,
            progress: 0.65,
            label: "08:45 #1/4".to_string(),
        }),
        ..DeskRenderOpts::default()
    };
    if let Some(pm) = render_desk(
        &typing_pose,
        &kb,
        SkinId::Black,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &flipped_opts,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_flipped.png"));
    }

    // v0.9.5 Pack 2, Daily Rhythm, Gentle Nudge & 7-day Pomodoro Chart previews
    let crown_opts = DeskRenderOpts {
        head_accessory: HeadAccessory::Crown,
        desk_prop: DeskProp::DeskLamp,
        ..DeskRenderOpts::default()
    };
    if let Some(pm) = render_desk(
        &idle_pose,
        &kb_empty,
        SkinId::Black,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &crown_opts,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_crown.png"));
    }
    if let Some(pm) = render_desk(
        &idle_pose,
        &kb_empty,
        SkinId::Orange,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &DeskRenderOpts {
            desk_prop: DeskProp::DeskLamp,
            ..DeskRenderOpts::default()
        },
    ) {
        save_pixmap(&pm, &out_dir.join("desk_lamp.png"));
    }
    if let Some(pm) = render_desk(
        &idle_pose,
        &kb_empty,
        SkinId::White,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &DeskRenderOpts {
            desk_prop: DeskProp::Cactus,
            ..DeskRenderOpts::default()
        },
    ) {
        save_pixmap(&pm, &out_dir.join("desk_cactus.png"));
    }
    if let Some(pm) = render_roam(
        &Pose {
            view: ViewMode::Side(Facing::Right),
            roam_sub: RoamSubPose::Sit,
            ..Pose::default()
        },
        SkinId::Orange,
        None,
        HeadAccessory::Crown,
        BubbleKind::None,
        0.0,
        2.0,
    ) {
        save_pixmap(&pm, &out_dir.join("roam_crown.png"));
    }
    if let Some(pm) = render_desk(
        &Pose {
            desk_sub: DeskSubPose::MorningStretch { elapsed_s: 1.2 },
            ..Pose::default()
        },
        &kb_empty,
        SkinId::Black,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &default_opts,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_stretch.png"));
    }
    if let Some(pm) = render_desk(
        &Pose {
            desk_sub: DeskSubPose::Yawn { elapsed_s: 0.8 },
            ..Pose::default()
        },
        &kb_empty,
        SkinId::Grey,
        true,
        BubbleKind::None,
        0.0,
        2.0,
        &default_opts,
    ) {
        save_pixmap(&pm, &out_dir.join("desk_yawn.png"));
    }
    if let Some(pm) = render_desk(
        &Pose {
            nudge_pulse: 1.0,
            ..Pose::default()
        },
        &kb_empty,
        SkinId::Black,
        true,
        BubbleKind::WaterDrop,
        0.2,
        2.0,
        &DeskRenderOpts {
            rgb_led_mode: RgbLedMode::Off,
            ..DeskRenderOpts::default()
        },
    ) {
        save_pixmap(&pm, &out_dir.join("desk_nudge.png"));
    }
    let sample_history = vec![
        PomodoroDayRecord {
            date: "2026-12-03".to_string(),
            sessions: 2,
            focus_minutes: 50,
        },
        PomodoroDayRecord {
            date: "2026-12-05".to_string(),
            sessions: 5,
            focus_minutes: 125,
        },
        PomodoroDayRecord {
            date: "2026-12-06".to_string(),
            sessions: 3,
            focus_minutes: 75,
        },
        PomodoroDayRecord {
            date: "2026-12-08".to_string(),
            sessions: 4,
            focus_minutes: 100,
        },
        PomodoroDayRecord {
            date: "2026-12-09".to_string(),
            sessions: 6,
            focus_minutes: 150,
        },
    ];
    let bars = build_pomodoro_7day_bars(&sample_history, "2026-12-09");
    let chart_bgra = render_pomodoro_chart_bgra(&bars, 360, 100, Lang::Vi);
    if let Some(mut chart_pm) = Pixmap::new(360, 100) {
        meomeo_render::rgba_to_bgra(&chart_bgra, chart_pm.data_mut());
        save_pixmap(&chart_pm, &out_dir.join("pomo_chart.png"));
    }

    generate_app_icon(Path::new("assets/meomeo.ico"));
    println!("Rendered preview PNGs to out/ and assets/meomeo.ico");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads the icon file back and returns sorted (width, height) pairs in pixels.
    fn decode_icon_sizes(path: &Path) -> Vec<(u32, u32)> {
        let file = fs::File::open(path).expect("open generated ico");
        let icon_dir = ico::IconDir::read(file).expect("parse generated ico");
        let mut sizes: Vec<(u32, u32)> = icon_dir
            .entries()
            .iter()
            .map(|entry| {
                // ICO directory headers store 0 for a 256 px dimension.
                let w = entry.width();
                let h = entry.height();
                (if w == 0 { 256 } else { w }, if h == 0 { 256 } else { h })
            })
            .collect();
        sizes.sort_unstable();
        sizes
    }

    #[test]
    fn icon_contains_expected_sizes_16_to_256() {
        let dir_name = format!("meomeo-preview-test-{}", std::process::id());
        let dir = std::env::temp_dir().join(dir_name);
        fs::create_dir_all(&dir).expect("create temp dir");
        let tmp_ico = dir.join("app_icon_sizes.ico");

        generate_app_icon(&tmp_ico);
        let sizes = decode_icon_sizes(&tmp_ico);

        fs::remove_file(&tmp_ico).ok();
        fs::remove_dir_all(&dir).ok();
        assert_eq!(sizes, [(16, 16), (32, 32), (48, 48), (64, 64), (256, 256)]);
    }

    #[test]
    fn unpremultiply_invariants() {
        // a == 0: fully transparent pixels collapse to zeroed RGBA.
        assert_eq!(unpremultiply(&[0, 0, 0, 0]), [0, 0, 0, 0]);
        assert_eq!(unpremultiply(&[200, 100, 50, 0]), [0, 0, 0, 0]);

        // a == 255: opaque pixels keep their RGB channels unchanged.
        assert_eq!(unpremultiply(&[10, 20, 30, 255]), [10, 20, 30, 255]);
        assert_eq!(unpremultiply(&[255, 255, 255, 255]), [255, 255, 255, 255]);

        // Partial alpha: no panic, output length preserved, alpha byte kept and
        // channels un-premultiplied (>= source) while clamped to 255.
        for a in [1u8, 64, 128, 200] {
            let out = unpremultiply(&[64, 32, 96, a]);
            assert_eq!(out.len(), 4);
            assert_eq!(out[3], a);
            assert!((64..=255).contains(&out[0]));
            assert!((32..=255).contains(&out[1]));
            assert!((96..=255).contains(&out[2]));
        }

        // Output length matches the input length for a full RGBA buffer.
        let input: Vec<u8> = (0..64).collect();
        assert_eq!(unpremultiply(&input).len(), 64);
    }

    #[test]
    fn atlas_grid_and_render_outputs_valid() {
        // Frame pack atlas grids must keep their fixed cell counts.
        assert_eq!(
            meomeo_core::DESK_PACK_COLS * meomeo_core::DESK_PACK_ROWS,
            15
        );
        assert_eq!(
            meomeo_core::DESK_PACK_COLS * meomeo_core::DESK_PACK_SMOOTH_ROWS,
            20
        );
        assert_eq!(
            meomeo_core::ROAM_PACK_COLS * meomeo_core::ROAM_PACK_ROWS,
            24
        );

        let desk = render_desk(
            &Pose::default(),
            &KeyboardState::default(),
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &DeskRenderOpts::default(),
        )
        .expect("render desk at 1.0x");
        assert_eq!((desk.width(), desk.height()), (360, 320));
        assert!(
            desk.data().chunks(4).any(|px| px[3] > 0),
            "desk render should contain visible pixels"
        );

        let roam = render_roam(
            &Pose {
                view: ViewMode::Side(Facing::Right),
                roam_sub: RoamSubPose::Walk,
                walk_phase: 0.0,
                ..Pose::default()
            },
            SkinId::Orange,
            None,
            HeadAccessory::None,
            BubbleKind::None,
            0.0,
            1.0,
        )
        .expect("render roam at 1.0x");
        assert_eq!((roam.width(), roam.height()), (200, 200));
        assert!(
            roam.data().chunks(4).any(|px| px[3] > 0),
            "roam render should contain visible pixels"
        );
    }
}
