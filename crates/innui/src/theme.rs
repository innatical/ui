use gpui::{App, WindowAppearance};

use crate::color::Color;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accent {
    pub color: Color,
    pub soft: Color,
    pub dark: Color,
    pub light: Color,
}

impl Accent {
    pub const INNDIGO: Self = Self::of(0x1e6feb, 0x6aa8ff, 0x020a1b, 0xf4f8ff);
    pub const EMBER: Self = Self::of(0xe8641f, 0xffb36b, 0x140804, 0xfff7f1);
    pub const MOSS: Self = Self::of(0x1f9a5c, 0x7fd9a4, 0x03110a, 0xf2fbf5);
    pub const PLUM: Self = Self::of(0x8b4ef0, 0xd0a6ff, 0x0f0619, 0xfaf5ff);
    pub const GRAPHITE: Self = Self::of(0x6b7486, 0xd6dbe3, 0x0b0c0f, 0xf6f7f9);

    pub fn from_color(color: Color) -> Self {
        let (l, c, h) = color.oklch();
        let c = c.min(0.24);
        Self {
            color: Color::from_oklch(l.clamp(0.5, 0.68), c, h),
            soft: Color::from_oklch((l + 0.17).clamp(0.74, 0.88), c * 0.62, h),
            dark: Color::from_oklch(0.15, (c * 0.2).min(0.042), h),
            light: Color::from_oklch(0.978, (c * 0.06).min(0.014), h),
        }
    }

    const fn of(color: u32, soft: u32, dark: u32, light: u32) -> Self {
        Self {
            color: Color::hex(color),
            soft: Color::hex(soft),
            dark: Color::hex(dark),
            light: Color::hex(light),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub accent: Accent,
    pub dark: bool,
    pub foreground: Color,
    pub mist: Color,
    pub surface: Color,
    pub frost: Color,
    pub panel: Color,
    pub sheet: Color,
    pub background: Color,
    pub raised: Color,
    pub line: Color,
    pub card_surface: Color,
    pub card: Color,
    pub card_hover: Color,
    /// A wash over things with no fill of their own.
    pub hover: Color,
    pub field: Color,
    pub border: Color,
    /// The thin edge around app icons and the home screen's widgets.
    pub outline: Color,
    pub destructive: Color,
    pub series_2: Color,
    pub primary: Color,
    pub wall: Color,
    pub chip_foreground: Color,
    pub chip_muted: Color,
}

impl Theme {
    pub fn new(accent: Accent, dark: bool) -> Self {
        let foreground = if dark {
            Color::WHITE
        } else {
            Color::hex(0x020a1b)
        };
        let base = if dark { accent.dark } else { accent.light };
        let (_, chroma, hue) = accent.color.oklch();
        let mist = if dark {
            Color::from_oklch(0.77, (chroma * 0.16).min(0.035), hue)
        } else {
            Color::from_oklch(0.48, (chroma * 0.3).min(0.06), hue)
        };
        let surface = if dark {
            accent.color.mix_oklch(6.0, accent.dark)
        } else {
            Color::WHITE
        }
        .alpha(0.6);
        Self {
            accent,
            dark,
            foreground,
            mist,
            surface,
            frost: if dark {
                accent.color.mix_oklch(9.0, accent.dark).alpha(0.8)
            } else {
                Color::WHITE.alpha(0.86)
            },
            panel: if dark {
                accent.color.mix_oklch(9.0, accent.dark)
            } else {
                Color::WHITE
            },
            sheet: if dark {
                accent.color.mix_oklch(14.0, accent.dark)
            } else {
                accent.color.mix_oklch(5.0, Color::WHITE)
            },
            background: base,
            raised: accent.color.mix_oklch(if dark { 22.0 } else { 10.0 }, base),
            line: accent.color.mix_oklch(if dark { 30.0 } else { 18.0 }, base),
            outline: if dark { foreground.alpha(0.12) } else { accent.color.alpha(0.1) },
            card_surface: if dark {
                accent.color.mix_oklch(8.0, accent.dark)
            } else {
                Color::WHITE
            },
            card: if dark {
                accent.color.mix_oklch(20.0, accent.dark)
            } else {
                accent.color.alpha(0.07)
            },
            card_hover: if dark {
                accent.color.mix_oklch(28.0, accent.dark)
            } else {
                accent.color.alpha(0.13)
            },
            hover: if dark { accent.soft.alpha(0.1) } else { accent.color.alpha(0.08) },
            border: foreground.alpha(if dark { 0.14 } else { 0.12 }),
            field: if dark { accent.soft.alpha(0.1) } else { accent.color.alpha(0.07) },
            destructive: Color::hex(0xef4444),
            series_2: if dark {
                Color::hex(0xe76624)
            } else {
                Color::hex(0xe05d1a)
            },
            primary: accent.color,
            wall: if dark { accent.dark } else { accent.soft },
            chip_foreground: if dark { foreground } else { accent.dark },
            chip_muted: if dark { mist } else { accent.dark.alpha(0.9) },
        }
    }
}

impl Accent {
    pub fn named(name: &str) -> Self {
        match name {
            "ember" => Self::EMBER,
            "moss" => Self::MOSS,
            "plum" => Self::PLUM,
            "graphite" => Self::GRAPHITE,
            _ => Color::parse(name).map_or(Self::INNDIGO, Self::from_color),
        }
    }
}

impl gpui::Global for Theme {}

impl Theme {
    /// Sets the light or dark theme to match the system, keeping the accent.
    pub fn follow(appearance: WindowAppearance, cx: &mut App) {
        let dark = matches!(appearance, WindowAppearance::Dark | WindowAppearance::VibrantDark);
        let accent = cx.try_global::<Self>().map_or(Accent::INNDIGO, |t| t.accent);
        if cx.try_global::<Self>().is_none_or(|t| t.dark != dark) {
            cx.set_global(Self::new(accent, dark));
        }
    }
}
