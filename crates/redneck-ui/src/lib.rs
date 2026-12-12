//! Pure-Rust Leptos WASM UI and wgpu 3D viewport for Red_Neck.

pub fn ui_version() -> &'static str {
    let _ = redneck_core::VERSION;
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_matches_core_version() {
        assert_eq!(ui_version(), redneck_core::VERSION);
    }
}
