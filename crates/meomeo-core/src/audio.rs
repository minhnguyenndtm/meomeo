#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum AudioSourceKind {
    #[default]
    Unknown = 0,
    PeakMeter = 1,
    SmtcMedia = 2,
}

impl AudioSourceKind {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::PeakMeter,
            2 => Self::SmtcMedia,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AudioTelemetry {
    pub is_active: bool,
    pub peak_level: f32,
    pub source_kind: AudioSourceKind,
}
