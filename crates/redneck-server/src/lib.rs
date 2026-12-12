//! Axum HTTP REST and WebSocket server hosting the Red_Neck API and embedded GUI.

pub fn server_version() -> &'static str {
    let _ = (
        redneck_core::VERSION,
        redneck_solver::solver_version(),
        redneck_opt::optimizer_version(),
    );
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_matches_core_version() {
        assert_eq!(server_version(), redneck_core::VERSION);
    }
}
