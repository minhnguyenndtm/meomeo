use meomeo_core::SkinId;
use tiny_skia::Color;

#[derive(Debug, Clone, Copy)]
pub struct SkinPalette {
    pub fur_main: Color,
    pub fur_highlight: Color,
    pub fur_shade: Color,
    pub belly: Color,
    pub muzzle: Color,
    pub outline: Color,
    pub ear_inner: Color,
    pub nose: Color,
    pub blush: Color,
    pub iris: Color,
    pub iris_highlight: Color,
    pub pupil: Color,
    pub paw_pad: Color,
    pub stripe: Option<Color>,
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba8(r, g, b, a)
}

pub fn palette_for(skin: SkinId) -> SkinPalette {
    match skin {
        SkinId::Black => SkinPalette {
            fur_main: rgba(42, 44, 54, 255),
            fur_highlight: rgba(66, 70, 86, 255),
            fur_shade: rgba(24, 25, 32, 255),
            belly: rgba(56, 59, 72, 255),
            muzzle: rgba(52, 55, 68, 255),
            outline: rgba(15, 16, 20, 255),
            ear_inner: rgba(232, 148, 162, 255),
            nose: rgba(240, 142, 158, 255),
            blush: rgba(245, 130, 150, 95),
            iris: rgba(242, 194, 72, 255),
            iris_highlight: rgba(255, 232, 140, 255),
            pupil: rgba(16, 16, 22, 255),
            paw_pad: rgba(230, 146, 162, 255),
            stripe: None,
        },
        SkinId::Orange => SkinPalette {
            fur_main: rgba(242, 156, 78, 255),
            fur_highlight: rgba(252, 186, 114, 255),
            fur_shade: rgba(208, 120, 52, 255),
            belly: rgba(252, 238, 218, 255),
            muzzle: rgba(252, 236, 214, 255),
            outline: rgba(88, 46, 24, 255),
            ear_inner: rgba(246, 164, 168, 255),
            nose: rgba(238, 126, 138, 255),
            blush: rgba(244, 118, 130, 100),
            iris: rgba(108, 186, 98, 255),
            iris_highlight: rgba(178, 232, 154, 255),
            pupil: rgba(24, 20, 20, 255),
            paw_pad: rgba(242, 156, 166, 255),
            stripe: Some(rgba(202, 108, 42, 210)),
        },
        SkinId::White => SkinPalette {
            fur_main: rgba(246, 244, 248, 255),
            fur_highlight: rgba(255, 255, 255, 255),
            fur_shade: rgba(214, 212, 224, 255),
            belly: rgba(255, 253, 255, 255),
            muzzle: rgba(255, 252, 255, 255),
            outline: rgba(74, 72, 86, 255),
            ear_inner: rgba(248, 174, 188, 255),
            nose: rgba(244, 148, 168, 255),
            blush: rgba(250, 150, 170, 110),
            iris: rgba(104, 178, 240, 255),
            iris_highlight: rgba(178, 224, 255, 255),
            pupil: rgba(24, 26, 36, 255),
            paw_pad: rgba(248, 172, 186, 255),
            stripe: None,
        },
        SkinId::Grey => SkinPalette {
            fur_main: rgba(144, 150, 164, 255),
            fur_highlight: rgba(176, 182, 196, 255),
            fur_shade: rgba(108, 114, 128, 255),
            belly: rgba(226, 229, 236, 255),
            muzzle: rgba(224, 227, 234, 255),
            outline: rgba(44, 48, 58, 255),
            ear_inner: rgba(232, 158, 172, 255),
            nose: rgba(212, 128, 142, 255),
            blush: rgba(240, 134, 154, 95),
            iris: rgba(124, 198, 132, 255),
            iris_highlight: rgba(184, 236, 176, 255),
            pupil: rgba(22, 24, 30, 255),
            paw_pad: rgba(226, 154, 168, 255),
            stripe: Some(rgba(82, 88, 102, 210)),
        },
    }
}
