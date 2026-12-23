use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PawSide {
    Left,
    Right,
}

impl PawSide {
    const fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct PawSlapState {
    pub(super) hold_s: f32,
    pub(super) depth: PawDepth,
    pub(super) rest_s: f32,
    pub(super) strike_age_s: f32,
    pub(super) rebound_s: f32,
    pub(super) down_shown_s: f32,
}

impl PawSlapState {
    pub(super) const fn new() -> Self {
        Self {
            hold_s: 0.0,
            depth: PawDepth::Outer,
            rest_s: 0.0,
            strike_age_s: 60.0,
            rebound_s: 0.0,
            down_shown_s: 0.0,
        }
    }

    fn advance(&mut self, dt: f32) {
        self.hold_s = (self.hold_s - dt).max(0.0);
        self.strike_age_s = (self.strike_age_s + dt).min(60.0);
        self.rebound_s = (self.rebound_s - dt).max(0.0);
        if self.hold_s > 0.0 {
            self.rest_s = 0.0;
            if self.rebound_s <= 0.0 {
                self.down_shown_s = (self.down_shown_s + dt).min(1.0);
            }
        } else {
            self.rebound_s = 0.0;
            self.down_shown_s = 0.0;
            self.rest_s = (self.rest_s + dt).min(60.0);
        }
    }

    fn trigger_held(&mut self, depth: PawDepth) {
        self.hold_s = PAW_SLAP_HOLD_S;
        self.depth = depth;
        self.rest_s = 0.0;
    }

    fn trigger_stroke(&mut self, depth: PawDepth, same_side_repeat: bool) {
        if same_side_repeat
            && self.hold_s > 0.0
            && self.rebound_s <= 0.0
            && self.down_shown_s >= PAW_REBOUND_MIN_DOWN_S
        {
            self.rebound_s = PAW_REBOUND_S;
            self.down_shown_s = 0.0;
        }
        self.hold_s = PAW_SLAP_HOLD_S;
        self.depth = depth;
        self.rest_s = 0.0;
        self.strike_age_s = 0.0;
    }

    pub(super) fn is_slapping(&self) -> bool {
        self.hold_s > 0.0
    }
}

impl super::CatBrain {
    pub fn on_desk_petted(&mut self) {
        if matches!(self.state, BrainState::Desk(_)) {
            self.heart_remaining_s = 1.6;
            self.bubble_phase = 0.0;
        }
    }

    fn pick_center_paw_side(&mut self) -> PawSide {
        let side = if (self.left_paw.rest_s - self.right_paw.rest_s).abs() > 1e-4 {
            if self.left_paw.rest_s > self.right_paw.rest_s {
                PawSide::Left
            } else {
                PawSide::Right
            }
        } else {
            self.next_center_side
        };
        self.next_center_side = side.opposite();
        side
    }

    fn trigger_held_paw(&mut self, side: PawSide, depth: PawDepth) {
        match side {
            PawSide::Left => self.left_paw.trigger_held(depth),
            PawSide::Right => self.right_paw.trigger_held(depth),
        }
    }

    fn trigger_stroke_paw(&mut self, side: PawSide, depth: PawDepth) {
        let same_side_repeat = self.last_stroke_side == Some(side);
        match side {
            PawSide::Left => self.left_paw.trigger_stroke(depth, same_side_repeat),
            PawSide::Right => self.right_paw.trigger_stroke(depth, same_side_repeat),
        }
        self.last_stroke_side = Some(side);
    }

    pub(super) fn update_typing_paws(&mut self, dt: f32, snap: &InputSnapshot) {
        self.left_paw.advance(dt);
        self.right_paw.advance(dt);

        if let Some(depth) = snap.held_left_paw {
            self.left_paw.trigger_held(depth);
        }
        if let Some(depth) = snap.held_right_paw {
            self.right_paw.trigger_held(depth);
        }
        if !snap.space_held {
            self.space_active_side = None;
        } else if let Some(side) = self.space_active_side {
            self.trigger_held_paw(side, PawDepth::Inner);
        }

        for &zone in &snap.paw_strokes {
            match zone {
                PawZone::LeftOuter => self.trigger_stroke_paw(PawSide::Left, PawDepth::Outer),
                PawZone::LeftInner => self.trigger_stroke_paw(PawSide::Left, PawDepth::Inner),
                PawZone::RightInner => self.trigger_stroke_paw(PawSide::Right, PawDepth::Inner),
                PawZone::RightOuter => self.trigger_stroke_paw(PawSide::Right, PawDepth::Outer),
                PawZone::Center => {
                    let side = self.pick_center_paw_side();
                    self.trigger_stroke_paw(side, PawDepth::Inner);
                    if snap.space_held {
                        self.space_active_side = Some(side);
                    }
                }
            }
        }

        if !self.left_paw.is_slapping() && !self.right_paw.is_slapping() {
            self.last_stroke_side = None;
        }
    }

    pub(super) fn update_blink(&mut self, dt: f32, env: &mut Env<'_>, dozing: bool) -> f32 {
        if dozing {
            return 0.0;
        }
        if self.blink_progress_s >= 0.0 {
            self.blink_progress_s += dt;
            let dur = 0.16;
            if self.blink_progress_s >= dur {
                self.blink_progress_s = -1.0;
                self.blink_timer_s = env.rng.range_f32(2.4, 5.5);
                1.0
            } else {
                let p = self.blink_progress_s / dur;
                if p < 0.5 {
                    1.0 - p * 2.0
                } else {
                    (p - 0.5) * 2.0
                }
            }
        } else {
            self.blink_timer_s -= dt;
            if self.blink_timer_s <= 0.0 {
                self.blink_progress_s = 0.0;
            }
            1.0
        }
    }
}
