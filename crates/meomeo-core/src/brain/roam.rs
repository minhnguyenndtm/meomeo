use super::*;

impl super::CatBrain {
    pub fn start_drag_roam(&mut self) {
        if matches!(self.state, BrainState::Roam { .. }) {
            self.state = BrainState::Roam {
                action: RoamAction::Dragged,
                remaining: 999.0,
            };
        }
    }

    pub fn move_drag_roam(&mut self, x: f32, y: f32, env: &Env<'_>) {
        let rw = ROAM_CANVAS_W * env.scale;
        let rh = ROAM_CANVAS_H * env.scale;
        let max_y = (env.work_area.y + env.work_area.h - rh).max(env.work_area.y);
        self.roam_x = x.clamp(
            env.work_area.x,
            (env.work_area.x + env.work_area.w - rw).max(env.work_area.x),
        );
        self.roam_y = if env.roam_zone == RoamZone::TaskbarEdge {
            max_y
        } else {
            y.clamp(env.work_area.y, max_y)
        };
    }

    pub fn end_drag_roam(&mut self, env: &mut Env<'_>) {
        if matches!(
            self.state,
            BrainState::Roam {
                action: RoamAction::Dragged,
                ..
            }
        ) {
            self.pick_next_roam_action(env);
        }
    }

    /// Computes the screen-space RoamWindow position whose cat center aligns with the DeskWindow seat.
    pub(super) fn home_roam_pos(env: &Env<'_>) -> (f32, f32) {
        let seat_screen_x = env.desk_rect.x + 184.0 * env.scale;
        let seat_screen_y = env.desk_rect.y + 188.0 * env.scale;
        let rx = seat_screen_x - (ROAM_CANVAS_W * 0.5) * env.scale;
        let ry = seat_screen_y - (ROAM_CANVAS_H * 0.65) * env.scale;
        (rx, ry)
    }

    pub(super) fn jump_land_pos(env: &mut Env<'_>) -> (f32, f32) {
        let (hx, hy) = Self::home_roam_pos(env);
        let rw = ROAM_CANVAS_W * env.scale;
        let rh = ROAM_CANVAS_H * env.scale;
        let min_x = env.work_area.x;
        let max_x = (env.work_area.x + env.work_area.w - rw).max(min_x);
        let min_y = env.work_area.y;
        let max_y = (env.work_area.y + env.work_area.h - rh).max(min_y);

        // Prefer landing near the bottom-side of the desk or slightly to the side.
        let dir = if hx + rw * 0.5 > env.work_area.x + env.work_area.w * 0.5 {
            -1.0
        } else {
            1.0
        };
        let lx = (hx + dir * 72.0 * env.scale).clamp(min_x, max_x);
        let ly = if env.roam_zone == RoamZone::TaskbarEdge {
            max_y
        } else {
            (hy + 54.0 * env.scale).clamp(min_y, max_y)
        };
        (lx, ly)
    }

    pub(super) fn facing_from_dx(&mut self, dx: f32) {
        if dx > 1.0 {
            self.facing = Facing::Right;
        } else if dx < -1.0 {
            self.facing = Facing::Left;
        }
    }

    pub(super) fn begin_leaving(&mut self, env: &mut Env<'_>) {
        let (sx, sy) = Self::home_roam_pos(env);
        let (ex, ey) = Self::jump_land_pos(env);
        self.roam_x = sx;
        self.roam_y = sy;
        self.facing = if ex >= sx {
            Facing::Right
        } else {
            Facing::Left
        };
        self.hunting = false;
        self.hunt_above_s = 0.0;
        self.hunt_below_s = 0.0;
        self.state = BrainState::Leaving {
            t: 0.0,
            start_x: sx,
            start_y: sy,
            end_x: ex,
            end_y: ey,
        };
    }

    pub(super) fn begin_returning(&mut self) {
        self.heart_remaining_s = 0.0;
        self.state = BrainState::Returning {
            phase: ReturnPhase::RunningHome,
            t: 0.0,
            start_x: self.roam_x,
            start_y: self.roam_y,
        };
    }

    pub(super) fn pick_next_roam_action(&mut self, env: &mut Env<'_>) {
        if self.laser_active {
            self.state = BrainState::Roam {
                action: RoamAction::ChaseLaser,
                remaining: 999.0,
            };
            return;
        }

        if env.roam_window_perching
            && env.roam_zone == RoamZone::FullScreen
            && !self.perch_surfaces.is_empty()
        {
            let cur_cx = self.roam_x + (ROAM_CANVAS_W * 0.5) * env.scale;
            let cur_cy = self.roam_y + ROAM_FEET_OFFSET_Y * env.scale;
            let valid: Vec<PerchSurface> = self
                .perch_surfaces
                .iter()
                .copied()
                .filter(|s| {
                    (s.right - s.left) >= 220
                        && (s.top as f32) >= env.work_area.y + 60.0
                        && (s.left as f32) < env.work_area.x + env.work_area.w - 80.0
                        && (s.right as f32) > env.work_area.x + 80.0
                })
                .collect();
            if !valid.is_empty() && env.rng.next_f32() < 0.35 {
                if let Some(best) = valid.iter().min_by(|a, b| {
                    let acx = (a.left + a.right) as f32 * 0.5;
                    let bcx = (b.left + b.right) as f32 * 0.5;
                    let ad2 = (acx - cur_cx).powi(2) + (a.top as f32 - cur_cy).powi(2);
                    let bd2 = (bcx - cur_cx).powi(2) + (b.top as f32 - cur_cy).powi(2);
                    ad2.total_cmp(&bd2)
                }) {
                    let min_ax = (best.left + 40) as f32;
                    let max_ax = (best.right - 40) as f32;
                    let anchor_x = if max_ax > min_ax {
                        env.rng.range_f32(min_ax, max_ax)
                    } else {
                        (best.left + best.right) as f32 * 0.5
                    };
                    let target_x = anchor_x - (ROAM_CANVAS_W * 0.5) * env.scale;
                    let target_y = best.top as f32 - ROAM_FEET_OFFSET_Y * env.scale;
                    self.facing_from_dx(target_x - self.roam_x);
                    self.state = BrainState::Roam {
                        action: RoamAction::MovingToPerch {
                            perch_id: best.id,
                            target_x,
                            target_y,
                        },
                        remaining: 8.0,
                    };
                    return;
                }
            }
        }

        let roll = env.rng.next_f32();
        let (action, duration) = if roll < 0.40 {
            let rw = ROAM_CANVAS_W * env.scale;
            let rh = ROAM_CANVAS_H * env.scale;
            let min_x = env.work_area.x;
            let max_x = (env.work_area.x + env.work_area.w - rw).max(min_x);
            let min_y = env.work_area.y;
            let max_y = (env.work_area.y + env.work_area.h - rh).max(min_y);

            // Walk around work area, slightly favouring the lower/outer bands like a desktop pet.
            let tx = env.rng.range_f32(min_x, max_x.max(min_x + 1.0));
            let ty = if env.roam_zone == RoamZone::TaskbarEdge {
                max_y
            } else if env.rng.next_f32() < 0.65 {
                let low_min = min_y + (max_y - min_y) * 0.55;
                env.rng.range_f32(low_min, max_y.max(low_min + 1.0))
            } else {
                env.rng.range_f32(min_y, max_y.max(min_y + 1.0))
            };
            let tx = tx.clamp(min_x, max_x);
            let ty = ty.clamp(min_y, max_y);
            self.facing_from_dx(tx - self.roam_x);
            (
                RoamAction::Walk {
                    target_x: tx,
                    target_y: ty,
                },
                env.rng.range_f32(4.0, 9.0),
            )
        } else if roll < 0.58 {
            (RoamAction::Sit, env.rng.range_f32(3.5, 7.0))
        } else if roll < 0.74 {
            (RoamAction::Loaf, env.rng.range_f32(4.5, 9.0))
        } else if roll < 0.88 {
            (RoamAction::Groom, env.rng.range_f32(3.0, 5.5))
        } else {
            (RoamAction::Sleep, env.rng.range_f32(6.0, 12.0))
        };
        self.state = BrainState::Roam {
            action,
            remaining: duration,
        };
    }
}
