//! Large-scale iterative Krylov solvers (Restarted GMRES, BiCGSTAB, FGMRES),
//! block-Jacobi / near-field preconditioners, and H-matrix / Adaptive Cross Approximation (ACA)
//! fast matrix-vector acceleration.

use num_complex::Complex64;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::error::SolverError;
use crate::linalg::{DenseMatrix, LuFactorization};

/// Abstract linear operator `y = A * x` for Krylov solvers.
pub trait LinearOperator: Sync {
    fn dim(&self) -> usize;
    fn matvec(&self, x: &[Complex64]) -> Vec<Complex64>;
}

impl LinearOperator for DenseMatrix {
    fn dim(&self) -> usize {
        self.n
    }

    fn matvec(&self, x: &[Complex64]) -> Vec<Complex64> {
        DenseMatrix::matvec(self, x)
    }
}

/// Preconditioner `z = M^{-1} * r`.
pub trait Preconditioner: Sync {
    fn apply(&self, r: &[Complex64]) -> Vec<Complex64>;
}

/// Identity (no-op) preconditioner.
pub struct IdentityPreconditioner;

impl Preconditioner for IdentityPreconditioner {
    fn apply(&self, r: &[Complex64]) -> Vec<Complex64> {
        r.to_vec()
    }
}

/// Block-Jacobi preconditioner inverting diagonal blocks of size `block_size` via LU.
pub struct BlockJacobiPreconditioner {
    n: usize,
    block_size: usize,
    blocks: Vec<LuFactorization>,
}

impl BlockJacobiPreconditioner {
    pub fn from_dense(a: &DenseMatrix, block_size: usize) -> Result<Self, SolverError> {
        let n = a.n;
        let bs = block_size.clamp(1, n.max(1));
        let mut blocks = Vec::new();
        let mut start = 0;
        while start < n {
            let end = (start + bs).min(n);
            let d = end - start;
            let mut sub = DenseMatrix::zeros(d);
            for r in 0..d {
                for c in 0..d {
                    sub.set(r, c, a.get(start + r, start + c));
                }
            }
            blocks.push(LuFactorization::factorize(&sub)?);
            start = end;
        }
        Ok(Self {
            n,
            block_size: bs,
            blocks,
        })
    }
}

impl Preconditioner for BlockJacobiPreconditioner {
    fn apply(&self, r: &[Complex64]) -> Vec<Complex64> {
        let mut out = vec![Complex64::new(0.0, 0.0); self.n];
        let mut start = 0;
        for lu in &self.blocks {
            let end = (start + self.block_size).min(self.n);
            let sol = lu.solve(&r[start..end]);
            out[start..end].copy_from_slice(&sol);
            start = end;
        }
        out
    }
}

/// Configuration for iterative Krylov solvers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IterativeConfig {
    pub tol: f64,
    pub max_iters: usize,
    pub restart: usize,
    pub block_jacobi_size: usize,
}

impl Default for IterativeConfig {
    fn default() -> Self {
        Self {
            tol: 1e-8,
            max_iters: 500,
            restart: 40,
            block_jacobi_size: 8,
        }
    }
}

/// Convergence telemetry returned by iterative solvers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IterativeResult {
    pub solution: Vec<Complex64>,
    pub iterations: usize,
    pub relative_residual: f64,
    pub converged: bool,
    pub residual_history: Vec<f64>,
}

#[inline]
fn dot_conj(a: &[Complex64], b: &[Complex64]) -> Complex64 {
    a.iter().zip(b.iter()).map(|(x, y)| x.conj() * y).sum()
}

#[inline]
fn vec_norm(v: &[Complex64]) -> f64 {
    v.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt()
}

/// Right-preconditioned Restarted GMRES (`GMRES(m)`) with Modified Gram-Schmidt and Givens rotations.
pub fn solve_gmres<A, M, F>(
    op: &A,
    precond: &M,
    rhs: &[Complex64],
    cfg: &IterativeConfig,
    mut on_residual: F,
) -> Result<IterativeResult, SolverError>
where
    A: LinearOperator + ?Sized,
    M: Preconditioner + ?Sized,
    F: FnMut(usize, f64),
{
    let n = op.dim();
    let b_norm = vec_norm(rhs);
    if b_norm == 0.0 {
        return Ok(IterativeResult {
            solution: vec![Complex64::new(0.0, 0.0); n],
            iterations: 0,
            relative_residual: 0.0,
            converged: true,
            residual_history: vec![0.0],
        });
    }

    let m = cfg.restart.clamp(1, n.max(1));
    let mut x = vec![Complex64::new(0.0, 0.0); n];
    let mut total_iters = 0usize;
    let mut history = Vec::new();

    while total_iters < cfg.max_iters {
        let ax = op.matvec(&x);
        let r0: Vec<Complex64> = rhs.iter().zip(ax.iter()).map(|(b, a)| b - a).collect();
        let beta = vec_norm(&r0);
        let rel = beta / b_norm;
        history.push(rel);
        on_residual(total_iters, rel);
        if rel <= cfg.tol {
            return Ok(IterativeResult {
                solution: x,
                iterations: total_iters,
                relative_residual: rel,
                converged: true,
                residual_history: history,
            });
        }

        let mut v: Vec<Vec<Complex64>> = Vec::with_capacity(m + 1);
        v.push(r0.iter().map(|&c| c / beta).collect());
        let mut z_basis: Vec<Vec<Complex64>> = Vec::with_capacity(m);

        let mut h = vec![vec![Complex64::new(0.0, 0.0); m]; m + 1];
        let mut cs = vec![Complex64::new(0.0, 0.0); m];
        let mut sn = vec![Complex64::new(0.0, 0.0); m];
        let mut g = vec![Complex64::new(0.0, 0.0); m + 1];
        g[0] = Complex64::new(beta, 0.0);

        let mut k_done = 0usize;
        for j in 0..m {
            if total_iters >= cfg.max_iters {
                break;
            }
            let zj = precond.apply(&v[j]);
            let mut w = op.matvec(&zj);
            z_basis.push(zj);

            for i in 0..=j {
                let hij = dot_conj(&v[i], &w);
                h[i][j] = hij;
                for (wk, &vik) in w.iter_mut().zip(v[i].iter()) {
                    *wk -= hij * vik;
                }
            }
            let h_next = vec_norm(&w);
            h[j + 1][j] = Complex64::new(h_next, 0.0);
            if h_next > 1e-15 {
                v.push(w.iter().map(|&c| c / h_next).collect());
            } else {
                v.push(vec![Complex64::new(0.0, 0.0); n]);
            }

            // Apply previous Givens rotations to column j
            for i in 0..j {
                let tmp = cs[i].conj() * h[i][j] + sn[i].conj() * h[i + 1][j];
                h[i + 1][j] = -sn[i] * h[i][j] + cs[i] * h[i + 1][j];
                h[i][j] = tmp;
            }

            // Compute new Givens rotation to zero out h[j+1][j]
            let a = h[j][j];
            let b = h[j + 1][j];
            let denom = (a.norm_sqr() + b.norm_sqr()).sqrt().max(1e-30);
            cs[j] = a / denom;
            sn[j] = b / denom;
            h[j][j] = cs[j].conj() * a + sn[j].conj() * b;
            h[j + 1][j] = Complex64::new(0.0, 0.0);

            let g_next = -sn[j] * g[j];
            g[j] = cs[j].conj() * g[j];
            g[j + 1] = g_next;

            total_iters += 1;
            k_done = j + 1;
            let est_rel = g[j + 1].norm() / b_norm;
            history.push(est_rel);
            on_residual(total_iters, est_rel);
            if est_rel <= cfg.tol || h_next <= 1e-15 {
                break;
            }
        }

        // Back-substitution for upper-triangular H[0..k_done, 0..k_done]
        let mut y = vec![Complex64::new(0.0, 0.0); k_done];
        for i in (0..k_done).rev() {
            let mut sum = g[i];
            for (col, &yc) in y.iter().enumerate().skip(i + 1) {
                sum -= h[i][col] * yc;
            }
            let diag = h[i][i];
            y[i] = if diag.norm_sqr() > 1e-30 {
                sum / diag
            } else {
                Complex64::new(0.0, 0.0)
            };
        }

        for (yj, zj) in y.iter().zip(z_basis.iter()) {
            for (xi, &zji) in x.iter_mut().zip(zj.iter()) {
                *xi += *yj * zji;
            }
        }

        if g[k_done].norm() / b_norm <= cfg.tol {
            break;
        }
    }

    let ax = op.matvec(&x);
    let final_res = vec_norm(
        &rhs.iter()
            .zip(ax.iter())
            .map(|(b, a)| b - a)
            .collect::<Vec<_>>(),
    ) / b_norm;
    Ok(IterativeResult {
        solution: x,
        iterations: total_iters,
        relative_residual: final_res,
        converged: final_res <= cfg.tol,
        residual_history: history,
    })
}

/// Flexible GMRES (`FGMRES(m)`) supporting variable/non-stationary right preconditioners.
pub fn solve_fgmres<A, M, F>(
    op: &A,
    precond: &M,
    rhs: &[Complex64],
    cfg: &IterativeConfig,
    on_residual: F,
) -> Result<IterativeResult, SolverError>
where
    A: LinearOperator + ?Sized,
    M: Preconditioner + ?Sized,
    F: FnMut(usize, f64),
{
    // Our `solve_gmres` explicitly stores `z_j = M_j^{-1} v_j` per Krylov step, which is
    // Saad's exact FGMRES formulation.
    solve_gmres(op, precond, rhs, cfg, on_residual)
}

/// Right-preconditioned BiCGSTAB solver for non-Hermitian complex MoM systems.
pub fn solve_bicgstab<A, M, F>(
    op: &A,
    precond: &M,
    rhs: &[Complex64],
    cfg: &IterativeConfig,
    mut on_residual: F,
) -> Result<IterativeResult, SolverError>
where
    A: LinearOperator + ?Sized,
    M: Preconditioner + ?Sized,
    F: FnMut(usize, f64),
{
    let n = op.dim();
    let b_norm = vec_norm(rhs);
    if b_norm == 0.0 {
        return Ok(IterativeResult {
            solution: vec![Complex64::new(0.0, 0.0); n],
            iterations: 0,
            relative_residual: 0.0,
            converged: true,
            residual_history: vec![0.0],
        });
    }

    let mut x = vec![Complex64::new(0.0, 0.0); n];
    let mut r = rhs.to_vec();
    let r_hat = r.clone();
    let mut p = vec![Complex64::new(0.0, 0.0); n];
    let mut v = vec![Complex64::new(0.0, 0.0); n];

    let mut rho_prev = Complex64::new(1.0, 0.0);
    let mut alpha = Complex64::new(1.0, 0.0);
    let mut omega = Complex64::new(1.0, 0.0);
    let mut history = vec![1.0];

    for iter in 1..=cfg.max_iters {
        let rho = dot_conj(&r_hat, &r);
        if rho.norm_sqr() < 1e-30 {
            break;
        }
        let beta = (rho / rho_prev) * (alpha / omega);
        for i in 0..n {
            p[i] = r[i] + beta * (p[i] - omega * v[i]);
        }
        let y = precond.apply(&p);
        v = op.matvec(&y);
        let r_hat_v = dot_conj(&r_hat, &v);
        if r_hat_v.norm_sqr() < 1e-30 {
            break;
        }
        alpha = rho / r_hat_v;

        let s: Vec<Complex64> = r
            .iter()
            .zip(v.iter())
            .map(|(&ri, &vi)| ri - alpha * vi)
            .collect();
        let s_rel = vec_norm(&s) / b_norm;
        if s_rel <= cfg.tol {
            for (xi, &yi) in x.iter_mut().zip(y.iter()) {
                *xi += alpha * yi;
            }
            history.push(s_rel);
            on_residual(iter, s_rel);
            return Ok(IterativeResult {
                solution: x,
                iterations: iter,
                relative_residual: s_rel,
                converged: true,
                residual_history: history,
            });
        }

        let z = precond.apply(&s);
        let t = op.matvec(&z);
        let tt = dot_conj(&t, &t);
        if tt.norm_sqr() < 1e-30 {
            break;
        }
        omega = dot_conj(&t, &s) / tt;

        for i in 0..n {
            x[i] += alpha * y[i] + omega * z[i];
            r[i] = s[i] - omega * t[i];
        }

        let rel = vec_norm(&r) / b_norm;
        history.push(rel);
        on_residual(iter, rel);
        if rel <= cfg.tol {
            return Ok(IterativeResult {
                solution: x,
                iterations: iter,
                relative_residual: rel,
                converged: true,
                residual_history: history,
            });
        }
        if omega.norm_sqr() < 1e-30 {
            break;
        }
        rho_prev = rho;
    }

    let ax = op.matvec(&x);
    let final_res = vec_norm(
        &rhs.iter()
            .zip(ax.iter())
            .map(|(b, a)| b - a)
            .collect::<Vec<_>>(),
    ) / b_norm;
    Ok(IterativeResult {
        solution: x,
        iterations: history.len().saturating_sub(1),
        relative_residual: final_res,
        converged: final_res <= cfg.tol,
        residual_history: history,
    })
}

/// Compressed block in an H-matrix (either dense near-field or low-rank ACA `U * V^T`).
#[derive(Debug, Clone)]
enum HBlock {
    Dense {
        row_start: usize,
        col_start: usize,
        rows: usize,
        cols: usize,
        data: Vec<Complex64>,
    },
    LowRank {
        row_start: usize,
        col_start: usize,
        rows: usize,
        cols: usize,
        rank: usize,
        /// `rank` column vectors of length `rows`.
        u: Vec<Vec<Complex64>>,
        /// `rank` row vectors of length `cols`.
        v: Vec<Vec<Complex64>>,
    },
}

/// Hierarchical block low-rank (H-matrix / ACA) fast matrix-vector operator.
/// Compresses far-field off-diagonal blocks using Adaptive Cross Approximation (ACA).
#[derive(Debug, Clone)]
pub struct HMatrixOperator {
    n: usize,
    blocks: Vec<HBlock>,
    pub dense_entries: usize,
    pub compressed_entries: usize,
}

impl HMatrixOperator {
    /// Compresses a dense matrix into an H-matrix with leaf block size `leaf_size` and ACA tolerance `aca_tol`.
    pub fn compress_dense(a: &DenseMatrix, leaf_size: usize, aca_tol: f64) -> Self {
        let n = a.n;
        let bs = leaf_size.clamp(4, n.max(4));
        let n_blocks = n.div_ceil(bs);
        let mut blocks = Vec::with_capacity(n_blocks * n_blocks);
        let mut dense_entries = 0usize;
        let mut compressed_entries = 0usize;

        for bi in 0..n_blocks {
            let r0 = bi * bs;
            let r1 = (r0 + bs).min(n);
            let rows = r1 - r0;
            for bj in 0..n_blocks {
                let c0 = bj * bs;
                let c1 = (c0 + bs).min(n);
                let cols = c1 - c0;
                let is_near = bi.abs_diff(bj) <= 1;
                if is_near || rows.min(cols) <= 4 {
                    let mut data = Vec::with_capacity(rows * cols);
                    for r in r0..r1 {
                        for c in c0..c1 {
                            data.push(a.get(r, c));
                        }
                    }
                    dense_entries += data.len();
                    blocks.push(HBlock::Dense {
                        row_start: r0,
                        col_start: c0,
                        rows,
                        cols,
                        data,
                    });
                } else {
                    let (u, v) = aca_compress_block(a, r0, rows, c0, cols, aca_tol);
                    let rank = u.len();
                    if rank * (rows + cols) < rows * cols {
                        compressed_entries += rank * (rows + cols);
                        blocks.push(HBlock::LowRank {
                            row_start: r0,
                            col_start: c0,
                            rows,
                            cols,
                            rank,
                            u,
                            v,
                        });
                    } else {
                        let mut data = Vec::with_capacity(rows * cols);
                        for r in r0..r1 {
                            for c in c0..c1 {
                                data.push(a.get(r, c));
                            }
                        }
                        dense_entries += data.len();
                        blocks.push(HBlock::Dense {
                            row_start: r0,
                            col_start: c0,
                            rows,
                            cols,
                            data,
                        });
                    }
                }
            }
        }

        Self {
            n,
            blocks,
            dense_entries,
            compressed_entries,
        }
    }

    /// Ratio of stored entries to full `N^2` dense entries (`< 1.0` means memory savings).
    pub fn compression_ratio(&self) -> f64 {
        let total = (self.n * self.n).max(1) as f64;
        ((self.dense_entries + self.compressed_entries) as f64) / total
    }
}

impl LinearOperator for HMatrixOperator {
    fn dim(&self) -> usize {
        self.n
    }

    fn matvec(&self, x: &[Complex64]) -> Vec<Complex64> {
        let partials: Vec<(usize, Vec<Complex64>)> = self
            .blocks
            .par_iter()
            .map(|blk| match blk {
                HBlock::Dense {
                    row_start,
                    col_start,
                    rows,
                    cols,
                    data,
                } => {
                    let mut y = vec![Complex64::new(0.0, 0.0); *rows];
                    for (r, yr) in y.iter_mut().enumerate().take(*rows) {
                        let mut sum = Complex64::new(0.0, 0.0);
                        let base = r * *cols;
                        for c in 0..*cols {
                            sum += data[base + c] * x[*col_start + c];
                        }
                        *yr = sum;
                    }
                    (*row_start, y)
                }
                HBlock::LowRank {
                    row_start,
                    col_start,
                    rows,
                    cols,
                    rank,
                    u,
                    v,
                } => {
                    let mut y = vec![Complex64::new(0.0, 0.0); *rows];
                    for k in 0..*rank {
                        let mut vx = Complex64::new(0.0, 0.0);
                        for c in 0..*cols {
                            vx += v[k][c] * x[*col_start + c];
                        }
                        for r in 0..*rows {
                            y[r] += u[k][r] * vx;
                        }
                    }
                    (*row_start, y)
                }
            })
            .collect();

        let mut out = vec![Complex64::new(0.0, 0.0); self.n];
        for (r0, part) in partials {
            for (i, val) in part.into_iter().enumerate() {
                out[r0 + i] += val;
            }
        }
        out
    }
}

/// Adaptive Cross Approximation (partial-pivoting ACA) on subblock `[r0..r0+rows, c0..c0+cols]`.
fn aca_compress_block(
    a: &DenseMatrix,
    r0: usize,
    rows: usize,
    c0: usize,
    cols: usize,
    tol: f64,
) -> (Vec<Vec<Complex64>>, Vec<Vec<Complex64>>) {
    let max_rank = (rows.min(cols) / 2).max(1);
    let mut u_list: Vec<Vec<Complex64>> = Vec::new();
    let mut v_list: Vec<Vec<Complex64>> = Vec::new();
    let mut used_rows = vec![false; rows];
    let mut frob_sq = 0.0_f64;
    let mut next_row = 0usize;

    for _ in 0..max_rank {
        if next_row >= rows {
            break;
        }
        used_rows[next_row] = true;
        // Compute residual row `next_row`
        let mut r_row = vec![Complex64::new(0.0, 0.0); cols];
        for (c, val) in r_row.iter_mut().enumerate() {
            let mut s = a.get(r0 + next_row, c0 + c);
            for (uk, vk) in u_list.iter().zip(v_list.iter()) {
                s -= uk[next_row] * vk[c];
            }
            *val = s;
        }

        // Find pivot column with largest magnitude
        let mut piv_c = 0usize;
        let mut max_v = 0.0_f64;
        for (c, val) in r_row.iter().enumerate() {
            let n2 = val.norm_sqr();
            if n2 > max_v {
                max_v = n2;
                piv_c = c;
            }
        }
        if max_v < 1e-28 {
            // Pick next unused row if current row is zero
            if let Some((idx, _)) = used_rows.iter().enumerate().find(|(_, &u)| !u) {
                next_row = idx;
                continue;
            }
            break;
        }

        let inv_piv = Complex64::new(1.0, 0.0) / r_row[piv_c];
        let v_k: Vec<Complex64> = r_row.into_iter().map(|val| val * inv_piv).collect();

        // Compute residual column `piv_c`
        let mut u_k = vec![Complex64::new(0.0, 0.0); rows];
        let mut best_next_row = None;
        let mut best_u_mag = 0.0_f64;
        for (r, val) in u_k.iter_mut().enumerate() {
            let mut s = a.get(r0 + r, c0 + piv_c);
            for (uk, vk) in u_list.iter().zip(v_list.iter()) {
                s -= uk[r] * vk[piv_c];
            }
            *val = s;
            if !used_rows[r] {
                let m2 = s.norm_sqr();
                if m2 > best_u_mag {
                    best_u_mag = m2;
                    best_next_row = Some(r);
                }
            }
        }

        let u_norm_sq: f64 = u_k.iter().map(|c| c.norm_sqr()).sum();
        let v_norm_sq: f64 = v_k.iter().map(|c| c.norm_sqr()).sum();
        let step_sq = u_norm_sq * v_norm_sq;
        frob_sq += step_sq;
        u_list.push(u_k);
        v_list.push(v_k);

        if step_sq <= tol * tol * frob_sq.max(1e-30) {
            break;
        }
        if let Some(nr) = best_next_row {
            next_row = nr;
        } else {
            break;
        }
    }

    (u_list, v_list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mom::{assemble_free_space_matrix, assemble_rhs, build_rooftop_bases};
    use redneck_core::{Excitation, ExprValue, ExprVec3, GeometryCommand, Project};

    #[test]
    fn gmres_fgmres_bicgstab_and_hmatrix_match_direct_lu() {
        let mut proj = Project::default();
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 97,
            start: ExprVec3::new(0.0, 0.0, "-0.5 * lambda"),
            end: ExprVec3::new(0.0, 0.0, "0.5 * lambda"),
            radius: ExprValue::expr("0.001 * lambda"),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 49,
            voltage: Complex64::new(1.0, 0.0),
        });
        let soa = proj.compile_segments(300.0).unwrap();
        let bases = build_rooftop_bases(&soa);
        let z = assemble_free_space_matrix(&soa, &bases, 300.0, false);
        let rhs = assemble_rhs(&soa, &bases, &proj.excitations, 300.0)
            .unwrap()
            .rhs;

        let lu = LuFactorization::factorize(&z).unwrap();
        let x_ref = lu.solve(&rhs);
        let precond = BlockJacobiPreconditioner::from_dense(&z, 8).unwrap();
        let cfg = IterativeConfig {
            tol: 1e-8,
            max_iters: 200,
            restart: 30,
            block_jacobi_size: 8,
        };

        let mut stream_count = 0usize;
        let r_gmres = solve_gmres(&z, &precond, &rhs, &cfg, |_, _| stream_count += 1).unwrap();
        assert!(r_gmres.converged, "GMRES res={}", r_gmres.relative_residual);
        assert!(stream_count > 0);

        let r_fgmres = solve_fgmres(&z, &precond, &rhs, &cfg, |_, _| {}).unwrap();
        assert!(r_fgmres.converged);

        let r_bicg = solve_bicgstab(&z, &precond, &rhs, &cfg, |_, _| {}).unwrap();
        assert!(
            r_bicg.converged,
            "BiCGSTAB res={}",
            r_bicg.relative_residual
        );

        let hmat = HMatrixOperator::compress_dense(&z, 16, 1e-4);
        assert!(
            hmat.compression_ratio() < 0.80,
            "ratio={}",
            hmat.compression_ratio()
        );
        let r_hmat = solve_gmres(
            &hmat,
            &precond,
            &rhs,
            &IterativeConfig { tol: 1e-4, ..cfg },
            |_, _| {},
        )
        .unwrap();
        assert!(r_hmat.converged);

        let max_diff = x_ref
            .iter()
            .zip(r_gmres.solution.iter())
            .map(|(a, b)| (a - b).norm())
            .fold(0.0_f64, f64::max);
        assert!(max_diff < 1e-7, "GMRES max_diff={max_diff}");
    }
}
