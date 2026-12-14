//! Embedded web application shell assembling `web/index.html` with dark theme CSS variables.

use crate::theme::theme_css_vars;

const INDEX_HTML_TEMPLATE: &str = include_str!("../web/index.html");

/// Renders the embedded single-binary web UI HTML shell.
pub fn render_app_shell_html() -> String {
    let css_vars = theme_css_vars();
    let ver = rednec_core::VERSION;
    INDEX_HTML_TEMPLATE
        .replace("{{VERSION}}", ver)
        .replace("{{CSS_VARS}}", &css_vars)
}
