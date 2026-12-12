//! Headless CLI for Red_Neck.

fn main() {
    let _ = (
        redneck_solver::solver_version(),
        redneck_opt::optimizer_version(),
        redneck_server::server_version(),
    );
    println!("Red_Neck v{}", redneck_core::VERSION);
}
