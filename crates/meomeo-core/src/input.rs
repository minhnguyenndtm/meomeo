use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PhysicalKey {
    Escape,
    K1,
    K2,
    K3,
    K4,
    K5,
    K6,
    K7,
    K8,
    K9,
    K0,
    Minus,
    Equal,
    Backspace,
    Tab,
    Q,
    W,
    E,
    R,
    T,
    Y,
    U,
    I,
    O,
    P,
    LeftBracket,
    RightBracket,
    Backslash,
    CapsLock,
    A,
    S,
    D,
    F,
    G,
    H,
    J,
    K,
    L,
    Semicolon,
    Quote,
    Enter,
    LeftShift,
    Z,
    X,
    C,
    V,
    B,
    N,
    M,
    Comma,
    Period,
    Slash,
    RightShift,
    ArrowUp,
    LeftControl,
    LeftAlt,
    LeftWin,
    Space,
    RightWin,
    RightAlt,
    ArrowLeft,
    ArrowDown,
    ArrowRight,
    // Logical keys that share a visual keycap or trigger badges:
    Grave,
    RightControl,
    Delete,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
}

impl PhysicalKey {
    pub fn label(self) -> &'static str {
        match self {
            Self::Escape => "ESC",
            Self::Grave => "~",
            Self::K1 => "1",
            Self::K2 => "2",
            Self::K3 => "3",
            Self::K4 => "4",
            Self::K5 => "5",
            Self::K6 => "6",
            Self::K7 => "7",
            Self::K8 => "8",
            Self::K9 => "9",
            Self::K0 => "0",
            Self::Minus => "-",
            Self::Equal => "=",
            Self::Backspace => "BK",
            Self::Delete => "DEL",
            Self::Tab => "TAB",
            Self::Q => "Q",
            Self::W => "W",
            Self::E => "E",
            Self::R => "R",
            Self::T => "T",
            Self::Y => "Y",
            Self::U => "U",
            Self::I => "I",
            Self::O => "O",
            Self::P => "P",
            Self::LeftBracket => "[",
            Self::RightBracket => "]",
            Self::Backslash => "\\",
            Self::CapsLock => "CAP",
            Self::A => "A",
            Self::S => "S",
            Self::D => "D",
            Self::F => "F",
            Self::G => "G",
            Self::H => "H",
            Self::J => "J",
            Self::K => "K",
            Self::L => "L",
            Self::Semicolon => ";",
            Self::Quote => "'",
            Self::Enter => "ENT",
            Self::LeftShift | Self::RightShift => "SHF",
            Self::Z => "Z",
            Self::X => "X",
            Self::C => "C",
            Self::V => "V",
            Self::B => "B",
            Self::N => "N",
            Self::M => "M",
            Self::Comma => ",",
            Self::Period => ".",
            Self::Slash => "/",
            Self::LeftControl | Self::RightControl => "CTL",
            Self::LeftAlt | Self::RightAlt => "ALT",
            Self::LeftWin | Self::RightWin => "WIN",
            Self::Space => "SPC",
            Self::ArrowUp => "^",
            Self::ArrowDown => "v",
            Self::ArrowLeft => "<",
            Self::ArrowRight => ">",
            Self::F1 => "F1",
            Self::F2 => "F2",
            Self::F3 => "F3",
            Self::F4 => "F4",
            Self::F5 => "F5",
            Self::F6 => "F6",
            Self::F7 => "F7",
            Self::F8 => "F8",
            Self::F9 => "F9",
            Self::F10 => "F10",
            Self::F11 => "F11",
            Self::F12 => "F12",
        }
    }

    /// Maps extra keys onto one of the 61 physical keycaps drawn on the mini keyboard.
    pub fn visual_key(self) -> PhysicalKey {
        match self {
            Self::Grave => Self::Escape,
            Self::Delete => Self::Backspace,
            Self::RightControl => Self::RightAlt,
            Self::F1 => Self::K1,
            Self::F2 => Self::K2,
            Self::F3 => Self::K3,
            Self::F4 => Self::K4,
            Self::F5 => Self::K5,
            Self::F6 => Self::K6,
            Self::F7 => Self::K7,
            Self::F8 => Self::K8,
            Self::F9 => Self::K9,
            Self::F10 => Self::K0,
            Self::F11 => Self::Minus,
            Self::F12 => Self::Equal,
            other => other,
        }
    }

    /// Maps Windows Raw Input hardware scancode (+ E0 flag) and VK fallback to `PhysicalKey`.
    pub fn from_windows_raw(scan: u16, extended: bool, vk: u16) -> Option<Self> {
        if extended {
            match scan {
                0x1C => return Some(Self::Enter),
                0x1D => return Some(Self::RightControl),
                0x35 => return Some(Self::Slash),
                0x38 => return Some(Self::RightAlt),
                0x48 => return Some(Self::ArrowUp),
                0x4B => return Some(Self::ArrowLeft),
                0x4D => return Some(Self::ArrowRight),
                0x50 => return Some(Self::ArrowDown),
                0x53 => return Some(Self::Delete),
                0x5B => return Some(Self::LeftWin),
                0x5C => return Some(Self::RightWin),
                _ => {}
            }
        } else {
            match scan {
                0x01 => return Some(Self::Escape),
                0x02 => return Some(Self::K1),
                0x03 => return Some(Self::K2),
                0x04 => return Some(Self::K3),
                0x05 => return Some(Self::K4),
                0x06 => return Some(Self::K5),
                0x07 => return Some(Self::K6),
                0x08 => return Some(Self::K7),
                0x09 => return Some(Self::K8),
                0x0A => return Some(Self::K9),
                0x0B => return Some(Self::K0),
                0x0C => return Some(Self::Minus),
                0x0D => return Some(Self::Equal),
                0x0E => return Some(Self::Backspace),
                0x0F => return Some(Self::Tab),
                0x10 => return Some(Self::Q),
                0x11 => return Some(Self::W),
                0x12 => return Some(Self::E),
                0x13 => return Some(Self::R),
                0x14 => return Some(Self::T),
                0x15 => return Some(Self::Y),
                0x16 => return Some(Self::U),
                0x17 => return Some(Self::I),
                0x18 => return Some(Self::O),
                0x19 => return Some(Self::P),
                0x1A => return Some(Self::LeftBracket),
                0x1B => return Some(Self::RightBracket),
                0x1C => return Some(Self::Enter),
                0x1D => return Some(Self::LeftControl),
                0x1E => return Some(Self::A),
                0x1F => return Some(Self::S),
                0x20 => return Some(Self::D),
                0x21 => return Some(Self::F),
                0x22 => return Some(Self::G),
                0x23 => return Some(Self::H),
                0x24 => return Some(Self::J),
                0x25 => return Some(Self::K),
                0x26 => return Some(Self::L),
                0x27 => return Some(Self::Semicolon),
                0x28 => return Some(Self::Quote),
                0x29 => return Some(Self::Grave),
                0x2A => return Some(Self::LeftShift),
                0x2B => return Some(Self::Backslash),
                0x2C => return Some(Self::Z),
                0x2D => return Some(Self::X),
                0x2E => return Some(Self::C),
                0x2F => return Some(Self::V),
                0x30 => return Some(Self::B),
                0x31 => return Some(Self::N),
                0x32 => return Some(Self::M),
                0x33 => return Some(Self::Comma),
                0x34 => return Some(Self::Period),
                0x35 => return Some(Self::Slash),
                0x36 => return Some(Self::RightShift),
                0x38 => return Some(Self::LeftAlt),
                0x39 => return Some(Self::Space),
                0x3A => return Some(Self::CapsLock),
                0x3B => return Some(Self::F1),
                0x3C => return Some(Self::F2),
                0x3D => return Some(Self::F3),
                0x3E => return Some(Self::F4),
                0x3F => return Some(Self::F5),
                0x40 => return Some(Self::F6),
                0x41 => return Some(Self::F7),
                0x42 => return Some(Self::F8),
                0x43 => return Some(Self::F9),
                0x44 => return Some(Self::F10),
                0x57 => return Some(Self::F11),
                0x58 => return Some(Self::F12),
                0x47 => return Some(Self::K7),
                0x48 => return Some(Self::K8),
                0x49 => return Some(Self::K9),
                0x4B => return Some(Self::K4),
                0x4C => return Some(Self::K5),
                0x4D => return Some(Self::K6),
                0x4F => return Some(Self::K1),
                0x50 => return Some(Self::K2),
                0x51 => return Some(Self::K3),
                0x52 => return Some(Self::K0),
                0x53 => return Some(Self::Period),
                _ => {}
            }
        }

        // Virtual key fallback
        match vk {
            0x41..=0x5A => {
                const LETTERS: [PhysicalKey; 26] = [
                    PhysicalKey::A,
                    PhysicalKey::B,
                    PhysicalKey::C,
                    PhysicalKey::D,
                    PhysicalKey::E,
                    PhysicalKey::F,
                    PhysicalKey::G,
                    PhysicalKey::H,
                    PhysicalKey::I,
                    PhysicalKey::J,
                    PhysicalKey::K,
                    PhysicalKey::L,
                    PhysicalKey::M,
                    PhysicalKey::N,
                    PhysicalKey::O,
                    PhysicalKey::P,
                    PhysicalKey::Q,
                    PhysicalKey::R,
                    PhysicalKey::S,
                    PhysicalKey::T,
                    PhysicalKey::U,
                    PhysicalKey::V,
                    PhysicalKey::W,
                    PhysicalKey::X,
                    PhysicalKey::Y,
                    PhysicalKey::Z,
                ];
                Some(LETTERS[(vk - 0x41) as usize])
            }
            0x20 => Some(Self::Space),
            0x0D => Some(Self::Enter),
            0x08 => Some(Self::Backspace),
            0x2E => Some(Self::Delete),
            0x1B => Some(Self::Escape),
            0x26 => Some(Self::ArrowUp),
            0x28 => Some(Self::ArrowDown),
            0x25 => Some(Self::ArrowLeft),
            0x27 => Some(Self::ArrowRight),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct KeycapSpec {
    pub key: PhysicalKey,
    pub row: u8,
    /// Normalized left edge in `[0.0, 1.0)` on the 15-unit keyboard width.
    pub u_x: f32,
    /// Normalized width in `(0.0, 1.0]`.
    pub u_w: f32,
    pub accent: bool,
}

impl KeycapSpec {
    /// Center in keyboard-local normalized `(u, v)` coordinates (`[0, 1]^2`, `u` left->right, `v` top->bottom).
    pub fn normalized_center(&self) -> (f32, f32) {
        (self.u_x + self.u_w * 0.5, (self.row as f32 + 0.5) / 5.0)
    }

    /// Maps `(u, v)` onto the 360x320 desk canvas, rotated 180 degrees to face the cat.
    pub fn canvas_point_on_desk(u: f32, v: f32) -> (f32, f32) {
        let su = 1.0 - u;
        let sv = 1.0 - v;
        let tl = (109.0f32, 242.0f32);
        let tr = (281.0f32, 242.0f32);
        let bl = (103.0f32, 287.0f32);
        let br = (287.0f32, 287.0f32);
        let top_x = tl.0 + (tr.0 - tl.0) * su;
        let top_y = tl.1 + (tr.1 - tl.1) * su;
        let bot_x = bl.0 + (br.0 - bl.0) * su;
        let bot_y = bl.1 + (br.1 - bl.1) * su;
        (top_x + (bot_x - top_x) * sv, top_y + (bot_y - top_y) * sv)
    }

    pub fn desk_center(&self) -> (f32, f32) {
        let (u, v) = self.normalized_center();
        Self::canvas_point_on_desk(u, v)
    }
}

pub fn keyboard_layout() -> &'static [KeycapSpec] {
    use std::sync::OnceLock;
    static LAYOUT: OnceLock<Vec<KeycapSpec>> = OnceLock::new();
    LAYOUT.get_or_init(|| {
        use PhysicalKey::*;
        let rows: [&[(PhysicalKey, f32, bool)]; 5] = [
            &[
                (Escape, 1.0, true),
                (K1, 1.0, false),
                (K2, 1.0, false),
                (K3, 1.0, false),
                (K4, 1.0, false),
                (K5, 1.0, false),
                (K6, 1.0, false),
                (K7, 1.0, false),
                (K8, 1.0, false),
                (K9, 1.0, false),
                (K0, 1.0, false),
                (Minus, 1.0, false),
                (Equal, 1.0, false),
                (Backspace, 2.0, false),
            ],
            &[
                (Tab, 1.5, false),
                (Q, 1.0, false),
                (W, 1.0, false),
                (E, 1.0, false),
                (R, 1.0, false),
                (T, 1.0, false),
                (Y, 1.0, false),
                (U, 1.0, false),
                (I, 1.0, false),
                (O, 1.0, false),
                (P, 1.0, false),
                (LeftBracket, 1.0, false),
                (RightBracket, 1.0, false),
                (Backslash, 1.5, false),
            ],
            &[
                (CapsLock, 1.75, false),
                (A, 1.0, false),
                (S, 1.0, false),
                (D, 1.0, false),
                (F, 1.0, false),
                (G, 1.0, false),
                (H, 1.0, false),
                (J, 1.0, false),
                (K, 1.0, false),
                (L, 1.0, false),
                (Semicolon, 1.0, false),
                (Quote, 1.0, false),
                (Enter, 2.25, true),
            ],
            &[
                (LeftShift, 2.25, false),
                (Z, 1.0, false),
                (X, 1.0, false),
                (C, 1.0, false),
                (V, 1.0, false),
                (B, 1.0, false),
                (N, 1.0, false),
                (M, 1.0, false),
                (Comma, 1.0, false),
                (Period, 1.0, false),
                (Slash, 1.0, false),
                (RightShift, 1.75, false),
                (ArrowUp, 1.0, false),
            ],
            &[
                (LeftControl, 1.25, false),
                (LeftAlt, 1.25, false),
                (LeftWin, 1.25, false),
                (Space, 6.25, false),
                (RightWin, 1.0, false),
                (RightAlt, 1.0, false),
                (ArrowLeft, 1.0, false),
                (ArrowDown, 1.0, false),
                (ArrowRight, 1.0, false),
            ],
        ];

        let total = 15.0f32;
        let mut out = Vec::with_capacity(62);
        for (r, row) in rows.iter().enumerate() {
            let mut x = 0.0f32;
            for &(key, w, accent) in *row {
                out.push(KeycapSpec {
                    key,
                    row: r as u8,
                    u_x: x / total,
                    u_w: w / total,
                    accent,
                });
                x += w;
            }
        }
        out
    })
}

pub fn find_keycap(key: PhysicalKey) -> Option<&'static KeycapSpec> {
    let vk = key.visual_key();
    keyboard_layout().iter().find(|k| k.key == vk)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Copy)]
pub enum InputEvent {
    KeyDown {
        scan: u16,
        vk: u16,
        extended: bool,
    },
    KeyUp {
        scan: u16,
        vk: u16,
        extended: bool,
    },
    MouseMove {
        dx: f32,
        dy: f32,
    },
    MouseButton {
        btn: MouseButton,
        down: bool,
    },
    Wheel,
}

#[derive(Debug, Clone)]
pub struct KeyPopup {
    pub label: &'static str,
    pub x: f32,
    pub y: f32,
    pub age: f32,
}

#[derive(Debug, Default)]
pub struct KeyboardState {
    pub pressed_visual: HashSet<PhysicalKey>,
    pub last_pressed: Option<PhysicalKey>,
    pub popups: Vec<KeyPopup>,
    pub mouse_left_down: bool,
    pub mouse_right_down: bool,
    pub total_keystrokes: u64,
    /// Accumulated mouse delta since last tick.
    pub pending_mouse_dx: f32,
    pub pending_mouse_dy: f32,
    /// True if a key press or mouse click happened since last tick (calls cat back).
    pub wake_action: bool,
    /// True if any input (including mouse move) happened since last tick (resets desk idle timer).
    pub any_activity: bool,
}

impl KeyboardState {
    pub fn push_event(&mut self, ev: InputEvent) {
        self.any_activity = true;
        match ev {
            InputEvent::KeyDown { scan, vk, extended } => {
                self.wake_action = true;
                if let Some(pk) = PhysicalKey::from_windows_raw(scan, extended, vk) {
                    let vis = pk.visual_key();
                    let is_new_press = self.pressed_visual.insert(vis);
                    if is_new_press {
                        self.total_keystrokes += 1;
                        self.last_pressed = Some(pk);
                        let (kx, ky) = find_keycap(pk)
                            .map(|c| c.desk_center())
                            .unwrap_or((195.0, 265.0));
                        // Avoid overflowing popups during fast typing.
                        if self.popups.len() >= 6 {
                            self.popups.remove(0);
                        }
                        self.popups.push(KeyPopup {
                            label: pk.label(),
                            x: kx,
                            y: ky - 8.0,
                            age: 0.0,
                        });
                    }
                } else {
                    self.total_keystrokes += 1;
                }
            }
            InputEvent::KeyUp { scan, vk, extended } => {
                if let Some(pk) = PhysicalKey::from_windows_raw(scan, extended, vk) {
                    self.pressed_visual.remove(&pk.visual_key());
                }
            }
            InputEvent::MouseMove { dx, dy } => {
                self.pending_mouse_dx += dx;
                self.pending_mouse_dy += dy;
            }
            InputEvent::MouseButton { btn, down } => {
                if down {
                    self.wake_action = true;
                }
                match btn {
                    MouseButton::Left => self.mouse_left_down = down,
                    MouseButton::Right => self.mouse_right_down = down,
                    MouseButton::Middle => {}
                }
            }
            InputEvent::Wheel => {
                self.wake_action = true;
            }
        }
    }

    pub fn advance_popups(&mut self, dt: f32) {
        for p in &mut self.popups {
            p.age += dt;
        }
        self.popups.retain(|p| p.age < 0.65);
    }

    /// Extracts a snapshot for `CatBrain::tick` and clears per-tick deltas/flags.
    pub fn take_snapshot(&mut self) -> InputSnapshot {
        let mut active_keys: Vec<(f32, f32)> = self
            .pressed_visual
            .iter()
            .filter_map(|k| find_keycap(*k).map(|c| c.desk_center()))
            .collect();
        active_keys.sort_by(|a, b| a.0.total_cmp(&b.0));

        let snap = InputSnapshot {
            pressed_count: self.pressed_visual.len(),
            last_key_pos: self
                .last_pressed
                .and_then(find_keycap)
                .map(|c| c.desk_center()),
            active_key_positions: active_keys,
            mouse_dx: self.pending_mouse_dx,
            mouse_dy: self.pending_mouse_dy,
            mouse_left_down: self.mouse_left_down,
            mouse_right_down: self.mouse_right_down,
            wake_action: self.wake_action,
            any_activity: self.any_activity,
        };
        self.pending_mouse_dx = 0.0;
        self.pending_mouse_dy = 0.0;
        self.wake_action = false;
        self.any_activity = false;
        snap
    }
}

#[derive(Debug, Clone, Default)]
pub struct InputSnapshot {
    pub pressed_count: usize,
    pub last_key_pos: Option<(f32, f32)>,
    pub active_key_positions: Vec<(f32, f32)>,
    pub mouse_dx: f32,
    pub mouse_dy: f32,
    pub mouse_left_down: bool,
    pub mouse_right_down: bool,
    pub wake_action: bool,
    pub any_activity: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_in_layout_is_unique() {
        let mut seen = HashSet::new();
        for cap in keyboard_layout() {
            assert!(
                seen.insert(cap.key),
                "duplicate key in layout: {:?}",
                cap.key
            );
        }
        assert_eq!(keyboard_layout().len(), 63);
    }

    #[test]
    fn row_widths_sum_to_fifteen() {
        let mut row_sums = [0.0f32; 5];
        for cap in keyboard_layout() {
            row_sums[cap.row as usize] += cap.u_w * 15.0;
        }
        for (i, sum) in row_sums.iter().enumerate() {
            assert!((sum - 15.0).abs() < 1e-4, "row {i} width sum was {sum}");
        }
    }
}
