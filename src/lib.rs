//! Proustite for MinkaDE's AntiWebUI apps: the palette's tokens, generated
//! from `Proustite.qml` at build time, and what every app draws with them,
//! so no app keeps a copy. App-specific tokens (bar metrics, chart palettes)
//! stay in each app's `theme.rs`, as they stay in each QML app's facade.

use anti_webui::prelude::*;
use anti_webui_md3e::{ColorScheme, set_color_scheme};

include!(concat!(env!("OUT_DIR"), "/tokens.rs"));

pub fn color(hex: u32) -> Color {
    Color::from_rgb(hex)
}

pub fn color_alpha(hex: u32, alpha: f32) -> Color {
    Color::from_rgb(hex).with_alpha(alpha.clamp(0.0, 1.0))
}

/// What text selected in a field is marked with.
pub fn selection_bg() -> Color {
    color_alpha(RED_DIM, 0.5)
}

/// The thumb of a scroller.
pub fn scrollbar_fg() -> Color {
    color_alpha(TEXT_FAINT, 0.6)
}

/// Proustite's tokens in Material's color roles: what the md3e components
/// draw with. The roles Proustite has no token for (the error ones and the
/// scrim) are the ones Material grows from Proustite's red.
///
/// Red, and no purple, marks what is chosen (Sophie's pick, 28/11/2026).
/// What is on or active is RED: a switch's track (`primary`, with a GROUND
/// knob), a slider's fill and handle, a focused field's outline. What is
/// chosen is filled RED with GROUND on it (5.02:1): a chip, a list item and
/// the indicator of a drawer, navigation bar or rail (`selected_container`),
/// a menu's chosen item (`tertiary_container`), a checked tonal toggle
/// (`secondary`). What is not chosen, and the tracks, are LINE
/// (`secondary_container`, `outline_variant`). An unchosen tonal toggle keeps
/// a TEXT label (12.31:1 on LINE): muted, it read worse (her call, 28/11).
///
/// Her pick does not name the focus ring: it is TEXT (`focus_indicator`),
/// so it still shows on a RED item (3.22:1). Material draws a checked
/// outlined toggle in `inverse_surface` (TEXT), so a choice is a tonal
/// toggle. A vibrant menu is all `tertiary_container`, RED, with its chosen
/// item in `tertiary` (WARN_AMBER).
pub fn scheme() -> ColorScheme {
    ColorScheme {
        primary: color(RED),
        on_primary: color(GROUND),
        primary_container: color(RED_DIM),
        on_primary_container: color(TEXT),
        secondary: color(RED),
        on_secondary: color(GROUND),
        secondary_container: color(LINE),
        on_secondary_container: color(TEXT),
        tertiary: color(WARN_AMBER),
        on_tertiary: color(GROUND),
        tertiary_container: color(RED),
        on_tertiary_container: color(GROUND),
        selected_container: color(RED),
        on_selected_container: color(GROUND),
        focus_indicator: color(TEXT),
        surface: color(GROUND),
        surface_dim: color(GROUND),
        surface_bright: color(LINE),
        surface_variant: color(SURFACE_RAISED),
        on_surface: color(TEXT),
        on_surface_variant: color(TEXT_MUTED),
        inverse_surface: color(TEXT),
        inverse_on_surface: color(GROUND),
        inverse_primary: color(RED_DIM),
        surface_container_lowest: color(GROUND),
        surface_container_low: color(SURFACE),
        surface_container: color(SURFACE),
        surface_container_high: color(SURFACE_RAISED),
        surface_container_highest: color(LINE),
        outline: color(TEXT_FAINT),
        outline_variant: color(LINE),
        ..ColorScheme::from_seed(color(RED), true)
    }
}

/// Proustite for the toolkit's own widgets (text fields, tray menus,
/// scrollers), which default to a light theme. As in `scheme`, what is lit
/// or focused is RED: a menu's lit row (`accent`, with GROUND `on_accent`
/// text) and a focused field's border; the focus ring is TEXT. A picked
/// row of a list, table or select is RED_DIM, as its label stays TEXT
/// (7.08:1; TEXT on RED is 3.22:1). A pressed primary button goes lighter, as
/// `pressed` (LINE) is lighter than `hover`: RED mixed 30% towards TEXT
/// keeps its GROUND label at 5.70:1, where RED_DIM would leave it at 2.28:1.
/// A toolkit `link` and accent badge take `accent_text` too, so they are
/// RED where MinkaSyu's own links stay purple.
pub fn widget_theme() -> Theme {
    Theme {
        page: color(GROUND),
        surface: color(SURFACE),
        surface_muted: color(SURFACE),
        overlay: color(SURFACE_RAISED),
        hover: color(SURFACE_RAISED),
        pressed: color(LINE),
        selected: color(RED_DIM),
        text: color(TEXT),
        text_muted: color(TEXT_MUTED),
        text_disabled: color(TEXT_FAINT),
        on_accent: color(GROUND),
        border: color(LINE),
        border_strong: color(TEXT_FAINT),
        accent: color(RED),
        accent_hover: color(RED),
        accent_pressed: color(RED).mix(color(TEXT), 0.3),
        accent_text: color(RED),
        accent_muted: color(GAUGE_DIM),
        warning: color(WARN_AMBER),
        success: color(OK_GREEN),
        danger: color(RED),
        tooltip: color(SURFACE_RAISED),
        on_tooltip: color(TEXT),
        focus_ring: color_alpha(TEXT, 0.7),
        field_focus_ring: color_alpha(RED, 0.35),
        scrollbar: scrollbar_fg(),
        text_selection: selection_bg(),
        ..Theme::dark()
    }
}

/// Both widget sets in Proustite: the md3e components take the scheme, the
/// toolkit's own widgets the theme. Call before the first view.
pub fn install() {
    set_color_scheme(scheme());
    set_theme(widget_theme());
}

pub fn ui_text(source: impl IntoTextSource, size: f32, hex: u32) -> Text {
    text(source)
        .font_family(FONT_FAMILY)
        .text_size(size)
        .text_color(color(hex))
}

pub fn mono_text(source: impl IntoTextSource, size: f32, hex: u32) -> Text {
    text(source)
        .font_family(MONO_FAMILY)
        .text_size(size)
        .text_color(color(hex))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG 2's contrast ratio of two opaque colours.
    fn contrast(a: Color, b: Color) -> f32 {
        let luminance = |c: Color| {
            let l = |v: f32| {
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * l(c.r) + 0.7152 * l(c.g) + 0.0722 * l(c.b)
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn what_is_chosen_lit_or_pressed_keeps_its_text_readable() {
        let c = scheme();
        let t = widget_theme();
        let pairs = [
            (
                "chip, list item, indicator",
                c.on_selected_container,
                c.selected_container,
            ),
            (
                "menu's chosen item",
                c.on_tertiary_container,
                c.tertiary_container,
            ),
            ("checked tonal toggle", c.on_secondary, c.secondary),
            (
                "unchosen tonal toggle, tonal button",
                c.on_secondary_container,
                c.secondary_container,
            ),
            ("filled button, switch knob", c.on_primary, c.primary),
            ("lit menu row", t.on_accent, t.accent),
            ("hovered primary button", t.on_accent, t.accent_hover),
            ("pressed primary button", t.on_accent, t.accent_pressed),
            ("picked row", t.text, t.selected),
        ];
        for (part, text, fill) in pairs {
            let ratio = contrast(text, fill);
            assert!(ratio >= 4.5, "{part}: {ratio:.2}");
        }
        assert!((contrast(t.on_accent, t.accent_pressed) - 5.70).abs() < 0.01);
    }

    /// Red marks what is chosen; purple stays for what only informs.
    #[test]
    fn nothing_chosen_lit_or_focused_is_purple() {
        let c = scheme();
        let t = widget_theme();
        let rgb = |c: Color| c.with_alpha(1.0).snapped();
        let purple = [rgb(color(PURPLE)), rgb(color(PURPLE_DIM))];
        let parts = [
            c.secondary,
            c.secondary_container,
            c.tertiary_container,
            c.selected_container,
            c.on_selected_container,
            c.focus_indicator,
            t.selected,
            t.accent,
            t.accent_hover,
            t.accent_pressed,
            t.accent_text,
            t.focus_ring,
            t.field_focus_ring,
        ];
        for (i, part) in parts.into_iter().enumerate() {
            assert!(!purple.contains(&rgb(part)), "{i}");
        }
    }
}
