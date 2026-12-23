use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerchSurface {
    pub id: u64,
    pub left: i32,
    pub right: i32,
    pub top: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerchSubAction {
    Sit,
    Loaf,
    Sleep,
}

impl super::CatBrain {
    pub fn sync_perch_surfaces(&mut self, surfaces: &[PerchSurface]) {
        self.perch_surfaces.clear();
        self.perch_surfaces.extend_from_slice(surfaces);

        match self.state {
            BrainState::Roam {
                action:
                    RoamAction::Perched {
                        perch_id,
                        anchor_x,
                        anchor_y,
                        ..
                    },
                ..
            } => {
                let valid = surfaces.iter().find(|s| s.id == perch_id).is_some_and(|s| {
                    (s.top as f32 - anchor_y).abs() <= 12.0
                        && anchor_x >= (s.left + 40) as f32
                        && anchor_x <= (s.right - 40) as f32
                });
                if !valid {
                    let rw = ROAM_CANVAS_W * self.last_scale;
                    let rh = ROAM_CANVAS_H * self.last_scale;
                    let min_x = self.last_work_area.x;
                    let max_x = (self.last_work_area.x + self.last_work_area.w - rw).max(min_x);
                    let min_y = self.last_work_area.y;
                    let max_y = (self.last_work_area.y + self.last_work_area.h - rh).max(min_y);
                    let target_x = self.roam_x.clamp(min_x, max_x);
                    let target_y = (self.roam_y + 120.0 * self.last_scale).clamp(min_y, max_y);
                    self.state = BrainState::Roam {
                        action: RoamAction::Walk { target_x, target_y },
                        remaining: 3.0,
                    };
                }
            }
            BrainState::Roam {
                action: RoamAction::MovingToPerch { perch_id, .. },
                ..
            } if !surfaces.iter().any(|s| s.id == perch_id) => {
                self.state = BrainState::Roam {
                    action: RoamAction::Sit,
                    remaining: 0.5,
                };
            }
            _ => {}
        }
    }
}
