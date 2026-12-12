//! Multi-objective antenna optimizer (Nelder-Mead, Differential Evolution, PSO).
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use rayon::prelude::*;
use rednec_core::{reflection_coeff, return_loss_db, swr_from_gamma, Project, Variable};
use rednec_solver::{
    compute_far_field, compute_polar_cut_metrics, solve_with_options, PrecisionMode, SolveOptions,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub fn optimizer_version() -> &'static str {
    let _ = (rednec_core::VERSION, rednec_solver::solver_version());
    env!("CARGO_PKG_VERSION")
}

#[derive(Debug, Error)]
pub enum OptError {
    #[error("no unlocked optimization parameters available")]
    NoParameters,
    #[error("variable '{0}' is locked or not an adjustable parameter")]
    ParameterNotUnlocked(String),
    #[error("invalid parameter bounds for '{name}': min={min} >= max={max}")]
    InvalidBounds { name: String, min: f64, max: f64 },
    #[error("solver error: {0}")]
    Solver(#[from] rednec_solver::SolverError),
}

/// Search-space bounds for a single parametric model variable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParameterBound {
    pub name: String,
    pub min: f64,
    pub max: f64,
    pub initial: f64,
}

/// Multi-objective weighted cost configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObjectiveWeights {
    #[serde(default = "default_one")]
    pub swr: f64,
    #[serde(default)]
    pub return_loss: f64,
    #[serde(default)]
    pub gain: f64,
    #[serde(default)]
    pub fb_ratio: f64,
    #[serde(default = "default_reactance_w")]
    pub reactance: f64,
    #[serde(default = "default_z0")]
    pub z0_ohm: f64,
    #[serde(default = "default_target_swr")]
    pub target_swr: f64,
    #[serde(default = "default_theta")]
    pub target_theta_deg: f64,
    #[serde(default)]
    pub target_phi_deg: f64,
}

fn default_one() -> f64 {
    1.0
}
fn default_reactance_w() -> f64 {
    0.05
}
fn default_z0() -> f64 {
    50.0
}
fn default_target_swr() -> f64 {
    1.5
}
fn default_theta() -> f64 {
    90.0
}

impl Default for ObjectiveWeights {
    fn default() -> Self {
        Self {
            swr: 1.0,
            return_loss: 0.0,
            gain: 0.0,
            fb_ratio: 0.0,
            reactance: 0.05,
            z0_ohm: 50.0,
            target_swr: 1.5,
            target_theta_deg: 90.0,
            target_phi_deg: 0.0,
        }
    }
}

/// Supported optimization algorithms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum OptimizerAlgorithm {
    #[default]
    NelderMead,
    DifferentialEvolution,
    Pso,
}

/// Full configuration for an antenna optimization run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptimizerConfig {
    #[serde(default)]
    pub algorithm: OptimizerAlgorithm,
    pub bounds: Vec<ParameterBound>,
    #[serde(default)]
    pub weights: ObjectiveWeights,
    #[serde(default)]
    pub frequencies_mhz: Vec<f64>,
    #[serde(default = "default_max_iters")]
    pub max_iterations: usize,
    #[serde(default = "default_pop_size")]
    pub population_size: usize,
    #[serde(default = "default_seed")]
    pub seed: u64,
    #[serde(default)]
    pub precision: PrecisionMode,
}

fn default_max_iters() -> usize {
    40
}
fn default_pop_size() -> usize {
    16
}
fn default_seed() -> u64 {
    42
}

/// Telemetry emitted at each optimizer iteration / generation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IterationRecord {
    pub iteration: usize,
    pub best_cost: f64,
    pub best_params: BTreeMap<String, f64>,
    pub best_swr: f64,
    pub best_gain_dbi: f64,
}

/// Final result of an antenna optimization run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptimizationResult {
    pub algorithm: OptimizerAlgorithm,
    pub best_cost: f64,
    pub best_params: BTreeMap<String, f64>,
    pub best_project: Project,
    pub best_swr: f64,
    pub best_gain_dbi: f64,
    pub evaluations: usize,
    pub cancelled: bool,
    pub history: Vec<IterationRecord>,
}

/// Deterministic Xorshift64* PRNG for reproducible global optimization.
struct Rng64(u64);

impl Rng64 {
    fn new(seed: u64) -> Self {
        Self(if seed == 0 {
            0x9e37_79b9_7f4a_7c15
        } else {
            seed
        })
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    fn range_usize(&mut self, upper: usize) -> usize {
        (self.next_u64() as usize) % upper.max(1)
    }
}

#[derive(Debug, Clone, Copy)]
struct EvalMetrics {
    cost: f64,
    swr: f64,
    gain_dbi: f64,
}

fn clamp_point(x: &[f64], bounds: &[ParameterBound]) -> Vec<f64> {
    x.iter()
        .zip(bounds.iter())
        .map(|(&v, b)| v.clamp(b.min, b.max))
        .collect()
}

fn apply_params(base: &Project, bounds: &[ParameterBound], x: &[f64]) -> Project {
    let mut proj = base.clone();
    for (b, &v) in bounds.iter().zip(x.iter()) {
        if let Some(var) = proj.parameters.get_mut(&b.name) {
            var.set_numeric_value(v);
        } else {
            proj.parameters.insert(
                b.name.clone(),
                Variable::parameter(v, b.min, b.max, false, None, None),
            );
        }
    }
    proj
}

fn params_map(bounds: &[ParameterBound], x: &[f64]) -> BTreeMap<String, f64> {
    bounds
        .iter()
        .zip(x.iter())
        .map(|(b, &v)| (b.name.clone(), v))
        .collect()
}

fn evaluate_candidate(
    base: &Project,
    cfg: &OptimizerConfig,
    freqs: &[f64],
    x: &[f64],
    eval_counter: &AtomicUsize,
) -> EvalMetrics {
    eval_counter.fetch_add(1, Ordering::Relaxed);
    let proj = apply_params(base, &cfg.bounds, x);
    let opts = SolveOptions {
        precision: cfg.precision,
        ..SolveOptions::default()
    };
    let need_ff = cfg.weights.gain.abs() > 0.0 || cfg.weights.fb_ratio.abs() > 0.0;
    let phi_cut: Vec<f64> = (0..36).map(|i| (i * 10) as f64).collect();

    let mut total_cost = 0.0;
    let mut max_swr = 1.0_f64;
    let mut avg_gain = 0.0_f64;

    for &f in freqs {
        let Ok(res) = solve_with_options(&proj, f, &opts) else {
            return EvalMetrics {
                cost: 1e9,
                swr: 999.0,
                gain_dbi: -50.0,
            };
        };
        let Some(fp) = res.feedpoints.first() else {
            return EvalMetrics {
                cost: 1e9,
                swr: 999.0,
                gain_dbi: -50.0,
            };
        };
        let z = fp.impedance;
        if !z.re.is_finite() || !z.im.is_finite() || z.re <= 0.0 {
            return EvalMetrics {
                cost: 1e9,
                swr: 999.0,
                gain_dbi: -50.0,
            };
        }
        let gamma = reflection_coeff(z, cfg.weights.z0_ohm);
        let swr = swr_from_gamma(gamma);
        let rl = return_loss_db(gamma);
        max_swr = max_swr.max(swr);

        let swr_excess = (swr - cfg.weights.target_swr).max(0.0);
        total_cost += cfg.weights.swr * (swr_excess * swr_excess + 0.1 * (swr - 1.0));
        total_cost += cfg.weights.reactance * (z.im.abs() / cfg.weights.z0_ohm);
        if cfg.weights.return_loss > 0.0 {
            total_cost -= cfg.weights.return_loss * rl.min(30.0) * 0.05;
        }

        if need_ff {
            if let Ok(soa) = proj.compile_segments(f) {
                let ff =
                    compute_far_field(&soa, &res, &proj, &[cfg.weights.target_theta_deg], &phi_cut);
                let cut: Vec<(f64, f64)> = ff
                    .points
                    .iter()
                    .map(|p| (p.phi_deg, p.gain_total_dbi))
                    .collect();
                let metrics = compute_polar_cut_metrics(&cut);
                let g_fwd = ff
                    .points
                    .iter()
                    .min_by(|a, b| {
                        (a.phi_deg - cfg.weights.target_phi_deg)
                            .abs()
                            .total_cmp(&(b.phi_deg - cfg.weights.target_phi_deg).abs())
                    })
                    .map(|p| p.gain_total_dbi)
                    .unwrap_or(metrics.peak_gain_dbi);
                avg_gain += g_fwd;
                total_cost -= cfg.weights.gain * g_fwd;
                if let Some(fb) = metrics.front_to_back_db {
                    total_cost -= cfg.weights.fb_ratio * fb.clamp(-10.0, 30.0) * 0.1;
                }
            }
        }
    }

    let nf = freqs.len().max(1) as f64;
    EvalMetrics {
        cost: total_cost / nf,
        swr: max_swr,
        gain_dbi: if need_ff { avg_gain / nf } else { 0.0 },
    }
}

/// Runs the configured multi-objective antenna optimization with cancellation and progress callbacks.
///
/// If `cfg.bounds` is empty, bounds are automatically derived from all unlocked `Parameter` variables
/// in `base.parameters`. Explicitly specified bounds must reference unlocked parameters.
pub fn optimize_project<F>(
    base: &Project,
    cfg: &OptimizerConfig,
    cancel: Option<&AtomicBool>,
    mut on_iteration: F,
) -> Result<OptimizationResult, OptError>
where
    F: FnMut(&IterationRecord),
{
    let resolved_bounds: Vec<ParameterBound> = if cfg.bounds.is_empty() {
        base.unlocked_parameters()
            .into_iter()
            .map(|(name, initial, min, max)| ParameterBound {
                name,
                min,
                max,
                initial,
            })
            .collect()
    } else {
        for b in &cfg.bounds {
            if let Some(var) = base.parameters.get(&b.name) {
                if !var.is_unlocked_parameter() {
                    return Err(OptError::ParameterNotUnlocked(b.name.clone()));
                }
            }
        }
        cfg.bounds.clone()
    };

    if resolved_bounds.is_empty() {
        return Err(OptError::NoParameters);
    }
    for b in &resolved_bounds {
        if !b.min.is_finite() || !b.max.is_finite() || b.min >= b.max {
            return Err(OptError::InvalidBounds {
                name: b.name.clone(),
                min: b.min,
                max: b.max,
            });
        }
    }

    let mut effective_cfg = cfg.clone();
    effective_cfg.bounds = resolved_bounds;

    let freqs = if effective_cfg.frequencies_mhz.is_empty() {
        vec![base.frequency.start_mhz]
    } else {
        effective_cfg.frequencies_mhz.clone()
    };

    let eval_counter = AtomicUsize::new(0);
    let (best_x, best_m, history, cancelled) = match effective_cfg.algorithm {
        OptimizerAlgorithm::NelderMead => run_nelder_mead(
            base,
            &effective_cfg,
            &freqs,
            &eval_counter,
            cancel,
            &mut on_iteration,
        ),
        OptimizerAlgorithm::DifferentialEvolution => run_differential_evolution(
            base,
            &effective_cfg,
            &freqs,
            &eval_counter,
            cancel,
            &mut on_iteration,
        ),
        OptimizerAlgorithm::Pso => run_pso(
            base,
            &effective_cfg,
            &freqs,
            &eval_counter,
            cancel,
            &mut on_iteration,
        ),
    };

    let best_params = params_map(&effective_cfg.bounds, &best_x);
    let best_project = apply_params(base, &effective_cfg.bounds, &best_x);

    Ok(OptimizationResult {
        algorithm: cfg.algorithm,
        best_cost: best_m.cost,
        best_params,
        best_project,
        best_swr: best_m.swr,
        best_gain_dbi: best_m.gain_dbi,
        evaluations: eval_counter.load(Ordering::Relaxed),
        cancelled,
        history,
    })
}

type OptLoopOutput = (Vec<f64>, EvalMetrics, Vec<IterationRecord>, bool);

fn is_cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|c| c.load(Ordering::SeqCst))
}

fn run_nelder_mead<F>(
    base: &Project,
    cfg: &OptimizerConfig,
    freqs: &[f64],
    evals: &AtomicUsize,
    cancel: Option<&AtomicBool>,
    on_iter: &mut F,
) -> OptLoopOutput
where
    F: FnMut(&IterationRecord),
{
    let d = cfg.bounds.len();
    let mut simplex: Vec<(Vec<f64>, EvalMetrics)> = Vec::with_capacity(d + 1);

    let x0: Vec<f64> = cfg
        .bounds
        .iter()
        .map(|b| b.initial.clamp(b.min, b.max))
        .collect();
    let m0 = evaluate_candidate(base, cfg, freqs, &x0, evals);
    simplex.push((x0.clone(), m0));

    for i in 0..d {
        let mut xi = x0.clone();
        let span = cfg.bounds[i].max - cfg.bounds[i].min;
        let step = 0.15 * span;
        xi[i] = if xi[i] + step <= cfg.bounds[i].max {
            xi[i] + step
        } else {
            (xi[i] - step).max(cfg.bounds[i].min)
        };
        let mi = evaluate_candidate(base, cfg, freqs, &xi, evals);
        simplex.push((xi, mi));
    }

    let mut history = Vec::new();
    let mut cancelled = false;

    for iter in 0..cfg.max_iterations {
        if is_cancelled(cancel) {
            cancelled = true;
            break;
        }
        simplex.sort_by(|a, b| a.1.cost.total_cmp(&b.1.cost));
        let rec = IterationRecord {
            iteration: iter,
            best_cost: simplex[0].1.cost,
            best_params: params_map(&cfg.bounds, &simplex[0].0),
            best_swr: simplex[0].1.swr,
            best_gain_dbi: simplex[0].1.gain_dbi,
        };
        on_iter(&rec);
        history.push(rec);

        // Centroid of best d points
        let mut centroid = vec![0.0; d];
        for (pt, _) in simplex.iter().take(d) {
            for (c, &v) in centroid.iter_mut().zip(pt.iter()) {
                *c += v / (d as f64);
            }
        }

        let worst = &simplex[d].0;
        // Reflection
        let xr = clamp_point(
            &centroid
                .iter()
                .zip(worst.iter())
                .map(|(&c, &w)| c + (c - w))
                .collect::<Vec<_>>(),
            &cfg.bounds,
        );
        let mr = evaluate_candidate(base, cfg, freqs, &xr, evals);

        if mr.cost < simplex[0].1.cost {
            // Expansion
            let xe = clamp_point(
                &centroid
                    .iter()
                    .zip(xr.iter())
                    .map(|(&c, &r)| c + 2.0 * (r - c))
                    .collect::<Vec<_>>(),
                &cfg.bounds,
            );
            let me = evaluate_candidate(base, cfg, freqs, &xe, evals);
            if me.cost < mr.cost {
                simplex[d] = (xe, me);
            } else {
                simplex[d] = (xr, mr);
            }
        } else if mr.cost < simplex[d - 1].1.cost {
            simplex[d] = (xr, mr);
        } else {
            // Contraction
            let xc = clamp_point(
                &centroid
                    .iter()
                    .zip(worst.iter())
                    .map(|(&c, &w)| c + 0.5 * (w - c))
                    .collect::<Vec<_>>(),
                &cfg.bounds,
            );
            let mc = evaluate_candidate(base, cfg, freqs, &xc, evals);
            if mc.cost < simplex[d].1.cost {
                simplex[d] = (xc, mc);
            } else {
                // Shrink toward best
                let best_pt = simplex[0].0.clone();
                for item in simplex.iter_mut().skip(1) {
                    let shrunk = clamp_point(
                        &best_pt
                            .iter()
                            .zip(item.0.iter())
                            .map(|(&b, &v)| b + 0.5 * (v - b))
                            .collect::<Vec<_>>(),
                        &cfg.bounds,
                    );
                    let ms = evaluate_candidate(base, cfg, freqs, &shrunk, evals);
                    *item = (shrunk, ms);
                }
            }
        }
    }

    simplex.sort_by(|a, b| a.1.cost.total_cmp(&b.1.cost));
    let (best_x, best_m) = simplex.remove(0);
    (best_x, best_m, history, cancelled)
}

fn run_differential_evolution<F>(
    base: &Project,
    cfg: &OptimizerConfig,
    freqs: &[f64],
    evals: &AtomicUsize,
    cancel: Option<&AtomicBool>,
    on_iter: &mut F,
) -> OptLoopOutput
where
    F: FnMut(&IterationRecord),
{
    let d = cfg.bounds.len();
    let pop_n = cfg.population_size.max(6);
    let mut rng = Rng64::new(cfg.seed);

    let mut pop: Vec<Vec<f64>> = Vec::with_capacity(pop_n);
    // Seed first member with initial point
    pop.push(
        cfg.bounds
            .iter()
            .map(|b| b.initial.clamp(b.min, b.max))
            .collect(),
    );
    for _ in 1..pop_n {
        pop.push(
            cfg.bounds
                .iter()
                .map(|b| b.min + rng.next_f64() * (b.max - b.min))
                .collect(),
        );
    }

    let mut metrics: Vec<EvalMetrics> = pop
        .par_iter()
        .map(|x| evaluate_candidate(base, cfg, freqs, x, evals))
        .collect();

    let mut history = Vec::new();
    let mut cancelled = false;
    let f_mut = 0.7;
    let cr = 0.85;

    for iter in 0..cfg.max_iterations {
        if is_cancelled(cancel) {
            cancelled = true;
            break;
        }
        let best_idx = metrics
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.cost.total_cmp(&b.1.cost))
            .map(|(i, _)| i)
            .unwrap_or(0);
        let rec = IterationRecord {
            iteration: iter,
            best_cost: metrics[best_idx].cost,
            best_params: params_map(&cfg.bounds, &pop[best_idx]),
            best_swr: metrics[best_idx].swr,
            best_gain_dbi: metrics[best_idx].gain_dbi,
        };
        on_iter(&rec);
        history.push(rec);

        let mut trials = Vec::with_capacity(pop_n);
        for i in 0..pop_n {
            let mut a = rng.range_usize(pop_n);
            while a == i {
                a = rng.range_usize(pop_n);
            }
            let mut b = rng.range_usize(pop_n);
            while b == i || b == a {
                b = rng.range_usize(pop_n);
            }
            let mut c = rng.range_usize(pop_n);
            while c == i || c == a || c == b {
                c = rng.range_usize(pop_n);
            }
            let j_rand = rng.range_usize(d);
            let mut trial = pop[i].clone();
            for j in 0..d {
                if j == j_rand || rng.next_f64() < cr {
                    trial[j] = (pop[a][j] + f_mut * (pop[b][j] - pop[c][j]))
                        .clamp(cfg.bounds[j].min, cfg.bounds[j].max);
                }
            }
            trials.push(trial);
        }

        let trial_metrics: Vec<EvalMetrics> = trials
            .par_iter()
            .map(|x| evaluate_candidate(base, cfg, freqs, x, evals))
            .collect();

        for i in 0..pop_n {
            if trial_metrics[i].cost < metrics[i].cost {
                pop[i] = trials[i].clone();
                metrics[i] = trial_metrics[i];
            }
        }
    }

    let best_idx = metrics
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.cost.total_cmp(&b.1.cost))
        .map(|(i, _)| i)
        .unwrap_or(0);
    (pop[best_idx].clone(), metrics[best_idx], history, cancelled)
}

fn run_pso<F>(
    base: &Project,
    cfg: &OptimizerConfig,
    freqs: &[f64],
    evals: &AtomicUsize,
    cancel: Option<&AtomicBool>,
    on_iter: &mut F,
) -> OptLoopOutput
where
    F: FnMut(&IterationRecord),
{
    let d = cfg.bounds.len();
    let n_particles = cfg.population_size.max(6);
    let mut rng = Rng64::new(cfg.seed);

    let mut pos: Vec<Vec<f64>> = Vec::with_capacity(n_particles);
    let mut vel: Vec<Vec<f64>> = Vec::with_capacity(n_particles);

    pos.push(
        cfg.bounds
            .iter()
            .map(|b| b.initial.clamp(b.min, b.max))
            .collect(),
    );
    vel.push(vec![0.0; d]);
    for _ in 1..n_particles {
        pos.push(
            cfg.bounds
                .iter()
                .map(|b| b.min + rng.next_f64() * (b.max - b.min))
                .collect(),
        );
        vel.push(
            cfg.bounds
                .iter()
                .map(|b| (rng.next_f64() - 0.5) * 0.2 * (b.max - b.min))
                .collect(),
        );
    }

    let mut pbest_pos = pos.clone();
    let mut pbest_m: Vec<EvalMetrics> = pos
        .par_iter()
        .map(|x| evaluate_candidate(base, cfg, freqs, x, evals))
        .collect();

    let mut gbest_idx = pbest_m
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.cost.total_cmp(&b.1.cost))
        .map(|(i, _)| i)
        .unwrap_or(0);
    let mut gbest_pos = pbest_pos[gbest_idx].clone();
    let mut gbest_m = pbest_m[gbest_idx];

    let mut history = Vec::new();
    let mut cancelled = false;
    let w_inertia = 0.72;
    let c1 = 1.49;
    let c2 = 1.49;

    for iter in 0..cfg.max_iterations {
        if is_cancelled(cancel) {
            cancelled = true;
            break;
        }
        let rec = IterationRecord {
            iteration: iter,
            best_cost: gbest_m.cost,
            best_params: params_map(&cfg.bounds, &gbest_pos),
            best_swr: gbest_m.swr,
            best_gain_dbi: gbest_m.gain_dbi,
        };
        on_iter(&rec);
        history.push(rec);

        for i in 0..n_particles {
            for j in 0..d {
                let r1 = rng.next_f64();
                let r2 = rng.next_f64();
                vel[i][j] = w_inertia * vel[i][j]
                    + c1 * r1 * (pbest_pos[i][j] - pos[i][j])
                    + c2 * r2 * (gbest_pos[j] - pos[i][j]);
                pos[i][j] = (pos[i][j] + vel[i][j]).clamp(cfg.bounds[j].min, cfg.bounds[j].max);
            }
        }

        let cur_m: Vec<EvalMetrics> = pos
            .par_iter()
            .map(|x| evaluate_candidate(base, cfg, freqs, x, evals))
            .collect();

        for i in 0..n_particles {
            if cur_m[i].cost < pbest_m[i].cost {
                pbest_m[i] = cur_m[i];
                pbest_pos[i] = pos[i].clone();
                if cur_m[i].cost < gbest_m.cost {
                    gbest_m = cur_m[i];
                    gbest_pos = pos[i].clone();
                    gbest_idx = i;
                }
            }
        }
        let _ = gbest_idx;
    }

    (gbest_pos, gbest_m, history, cancelled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rednec_core::{build_template, AntennaTemplate};

    #[test]
    fn optimizer_matches_core_version() {
        assert_eq!(optimizer_version(), rednec_core::VERSION);
    }

    #[test]
    fn nelder_mead_de_and_pso_tune_dipole_for_lower_swr() {
        let mut proj = build_template(AntennaTemplate::HalfWaveDipole, 300.0);
        // Start deliberately detuned (0.58 lambda instead of ~0.475 lambda)
        proj.parameters.insert(
            "len_wl".into(),
            Variable::parameter(0.58, 0.35, 0.62, false, Some("lambda"), None),
        );

        // Empty bounds automatically discover all unlocked parameters
        let base_cfg = OptimizerConfig {
            algorithm: OptimizerAlgorithm::NelderMead,
            bounds: Vec::new(),
            weights: ObjectiveWeights::default(),
            frequencies_mhz: vec![300.0],
            max_iterations: 12,
            population_size: 8,
            seed: 7,
            precision: PrecisionMode::FastF32,
        };

        for alg in [
            OptimizerAlgorithm::NelderMead,
            OptimizerAlgorithm::DifferentialEvolution,
            OptimizerAlgorithm::Pso,
        ] {
            let mut cfg = base_cfg.clone();
            cfg.algorithm = alg;
            let res = optimize_project(&proj, &cfg, None, |_| {}).unwrap();
            assert!(!res.cancelled);
            assert!(res.best_swr < 2.0, "{alg:?} best_swr={}", res.best_swr);
            let opt_len = res.best_params["len_wl"];
            assert!(
                opt_len > 0.42 && opt_len < 0.52,
                "{alg:?} converged to unexpected len_wl={opt_len}"
            );
        }

        // Locking the parameter prevents optimization
        proj.parameters.insert(
            "len_wl".into(),
            Variable::parameter(0.58, 0.35, 0.62, true, Some("lambda"), None),
        );
        let err = optimize_project(&proj, &base_cfg, None, |_| {}).unwrap_err();
        assert!(matches!(err, OptError::NoParameters));
    }
}
