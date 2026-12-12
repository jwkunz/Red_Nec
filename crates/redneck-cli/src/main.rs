//! Headless CLI for Red_Neck: solve, sweep, validate, convert, and bench.
#![forbid(unsafe_code)]

use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use clap::{Parser, Subcommand, ValueEnum};
use num_complex::Complex64;
use redneck_core::{
    export_currents_csv, export_far_field_csv, export_nec, export_sweep_csv, export_touchstone_s1p,
    lint_project, parse_nec, Excitation, ExprValue, ExprVec3, FrequencySpec, GeometryCommand,
    Project, Severity,
};
use redneck_opt::{
    optimize_project, ObjectiveWeights, OptimizerAlgorithm, OptimizerConfig, ParameterBound,
};
use redneck_solver::{
    compute_far_field, run_frequency_sweep, solve_with_options, PrecisionMode, SolveOptions,
};

#[derive(Parser, Debug)]
#[command(
    name = "redneck",
    version = redneck_core::VERSION,
    about = "Red_Neck — High-performance Rust NEC-2/NEC-4 electromagnetic modeling CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum OutputFormat {
    Json,
    Csv,
    Touchstone,
    Nec,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum CliPrecision {
    StrictF64,
    Mixed,
    FastF32,
}

impl From<CliPrecision> for PrecisionMode {
    fn from(p: CliPrecision) -> Self {
        match p {
            CliPrecision::StrictF64 => PrecisionMode::StrictF64,
            CliPrecision::Mixed => PrecisionMode::Mixed,
            CliPrecision::FastF32 => PrecisionMode::FastF32,
        }
    }
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Solve a .nec or .redneck.json antenna model at a single frequency.
    Solve {
        /// Input model path (.nec or .redneck.json)
        input: PathBuf,
        /// Override frequency in MHz
        #[arg(short, long)]
        freq_mhz: Option<f64>,
        /// Optional output path (stdout if omitted)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Output format (json or csv for currents)
        #[arg(long, value_enum, default_value_t = OutputFormat::Json)]
        format: OutputFormat,
        /// Numerical precision mode
        #[arg(long, value_enum, default_value_t = CliPrecision::StrictF64)]
        precision: CliPrecision,
        /// Also compute far-field grid and export CSV to this path
        #[arg(long)]
        far_field_csv: Option<PathBuf>,
    },
    /// Run a multi-frequency sweep and export JSON, CSV, or Touchstone .s1p.
    Sweep {
        /// Input model path (.nec or .redneck.json)
        input: PathBuf,
        /// Reference impedance Z0 in Ohms
        #[arg(long, default_value_t = 50.0)]
        z0: f64,
        /// Optional output path (stdout if omitted)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Output format (json, csv, or touchstone)
        #[arg(long, value_enum, default_value_t = OutputFormat::Json)]
        format: OutputFormat,
    },
    /// Validate geometry rules and return non-zero exit code on errors.
    Validate {
        /// Input model path(s) (.nec or .redneck.json)
        inputs: Vec<PathBuf>,
        /// Fail on warnings in addition to errors
        #[arg(long)]
        strict: bool,
        /// Emit machine-readable JSON report
        #[arg(long)]
        json: bool,
    },
    /// Convert between legacy .nec card decks and .redneck.json projects.
    Convert {
        /// Input file (.nec or .redneck.json)
        input: PathBuf,
        /// Output file (.nec or .redneck.json)
        output: PathBuf,
    },
    /// Run built-in solver throughput benchmark.
    Bench {
        /// Number of dipole segments
        #[arg(short, long, default_value_t = 101)]
        segments: usize,
        /// Number of repeated solves
        #[arg(short, long, default_value_t = 5)]
        iters: usize,
    },
    /// Start the local HTTP/WebSocket API and embedded web GUI server.
    Serve {
        /// Bind address (e.g. 127.0.0.1:8080 or 0.0.0.0:8080)
        #[arg(short, long, default_value = "127.0.0.1:8080")]
        bind: String,
    },
    /// Run multi-objective antenna optimization over a parametric variable.
    Optimize {
        /// Input model path (.nec or .redneck.json)
        input: PathBuf,
        /// Parameter name to optimize
        #[arg(short, long)]
        param: String,
        /// Lower bound for parameter
        #[arg(long)]
        min: f64,
        /// Upper bound for parameter
        #[arg(long)]
        max: f64,
        /// Initial parameter value
        #[arg(long)]
        initial: f64,
        /// Algorithm (nelder-mead, de, pso)
        #[arg(short, long, default_value = "nelder-mead")]
        algorithm: String,
        /// Maximum iterations / generations
        #[arg(long, default_value_t = 25)]
        iters: usize,
        /// Optional output path for optimized .redneck.json
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
}

fn load_project(path: &Path) -> Result<Project, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("failed to read '{}': {e}", path.display()))?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "json" {
        Project::from_json(&text).map_err(|e| e.to_string())
    } else if ext == "nec" {
        parse_nec(&text).map_err(|e| e.to_string())
    } else if text.trim_start().starts_with('{') {
        Project::from_json(&text).map_err(|e| e.to_string())
    } else {
        parse_nec(&text).map_err(|e| e.to_string())
    }
}

fn write_output(output: Option<&Path>, content: &str) -> Result<(), String> {
    if let Some(path) = output {
        fs::write(path, content)
            .map_err(|e| format!("failed to write '{}': {e}", path.display()))?;
    } else {
        print!("{content}");
    }
    Ok(())
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    let _ = (
        redneck_opt::optimizer_version(),
        redneck_server::server_version(),
    );

    match cli.command {
        Commands::Solve {
            input,
            freq_mhz,
            output,
            format,
            precision,
            far_field_csv,
        } => {
            let project = load_project(&input)?;
            let freq = freq_mhz.unwrap_or(project.frequency.start_mhz);
            let opts = SolveOptions {
                precision: precision.into(),
                ..SolveOptions::default()
            };
            let res = solve_with_options(&project, freq, &opts).map_err(|e| e.to_string())?;
            let soa = project.compile_segments(freq).map_err(|e| e.to_string())?;

            if let Some(ff_path) = far_field_csv {
                let theta: Vec<f64> = (0..=36).map(|i| (i * 5) as f64).collect();
                let phi: Vec<f64> = (0..72).map(|i| (i * 5) as f64).collect();
                let ff = compute_far_field(&soa, &res, &project, &theta, &phi);
                let rows: Vec<(f64, f64, f64, f64, f64)> = ff
                    .points
                    .iter()
                    .map(|p| {
                        (
                            p.theta_deg,
                            p.phi_deg,
                            p.gain_total_dbi,
                            p.gain_theta_dbi,
                            p.gain_phi_dbi,
                        )
                    })
                    .collect();
                let csv = export_far_field_csv(&rows);
                write_output(Some(&ff_path), &csv)?;
            }

            let rendered = match format {
                OutputFormat::Csv => {
                    let rows: Vec<(usize, u32, usize, Complex64)> = res
                        .currents
                        .iter()
                        .enumerate()
                        .map(|(i, &c)| (i, soa.tag[i], soa.seg_in_tag[i], c))
                        .collect();
                    export_currents_csv(&rows)
                }
                _ => {
                    let json = serde_json::to_string_pretty(&res).map_err(|e| e.to_string())?;
                    format!("{json}\n")
                }
            };
            write_output(output.as_deref(), &rendered)?;
            Ok(ExitCode::SUCCESS)
        }
        Commands::Sweep {
            input,
            z0,
            output,
            format,
        } => {
            let project = load_project(&input)?;
            let sweep = run_frequency_sweep(&project, z0).map_err(|e| e.to_string())?;
            let rendered = match format {
                OutputFormat::Csv => export_sweep_csv(&sweep.to_export_rows()),
                OutputFormat::Touchstone => {
                    export_touchstone_s1p(&sweep.to_export_rows(), z0, &project.name)
                }
                _ => {
                    let json = serde_json::to_string_pretty(&sweep).map_err(|e| e.to_string())?;
                    format!("{json}\n")
                }
            };
            write_output(output.as_deref(), &rendered)?;
            Ok(ExitCode::SUCCESS)
        }
        Commands::Validate {
            inputs,
            strict,
            json,
        } => {
            let mut failed = false;
            let mut reports = Vec::with_capacity(inputs.len());
            for path in &inputs {
                let project = load_project(path)?;
                let report = lint_project(&project).map_err(|e| e.to_string())?;
                if report.has_errors() || (strict && report.warning_count() > 0) {
                    failed = true;
                }
                if !json {
                    println!(
                        "{}: {} segments, {} error(s), {} warning(s)",
                        path.display(),
                        report.segment_count,
                        report.error_count(),
                        report.warning_count()
                    );
                    for d in &report.diagnostics {
                        let lvl = match d.severity {
                            Severity::Error => "ERROR",
                            Severity::Warning => "WARN",
                            Severity::Info => "INFO",
                        };
                        println!("  [{lvl}] {}: {}", d.code, d.message);
                    }
                }
                reports.push(report);
            }
            if json {
                let out = serde_json::to_string_pretty(&reports).map_err(|e| e.to_string())?;
                println!("{out}");
            }
            Ok(if failed {
                ExitCode::from(2)
            } else {
                ExitCode::SUCCESS
            })
        }
        Commands::Convert { input, output } => {
            let project = load_project(&input)?;
            let ext = output
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let rendered = if ext == "nec" {
                export_nec(&project)
            } else {
                format!("{}\n", project.to_json_pretty().map_err(|e| e.to_string())?)
            };
            write_output(Some(&output), &rendered)?;
            Ok(ExitCode::SUCCESS)
        }
        Commands::Bench { segments, iters } => {
            let segs = segments.max(5);
            let count = iters.max(1);
            let mut proj = Project {
                name: "Bench Dipole".into(),
                frequency: FrequencySpec {
                    start_mhz: 300.0,
                    step_mhz: 0.0,
                    count: 1,
                    multiplicative: false,
                },
                ..Project::default()
            };
            proj.geometry.push(GeometryCommand::Wire {
                tag: 1,
                segments: segs,
                start: ExprVec3::new(0.0, 0.0, "-0.25 * lambda"),
                end: ExprVec3::new(0.0, 0.0, "0.25 * lambda"),
                radius: ExprValue::expr("0.001 * lambda"),
                length_ratio: None,
                radius_ratio: None,
            });
            proj.excitations.push(Excitation::VoltageSource {
                tag: 1,
                segment: segs / 2 + 1,
                voltage: Complex64::new(1.0, 0.0),
            });

            let t0 = Instant::now();
            let mut last_res = None;
            for _ in 0..count {
                last_res = Some(
                    solve_with_options(&proj, 300.0, &SolveOptions::default())
                        .map_err(|e| e.to_string())?,
                );
            }
            let elapsed = t0.elapsed();
            let per_iter_ms = elapsed.as_secs_f64() * 1000.0 / (count as f64);
            let r = last_res.unwrap();
            println!(
                "segments={segs} iters={count} avg_ms={per_iter_ms:.2} backend={} precision={} residual={:.2e}",
                r.backend, r.precision, r.linear_residual
            );
            Ok(ExitCode::SUCCESS)
        }
        Commands::Serve { bind } => {
            let addr: SocketAddr = bind
                .parse()
                .map_err(|e| format!("invalid bind address '{bind}': {e}"))?;
            println!(
                "Red_Neck v{} listening on http://{addr}",
                redneck_core::VERSION
            );
            let rt = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
            rt.block_on(redneck_server::serve(addr))
                .map_err(|e| e.to_string())?;
            Ok(ExitCode::SUCCESS)
        }
        Commands::Optimize {
            input,
            param,
            min,
            max,
            initial,
            algorithm,
            iters,
            output,
        } => {
            let project = load_project(&input)?;
            let alg = match algorithm.to_ascii_lowercase().as_str() {
                "de" | "differential-evolution" => OptimizerAlgorithm::DifferentialEvolution,
                "pso" => OptimizerAlgorithm::Pso,
                _ => OptimizerAlgorithm::NelderMead,
            };
            let cfg = OptimizerConfig {
                algorithm: alg,
                bounds: vec![ParameterBound {
                    name: param,
                    min,
                    max,
                    initial,
                }],
                weights: ObjectiveWeights::default(),
                frequencies_mhz: project.frequency.frequencies_mhz(),
                max_iterations: iters,
                population_size: 12,
                seed: 42,
                precision: PrecisionMode::Mixed,
            };
            let res = optimize_project(&project, &cfg, None, |_| {}).map_err(|e| e.to_string())?;
            let json = serde_json::to_string_pretty(&res).map_err(|e| e.to_string())?;
            write_output(output.as_deref(), &format!("{json}\n"))?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses_all_subcommands() {
        let c1 = Cli::try_parse_from(["redneck", "bench", "-s", "21", "-i", "1"]).unwrap();
        assert_eq!(run(c1).unwrap(), ExitCode::SUCCESS);
    }
}
