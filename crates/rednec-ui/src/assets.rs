//! Compile-time embedded frontend asset registry served under `/assets/*`.

/// Static list of `(relative_path, mime_type, content)` tuples for all embedded web assets.
pub const WEB_ASSETS: &[(&str, &str, &str)] = &[
    (
        "css/base.css",
        "text/css; charset=utf-8",
        include_str!("../web/css/base.css"),
    ),
    (
        "css/model.css",
        "text/css; charset=utf-8",
        include_str!("../web/css/model.css"),
    ),
    (
        "css/simulate.css",
        "text/css; charset=utf-8",
        include_str!("../web/css/simulate.css"),
    ),
    (
        "css/visualize.css",
        "text/css; charset=utf-8",
        include_str!("../web/css/visualize.css"),
    ),
    (
        "css/console.css",
        "text/css; charset=utf-8",
        include_str!("../web/css/console.css"),
    ),
    (
        "js/console.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/console.js"),
    ),
    (
        "js/state.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/state.js"),
    ),
    (
        "js/expr.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/expr.js"),
    ),
    (
        "js/viewport3d.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/viewport3d.js"),
    ),
    (
        "js/api.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/api.js"),
    ),
    (
        "js/files.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/files.js"),
    ),
    (
        "js/tabs/project.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/tabs/project.js"),
    ),
    (
        "js/tabs/model_nec.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/tabs/model_nec.js"),
    ),
    (
        "js/tabs/model_vars.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/tabs/model_vars.js"),
    ),
    (
        "js/tabs/model_editor.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/tabs/model_editor.js"),
    ),
    (
        "js/tabs/sim_mesh.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/tabs/sim_mesh.js"),
    ),
    (
        "js/tabs/sim_settings.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/tabs/sim_settings.js"),
    ),
    (
        "js/tabs/sim_batch_create.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/tabs/sim_batch_create.js"),
    ),
    (
        "js/tabs/sim_batch_exec.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/tabs/sim_batch_exec.js"),
    ),
    (
        "js/tabs/sim_io_post.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/tabs/sim_io_post.js"),
    ),
    (
        "js/tabs/vis_calc.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/tabs/vis_calc.js"),
    ),
    (
        "js/tabs/vis_3d.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/tabs/vis_3d.js"),
    ),
    (
        "js/tabs/vis_network.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/tabs/vis_network.js"),
    ),
    (
        "js/plots/cartesian.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/plots/cartesian.js"),
    ),
    (
        "js/plots/polar.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/plots/polar.js"),
    ),
    (
        "js/plots/smith.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/plots/smith.js"),
    ),
    (
        "js/plots/builder.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/plots/builder.js"),
    ),
    (
        "js/main.js",
        "application/javascript; charset=utf-8",
        include_str!("../web/js/main.js"),
    ),
];

/// Resolves an embedded frontend asset by its path relative to `/assets/`.
/// Returns `Some((content_type, body))` only for known compile-time assets.
pub fn lookup_web_asset(path: &str) -> Option<(&'static str, &'static str)> {
    let clean = path.trim_start_matches('/');
    WEB_ASSETS
        .iter()
        .find(|&&(p, _, _)| p == clean)
        .map(|&(_, mime, body)| (mime, body))
}
