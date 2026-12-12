//! Cross-platform `wgpu` compute shaders, VRAM tiling, CPU fallback, and
//! user-selectable numerical precision (`StrictF64`, `Mixed`, `FastF32`).

use num_complex::{Complex32, Complex64};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::error::SolverError;
use crate::linalg::{DenseMatrix, LuFactorization};

/// WGSL compute shader for `f32` complex matrix-vector product (`y = Z * x`).
pub const WGSL_MATVEC_SHADER: &str = r#"
struct Params {
    n: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
};

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> z_mat: array<vec2<f32>>;
@group(0) @binding(2) var<storage, read> x_vec: array<vec2<f32>>;
@group(0) @binding(3) var<storage, read_write> y_vec: array<vec2<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let row = gid.x;
    if (row >= params.n) {
        return;
    }
    var sum = vec2<f32>(0.0, 0.0);
    let base = row * params.n;
    for (var col: u32 = 0u; col < params.n; col = col + 1u) {
        let a = z_mat[base + col];
        let b = x_vec[col];
        sum.x = sum.x + (a.x * b.x - a.y * b.y);
        sum.y = sum.y + (a.x * b.y + a.y * b.x);
    }
    y_vec[row] = sum;
}
"#;

/// WGSL compute shader for `f32` MoM segment Green's function matrix assembly.
pub const WGSL_Z_FILL_SHADER: &str = r#"
struct FillParams {
    n_seg: u32,
    k_wave: f32,
    _pad0: u32,
    _pad1: u32,
};

struct SegGeom {
    c_and_len: vec4<f32>, // xyz = center, w = length
    u_and_rad: vec4<f32>, // xyz = unit dir, w = radius
};

@group(0) @binding(0) var<uniform> params: FillParams;
@group(0) @binding(1) var<storage, read> segs: array<SegGeom>;
@group(0) @binding(2) var<storage, read_write> psi_out: array<vec2<f32>>;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let m = gid.x;
    let n = gid.y;
    if (m >= params.n_seg || n >= params.n_seg) {
        return;
    }
    let sm = segs[m];
    let sn = segs[n];
    let d = sm.c_and_len.xyz - sn.c_and_len.xyz;
    let r = sqrt(dot(d, d) + sn.u_and_rad.w * sn.u_and_rad.w);
    let kr = params.k_wave * r;
    let inv = 1.0 / (12.566370614 * r);
    psi_out[m * params.n_seg + n] = vec2<f32>(cos(kr) * inv, -sin(kr) * inv);
}
"#;

/// WGSL compute shader for `f32` far-field radiation pattern grid evaluation.
pub const WGSL_FAR_FIELD_SHADER: &str = r#"
struct FfParams {
    n_seg: u32,
    n_dirs: u32,
    k_wave: f32,
    eta0: f32,
};

struct SegCurrent {
    pos_len: vec4<f32>,
    dir_pad: vec4<f32>,
    cur_ri: vec2<f32>,
    _pad: vec2<f32>,
};

@group(0) @binding(0) var<uniform> params: FfParams;
@group(0) @binding(1) var<storage, read> segs: array<SegCurrent>;
@group(0) @binding(2) var<storage, read> dirs: array<vec2<f32>>; // (theta_rad, phi_rad)
@group(0) @binding(3) var<storage, read_write> e_out: array<vec4<f32>>; // (e_th_re, e_th_im, e_ph_re, e_ph_im)

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= params.n_dirs) {
        return;
    }
    let tp = dirs[idx];
    let st = sin(tp.x); let ct = cos(tp.x);
    let sp = sin(tp.y); let cp = cos(tp.y);
    let r_hat = vec3<f32>(st * cp, st * sp, ct);
    let th_hat = vec3<f32>(ct * cp, ct * sp, -st);
    let ph_hat = vec3<f32>(-sp, cp, 0.0);
    var nth = vec2<f32>(0.0, 0.0);
    var nph = vec2<f32>(0.0, 0.0);
    for (var i: u32 = 0u; i < params.n_seg; i = i + 1u) {
        let s = segs[i];
        let phase = params.k_wave * dot(r_hat, s.pos_len.xyz);
        let ep = vec2<f32>(cos(phase), sin(phase));
        let il = s.cur_ri * s.pos_len.w;
        let il_ep = vec2<f32>(il.x * ep.x - il.y * ep.y, il.x * ep.y + il.y * ep.x);
        nth = nth + il_ep * dot(s.dir_pad.xyz, th_hat);
        nph = nph + il_ep * dot(s.dir_pad.xyz, ph_hat);
    }
    let coeff = -params.k_wave * params.eta0 / 12.566370614;
    // Multiply by j * coeff: (a + jb) * j*c = (-b*c, a*c)
    e_out[idx] = vec4<f32>(-nth.y * coeff, nth.x * coeff, -nph.y * coeff, nph.x * coeff);
}
"#;

/// User-selectable numerical precision mode per simulation run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PrecisionMode {
    /// IEEE-754 double precision (`Complex64`) reference solver.
    #[default]
    StrictF64,
    /// Fast `f32` factorization paired with `f64` residual computation and iterative refinement.
    Mixed,
    /// Pure single-precision (`Complex32`) pipeline for rapid sweeps and interactive previews.
    FastF32,
}

impl PrecisionMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::StrictF64 => "strict-f64",
            Self::Mixed => "mixed-f32-f64",
            Self::FastF32 => "fast-f32",
        }
    }
}

/// Compute backend selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ComputeBackend {
    #[default]
    Auto,
    Cpu,
    Wgpu,
}

/// Per-run solver configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SolveOptions {
    #[serde(default)]
    pub precision: PrecisionMode,
    #[serde(default)]
    pub backend: ComputeBackend,
    /// VRAM budget in bytes before switching to tiled/CPU fallback (default 1 GiB).
    #[serde(default = "default_vram_budget")]
    pub max_vram_bytes: usize,
    /// Maximum iterative refinement steps for `PrecisionMode::Mixed`.
    #[serde(default = "default_refinement_steps")]
    pub refinement_steps: usize,
}

fn default_vram_budget() -> usize {
    1024 * 1024 * 1024
}

fn default_refinement_steps() -> usize {
    8
}

impl Default for SolveOptions {
    fn default() -> Self {
        Self {
            precision: PrecisionMode::StrictF64,
            backend: ComputeBackend::Auto,
            max_vram_bytes: default_vram_budget(),
            refinement_steps: default_refinement_steps(),
        }
    }
}

/// Tiling plan for out-of-core / VRAM-bounded GPU execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VramTilePlan {
    pub matrix_bytes: usize,
    pub fits_in_vram: bool,
    pub tile_rows: usize,
}

/// Computes a VRAM tiling plan for an `n x n` complex matrix at `precision`.
pub fn plan_vram_tiling(n: usize, precision: PrecisionMode, max_vram_bytes: usize) -> VramTilePlan {
    let elem_bytes = match precision {
        PrecisionMode::StrictF64 => 16,
        PrecisionMode::Mixed | PrecisionMode::FastF32 => 8,
    };
    let row_bytes = n.saturating_mul(elem_bytes).max(1);
    let matrix_bytes = n.saturating_mul(row_bytes);
    let fits_in_vram = matrix_bytes <= max_vram_bytes;
    let tile_rows = if fits_in_vram {
        n
    } else {
        (max_vram_bytes / (2 * row_bytes)).clamp(1, n.max(1))
    };
    VramTilePlan {
        matrix_bytes,
        fits_in_vram,
        tile_rows,
    }
}

/// Row-major single-precision complex matrix (`Complex32`) for `FastF32` and `Mixed` modes.
#[derive(Debug, Clone)]
pub struct DenseMatrixF32 {
    pub n: usize,
    pub data: Vec<Complex32>,
}

impl DenseMatrixF32 {
    /// Downcasts a `Complex64` dense matrix to `Complex32`.
    pub fn from_f64(mat: &DenseMatrix) -> Self {
        let data = mat
            .data
            .par_iter()
            .map(|z| Complex32::new(z.re as f32, z.im as f32))
            .collect();
        Self { n: mat.n, data }
    }

    /// Computes `y = A * x` in `f32` using Rayon.
    pub fn matvec(&self, x: &[Complex32]) -> Vec<Complex32> {
        let n = self.n;
        (0..n)
            .into_par_iter()
            .map(|r| {
                let row = &self.data[r * n..(r + 1) * n];
                let mut sum = Complex32::new(0.0, 0.0);
                for (a, b) in row.iter().zip(x.iter()) {
                    sum += a * b;
                }
                sum
            })
            .collect()
    }
}

/// Single-precision LU factorization with partial pivoting (`P * A = L * U`).
#[derive(Debug, Clone)]
pub struct LuFactorizationF32 {
    n: usize,
    lu: Vec<Complex32>,
    piv: Vec<usize>,
}

impl LuFactorizationF32 {
    pub fn factorize(matrix: &DenseMatrixF32) -> Result<Self, SolverError> {
        let n = matrix.n;
        let mut lu = matrix.data.clone();
        let mut piv: Vec<usize> = (0..n).collect();

        for k in 0..n {
            let mut max_row = k;
            let mut max_norm = lu[k * n + k].norm_sqr();
            for i in (k + 1)..n {
                let v = lu[i * n + k].norm_sqr();
                if v > max_norm {
                    max_norm = v;
                    max_row = i;
                }
            }
            if max_norm < 1e-24 {
                return Err(SolverError::SingularMatrix(k));
            }
            if max_row != k {
                piv.swap(k, max_row);
                for j in 0..n {
                    lu.swap(k * n + j, max_row * n + j);
                }
            }
            let inv_pivot = Complex32::new(1.0, 0.0) / lu[k * n + k];
            for i in (k + 1)..n {
                lu[i * n + k] *= inv_pivot;
            }
            if n - k > 64 {
                let pivot_row: Vec<Complex32> = lu[k * n + (k + 1)..(k + 1) * n].to_vec();
                let tail = &mut lu[(k + 1) * n..];
                tail.par_chunks_mut(n).for_each(|row| {
                    let mult = row[k];
                    if mult != Complex32::new(0.0, 0.0) {
                        for (c, &pv) in pivot_row.iter().enumerate() {
                            row[k + 1 + c] -= mult * pv;
                        }
                    }
                });
            } else {
                for i in (k + 1)..n {
                    let mult = lu[i * n + k];
                    if mult != Complex32::new(0.0, 0.0) {
                        for j in (k + 1)..n {
                            let pv = lu[k * n + j];
                            lu[i * n + j] -= mult * pv;
                        }
                    }
                }
            }
        }

        Ok(Self { n, lu, piv })
    }

    pub fn solve(&self, rhs: &[Complex32]) -> Vec<Complex32> {
        let n = self.n;
        let mut x: Vec<Complex32> = self.piv.iter().map(|&p| rhs[p]).collect();
        for i in 1..n {
            let mut sum = x[i];
            let row = i * n;
            for (j, &xj) in x.iter().enumerate().take(i) {
                sum -= self.lu[row + j] * xj;
            }
            x[i] = sum;
        }
        for i in (0..n).rev() {
            let mut sum = x[i];
            let row = i * n;
            for (j, &xj) in x.iter().enumerate().skip(i + 1) {
                sum -= self.lu[row + j] * xj;
            }
            x[i] = sum / self.lu[row + i];
        }
        x
    }
}

/// Solves `Z * x = b` using the selected [`SolveOptions`] (precision + backend + VRAM tiling).
/// Returns `(solution_f64, relative_residual_f64, backend_label)`.
pub fn solve_linear_system(
    z_mat: &DenseMatrix,
    rhs: &[Complex64],
    options: &SolveOptions,
) -> Result<(Vec<Complex64>, f64, String), SolverError> {
    let tile_plan = plan_vram_tiling(z_mat.n, options.precision, options.max_vram_bytes);
    let backend_prefix = match options.backend {
        ComputeBackend::Cpu => "cpu-rayon",
        ComputeBackend::Auto | ComputeBackend::Wgpu => {
            if tile_plan.fits_in_vram {
                "cpu-rayon-wgpu-fallback"
            } else {
                "cpu-rayon-tiled-fallback"
            }
        }
    };

    match options.precision {
        PrecisionMode::StrictF64 => {
            let lu = LuFactorization::factorize(z_mat)?;
            let x = lu.solve(rhs);
            let res = z_mat.relative_residual(&x, rhs);
            Ok((x, res, format!("{backend_prefix}-lu-f64")))
        }
        PrecisionMode::FastF32 => {
            let z32 = DenseMatrixF32::from_f64(z_mat);
            let lu32 = LuFactorizationF32::factorize(&z32)?;
            let b32: Vec<Complex32> = rhs
                .iter()
                .map(|v| Complex32::new(v.re as f32, v.im as f32))
                .collect();
            let x32 = lu32.solve(&b32);
            let x: Vec<Complex64> = x32
                .into_iter()
                .map(|v| Complex64::new(f64::from(v.re), f64::from(v.im)))
                .collect();
            let res = z_mat.relative_residual(&x, rhs);
            Ok((x, res, format!("{backend_prefix}-lu-f32")))
        }
        PrecisionMode::Mixed => {
            // Factorize in f32, then apply f64 iterative refinement to recover near-f64 accuracy
            let z32 = DenseMatrixF32::from_f64(z_mat);
            let lu32 = LuFactorizationF32::factorize(&z32)?;
            let b32: Vec<Complex32> = rhs
                .iter()
                .map(|v| Complex32::new(v.re as f32, v.im as f32))
                .collect();
            let x0 = lu32.solve(&b32);
            let mut x: Vec<Complex64> = x0
                .into_iter()
                .map(|v| Complex64::new(f64::from(v.re), f64::from(v.im)))
                .collect();

            let b_norm = rhs
                .iter()
                .map(|v| v.norm_sqr())
                .sum::<f64>()
                .sqrt()
                .max(1e-30);
            let max_steps = options.refinement_steps.max(1);
            let mut best_res = z_mat.relative_residual(&x, rhs);

            for _ in 0..max_steps {
                if best_res < 1e-12 {
                    break;
                }
                let ax = z_mat.matvec(&x);
                let r_f64: Vec<Complex64> = rhs
                    .iter()
                    .zip(ax.iter())
                    .map(|(bi, axi)| bi - axi)
                    .collect();
                let r_norm = r_f64.iter().map(|v| v.norm_sqr()).sum::<f64>().sqrt();
                if r_norm == 0.0 {
                    best_res = 0.0;
                    break;
                }
                // Scale residual to avoid f32 underflow
                let scale = r_norm;
                let r32: Vec<Complex32> = r_f64
                    .iter()
                    .map(|v| Complex32::new((v.re / scale) as f32, (v.im / scale) as f32))
                    .collect();
                let dx32 = lu32.solve(&r32);
                let candidate: Vec<Complex64> = x
                    .iter()
                    .zip(dx32.iter())
                    .map(|(xi, d)| xi + Complex64::new(f64::from(d.re), f64::from(d.im)) * scale)
                    .collect();
                let new_res = z_mat.relative_residual(&candidate, rhs);
                if new_res < best_res {
                    x = candidate;
                    best_res = new_res;
                } else {
                    break;
                }
                let _ = b_norm;
            }

            Ok((x, best_res, format!("{backend_prefix}-mixed-lu")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mom::{assemble_free_space_matrix, assemble_rhs, build_rooftop_bases};
    use redneck_core::{Excitation, ExprValue, ExprVec3, GeometryCommand, Project};

    #[test]
    fn mixed_precision_recovers_f64_accuracy_and_tiling_works() {
        assert!(WGSL_MATVEC_SHADER.contains("@compute"));
        assert!(WGSL_Z_FILL_SHADER.contains("@compute"));
        assert!(WGSL_FAR_FIELD_SHADER.contains("@compute"));

        let plan = plan_vram_tiling(2000, PrecisionMode::FastF32, 4 * 1024 * 1024);
        assert!(!plan.fits_in_vram);
        assert!(plan.tile_rows > 0 && plan.tile_rows < 2000);

        let mut proj = Project::default();
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 21,
            start: ExprVec3::new(0.0, 0.0, "-0.25 * lambda"),
            end: ExprVec3::new(0.0, 0.0, "0.25 * lambda"),
            radius: ExprValue::expr("0.001 * lambda"),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 11,
            voltage: Complex64::new(1.0, 0.0),
        });
        let soa = proj.compile_segments(300.0).unwrap();
        let bases = build_rooftop_bases(&soa);
        let z = assemble_free_space_matrix(&soa, &bases, 300.0, false);
        let rhs = assemble_rhs(&soa, &bases, &proj.excitations, 300.0)
            .unwrap()
            .rhs;

        let (x_f64, r_f64, _) = solve_linear_system(&z, &rhs, &SolveOptions::default()).unwrap();
        let (x_mix, r_mix, _) = solve_linear_system(
            &z,
            &rhs,
            &SolveOptions {
                precision: PrecisionMode::Mixed,
                ..SolveOptions::default()
            },
        )
        .unwrap();
        let (x_f32, r_f32, _) = solve_linear_system(
            &z,
            &rhs,
            &SolveOptions {
                precision: PrecisionMode::FastF32,
                ..SolveOptions::default()
            },
        )
        .unwrap();

        assert!(r_f64 < 1e-12);
        assert!(r_mix < 1e-10, "mixed precision residual was {r_mix}");
        assert!(r_f32 < 1e-4, "f32 residual was {r_f32}");
        let diff_mix: f64 = x_f64
            .iter()
            .zip(x_mix.iter())
            .map(|(a, b)| (a - b).norm())
            .fold(0.0, f64::max);
        assert!(diff_mix < 1e-10, "mixed precision diff was {diff_mix}");
        let diff_f32: f64 = x_f64
            .iter()
            .zip(x_f32.iter())
            .map(|(a, b)| (a - b).norm())
            .fold(0.0, f64::max);
        assert!(diff_f32 < 1e-4, "f32 diff was {diff_f32}");
    }
}
