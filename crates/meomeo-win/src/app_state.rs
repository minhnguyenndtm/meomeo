// Shared Windows app state, render context and helpers.
// Moved verbatim from main.rs (M4.2a); visibility widened to pub(super).

use super::*;

pub(super) struct AppState {
    pub(super) cfg: Config,
    pub(super) brain: CatBrain,
    pub(super) kb: KeyboardState,
    pub(super) rng: Rng,
    pub(super) hinst: HINSTANCE,
    pub(super) desk_hwnd: HWND,
    pub(super) roam_hwnd: HWND,
    pub(super) desk_x: i32,
    pub(super) desk_y: i32,
    pub(super) last_tick: Instant,
    pub(super) timer_ms: u32,
    pub(super) roam_visible: bool,
    pub(super) rgb_phase: f32,
    pub(super) hidden_by_fullscreen: bool,
    pub(super) battery_saver: bool,
    pub(super) last_fs_check: Instant,
    pub(super) last_power_check: Instant,
    pub(super) last_perch_scan: Instant,
    pub(super) last_local_time_sync: Instant,
    pub(super) audio_monitor: AudioMonitorHandle,
    pub(super) pomodoro: PomodoroTimer,
    pub(super) custom_skins: Vec<(String, CustomPalette)>,
    pub(super) frame_packs: Vec<FramePackManifest>,
    pub(super) active_frame_pack: Option<LoadedFramePack>,
    pub(super) desk_hidden_for_roam_pack: bool,

    // Drag tracking
    pub(super) dragging_desk: bool,
    pub(super) desk_drag_moved: bool,
    pub(super) desk_drag_start_cursor: (i32, i32),
    pub(super) drag_offset: (i32, i32),
    pub(super) dragging_roam: bool,
    pub(super) roam_drag_moved: bool,
    pub(super) roam_drag_start_cursor: (i32, i32),
    pub(super) config_saved_on_exit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RoamVisualKey {
    pub(super) pos: (i32, i32),
    pub(super) alpha: u8,
    pub(super) pscale_bits: u32,
    pub(super) facing_left: bool,
    pub(super) roam_sub: u8,
    pub(super) anim_frame: u8,
    pub(super) skin: SkinId,
    pub(super) custom_palette: Option<CustomPalette>,
    pub(super) head_accessory: HeadAccessory,
    pub(super) bubble: BubbleKind,
    pub(super) bubble_step: i32,
    pub(super) petted_q: u8,
    pub(super) pounce_q: u8,
    pub(super) frame_pack_hash: u64,
}

impl RoamVisualKey {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn from_state(
        pos: (i32, i32),
        alpha: u8,
        pscale: f32,
        pose: &Pose,
        skin: SkinId,
        custom_palette: Option<CustomPalette>,
        head_accessory: HeadAccessory,
        bubble: BubbleKind,
        bubble_phase: f32,
        frame_pack_hash: u64,
    ) -> Self {
        let (col, row) = meomeo_render::roam_sprite_cell(pose);
        let roam_sub = pose.roam_sub as u8;
        let anim_frame = (row * 6 + col) as u8;
        let bubble_step = if bubble == BubbleKind::None {
            0
        } else {
            (bubble_phase * 20.0).round() as i32
        };
        let petted_q = if pose.petted_intensity > 0.35 {
            (pose.petted_intensity.clamp(0.0, 1.0) * 16.0).round() as u8
        } else {
            0
        };
        let pounce_q = if matches!(pose.roam_sub, RoamSubPose::Pounce) {
            (pose.pounce_arc.clamp(0.0, 1.0) * 28.0).round() as u8
        } else {
            0
        };
        Self {
            pos,
            alpha,
            pscale_bits: pscale.to_bits(),
            facing_left: matches!(pose.view, ViewMode::Side(Facing::Left)),
            roam_sub,
            anim_frame,
            skin,
            custom_palette,
            head_accessory,
            bubble,
            bubble_step,
            petted_q,
            pounce_q,
            frame_pack_hash,
        }
    }
}

pub(super) struct DeskRenderJob {
    pub(super) pos: (i32, i32),
    pub(super) pose: Pose,
    pub(super) popups: Vec<KeyPopup>,
    pub(super) skin: SkinId,
    pub(super) draw_cat: bool,
    pub(super) bubble: BubbleKind,
    pub(super) bubble_phase: f32,
    pub(super) pscale: f32,
    pub(super) opts: DeskRenderOpts,
    pub(super) key: DeskVisualKey,
}

pub(super) struct RoamRenderJob {
    pub(super) pos: (i32, i32),
    pub(super) pose: Pose,
    pub(super) skin: SkinId,
    pub(super) custom_palette: Option<CustomPalette>,
    pub(super) head_accessory: HeadAccessory,
    pub(super) bubble: BubbleKind,
    pub(super) bubble_phase: f32,
    pub(super) pscale: f32,
    pub(super) key: RoamVisualKey,
}

pub(super) enum LaserAction {
    Hide,
    Move(i32, i32),
}

pub(super) struct RenderBatch {
    pub(super) desk_hwnd: HWND,
    pub(super) desk_job: Option<DeskRenderJob>,
    pub(super) desk_show: Option<bool>,
    pub(super) roam_hwnd: HWND,
    pub(super) roam_job: Option<RoamRenderJob>,
    pub(super) roam_show: Option<bool>,
    pub(super) alpha: u8,
    pub(super) force_render: bool,
    pub(super) new_timer_ms: Option<u32>,
    pub(super) balloon: Option<(&'static str, &'static str)>,
    pub(super) chime: Option<ChimeKind>,
    pub(super) sync_settings: Option<SettingsSnapshot>,
    pub(super) laser_action: Option<LaserAction>,
    pub(super) laser_temp_hide: Option<bool>,
}

pub(super) struct RenderContext {
    pub(super) renderer: Renderer,
    pub(super) desk_surface: LayeredSurface,
    pub(super) roam_surface: LayeredSurface,
    pub(super) last_desk_key: Option<DeskVisualKey>,
    pub(super) last_roam_key: Option<RoamVisualKey>,
}

impl RenderContext {
    pub(super) fn new() -> Self {
        Self {
            renderer: Renderer::new(),
            desk_surface: LayeredSurface::new(),
            roam_surface: LayeredSurface::new(),
            last_desk_key: None,
            last_roam_key: None,
        }
    }
}

pub(super) struct CommandEffects {
    pub(super) click_through: Option<(HWND, HWND, bool)>,
    pub(super) tray_tip: Option<(HWND, &'static str)>,
    pub(super) spawn_update: Option<(isize, Lang)>,
    pub(super) open_settings: Option<(HINSTANCE, HWND, SettingsSnapshot)>,
    pub(super) sync_settings: Option<SettingsSnapshot>,
    pub(super) open_skins_folder: bool,
    pub(super) balloon: Option<(HWND, &'static str, &'static str)>,
    pub(super) invalidate_atlas: bool,
    pub(super) update_frame_pack: Option<Option<LoadedFramePack>>,
    pub(super) laser_toggle: Option<(bool, HINSTANCE, HWND, i32, i32)>,
    pub(super) apply_hotkeys: Option<(HWND, HotkeyConfig)>,
    pub(super) suspend_hotkeys: Option<HWND>,
    pub(super) resume_hotkeys: Option<HWND>,
    pub(super) hotkey_status: Option<Key>,
    pub(super) quit: Option<HWND>,
    pub(super) need_render: bool,
}

thread_local! {
    pub(super) static APP: RefCell<Option<AppState>> = const { RefCell::new(None) };
    pub(super) static RENDER_CTX: RefCell<Option<RenderContext>> = const { RefCell::new(None) };
}

pub(super) fn try_with_app<R>(f: impl FnOnce(&mut AppState) -> R) -> Option<R> {
    APP.with(|cell| {
        let mut guard = cell.try_borrow_mut().ok()?;
        guard.as_mut().map(f)
    })
}

pub(super) fn release_render_context() {
    RENDER_CTX.with(|cell| {
        if let Ok(mut guard) = cell.try_borrow_mut() {
            *guard = None;
        }
    });
}

pub(super) unsafe fn desk_pixel_scale(hwnd: HWND, cfg: &Config) -> f32 {
    cfg.scale * window_dpi_scale(hwnd)
}

pub(super) unsafe fn clamp_desk_pos_in_app(app: &mut AppState) -> bool {
    let pscale = desk_pixel_scale(app.desk_hwnd, &app.cfg);
    let desk_w = (DESK_CANVAS_W * pscale).round().max(1.0) as i32;
    let desk_h = (DESK_CANVAS_H * pscale).round().max(1.0) as i32;
    let (cx, cy) = clamp_pos_to_nearest_monitor(app.desk_x, app.desk_y, desk_w, desk_h);
    if cx != app.desk_x || cy != app.desk_y {
        app.desk_x = cx;
        app.desk_y = cy;
        true
    } else {
        false
    }
}

pub(super) fn active_custom_palette(app: &AppState) -> Option<CustomPalette> {
    let name = app.cfg.custom_skin.as_deref()?;
    app.custom_skins
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, pal)| *pal)
}

pub(super) fn build_settings_snapshot(app: &AppState) -> SettingsSnapshot {
    let dp = data_paths();
    let mut cfg = app.cfg.clone();
    cfg.hotkeys = hotkeys::current_effective();
    SettingsSnapshot {
        cfg,
        custom_skin_names: app.custom_skins.iter().map(|(n, _)| n.clone()).collect(),
        active_custom_palette: active_custom_palette(app),
        frame_packs: app.frame_packs.clone(),
        active_frame_pack: app.active_frame_pack.clone(),
        is_portable: dp.is_portable,
        portable_fallback_used: dp.portable_fallback_used,
        today_ymd: local_date_yyyy_mm_dd(),
        pomodoro_phase: app.pomodoro.phase,
        pomodoro_paused: app.pomodoro.is_paused(),
        update_check_in_progress: updater::is_update_check_in_progress(),
    }
}

pub(super) fn reload_frame_packs_in_app(app: &mut AppState) -> Option<LoadedFramePack> {
    let paths = data_paths();
    app.frame_packs = list_frame_packs(paths);
    let loaded = app
        .cfg
        .active_frame_pack
        .as_deref()
        .and_then(|id| load_frame_pack_assets(paths, id));
    if loaded.is_none() && app.cfg.active_frame_pack.is_some() {
        app.cfg.active_frame_pack = None;
    }
    app.active_frame_pack = loaded.clone();
    loaded
}
