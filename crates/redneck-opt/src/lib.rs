//! Multi-objective antenna optimizer (Nelder-Mead, Differential Evolution, PSO).

pub fn optimizer_version() -> &'static str {
    let _ = (redneck_core::VERSION, redneck_solver::solver_version());
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optimizer_matches_core_version() {
        assert_eq!(optimizer_version(), redneck_core::VERSION);
    }
}
