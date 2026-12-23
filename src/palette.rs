//! The colour themes of View → Theme (devlog 237).

use egui::{Color32, Visuals};
use egui_commonmark_extended::TableStyle;

/// One theme. Light and dark mode each remember their own, so Ctrl+D and the
/// system's setting switch between the two the reader chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Palette {
    Light,
    WarmPaper,
    LowContrastLight,
    Dark,
    LowContrastDark,
}

impl Palette {
    pub(crate) const ALL: [Self; 5] = [
        Self::Light,
        Self::WarmPaper,
        Self::LowContrastLight,
        Self::Dark,
        Self::LowContrastDark,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::WarmPaper => "Warm Paper",
            Self::LowContrastLight => "Low Contrast Light",
            Self::Dark => "Dark",
            Self::LowContrastDark => "Low Contrast Dark",
        }
    }

    /// The name in the saved state, kept as text so that a version without
    /// this theme can still read the rest of the state.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::WarmPaper => "warm-paper",
            Self::LowContrastLight => "low-contrast-light",
            Self::Dark => "dark",
            Self::LowContrastDark => "low-contrast-dark",
        }
    }

    pub(crate) fn is_dark(self) -> bool {
        matches!(self, Self::Dark | Self::LowContrastDark)
    }

    /// The saved theme for light or dark mode; the plain one when there is
    /// none, or one this version does not know.
    pub(crate) fn restored(id: Option<&str>, dark: bool) -> Self {
        Self::ALL
            .into_iter()
            .find(|palette| Some(palette.id()) == id && palette.is_dark() == dark)
            .unwrap_or(if dark { Self::Dark } else { Self::Light })
    }

    /// The colours of the document's tables (devlog 238). `header_text` is the
    /// theme's accent: headings have it too (devlog 239).
    pub(crate) fn table_style(self) -> TableStyle {
        let (row, stripe, header_text) = match self {
            Self::Light => (0xF0F0F0, 0xE6E6E6, 0x2F5D8A),
            Self::WarmPaper => (0xEBE1C9, 0xE2D6B9, 0x8A4B1F),
            Self::LowContrastLight => (0xE3DFD6, 0xD9D3C6, 0x82502A),
            Self::Dark => (0x2A2C31, 0x33363D, 0x8FB8DE),
            Self::LowContrastDark => (0x272624, 0x32302C, 0xC9A066),
        };
        TableStyle {
            row: hex(row),
            stripe: hex(stripe),
            header_text: hex(header_text),
        }
    }

    pub(crate) fn visuals(self) -> Visuals {
        match self {
            Self::Light => {
                let mut v = Visuals::light();
                v.panel_fill = hex(0xF8F8F8);
                v.window_fill = hex(0xF8F8F8);
                v.extreme_bg_color = hex(0xF0F0F0);
                v.override_text_color = Some(hex(0x333333));
                v
            }
            Self::WarmPaper => Paper {
                background: 0xF2EAD6,
                text: 0x2E2A22,
                field: 0xF9F4E7,
                stripe: 0xECE2CB,
                shade: 0xE5DAC0,
                deep_shade: 0xD6C8A6,
                border: 0xCBBD9C,
                selection: 0xE2C088,
                weak_alpha: 0.75,
            }
            .visuals(),
            Self::LowContrastLight => Paper {
                background: 0xEAE7E0,
                text: 0x55524C,
                field: 0xF1EFE9,
                stripe: 0xE3DFD6,
                shade: 0xDEDAD0,
                deep_shade: 0xCFC9BB,
                border: 0xC4BFB3,
                selection: 0xE6D2AC,
                // The text is close to the background already.
                weak_alpha: 0.86,
            }
            .visuals(),
            // Grey on charcoal rather than white on black, which glares.
            Self::Dark => Night {
                background: 0x222428,
                text: 0xC4C7CC,
                strong: 0xDCDEE2,
                field: 0x2B2D32,
                code: 0x41444C,
                border: 0x44474D,
            }
            .visuals(),
            Self::LowContrastDark => {
                let text = 0xC9C4BB;
                let mut v = Night {
                    background: 0x1E1E1E,
                    text,
                    strong: text,
                    field: 0x282725,
                    code: 0x413D38,
                    border: 0x45423D,
                }
                .visuals();
                v.hyperlink_color = hex(0x748FFC);
                v.selection.bg_fill = hex(0x4F4635);
                v.selection.stroke.color = hex(text);
                v
            }
        }
    }
}

fn hex(rgb: u32) -> Color32 {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

/// A tinted light theme: a background and a text colour, and shades between
/// the two for everything else.
struct Paper {
    background: u32,
    text: u32,
    field: u32,
    stripe: u32,
    shade: u32,
    deep_shade: u32,
    border: u32,
    selection: u32,
    weak_alpha: f32,
}

impl Paper {
    fn visuals(self) -> Visuals {
        let (background, text) = (hex(self.background), hex(self.text));
        let border = hex(self.border);

        let mut v = Visuals::light();
        v.panel_fill = background;
        v.window_fill = background;
        v.extreme_bg_color = hex(self.field);
        v.faint_bg_color = hex(self.stripe);
        // Darker than a table's stripes, so code shows in its rows too.
        v.code_bg_color = hex(self.deep_shade);
        v.override_text_color = Some(text);
        v.weak_text_alpha = self.weak_alpha;
        // egui's light blue is hard to read on a tinted page.
        v.hyperlink_color = hex(0x3B5BDB);
        v.selection.bg_fill = hex(self.selection);
        v.selection.stroke.color = text;
        v.window_stroke.color = border;

        let widgets = &mut v.widgets;
        widgets.noninteractive.bg_fill = background;
        widgets.noninteractive.weak_bg_fill = background;
        widgets.noninteractive.bg_stroke.color = border;
        widgets.open.bg_stroke.color = border;
        for (widget, fill) in [
            (&mut widgets.inactive, hex(self.shade)),
            (&mut widgets.hovered, hex(self.deep_shade)),
            (&mut widgets.open, hex(self.deep_shade)),
            (&mut widgets.active, border),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.fg_stroke.color = text;
        }
        widgets.active.bg_stroke.color = text;
        v
    }
}

/// A dark theme. Headings and bold text take egui's strong colour, the active
/// widget's stroke, which is pure white unless it is set here.
struct Night {
    background: u32,
    text: u32,
    strong: u32,
    field: u32,
    code: u32,
    border: u32,
}

impl Night {
    fn visuals(self) -> Visuals {
        let (strong, border) = (hex(self.strong), hex(self.border));

        let mut v = Visuals::dark();
        v.panel_fill = hex(self.background);
        v.window_fill = hex(self.background);
        v.extreme_bg_color = hex(self.field);
        v.code_bg_color = hex(self.code);
        v.override_text_color = Some(hex(self.text));
        // egui's 0.6 would leave quotes and hints too faint.
        v.weak_text_alpha = 0.7;
        v.window_stroke.color = border;
        v.widgets.noninteractive.bg_stroke.color = border;
        v.widgets.open.bg_stroke.color = border;
        v.widgets.hovered.fg_stroke.color = strong;
        v.widgets.active.fg_stroke.color = strong;
        v.widgets.active.bg_stroke.color = strong;
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG 2 contrast ratio of two opaque colours.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let luminance = |c: Color32| {
            let c = egui::Rgba::from(c);
            0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b()
        };
        let (a, b) = (luminance(a) + 0.05, luminance(b) + 0.05);
        a.max(b) / a.min(b)
    }

    /// WCAG AA (4.5) on every background. The plain light theme is older than
    /// this rule: its links are egui's light blue.
    #[test]
    fn themes_are_readable() {
        for palette in Palette::ALL {
            let v = palette.visuals();
            assert_eq!(v.dark_mode, palette.is_dark(), "{palette:?}");
            if palette == Palette::Light {
                continue;
            }
            for background in [v.panel_fill, v.window_fill, v.extreme_bg_color] {
                for (name, text) in [
                    ("body", v.text_color()),
                    ("strong", v.strong_text_color()),
                    ("weak", background.blend(v.weak_text_color())),
                    ("link", v.hyperlink_color),
                ] {
                    let ratio = contrast(text, background);
                    assert!(
                        ratio >= 4.5,
                        "{palette:?}: {name} text on {background:?}: {ratio}"
                    );
                }
            }
            let table = palette.table_style();
            for (text, background) in [
                (v.text_color(), v.code_bg_color),
                (v.text_color(), table.row),
                (v.text_color(), table.stripe),
                (table.header_text, table.row),
                // Headings have the same colour, on the page.
                (table.header_text, v.panel_fill),
                (v.selection.stroke.color, v.selection.bg_fill),
            ] {
                let ratio = contrast(text, background);
                assert!(
                    ratio >= 4.5,
                    "{palette:?}: {text:?} on {background:?}: {ratio}"
                );
            }
        }
    }

    #[test]
    fn dark_theme_does_not_glare() {
        let v = Palette::Dark.visuals();
        // White on near-black was 18:1.
        assert!(contrast(v.strong_text_color(), v.panel_fill) < 13.0);
        assert!(
            contrast(v.strong_text_color(), v.panel_fill) > contrast(v.text_color(), v.panel_fill),
            "headings and bold text stand out from the body"
        );
    }

    #[test]
    fn ported_themes_have_storyapps_colours() {
        for (palette, background, text) in [
            (Palette::WarmPaper, 0xF2EAD6, 0x2E2A22),
            (Palette::LowContrastLight, 0xEAE7E0, 0x55524C),
            (Palette::LowContrastDark, 0x1E1E1E, 0xC9C4BB),
        ] {
            let v = palette.visuals();
            assert_eq!(v.panel_fill, hex(background), "{palette:?}");
            assert_eq!(v.text_color(), hex(text), "{palette:?}");
            assert_eq!(v.strong_text_color(), hex(text), "{palette:?}");
        }
    }

    #[test]
    fn saved_themes_are_restored_for_their_own_mode() {
        for palette in Palette::ALL {
            let dark = palette.is_dark();
            assert_eq!(Palette::restored(Some(palette.id()), dark), palette);
            let other = Palette::restored(Some(palette.id()), !dark);
            assert_ne!(other.is_dark(), dark);
        }
        assert_eq!(Palette::restored(None, false), Palette::Light);
        assert_eq!(Palette::restored(None, true), Palette::Dark);
        assert_eq!(Palette::restored(Some("newer"), true), Palette::Dark);
    }
}
