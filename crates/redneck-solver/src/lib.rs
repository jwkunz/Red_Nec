//! Electromagnetic MoM, surface patch/RWG, and GPU/CPU compute solver.

pub fn solver_version() -> &'static str {
    let _ = redneck_core::VERSION;
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solver_matches_core_version() {
        assert_eq!(solver_version(), redneck_core::VERSION);
    }
}
