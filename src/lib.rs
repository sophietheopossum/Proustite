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
pub fn scheme() -> ColorScheme {
    ColorScheme {
        primary: color(RED),
        on_primary: color(GROUND),
        primary_container: color(RED_DIM),
        on_primary_container: color(TEXT),
        secondary: color(PURPLE),
        on_secondary: color(GROUND),
        secondary_container: color(PURPLE_DIM),
        on_secondary_container: color(TEXT),
        tertiary: color(WARN_AMBER),
        on_tertiary: color(GROUND),
        tertiary_container: color(GAUGE_DIM),
        on_tertiary_container: color(TEXT),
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
/// scrollers), which default to a light theme.
pub fn widget_theme() -> Theme {
    Theme {
        page: color(GROUND),
        surface: color(SURFACE),
        surface_muted: color(SURFACE),
        overlay: color(SURFACE_RAISED),
        hover: color(SURFACE_RAISED),
        pressed: color(LINE),
        selected: color(PURPLE_DIM),
        text: color(TEXT),
        text_muted: color(TEXT_MUTED),
        text_disabled: color(TEXT_FAINT),
        on_accent: color(TEXT),
        border: color(LINE),
        border_strong: color(TEXT_FAINT),
        accent: color(PURPLE_DIM),
        accent_hover: color(PURPLE),
        accent_pressed: color(PURPLE_DIM),
        accent_text: color(PURPLE),
        accent_muted: color(GAUGE_DIM),
        warning: color(WARN_AMBER),
        success: color(OK_GREEN),
        danger: color(RED),
        tooltip: color(SURFACE_RAISED),
        on_tooltip: color(TEXT),
        focus_ring: color_alpha(PURPLE, 0.7),
        field_focus_ring: color_alpha(PURPLE, 0.35),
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
