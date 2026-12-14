//! The Mirai icon and wordmark, in the style chosen in Settings > Appearance.
//!
//! Retain upstream's serialized logo-style names for existing settings, but always draw Mirai
//! assets, never the original project's trademarked mark or wordmark.

use egui::{Rect, Ui, Vec2, vec2};
use serde::{Deserialize, Serialize};

use crate::theme::Tokens;

/// How the Mirai logo is drawn in the header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogoStyle {
    /// The whole wordmark in the theme's accent.
    AccentWordmark,
    /// The Mirai icon alone.
    Mark,
    /// The Mirai icon alone, accented.
    AccentMark,
    /// The Mirai icon on an accent tile.
    Tile,
    /// The wordmark with an accent behind the icon.
    AccentA,
    /// The wordmark as supplied: the original icon and theme-colored letters.
    #[default]
    #[serde(other)]
    Wordmark,
}

impl LogoStyle {
    pub const ALL: [Self; 6] = [Self::Wordmark, Self::AccentA, Self::AccentWordmark, Self::Mark, Self::AccentMark, Self::Tile];

    pub fn label(self) -> &'static str {
        match self {
            Self::Wordmark => tl!("Wordmark"),
            Self::AccentA => tl!("Wordmark with accent tile"),
            Self::AccentWordmark => tl!("Accent wordmark"),
            Self::Mark => tl!("App icon"),
            Self::AccentMark => tl!("Accent app icon"),
            Self::Tile => tl!("App icon on accent"),
        }
    }

    fn has_letters(self) -> bool {
        matches!(self, Self::Wordmark | Self::AccentA | Self::AccentWordmark)
    }
}

/// The room each style takes. Compact headers show the icon without the letters.
pub(crate) const MARK: f32 = 28.0;
const WORDMARK_W: f32 = 72.0;

pub(crate) fn size(style: LogoStyle, compact: bool) -> Vec2 {
    if style.has_letters() && !compact { vec2(WORDMARK_W, MARK) } else { Vec2::splat(MARK) }
}

/// Paints `style` into `rect`, which is [`size`] for the same `style` and `compact`.
pub(crate) fn paint(ui: &Ui, style: LogoStyle, compact: bool, rect: Rect, t: &Tokens) {
    let letters = style.has_letters() && !compact;
    let scale = rect.height() / MARK;
    let mut icon_rect =
        if letters { Rect::from_center_size(egui::pos2(rect.left() + 11.0 * scale, rect.center().y), Vec2::splat(20.0 * scale)) } else { rect };
    if matches!(style, LogoStyle::AccentA | LogoStyle::Tile) {
        ui.painter().rect_filled(icon_rect, (icon_rect.width() * 0.21).round(), t.accent);
        icon_rect = Rect::from_center_size(icon_rect.center(), icon_rect.size() * 0.80);
    }
    let icon = egui::Image::new(crate::icons::app_mark()).alt_text("Mirai");
    let icon = if style == LogoStyle::AccentMark { icon.tint(t.accent) } else { icon };
    icon.paint_at(ui, icon_rect);
    if letters {
        let color = if style == LogoStyle::AccentWordmark { t.accent_ink } else { t.ink_strong };
        ui.painter().text(
            egui::pos2(rect.left() + 28.0 * scale, rect.center().y),
            egui::Align2::LEFT_CENTER,
            "Mirai",
            egui::FontId::new(16.0 * scale, crate::theme::display()),
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_narrow_header_draws_every_style_as_a_square_no_wider_than_the_wordmark() {
        let wordmark = size(LogoStyle::Wordmark, false);
        for style in LogoStyle::ALL {
            let narrow = size(style, true);
            assert!((narrow.x - narrow.y).abs() < f32::EPSILON && narrow.x < wordmark.x, "{style:?}");
            assert!(size(style, false).x <= wordmark.x, "{style:?}");
        }
    }
}
