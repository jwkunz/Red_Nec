//! Planar and rotational symmetry detection and block-diagonalized solver.

use num_complex::Complex64;
use redneck_core::{SegmentSoA, Vec3};

use crate::error::SolverError;
use crate::linalg::{DenseMatrix, LuFactorization};
use crate::mom::RooftopBasis;

/// Detected planar reflection symmetry across a coordinate plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymmetryPlane {
    /// Reflection across the `x = 0` plane (`x -> -x`).
    PlaneX,
    /// Reflection across the `y = 0` plane (`y -> -y`).
    PlaneY,
    /// Reflection across the `z = 0` plane (`z -> -z`).
    PlaneZ,
}

impl SymmetryPlane {
    #[inline]
    fn mirror(self, p: Vec3) -> Vec3 {
        match self {
            Self::PlaneX => Vec3::new(-p.x, p.y, p.z),
            Self::PlaneY => Vec3::new(p.x, -p.y, p.z),
            Self::PlaneZ => Vec3::new(p.x, p.y, -p.z),
        }
    }
}

/// Pairing of rooftop basis indices under a planar reflection involution `P` (`P^2 = I`).
#[derive(Debug, Clone)]
pub struct PlanarSymmetry {
    pub plane: SymmetryPlane,
    /// Pairs `(i, j, sign)` where `i < j` and `P(basis_i) = sign * basis_j`.
    pub pairs: Vec<(usize, usize, f64)>,
    /// Self-mapped bases `(i, sign)` where `P(basis_i) = sign * basis_i` (`sign` is `+1` or `-1`).
    pub fixed: Vec<(usize, f64)>,
}

impl PlanarSymmetry {
    /// Attempts to detect planar reflection symmetry over the rooftop basis set.
    /// Returns `Some(PlanarSymmetry)` if the entire basis set is invariant under a coordinate plane.
    pub fn detect(soa: &SegmentSoA, bases: &[RooftopBasis], allow_z: bool) -> Option<Self> {
        let candidates = if allow_z {
            vec![
                SymmetryPlane::PlaneX,
                SymmetryPlane::PlaneY,
                SymmetryPlane::PlaneZ,
            ]
        } else {
            vec![SymmetryPlane::PlaneX, SymmetryPlane::PlaneY]
        };
        for plane in candidates {
            if let Some(sym) = Self::detect_for_plane(soa, bases, plane) {
                // Only exploit symmetry when at least one pair exists
                if !sym.pairs.is_empty() {
                    return Some(sym);
                }
            }
        }
        None
    }

    fn detect_for_plane(
        soa: &SegmentSoA,
        bases: &[RooftopBasis],
        plane: SymmetryPlane,
    ) -> Option<Self> {
        let n_seg = soa.len();
        // Build segment mirror mapping: seg_map[i] = (mirrored_seg, orient_sign)
        let mut seg_map = vec![(0usize, 1.0_f64); n_seg];
        for (i, entry) in seg_map.iter_mut().enumerate() {
            let mp1 = plane.mirror(soa.start(i));
            let mp2 = plane.mirror(soa.end(i));
            let tol = (1e-4 * soa.length[i]).max(1e-7);
            let mut found = None;
            for j in 0..n_seg {
                if (soa.radius[i] - soa.radius[j]).abs() > tol {
                    continue;
                }
                if soa.start(j).dist(mp1) <= tol && soa.end(j).dist(mp2) <= tol {
                    found = Some((j, 1.0));
                    break;
                }
                if soa.start(j).dist(mp2) <= tol && soa.end(j).dist(mp1) <= tol {
                    found = Some((j, -1.0));
                    break;
                }
            }
            *entry = found?;
        }

        let m = bases.len();
        let mut basis_map = vec![(0usize, 1.0_f64); m];
        for (p, &bp) in bases.iter().enumerate() {
            let (m_plus, o_plus) = seg_map[bp.seg_plus];
            let s_plus = bp.sign_plus * o_plus;
            let m_minus_opt = bp.seg_minus.map(|sm| {
                let (mm, om) = seg_map[sm];
                (mm, bp.sign_minus * om)
            });

            let mut matched = None;
            for (q, &bq) in bases.iter().enumerate() {
                match (m_minus_opt, bq.seg_minus) {
                    (Some((m_minus, s_minus)), Some(bq_minus)) => {
                        if bq.seg_plus == m_plus
                            && bq_minus == m_minus
                            && (bq.sign_plus - s_plus).abs() < 0.5
                            && (bq.sign_minus - s_minus).abs() < 0.5
                        {
                            matched = Some((q, 1.0));
                            break;
                        }
                        if bq.seg_plus == m_minus
                            && bq_minus == m_plus
                            && (bq.sign_plus + s_minus).abs() < 0.5
                            && (bq.sign_minus + s_plus).abs() < 0.5
                        {
                            matched = Some((q, -1.0));
                            break;
                        }
                    }
                    (None, None)
                        if bq.seg_plus == m_plus && (bq.sign_plus - s_plus).abs() < 0.5 =>
                    {
                        matched = Some((q, 1.0));
                        break;
                    }
                    _ => {}
                }
            }
            basis_map[p] = matched?;
        }

        let mut pairs = Vec::new();
        let mut fixed = Vec::new();
        let mut visited = vec![false; m];
        for i in 0..m {
            if visited[i] {
                continue;
            }
            let (j, sign) = basis_map[i];
            if i == j {
                visited[i] = true;
                fixed.push((i, sign));
            } else {
                let (back, back_sign) = basis_map[j];
                if back != i || (back_sign - sign).abs() > 0.5 {
                    return None;
                }
                visited[i] = true;
                visited[j] = true;
                pairs.push((i, j, sign));
            }
        }

        Some(Self {
            plane,
            pairs,
            fixed,
        })
    }

    /// Solves `Z * x = b` by block-diagonalizing `Z` into even (`+1`) and odd (`-1`)
    /// symmetry subspaces, reducing LU cost by ~4x for large symmetric structures.
    pub fn solve_block_diagonal(
        &self,
        z_mat: &DenseMatrix,
        rhs: &[Complex64],
    ) -> Result<Vec<Complex64>, SolverError> {
        let m = z_mat.n;
        // Verify Z commutes with symmetry on a quick sample; if loads broke symmetry, fall back.
        let inv_sqrt2 = std::f64::consts::FRAC_1_SQRT_2;

        // Build orthonormal basis vectors for Even (+1) and Odd (-1) subspaces.
        // Each basis vector is sparse with 1 or 2 non-zeros.
        let mut even_modes: Vec<Vec<(usize, f64)>> = Vec::new();
        let mut odd_modes: Vec<Vec<(usize, f64)>> = Vec::new();

        for &(i, j, sign) in &self.pairs {
            even_modes.push(vec![(i, inv_sqrt2), (j, sign * inv_sqrt2)]);
            odd_modes.push(vec![(i, inv_sqrt2), (j, -sign * inv_sqrt2)]);
        }
        for &(i, sign) in &self.fixed {
            if sign > 0.0 {
                even_modes.push(vec![(i, 1.0)]);
            } else {
                odd_modes.push(vec![(i, 1.0)]);
            }
        }

        // Verify cross-block coupling is negligible (e.g., asymmetric loads)
        if !even_modes.is_empty() && !odd_modes.is_empty() {
            let cross = project_entry(z_mat, &even_modes[0], &odd_modes[0]).norm();
            let diag = project_entry(z_mat, &even_modes[0], &even_modes[0])
                .norm()
                .max(1e-12);
            if cross / diag > 1e-6 {
                let lu = LuFactorization::factorize(z_mat)?;
                return Ok(lu.solve(rhs));
            }
        }

        let mut x = vec![Complex64::new(0.0, 0.0); m];
        for modes in [&even_modes, &odd_modes] {
            let d = modes.len();
            if d == 0 {
                continue;
            }
            let mut z_sub = DenseMatrix::zeros(d);
            let mut b_sub = vec![Complex64::new(0.0, 0.0); d];
            for (r, row_mode) in modes.iter().enumerate() {
                let mut br = Complex64::new(0.0, 0.0);
                for &(idx, w) in row_mode {
                    br += rhs[idx] * w;
                }
                b_sub[r] = br;
                for (c, col_mode) in modes.iter().enumerate() {
                    z_sub.set(r, c, project_entry(z_mat, row_mode, col_mode));
                }
            }
            let lu = LuFactorization::factorize(&z_sub)?;
            let x_sub = lu.solve(&b_sub);
            for (mode, &coeff) in modes.iter().zip(x_sub.iter()) {
                for &(idx, w) in mode {
                    x[idx] += coeff * w;
                }
            }
        }

        Ok(x)
    }
}

#[inline]
fn project_entry(
    z_mat: &DenseMatrix,
    row_mode: &[(usize, f64)],
    col_mode: &[(usize, f64)],
) -> Complex64 {
    let mut sum = Complex64::new(0.0, 0.0);
    for &(r, wr) in row_mode {
        for &(c, wc) in col_mode {
            sum += z_mat.get(r, c) * (wr * wc);
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mom::{assemble_free_space_matrix, build_rooftop_bases};
    use redneck_core::{ExprValue, ExprVec3, GeometryCommand, Project};

    #[test]
    fn planar_symmetry_matches_direct_lu() {
        let mut proj = Project::default();
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 7,
            start: ExprVec3::new(0.0, 0.0, "-0.25 * lambda"),
            end: ExprVec3::new(0.0, 0.0, "0.25 * lambda"),
            radius: ExprValue::expr("0.001 * lambda"),
            length_ratio: None,
            radius_ratio: None,
        });
        let soa = proj.compile_segments(300.0).unwrap();
        let bases = build_rooftop_bases(&soa);
        let sym = PlanarSymmetry::detect(&soa, &bases, true).unwrap();
        let z = assemble_free_space_matrix(&soa, &bases, 300.0, false);
        let mut rhs = vec![Complex64::new(0.0, 0.0); bases.len()];
        rhs[bases.len() / 2] = Complex64::new(1.0, 0.0);
        let x_sym = sym.solve_block_diagonal(&z, &rhs).unwrap();
        let res = z.relative_residual(&x_sym, &rhs);
        assert!(res < 1e-12, "symmetry residual was {res}");
    }
}
