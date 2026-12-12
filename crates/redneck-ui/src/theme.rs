//! Dark color theme derived from the Red_Neck project logo (`docs/logo.png`).

/// Brand dark palette: obsidian/charcoal surfaces, crimson accents, warm parchment text, bronze borders.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemePalette {
    pub bg_primary: &'static str,
    pub bg_surface: &'static str,
    pub bg_elevated: &'static str,
    pub border_umber: &'static str,
    pub border_bronze: &'static str,
    pub accent_crimson: &'static str,
    pub accent_crimson_hover: &'static str,
    pub accent_crimson_pressed: &'static str,
    pub text_primary: &'static str,
    pub text_secondary: &'static str,
    pub text_muted: &'static str,
    pub viewport_clear: [f32; 4],
    pub wire_color: [f32; 4],
    pub wire_selected: [f32; 4],
    pub source_color: [f32; 4],
    pub load_color: [f32; 4],
    pub grid_color: [f32; 4],
}

pub const DARK_THEME: ThemePalette = ThemePalette {
    bg_primary: "#0b0a0a",
    bg_surface: "#141010",
    bg_elevated: "#1e1817",
    border_umber: "#3b271e",
    border_bronze: "#583828",
    accent_crimson: "#c81414",
    accent_crimson_hover: "#dc2626",
    accent_crimson_pressed: "#8f0e0e",
    text_primary: "#f2e2c4",
    text_secondary: "#d8bc90",
    text_muted: "#9c8366",
    viewport_clear: [0.039, 0.035, 0.035, 1.0],
    wire_color: [0.941, 0.816, 0.627, 1.0], // #f0d0a0 warm gold/amber
    wire_selected: [0.988, 0.914, 0.745, 1.0], // bright parchment highlight
    source_color: [0.878, 0.118, 0.118, 1.0], // #e01e1e crimson
    load_color: [0.847, 0.569, 0.251, 1.0], // warm bronze/amber
    grid_color: [0.231, 0.153, 0.118, 0.65], // #3b271e warm umber
};

/// Generates CSS custom properties for the Red_Neck dark theme.
pub fn theme_css_vars() -> String {
    let t = DARK_THEME;
    format!(
        ":root {{\
  --bg-primary: {bg_p};\
  --bg-surface: {bg_s};\
  --bg-elevated: {bg_e};\
  --border-umber: {b_u};\
  --border-bronze: {b_b};\
  --accent-crimson: {a_c};\
  --accent-crimson-hover: {a_h};\
  --accent-crimson-pressed: {a_p};\
  --text-primary: {t_p};\
  --text-secondary: {t_s};\
  --text-muted: {t_m};\
}}",
        bg_p = t.bg_primary,
        bg_s = t.bg_surface,
        bg_e = t.bg_elevated,
        b_u = t.border_umber,
        b_b = t.border_bronze,
        a_c = t.accent_crimson,
        a_h = t.accent_crimson_hover,
        a_p = t.accent_crimson_pressed,
        t_p = t.text_primary,
        t_s = t.text_secondary,
        t_m = t.text_muted,
    )
}
