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
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    NumLock,
    Numpad0,
    Numpad1,
    Numpad2,
    Numpad3,
    Numpad4,
    Numpad5,
    Numpad6,
    Numpad7,
    Numpad8,
    Numpad9,
    NumpadDecimal,
    NumpadAdd,
    NumpadSubtract,
    NumpadMultiply,
    NumpadDivide,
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
            Self::Insert => "INS",
            Self::Home => "HOME",
            Self::End => "END",
            Self::PageUp => "PGUP",
            Self::PageDown => "PGDN",
            Self::NumLock => "NUM",
            Self::Numpad0 => "NP0",
            Self::Numpad1 => "NP1",
            Self::Numpad2 => "NP2",
            Self::Numpad3 => "NP3",
            Self::Numpad4 => "NP4",
            Self::Numpad5 => "NP5",
            Self::Numpad6 => "NP6",
            Self::Numpad7 => "NP7",
            Self::Numpad8 => "NP8",
            Self::Numpad9 => "NP9",
            Self::NumpadDecimal => "NP.",
            Self::NumpadAdd => "NP+",
            Self::NumpadSubtract => "NP-",
            Self::NumpadMultiply => "MUL",
            Self::NumpadDivide => "NP/",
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
            Self::LeftShift | Self::RightShift => "SHIFT",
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
            Self::LeftControl | Self::RightControl => "CTRL",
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

    pub fn is_modifier(self) -> bool {
        matches!(
            self,
            Self::LeftControl
                | Self::RightControl
                | Self::LeftAlt
                | Self::RightAlt
                | Self::LeftShift
                | Self::RightShift
                | Self::LeftWin
                | Self::RightWin
        )
    }

    /// Maps extra keys onto one of the 61 physical keycaps drawn on the mini keyboard.
    pub fn visual_key(self) -> PhysicalKey {
        match self {
            Self::Grave => Self::Escape,
            Self::Delete | Self::Insert => Self::Backspace,
            Self::Home | Self::PageUp => Self::Equal,
            Self::End
            | Self::PageDown
            | Self::NumLock
            | Self::Numpad0
            | Self::Numpad1
            | Self::Numpad2
            | Self::Numpad3
            | Self::Numpad4
            | Self::Numpad5
            | Self::Numpad6
            | Self::Numpad7
            | Self::Numpad8
            | Self::Numpad9
            | Self::NumpadDecimal
            | Self::NumpadAdd
            | Self::NumpadSubtract
            | Self::NumpadMultiply
            | Self::NumpadDivide => Self::Enter,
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

    /// Screen-aligned paw zone for Desk mode typing.
    ///
    /// Left half keys map to the viewer-left paw (`LeftOuter` / `LeftInner`),
    /// right half keys (including navigation cluster and Numpad) map to the
    /// viewer-right paw (`RightInner` / `RightOuter`), and `Space` maps to `Center`.
    pub fn paw_zone(self) -> PawZone {
        match self {
            Self::Escape
            | Self::Grave
            | Self::F1
            | Self::F2
            | Self::F3
            | Self::K1
            | Self::K2
            | Self::Tab
            | Self::Q
            | Self::W
            | Self::CapsLock
            | Self::A
            | Self::S
            | Self::LeftShift
            | Self::Z
            | Self::X
            | Self::LeftControl
            | Self::LeftWin
            | Self::LeftAlt => PawZone::LeftOuter,

            Self::F4
            | Self::F5
            | Self::F6
            | Self::K3
            | Self::K4
            | Self::K5
            | Self::E
            | Self::R
            | Self::T
            | Self::D
            | Self::F
            | Self::G
            | Self::C
            | Self::V
            | Self::B => PawZone::LeftInner,

            Self::F7
            | Self::F8
            | Self::F9
            | Self::K6
            | Self::K7
            | Self::K8
            | Self::Y
            | Self::U
            | Self::I
            | Self::H
            | Self::J
            | Self::K
            | Self::N
            | Self::M
            | Self::Comma => PawZone::RightInner,

            Self::F10
            | Self::F11
            | Self::F12
            | Self::K9
            | Self::K0
            | Self::Minus
            | Self::Equal
            | Self::Backspace
            | Self::O
            | Self::P
            | Self::LeftBracket
            | Self::RightBracket
            | Self::Backslash
            | Self::L
            | Self::Semicolon
            | Self::Quote
            | Self::Enter
            | Self::Period
            | Self::Slash
            | Self::RightShift
            | Self::RightAlt
            | Self::RightWin
            | Self::RightControl
            | Self::Insert
            | Self::Delete
            | Self::Home
            | Self::End
            | Self::PageUp
            | Self::PageDown
            | Self::ArrowUp
            | Self::ArrowDown
            | Self::ArrowLeft
            | Self::ArrowRight
            | Self::NumLock
            | Self::Numpad0
            | Self::Numpad1
            | Self::Numpad2
            | Self::Numpad3
            | Self::Numpad4
            | Self::Numpad5
            | Self::Numpad6
            | Self::Numpad7
            | Self::Numpad8
            | Self::Numpad9
            | Self::NumpadDecimal
            | Self::NumpadAdd
            | Self::NumpadSubtract
            | Self::NumpadMultiply
            | Self::NumpadDivide => PawZone::RightOuter,

            Self::Space => PawZone::Center,
        }
    }

    /// Maps Windows Raw Input hardware scancode (+ E0 flag) and VK fallback to `PhysicalKey`.
    pub fn from_windows_raw(scan: u16, extended: bool, vk: u16) -> Option<Self> {
        if extended {
            match scan {
                0x1C => return Some(Self::Enter),
                0x1D | 0x5D => return Some(Self::RightControl),
                0x35 => return Some(Self::NumpadDivide),
                0x36 => return Some(Self::RightShift),
                0x38 => return Some(Self::RightAlt),
                0x47 => return Some(Self::Home),
                0x48 => return Some(Self::ArrowUp),
                0x49 => return Some(Self::PageUp),
                0x4B => return Some(Self::ArrowLeft),
                0x4D => return Some(Self::ArrowRight),
                0x4F => return Some(Self::End),
                0x50 => return Some(Self::ArrowDown),
                0x51 => return Some(Self::PageDown),
                0x52 => return Some(Self::Insert),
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
                0x37 => return Some(Self::NumpadMultiply),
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
                0x45 => return Some(Self::NumLock),
                0x47 => return Some(Self::Numpad7),
                0x48 => return Some(Self::Numpad8),
                0x49 => return Some(Self::Numpad9),
                0x4A => return Some(Self::NumpadSubtract),
                0x4B => return Some(Self::Numpad4),
                0x4C => return Some(Self::Numpad5),
                0x4D => return Some(Self::Numpad6),
                0x4E => return Some(Self::NumpadAdd),
                0x4F => return Some(Self::Numpad1),
                0x50 => return Some(Self::Numpad2),
                0x51 => return Some(Self::Numpad3),
                0x52 => return Some(Self::Numpad0),
                0x53 => return Some(Self::NumpadDecimal),
                0x57 => return Some(Self::F11),
                0x58 => return Some(Self::F12),
                _ => {}
            }
        }

        // Virtual key fallback
        match vk {
            0x30..=0x39 => {
                const DIGITS: [PhysicalKey; 10] = [
                    PhysicalKey::K0,
                    PhysicalKey::K1,
                    PhysicalKey::K2,
                    PhysicalKey::K3,
                    PhysicalKey::K4,
                    PhysicalKey::K5,
                    PhysicalKey::K6,
                    PhysicalKey::K7,
                    PhysicalKey::K8,
                    PhysicalKey::K9,
                ];
                Some(DIGITS[(vk - 0x30) as usize])
            }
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
            0x60..=0x69 => {
                const NUMPAD_DIGITS: [PhysicalKey; 10] = [
                    PhysicalKey::Numpad0,
                    PhysicalKey::Numpad1,
                    PhysicalKey::Numpad2,
                    PhysicalKey::Numpad3,
                    PhysicalKey::Numpad4,
                    PhysicalKey::Numpad5,
                    PhysicalKey::Numpad6,
                    PhysicalKey::Numpad7,
                    PhysicalKey::Numpad8,
                    PhysicalKey::Numpad9,
                ];
                Some(NUMPAD_DIGITS[(vk - 0x60) as usize])
            }
            0x70..=0x7B => {
                const F_KEYS: [PhysicalKey; 12] = [
                    PhysicalKey::F1,
                    PhysicalKey::F2,
                    PhysicalKey::F3,
                    PhysicalKey::F4,
                    PhysicalKey::F5,
                    PhysicalKey::F6,
                    PhysicalKey::F7,
                    PhysicalKey::F8,
                    PhysicalKey::F9,
                    PhysicalKey::F10,
                    PhysicalKey::F11,
                    PhysicalKey::F12,
                ];
                Some(F_KEYS[(vk - 0x70) as usize])
            }
            0x08 => Some(Self::Backspace),
            0x09 => Some(Self::Tab),
            0x0D => Some(Self::Enter),
            0x10 => Some(if scan == 0x36 {
                Self::RightShift
            } else {
                Self::LeftShift
            }),
            0x11 => Some(if extended {
                Self::RightControl
            } else {
                Self::LeftControl
            }),
            0x12 => Some(if extended {
                Self::RightAlt
            } else {
                Self::LeftAlt
            }),
            0x14 => Some(Self::CapsLock),
            0x1B => Some(Self::Escape),
            0x20 => Some(Self::Space),
            0x21 => Some(Self::PageUp),
            0x22 => Some(Self::PageDown),
            0x23 => Some(Self::End),
            0x24 => Some(Self::Home),
            0x25 => Some(Self::ArrowLeft),
            0x26 => Some(Self::ArrowUp),
            0x27 => Some(Self::ArrowRight),
            0x28 => Some(Self::ArrowDown),
            0x2D => Some(Self::Insert),
            0x2E => Some(Self::Delete),
            0x5B => Some(Self::LeftWin),
            0x5C => Some(Self::RightWin),
            0x6A => Some(Self::NumpadMultiply),
            0x6B => Some(Self::NumpadAdd),
            0x6D => Some(Self::NumpadSubtract),
            0x6E => Some(Self::NumpadDecimal),
            0x6F => Some(Self::NumpadDivide),
            0x90 => Some(Self::NumLock),
            0xA0 => Some(Self::LeftShift),
            0xA1 => Some(Self::RightShift),
            0xA2 => Some(Self::LeftControl),
            0xA3 => Some(Self::RightControl),
            0xA4 => Some(Self::LeftAlt),
            0xA5 => Some(Self::RightAlt),
            0xBA => Some(Self::Semicolon),
            0xBB => Some(Self::Equal),
            0xBC => Some(Self::Comma),
            0xBD => Some(Self::Minus),
            0xBE => Some(Self::Period),
            0xBF => Some(Self::Slash),
            0xC0 => Some(Self::Grave),
            0xDB => Some(Self::LeftBracket),
            0xDC => Some(Self::Backslash),
            0xDD => Some(Self::RightBracket),
            0xDE => Some(Self::Quote),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PawDepth {
    Outer,
    Inner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PawZone {
    LeftOuter,
    LeftInner,
    RightInner,
    RightOuter,
    Center,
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
    KeyDown { scan: u16, vk: u16, extended: bool },
    KeyUp { scan: u16, vk: u16, extended: bool },
    MouseMove { dx: f32, dy: f32 },
    MouseButton { btn: MouseButton, down: bool },
    Wheel,
}

pub const MODIFIER_STUCK_TIMEOUT_SECS: f32 = 2.5;

#[derive(Debug, Clone)]
pub struct KeyPopup {
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub age: f32,
    pub is_modifier_only: bool,
}

#[derive(Debug, Clone)]
pub struct KpmTracker {
    buckets: [u16; 60],
    current_bucket: usize,
    accum_s: f32,
}

impl Default for KpmTracker {
    fn default() -> Self {
        Self {
            buckets: [0; 60],
            current_bucket: 0,
            accum_s: 0.0,
        }
    }
}

impl KpmTracker {
    pub fn record_keystroke(&mut self) {
        self.buckets[self.current_bucket] = self.buckets[self.current_bucket].saturating_add(1);
    }

    pub fn advance(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.accum_s += dt;
        if self.accum_s >= 60.0 {
            self.buckets = [0; 60];
            self.accum_s %= 1.0;
            return;
        }
        while self.accum_s >= 1.0 {
            self.accum_s -= 1.0;
            self.current_bucket = (self.current_bucket + 1) % 60;
            self.buckets[self.current_bucket] = 0;
        }
    }

    pub fn current_kpm(&self) -> u32 {
        self.buckets.iter().map(|&c| c as u32).sum()
    }
}

#[derive(Debug, Default)]
pub struct KeyboardState {
    pub pressed_physical: HashSet<PhysicalKey>,
    pub pressed_visual: HashSet<PhysicalKey>,
    pressed_unmapped: HashSet<(u16, bool)>,
    modifier_idle_ages: Vec<(PhysicalKey, f32)>,
    pub last_pressed: Option<PhysicalKey>,
    pub popups: Vec<KeyPopup>,
    pub mouse_left_down: bool,
    pub mouse_right_down: bool,
    pub total_keystrokes: u64,
    pub kpm: KpmTracker,
    /// Accumulated mouse delta since last tick.
    pub pending_mouse_dx: f32,
    pub pending_mouse_dy: f32,
    /// True if a key press or mouse click happened since last tick (calls cat back).
    pub wake_action: bool,
    /// True if any input (including mouse move) happened since last tick (resets desk idle timer).
    pub any_activity: bool,
    pending_keystroke: bool,
    pending_paw_strokes: Vec<PawZone>,
    last_left_key: Option<PhysicalKey>,
    last_right_key: Option<PhysicalKey>,
}

impl KeyboardState {
    pub fn has_any_modifier_pressed(&self) -> bool {
        !self.modifier_idle_ages.is_empty()
    }

    pub fn is_key_pressed(&self, pk: PhysicalKey) -> bool {
        self.pressed_physical.contains(&pk)
    }

    pub fn refresh_modifier(&mut self, pk: PhysicalKey) {
        if pk.is_modifier() && self.pressed_physical.contains(&pk) {
            self.refresh_modifier_age(pk);
        }
    }

    pub fn release_key(&mut self, pk: PhysicalKey) {
        self.pressed_physical.remove(&pk);
        self.modifier_idle_ages.retain(|(m, _)| *m != pk);
        let vis = pk.visual_key();
        if !self
            .pressed_physical
            .iter()
            .any(|other| other.visual_key() == vis)
        {
            self.pressed_visual.remove(&vis);
        }
    }

    fn refresh_modifier_age(&mut self, pk: PhysicalKey) {
        if let Some((_, age)) = self.modifier_idle_ages.iter_mut().find(|(m, _)| *m == pk) {
            *age = 0.0;
        } else {
            self.modifier_idle_ages.push((pk, 0.0));
        }
    }

    fn refresh_all_modifier_ages(&mut self) {
        for (_, age) in &mut self.modifier_idle_ages {
            *age = 0.0;
        }
    }

    fn active_modifier_prefix(&self) -> Vec<&'static str> {
        let mut parts = Vec::with_capacity(4);
        if self.pressed_physical.contains(&PhysicalKey::LeftControl)
            || self.pressed_physical.contains(&PhysicalKey::RightControl)
        {
            parts.push("CTRL");
        }
        if self.pressed_physical.contains(&PhysicalKey::LeftAlt)
            || self.pressed_physical.contains(&PhysicalKey::RightAlt)
        {
            parts.push("ALT");
        }
        if self.pressed_physical.contains(&PhysicalKey::LeftShift)
            || self.pressed_physical.contains(&PhysicalKey::RightShift)
        {
            parts.push("SHIFT");
        }
        if self.pressed_physical.contains(&PhysicalKey::LeftWin)
            || self.pressed_physical.contains(&PhysicalKey::RightWin)
        {
            parts.push("WIN");
        }
        parts
    }

    fn push_popup(&mut self, popup: KeyPopup) {
        // Avoid overflowing popups during fast typing.
        if self.popups.len() >= 6 {
            self.popups.remove(0);
        }
        self.popups.push(popup);
    }

    pub fn push_event(&mut self, ev: InputEvent) {
        self.any_activity = true;
        match ev {
            InputEvent::KeyDown { scan, vk, extended } => {
                self.wake_action = true;
                if let Some(pk) = PhysicalKey::from_windows_raw(scan, extended, vk) {
                    let is_new_press = self.pressed_physical.insert(pk);
                    self.pressed_visual.insert(pk.visual_key());
                    if pk.is_modifier() {
                        self.refresh_modifier_age(pk);
                    }
                    if !is_new_press {
                        return;
                    }
                    self.total_keystrokes += 1;
                    self.kpm.record_keystroke();
                    self.pending_keystroke = true;
                    self.last_pressed = Some(pk);
                    let zone = pk.paw_zone();
                    self.pending_paw_strokes.push(zone);
                    match zone {
                        PawZone::LeftOuter | PawZone::LeftInner => self.last_left_key = Some(pk),
                        PawZone::RightInner | PawZone::RightOuter => {
                            self.last_right_key = Some(pk);
                        }
                        PawZone::Center => {}
                    }
                    let (kx, ky) = find_keycap(pk)
                        .map(|c| c.desk_center())
                        .unwrap_or((195.0, 265.0));

                    if pk.is_modifier() {
                        let label = self.active_modifier_prefix().join("+");
                        if let Some(last) = self.popups.last_mut() {
                            if last.is_modifier_only && last.age < 0.45 {
                                last.label = label;
                                last.x = kx;
                                last.y = ky - 8.0;
                                last.age = 0.0;
                                return;
                            }
                        }
                        self.push_popup(KeyPopup {
                            label,
                            x: kx,
                            y: ky - 8.0,
                            age: 0.0,
                            is_modifier_only: true,
                        });
                    } else {
                        let mut parts = self.active_modifier_prefix();
                        if !parts.is_empty() {
                            self.refresh_all_modifier_ages();
                            parts.push(pk.label());
                            let label = parts.join("+");
                            if let Some(last) = self.popups.last_mut() {
                                if last.is_modifier_only && last.age < 0.55 {
                                    last.label = label;
                                    last.x = kx;
                                    last.y = ky - 8.0;
                                    last.age = 0.0;
                                    last.is_modifier_only = false;
                                    return;
                                }
                            }
                            self.push_popup(KeyPopup {
                                label,
                                x: kx,
                                y: ky - 8.0,
                                age: 0.0,
                                is_modifier_only: false,
                            });
                        } else {
                            self.push_popup(KeyPopup {
                                label: pk.label().to_string(),
                                x: kx,
                                y: ky - 8.0,
                                age: 0.0,
                                is_modifier_only: false,
                            });
                        }
                    }
                } else {
                    if self.pressed_unmapped.len() >= 32 {
                        self.pressed_unmapped.clear();
                    }
                    if !self.pressed_unmapped.insert((scan, extended)) {
                        return;
                    }
                    self.total_keystrokes += 1;
                    self.kpm.record_keystroke();
                    self.pending_keystroke = true;
                    self.pending_paw_strokes.push(PawZone::Center);
                }
            }
            InputEvent::KeyUp { scan, vk, extended } => {
                if let Some(pk) = PhysicalKey::from_windows_raw(scan, extended, vk) {
                    self.release_key(pk);
                } else {
                    self.pressed_unmapped.remove(&(scan, extended));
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
        self.kpm.advance(dt);
        for p in &mut self.popups {
            p.age += dt;
        }
        self.popups.retain(|p| p.age < 0.65);

        let mut expired = Vec::new();
        for (pk, age) in &mut self.modifier_idle_ages {
            *age += dt;
            if *age >= MODIFIER_STUCK_TIMEOUT_SECS {
                expired.push(*pk);
            }
        }
        for pk in expired {
            self.release_key(pk);
        }
    }

    fn held_left_paw_depth(&self) -> Option<PawDepth> {
        if let Some(pk) = self.last_left_key {
            if self.pressed_physical.contains(&pk) {
                match pk.paw_zone() {
                    PawZone::LeftOuter => return Some(PawDepth::Outer),
                    PawZone::LeftInner => return Some(PawDepth::Inner),
                    _ => {}
                }
            }
        }
        let mut saw_outer = false;
        for &pk in &self.pressed_physical {
            match pk.paw_zone() {
                PawZone::LeftInner => return Some(PawDepth::Inner),
                PawZone::LeftOuter => saw_outer = true,
                _ => {}
            }
        }
        saw_outer.then_some(PawDepth::Outer)
    }

    fn held_right_paw_depth(&self) -> Option<PawDepth> {
        if let Some(pk) = self.last_right_key {
            if self.pressed_physical.contains(&pk) {
                match pk.paw_zone() {
                    PawZone::RightOuter => return Some(PawDepth::Outer),
                    PawZone::RightInner => return Some(PawDepth::Inner),
                    _ => {}
                }
            }
        }
        let mut saw_outer = false;
        for &pk in &self.pressed_physical {
            match pk.paw_zone() {
                PawZone::RightInner => return Some(PawDepth::Inner),
                PawZone::RightOuter => saw_outer = true,
                _ => {}
            }
        }
        saw_outer.then_some(PawDepth::Outer)
    }

    /// Extracts a snapshot for `CatBrain::tick` and clears per-tick deltas/flags.
    pub fn take_snapshot(&mut self) -> InputSnapshot {
        let snap = InputSnapshot {
            pressed_count: self.pressed_visual.len(),
            last_key_pos: self
                .last_pressed
                .and_then(find_keycap)
                .map(|c| c.desk_center()),
            paw_strokes: std::mem::take(&mut self.pending_paw_strokes),
            held_left_paw: self.held_left_paw_depth(),
            held_right_paw: self.held_right_paw_depth(),
            space_held: self.pressed_physical.contains(&PhysicalKey::Space),
            mouse_dx: self.pending_mouse_dx,
            mouse_dy: self.pending_mouse_dy,
            mouse_left_down: self.mouse_left_down,
            mouse_right_down: self.mouse_right_down,
            wake_action: self.wake_action,
            any_activity: self.any_activity,
            kpm: self.kpm.current_kpm(),
            had_keystroke: self.pending_keystroke,
        };
        self.pending_mouse_dx = 0.0;
        self.pending_mouse_dy = 0.0;
        self.wake_action = false;
        self.any_activity = false;
        self.pending_keystroke = false;
        snap
    }
}

#[derive(Debug, Clone, Default)]
pub struct InputSnapshot {
    pub pressed_count: usize,
    pub last_key_pos: Option<(f32, f32)>,
    pub paw_strokes: Vec<PawZone>,
    pub held_left_paw: Option<PawDepth>,
    pub held_right_paw: Option<PawDepth>,
    pub space_held: bool,
    pub mouse_dx: f32,
    pub mouse_dy: f32,
    pub mouse_left_down: bool,
    pub mouse_right_down: bool,
    pub wake_action: bool,
    pub any_activity: bool,
    pub kpm: u32,
    pub had_keystroke: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PettingOutput {
    pub intensity: f32,
    pub heart_trigger: bool,
    pub chime_trigger: bool,
    pub active: bool,
}

#[derive(Debug, Clone)]
pub struct PettingDetector {
    stroke_distance_px: f32,
    petted_timer_s: f32,
    intensity: crate::math::Spring,
    heart_cooldown_s: f32,
    chime_cooldown_s: f32,
}

impl Default for PettingDetector {
    fn default() -> Self {
        Self::new()
    }
}

impl PettingDetector {
    pub const fn new() -> Self {
        Self {
            stroke_distance_px: 0.0,
            petted_timer_s: 0.0,
            intensity: crate::math::Spring::new(0.0),
            heart_cooldown_s: 0.0,
            chime_cooldown_s: 0.0,
        }
    }

    pub fn update(
        &mut self,
        dt: f32,
        in_hitbox: bool,
        dx: f32,
        dy: f32,
        enabled: bool,
    ) -> PettingOutput {
        let dt = dt.clamp(0.001, 0.1);
        self.petted_timer_s = (self.petted_timer_s - dt).max(0.0);
        self.heart_cooldown_s = (self.heart_cooldown_s - dt).max(0.0);
        self.chime_cooldown_s = (self.chime_cooldown_s - dt).max(0.0);

        if !enabled {
            self.stroke_distance_px = 0.0;
            self.petted_timer_s = 0.0;
        } else if in_hitbox {
            let dist = (dx * dx + dy * dy).sqrt();
            let speed = dist / dt;
            if (60.0..=1400.0).contains(&speed) {
                self.stroke_distance_px += dist;
                if self.stroke_distance_px >= 140.0 {
                    self.petted_timer_s = 1.6;
                    self.stroke_distance_px = self.stroke_distance_px.min(180.0);
                }
            } else if speed > 1400.0 {
                // Fast cursor shakes belong to Hunting, not gentle petting.
                self.stroke_distance_px = 0.0;
            } else {
                self.stroke_distance_px = (self.stroke_distance_px - dt * 120.0).max(0.0);
            }
        } else {
            self.stroke_distance_px = (self.stroke_distance_px - dt * 200.0).max(0.0);
        }

        let active = self.petted_timer_s > 0.0;
        let target = if active { 1.0 } else { 0.0 };
        let intensity = self.intensity.step(target, 12.0, dt).clamp(0.0, 1.0);
        let heart_trigger = if active && self.heart_cooldown_s <= 0.0 {
            self.heart_cooldown_s = 0.9;
            true
        } else {
            false
        };
        let chime_trigger = if active && self.chime_cooldown_s <= 0.0 {
            self.chime_cooldown_s = 3.5;
            true
        } else {
            false
        };

        PettingOutput {
            intensity,
            heart_trigger,
            chime_trigger,
            active,
        }
    }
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

    #[test]
    fn alt_tab_chord_replaces_modifier_popup_and_blocks_key_repeat() {
        let mut kb = KeyboardState::default();
        // LeftAlt down + key-repeat
        kb.push_event(InputEvent::KeyDown {
            scan: 0x38,
            vk: 0xA4,
            extended: false,
        });
        kb.push_event(InputEvent::KeyDown {
            scan: 0x38,
            vk: 0xA4,
            extended: false,
        });
        assert_eq!(kb.total_keystrokes, 1);
        assert_eq!(kb.popups.len(), 1);
        assert_eq!(kb.popups[0].label, "ALT");

        // Tab down + key-repeat while LeftAlt is held
        kb.push_event(InputEvent::KeyDown {
            scan: 0x0F,
            vk: 0x09,
            extended: false,
        });
        kb.push_event(InputEvent::KeyDown {
            scan: 0x0F,
            vk: 0x09,
            extended: false,
        });
        assert_eq!(kb.total_keystrokes, 2);
        assert_eq!(kb.popups.len(), 1);
        assert_eq!(kb.popups[0].label, "ALT+TAB");

        // Release both
        kb.push_event(InputEvent::KeyUp {
            scan: 0x0F,
            vk: 0x09,
            extended: false,
        });
        kb.push_event(InputEvent::KeyUp {
            scan: 0x38,
            vk: 0xA4,
            extended: false,
        });
        assert!(kb.pressed_physical.is_empty());
        assert!(kb.pressed_visual.is_empty());
        assert!(!kb.has_any_modifier_pressed());
    }

    #[test]
    fn multi_modifier_chords_format_canonically() {
        let mut kb = KeyboardState::default();
        // Ctrl + Shift + S
        kb.push_event(InputEvent::KeyDown {
            scan: 0x1D,
            vk: 0xA2,
            extended: false,
        });
        kb.push_event(InputEvent::KeyDown {
            scan: 0x2A,
            vk: 0xA0,
            extended: false,
        });
        kb.push_event(InputEvent::KeyDown {
            scan: 0x1F,
            vk: b'S' as u16,
            extended: false,
        });
        assert_eq!(kb.popups.len(), 1);
        assert_eq!(kb.popups[0].label, "CTRL+SHIFT+S");

        kb.push_event(InputEvent::KeyUp {
            scan: 0x1F,
            vk: b'S' as u16,
            extended: false,
        });
        kb.push_event(InputEvent::KeyUp {
            scan: 0x2A,
            vk: 0xA0,
            extended: false,
        });
        kb.push_event(InputEvent::KeyUp {
            scan: 0x1D,
            vk: 0xA2,
            extended: false,
        });

        // Win + D
        kb.push_event(InputEvent::KeyDown {
            scan: 0x5B,
            vk: 0x5B,
            extended: true,
        });
        kb.push_event(InputEvent::KeyDown {
            scan: 0x20,
            vk: b'D' as u16,
            extended: false,
        });
        assert_eq!(kb.popups.len(), 2);
        assert_eq!(kb.popups[1].label, "WIN+D");
    }

    #[test]
    fn stuck_modifier_auto_releases_after_timeout() {
        let mut kb = KeyboardState::default();
        kb.push_event(InputEvent::KeyDown {
            scan: 0x38,
            vk: 0xA4,
            extended: false,
        });
        assert!(kb.has_any_modifier_pressed());

        kb.advance_popups(MODIFIER_STUCK_TIMEOUT_SECS + 0.1);
        assert!(!kb.has_any_modifier_pressed());
        assert!(kb.pressed_physical.is_empty());

        kb.push_event(InputEvent::KeyDown {
            scan: 0x1E,
            vk: b'A' as u16,
            extended: false,
        });
        assert_eq!(kb.popups.len(), 1);
        assert_eq!(kb.popups[0].label, "A");
    }

    #[test]
    fn maps_tab_and_all_modifiers() {
        assert_eq!(
            PhysicalKey::from_windows_raw(0x0F, false, 0x09),
            Some(PhysicalKey::Tab)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0, false, 0x09),
            Some(PhysicalKey::Tab)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0x38, false, 0xA4),
            Some(PhysicalKey::LeftAlt)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0x38, true, 0xA5),
            Some(PhysicalKey::RightAlt)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0x1D, false, 0xA2),
            Some(PhysicalKey::LeftControl)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0x1D, true, 0xA3),
            Some(PhysicalKey::RightControl)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0x2A, false, 0xA0),
            Some(PhysicalKey::LeftShift)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0x36, false, 0xA1),
            Some(PhysicalKey::RightShift)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0x5B, true, 0x5B),
            Some(PhysicalKey::LeftWin)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0x5C, true, 0x5C),
            Some(PhysicalKey::RightWin)
        );
        // VK-only fallback
        assert_eq!(
            PhysicalKey::from_windows_raw(0, true, 0x12),
            Some(PhysicalKey::RightAlt)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0, false, 0x11),
            Some(PhysicalKey::LeftControl)
        );
    }

    #[test]
    fn refreshed_modifier_does_not_timeout_while_held() {
        let mut kb = KeyboardState::default();
        kb.push_event(InputEvent::KeyDown {
            scan: 0x38,
            vk: 0xA4,
            extended: false,
        });
        kb.advance_popups(2.0);
        kb.refresh_modifier(PhysicalKey::LeftAlt);
        kb.advance_popups(1.0);
        assert!(kb.is_key_pressed(PhysicalKey::LeftAlt));

        kb.push_event(InputEvent::KeyDown {
            scan: 0x0F,
            vk: 0x09,
            extended: false,
        });
        assert_eq!(kb.popups.last().map(|p| p.label.as_str()), Some("ALT+TAB"));
    }

    #[test]
    fn kpm_tracker_counts_and_decays_over_60_seconds() {
        let mut kpm = KpmTracker::default();
        for _ in 0..15 {
            kpm.record_keystroke();
        }
        assert_eq!(kpm.current_kpm(), 15);

        kpm.advance(30.0);
        for _ in 0..10 {
            kpm.record_keystroke();
        }
        assert_eq!(kpm.current_kpm(), 25);

        // Advance another 30s -> first 15 expire, 10 remain
        kpm.advance(30.0);
        assert_eq!(kpm.current_kpm(), 10);

        // Advance >= 60s -> all expire
        kpm.advance(60.0);
        assert_eq!(kpm.current_kpm(), 0);
    }

    #[test]
    fn kpm_ignores_key_repeat_held_events() {
        let mut kb = KeyboardState::default();
        for _ in 0..5 {
            kb.push_event(InputEvent::KeyDown {
                scan: 0x1E,
                vk: b'A' as u16,
                extended: false,
            });
        }
        assert_eq!(kb.total_keystrokes, 1);
        assert_eq!(kb.kpm.current_kpm(), 1);
    }

    #[test]
    fn petting_detector_distinguishes_gentle_strokes_from_idle_and_fast_shakes() {
        let mut det = PettingDetector::new();

        // Stationary cursor inside hitbox does not trigger petting.
        for _ in 0..30 {
            let out = det.update(0.016, true, 0.0, 0.0, true);
            assert!(!out.active);
            assert!(out.intensity < 0.01);
        }

        // Fast shake (~3000 px/s) yields to Hunting and does not trigger petting.
        for _ in 0..30 {
            let out = det.update(0.016, true, 48.0, 0.0, true);
            assert!(!out.active);
            assert!(out.intensity < 0.01);
        }

        // Gentle strokes (~500 px/s) inside hitbox trigger petting & decay once stopped.
        let mut saw_chime = false;
        let mut saw_heart = false;
        for _ in 0..30 {
            let out = det.update(0.016, true, 8.0, 0.0, true);
            saw_chime |= out.chime_trigger;
            saw_heart |= out.heart_trigger;
        }
        let peak = det.update(0.016, true, 8.0, 0.0, true);
        assert!(peak.active);
        assert!(peak.intensity > 0.35);
        assert!(saw_chime);
        assert!(saw_heart);

        // Stop moving and let timer + spring decay back to 0.
        for _ in 0..160 {
            det.update(0.016, true, 0.0, 0.0, true);
        }
        let calm = det.update(0.016, true, 0.0, 0.0, true);
        assert!(!calm.active);
        assert!(calm.intensity < 0.02);
    }

    #[test]
    fn screen_aligned_paw_zones_cover_left_right_and_center() {
        use PhysicalKey::*;

        for k in [
            Escape,
            Grave,
            F1,
            F2,
            F3,
            K1,
            K2,
            Tab,
            Q,
            W,
            CapsLock,
            A,
            S,
            LeftShift,
            Z,
            X,
            LeftControl,
            LeftWin,
            LeftAlt,
        ] {
            assert_eq!(k.paw_zone(), PawZone::LeftOuter, "{k:?}");
        }

        for k in [F4, F5, F6, K3, K4, K5, E, R, T, D, F, G, C, V, B] {
            assert_eq!(k.paw_zone(), PawZone::LeftInner, "{k:?}");
        }

        for k in [F7, F8, F9, K6, K7, K8, Y, U, I, H, J, K, N, M, Comma] {
            assert_eq!(k.paw_zone(), PawZone::RightInner, "{k:?}");
        }

        for k in [
            F10,
            F11,
            F12,
            K9,
            K0,
            Minus,
            Equal,
            Backspace,
            O,
            P,
            LeftBracket,
            RightBracket,
            Backslash,
            L,
            Semicolon,
            Quote,
            Enter,
            Period,
            Slash,
            RightShift,
            RightAlt,
            RightWin,
            RightControl,
            Insert,
            Delete,
            Home,
            End,
            PageUp,
            PageDown,
            ArrowUp,
            ArrowDown,
            ArrowLeft,
            ArrowRight,
            NumLock,
            Numpad0,
            Numpad1,
            Numpad2,
            Numpad3,
            Numpad4,
            Numpad5,
            Numpad6,
            Numpad7,
            Numpad8,
            Numpad9,
            NumpadDecimal,
            NumpadAdd,
            NumpadSubtract,
            NumpadMultiply,
            NumpadDivide,
        ] {
            assert_eq!(k.paw_zone(), PawZone::RightOuter, "{k:?}");
        }

        assert_eq!(Space.paw_zone(), PawZone::Center);
    }

    #[test]
    fn raw_input_distinguishes_numpad_and_navigation_from_left_top_row() {
        // Top-row 1..5 -> Left half
        assert_eq!(
            PhysicalKey::from_windows_raw(0x02, false, b'1' as u16).map(PhysicalKey::paw_zone),
            Some(PawZone::LeftOuter)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0x06, false, b'5' as u16).map(PhysicalKey::paw_zone),
            Some(PawZone::LeftInner)
        );

        // Numpad 1..5 (even with NumLock off VK fallback or NumLock on VK_NUMPAD1..5) -> RightOuter
        assert_eq!(
            PhysicalKey::from_windows_raw(0x4F, false, 0x61),
            Some(PhysicalKey::Numpad1)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0x4C, false, 0x65),
            Some(PhysicalKey::Numpad5)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0x4F, false, 0x23).map(PhysicalKey::paw_zone),
            Some(PawZone::RightOuter)
        );
        assert_eq!(
            PhysicalKey::from_windows_raw(0x4C, false, 0x0C).map(PhysicalKey::paw_zone),
            Some(PawZone::RightOuter)
        );

        // Extended navigation keys -> RightOuter
        for (scan, vk, expected) in [
            (0x52, 0x2D, PhysicalKey::Insert),
            (0x47, 0x24, PhysicalKey::Home),
            (0x4F, 0x23, PhysicalKey::End),
            (0x49, 0x21, PhysicalKey::PageUp),
            (0x51, 0x22, PhysicalKey::PageDown),
            (0x35, 0x6F, PhysicalKey::NumpadDivide),
        ] {
            let pk = PhysicalKey::from_windows_raw(scan, true, vk).expect("extended key");
            assert_eq!(pk, expected);
            assert_eq!(pk.paw_zone(), PawZone::RightOuter);
            assert!(find_keycap(pk).is_some());
        }
    }

    #[test]
    fn unmapped_held_key_repeat_does_not_inflate_kpm() {
        let mut kb = KeyboardState::default();
        // Media/unmapped scancode 0x7E
        assert_eq!(PhysicalKey::from_windows_raw(0x7E, false, 0xFF), None);
        for _ in 0..10 {
            kb.push_event(InputEvent::KeyDown {
                scan: 0x7E,
                vk: 0xFF,
                extended: false,
            });
        }
        assert_eq!(kb.total_keystrokes, 1);
        assert_eq!(kb.kpm.current_kpm(), 1);

        kb.push_event(InputEvent::KeyUp {
            scan: 0x7E,
            vk: 0xFF,
            extended: false,
        });
        kb.push_event(InputEvent::KeyDown {
            scan: 0x7E,
            vk: 0xFF,
            extended: false,
        });
        assert_eq!(kb.total_keystrokes, 2);
        assert_eq!(kb.kpm.current_kpm(), 2);
    }
}
