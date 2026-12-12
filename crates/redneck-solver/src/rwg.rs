//! Legacy NEC surface patches (`SP`/`SM` MFIE) and Rao-Wilton-Glisson (RWG)
//! triangular surface mesh EFIE / CFIE solver with wire-to-surface junction detection.

use std::collections::HashMap;
use std::f64::consts::PI;

use num_complex::Complex64;
use rayon::prelude::*;
use redneck_core::{SegmentSoA, SurfacePatch, TriMesh, Vec3, SPEED_OF_LIGHT};
use serde::{Deserialize, Serialize};

use crate::error::SolverError;
use crate::linalg::{DenseMatrix, LuFactorization};
use crate::mom::{EPS0, ETA0, MU0};

/// An interior edge shared by two triangles `tri_plus` and `tri_minus` defining one RWG basis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RwgBasis {
    pub edge_verts: (usize, usize),
    pub edge_length: f64,
    pub tri_plus: usize,
    pub free_vert_plus: usize,
    pub area_plus: f64,
    pub tri_minus: usize,
    pub free_vert_minus: usize,
    pub area_minus: f64,
}

/// Wire-to-surface attachment junction linking a wire segment endpoint to a mesh vertex.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WireSurfaceJunction {
    pub segment_index: usize,
    pub is_segment_end: bool,
    pub mesh_vertex: usize,
    pub distance_m: f64,
}

/// Integral equation formulation for RWG surface solves.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SurfaceFormulation {
    /// Electric Field Integral Equation (open or closed surfaces).
    #[default]
    Efie,
    /// Combined Field Integral Equation `alpha * EFIE + (1 - alpha) * eta0 * MFIE` (closed bodies).
    Cfie { alpha: f64 },
}

/// Result of solving an RWG triangular surface mesh.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RwgSolveResult {
    pub frequency_mhz: f64,
    pub basis_count: usize,
    pub edge_currents: Vec<Complex64>,
    pub linear_residual: f64,
}

/// Extracts all interior-edge RWG basis functions from a [`TriMesh`].
pub fn build_rwg_bases(mesh: &TriMesh) -> Vec<RwgBasis> {
    // Map canonical undirected edge (min_v, max_v) -> list of (tri_idx, opposite_vertex)
    let mut edge_map: HashMap<(usize, usize), Vec<(usize, usize)>> = HashMap::new();
    for (t_idx, &[a, b, c]) in mesh.triangles.iter().enumerate() {
        for ((u, v), opp) in [((a, b), c), ((b, c), a), ((c, a), b)] {
            let key = if u < v { (u, v) } else { (v, u) };
            edge_map.entry(key).or_default().push((t_idx, opp));
        }
    }

    let mut bases = Vec::new();
    let mut keys: Vec<(usize, usize)> = edge_map.keys().copied().collect();
    keys.sort_unstable();

    for (u, v) in keys {
        let adj = &edge_map[&(u, v)];
        if adj.len() != 2 {
            continue;
        }
        let (t_plus, free_plus) = adj[0];
        let (t_minus, free_minus) = adj[1];
        let edge_length = mesh.vertices[u].dist(mesh.vertices[v]);
        if edge_length <= 1e-12 {
            continue;
        }
        let (area_plus, _) = mesh.triangle_area_and_normal(t_plus);
        let (area_minus, _) = mesh.triangle_area_and_normal(t_minus);
        if area_plus <= 1e-15 || area_minus <= 1e-15 {
            continue;
        }
        bases.push(RwgBasis {
            edge_verts: (u, v),
            edge_length,
            tri_plus: t_plus,
            free_vert_plus: free_plus,
            area_plus,
            tri_minus: t_minus,
            free_vert_minus: free_minus,
            area_minus,
        });
    }

    bases
}

/// Detects wire-to-surface attachment junctions where a wire endpoint lies within `tol_m` of a mesh vertex.
pub fn detect_wire_surface_junctions(
    soa: &SegmentSoA,
    mesh: &TriMesh,
    tol_m: f64,
) -> Vec<WireSurfaceJunction> {
    let mut junctions = Vec::new();
    for seg in 0..soa.len() {
        for (pt, is_end) in [(soa.start(seg), false), (soa.end(seg), true)] {
            if let Some((v_idx, d)) = mesh
                .vertices
                .iter()
                .enumerate()
                .map(|(i, &v)| (i, v.dist(pt)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
            {
                if d <= tol_m {
                    junctions.push(WireSurfaceJunction {
                        segment_index: seg,
                        is_segment_end: is_end,
                        mesh_vertex: v_idx,
                        distance_m: d,
                    });
                }
            }
        }
    }
    junctions
}

/// Evaluates the scalar Green's function between two triangle centroids with analytical
/// self-term singularity regularization (`R_eff = sqrt(A / pi)`).
#[inline]
fn triangle_greens(c_m: Vec3, c_n: Vec3, area_n: f64, k: f64, same_tri: bool) -> Complex64 {
    if same_tri {
        let a_eq = (area_n / PI).sqrt().max(1e-9);
        // Integral of 1/(4*pi*R) over disk of radius a_eq divided by area = 1 / (2 * pi * a_eq)
        let re = 1.0 / (2.0 * PI * a_eq);
        let im = -k / (4.0 * PI);
        Complex64::new(re, im)
    } else {
        let r = c_m.dist(c_n).max(1e-6);
        let kr = k * r;
        let (s, c) = kr.sin_cos();
        Complex64::new(c, -s) / (4.0 * PI * r)
    }
}

/// Assembles the `M x M` RWG EFIE or CFIE impedance matrix in parallel using `rayon`.
pub fn assemble_rwg_matrix(
    mesh: &TriMesh,
    bases: &[RwgBasis],
    freq_mhz: f64,
    formulation: SurfaceFormulation,
) -> DenseMatrix {
    let m = bases.len();
    let n_tri = mesh.triangles.len();
    let omega = 2.0 * PI * freq_mhz * 1e6;
    let k = omega / SPEED_OF_LIGHT;
    let j_omega_mu = Complex64::new(0.0, omega * MU0);
    let inv_j_omega_eps = Complex64::new(0.0, -1.0 / (omega * EPS0));

    let centroids: Vec<Vec3> = (0..n_tri).map(|t| mesh.triangle_centroid(t)).collect();
    let areas_normals: Vec<(f64, Vec3)> = (0..n_tri)
        .map(|t| mesh.triangle_area_and_normal(t))
        .collect();

    let (alpha_efie, beta_mfie) = match formulation {
        SurfaceFormulation::Efie => (1.0, 0.0),
        SurfaceFormulation::Cfie { alpha } => {
            let a = alpha.clamp(0.0, 1.0);
            (a, (1.0 - a) * ETA0)
        }
    };

    let mut data = vec![Complex64::new(0.0, 0.0); m * m];
    data.par_chunks_mut(m).enumerate().for_each(|(p, row)| {
        let bp = bases[p];
        let cp_plus = centroids[bp.tri_plus];
        let cp_minus = centroids[bp.tri_minus];
        let rho_p_plus = cp_plus - mesh.vertices[bp.free_vert_plus];
        let rho_p_minus = mesh.vertices[bp.free_vert_minus] - cp_minus;
        let p_halves = [
            (bp.tri_plus, cp_plus, rho_p_plus, bp.area_plus, 1.0_f64),
            (bp.tri_minus, cp_minus, rho_p_minus, bp.area_minus, -1.0_f64),
        ];

        for (q, entry) in row.iter_mut().enumerate() {
            let bq = bases[q];
            let cq_plus = centroids[bq.tri_plus];
            let cq_minus = centroids[bq.tri_minus];
            let rho_q_plus = cq_plus - mesh.vertices[bq.free_vert_plus];
            let rho_q_minus = mesh.vertices[bq.free_vert_minus] - cq_minus;
            let q_halves = [
                (bq.tri_plus, cq_plus, rho_q_plus, bq.area_plus, 1.0_f64),
                (bq.tri_minus, cq_minus, rho_q_minus, bq.area_minus, -1.0_f64),
            ];

            let mut z_efie = Complex64::new(0.0, 0.0);
            let mut z_mfie = Complex64::new(0.0, 0.0);

            for &(tp, cp, rhop, ap, sgn_p) in &p_halves {
                for &(tq, cq, rhoq, aq, sgn_q) in &q_halves {
                    let g = triangle_greens(cp, cq, aq, k, tp == tq);
                    // EFIE vector + scalar potential terms (RWG centroid approximation)
                    let vec_dot = rhop.dot(rhoq);
                    let vec_term =
                        j_omega_mu * (0.25 * bp.edge_length * bq.edge_length * vec_dot) * g;
                    let scalar_term =
                        inv_j_omega_eps * (bp.edge_length * bq.edge_length * sgn_p * sgn_q) * g;
                    z_efie += vec_term + scalar_term;

                    if beta_mfie > 0.0 && tp == tq {
                        // MFIE identity self-term: 0.5 * <f_p, f_q>
                        let overlap =
                            0.25 * bp.edge_length * bq.edge_length * vec_dot / ap.max(1e-12);
                        z_mfie += Complex64::new(0.5 * overlap, 0.0);
                    } else if beta_mfie > 0.0 {
                        let r_vec = cp - cq;
                        let r = r_vec.norm().max(1e-6);
                        let grad_g = g * Complex64::new(-1.0 / (r * r), -k / r);
                        let n_p = areas_normals[tp].1;
                        let cross_term = r_vec.cross(rhoq);
                        let n_cross = n_p.cross(cross_term);
                        let dot_val = rhop.dot(n_cross);
                        z_mfie -= grad_g * (0.25 * bp.edge_length * bq.edge_length * dot_val);
                    }
                }
            }

            *entry = z_efie * alpha_efie + z_mfie * beta_mfie;
        }
    });

    DenseMatrix { n: m, data }
}

/// Solves an RWG triangular mesh under an incident plane wave `(theta_deg, phi_deg)`.
pub fn solve_rwg_plane_wave(
    mesh: &TriMesh,
    freq_mhz: f64,
    theta_deg: f64,
    phi_deg: f64,
    formulation: SurfaceFormulation,
) -> Result<RwgSolveResult, SolverError> {
    if freq_mhz <= 0.0 || !freq_mhz.is_finite() {
        return Err(SolverError::InvalidFrequency(freq_mhz));
    }
    let bases = build_rwg_bases(mesh);
    if bases.is_empty() {
        return Err(SolverError::EmptyModel);
    }

    let z_mat = assemble_rwg_matrix(mesh, &bases, freq_mhz, formulation);
    let k = 2.0 * PI * freq_mhz * 1e6 / SPEED_OF_LIGHT;
    let theta = theta_deg.to_radians();
    let phi = phi_deg.to_radians();
    let (st, ct) = theta.sin_cos();
    let (sp, cp) = phi.sin_cos();
    let k_hat = Vec3::new(-st * cp, -st * sp, -ct);
    let e_pol = Vec3::new(ct * cp, ct * sp, -st);

    let mut rhs = vec![Complex64::new(0.0, 0.0); bases.len()];
    for (p, bp) in bases.iter().enumerate() {
        let c_plus = mesh.triangle_centroid(bp.tri_plus);
        let c_minus = mesh.triangle_centroid(bp.tri_minus);
        let rho_plus = c_plus - mesh.vertices[bp.free_vert_plus];
        let rho_minus = mesh.vertices[bp.free_vert_minus] - c_minus;

        let ph_p = -k * k_hat.dot(c_plus);
        let ep = Complex64::new(ph_p.cos(), ph_p.sin());
        let ph_m = -k * k_hat.dot(c_minus);
        let em = Complex64::new(ph_m.cos(), ph_m.sin());

        rhs[p] = 0.5 * bp.edge_length * (ep * e_pol.dot(rho_plus) + em * e_pol.dot(rho_minus));
    }

    let lu = LuFactorization::factorize(&z_mat)?;
    let edge_currents = lu.solve(&rhs);
    let linear_residual = z_mat.relative_residual(&edge_currents, &rhs);

    Ok(RwgSolveResult {
        frequency_mhz: freq_mhz,
        basis_count: bases.len(),
        edge_currents,
        linear_residual,
    })
}

/// Solves legacy NEC MFIE surface patches (`SP`/`SM`) under an incident plane wave.
/// Returns `(tangential_j_t1, tangential_j_t2)` surface current density pairs per patch.
pub fn solve_mfie_patches(
    patches: &[SurfacePatch],
    freq_mhz: f64,
    theta_deg: f64,
    phi_deg: f64,
) -> Result<(Vec<[Complex64; 2]>, f64), SolverError> {
    let n = patches.len();
    if n == 0 {
        return Err(SolverError::EmptyModel);
    }
    let k = 2.0 * PI * freq_mhz * 1e6 / SPEED_OF_LIGHT;
    let dim = 2 * n;

    // Construct orthonormal tangent basis (t1, t2) on each patch
    let tangents: Vec<(Vec3, Vec3)> = patches
        .iter()
        .map(|p| {
            let n_hat = p.normal.scale(1.0 / p.normal.norm().max(1e-12));
            let ref_v = if n_hat.x.abs() < 0.9 {
                Vec3::new(1.0, 0.0, 0.0)
            } else {
                Vec3::new(0.0, 1.0, 0.0)
            };
            let t1_raw = n_hat.cross(ref_v);
            let t1 = t1_raw.scale(1.0 / t1_raw.norm().max(1e-12));
            let t2 = n_hat.cross(t1);
            (t1, t2)
        })
        .collect();

    let mut mat = DenseMatrix::zeros(dim);
    for i in 0..n {
        mat.set(2 * i, 2 * i, Complex64::new(0.5, 0.0));
        mat.set(2 * i + 1, 2 * i + 1, Complex64::new(0.5, 0.0));
        let n_i = patches[i].normal;
        let (t1_i, t2_i) = tangents[i];
        for j in 0..n {
            if i == j {
                continue;
            }
            let r_vec = patches[i].center - patches[j].center;
            let r = r_vec.norm().max(1e-6);
            let kr = k * r;
            let g = Complex64::new(kr.cos(), -kr.sin()) / (4.0 * PI * r);
            let grad_factor = g * Complex64::new(-1.0 / (r * r), -k / r) * patches[j].area_m2;
            let (t1_j, t2_j) = tangents[j];
            for (c_off, tj) in [(0usize, t1_j), (1usize, t2_j)] {
                let term = n_i.cross(tj.cross(r_vec));
                mat.add_assign(2 * i, 2 * j + c_off, -grad_factor * t1_i.dot(term));
                mat.add_assign(2 * i + 1, 2 * j + c_off, -grad_factor * t2_i.dot(term));
            }
        }
    }

    let theta = theta_deg.to_radians();
    let phi = phi_deg.to_radians();
    let (st, ct) = theta.sin_cos();
    let (sp, cp) = phi.sin_cos();
    let k_hat = Vec3::new(-st * cp, -st * sp, -ct);
    let h_pol = Vec3::new(-sp, cp, 0.0).scale(1.0 / ETA0);

    let mut rhs = vec![Complex64::new(0.0, 0.0); dim];
    for i in 0..n {
        let ph = -k * k_hat.dot(patches[i].center);
        let exp_p = Complex64::new(ph.cos(), ph.sin());
        let n_cross_h = patches[i].normal.cross(h_pol);
        let (t1_i, t2_i) = tangents[i];
        rhs[2 * i] = exp_p * t1_i.dot(n_cross_h);
        rhs[2 * i + 1] = exp_p * t2_i.dot(n_cross_h);
    }

    let lu = LuFactorization::factorize(&mat)?;
    let sol = lu.solve(&rhs);
    let residual = mat.relative_residual(&sol, &rhs);
    let currents = (0..n).map(|i| [sol[2 * i], sol[2 * i + 1]]).collect();
    Ok((currents, residual))
}

#[cfg(test)]
mod tests {
    use super::*;
    use redneck_core::{ExprValue, ExprVec3, GeometryCommand, Project};

    #[test]
    fn rwg_efie_and_cfie_solve_conducting_plate() {
        let plate = TriMesh::rectangular_plate("PEC Plate", 0.5, 0.5, 0.0, 3, 3);
        let bases = build_rwg_bases(&plate);
        assert!(bases.len() >= 15);

        let res_efie =
            solve_rwg_plane_wave(&plate, 300.0, 0.0, 0.0, SurfaceFormulation::Efie).unwrap();
        assert!(res_efie.linear_residual < 1e-11);
        assert!(res_efie.edge_currents.iter().any(|c| c.norm() > 1e-6));

        let res_cfie = solve_rwg_plane_wave(
            &plate,
            300.0,
            0.0,
            0.0,
            SurfaceFormulation::Cfie { alpha: 0.5 },
        )
        .unwrap();
        assert!(res_cfie.linear_residual < 1e-11);
    }

    #[test]
    fn detects_wire_to_surface_junction_and_solves_mfie_patches() {
        let plate = TriMesh::rectangular_plate("Ground Plate", 0.4, 0.4, 0.0, 2, 2);
        let mut proj = Project::default();
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 5,
            start: ExprVec3::new(0.0, 0.0, 0.0),
            end: ExprVec3::new(0.0, 0.0, 0.25),
            radius: ExprValue::num(0.001),
            length_ratio: None,
            radius_ratio: None,
        });
        let soa = proj.compile_segments(300.0).unwrap();
        let juncs = detect_wire_surface_junctions(&soa, &plate, 1e-4);
        assert_eq!(juncs.len(), 1);
        assert_eq!(juncs[0].segment_index, 0);

        let patches = vec![
            SurfacePatch {
                center: Vec3::new(-0.1, 0.0, 0.0),
                normal: Vec3::new(0.0, 0.0, 1.0),
                area_m2: 0.01,
            },
            SurfacePatch {
                center: Vec3::new(0.1, 0.0, 0.0),
                normal: Vec3::new(0.0, 0.0, 1.0),
                area_m2: 0.01,
            },
        ];
        let (cur, res) = solve_mfie_patches(&patches, 300.0, 0.0, 0.0).unwrap();
        assert_eq!(cur.len(), 2);
        assert!(res < 1e-12);
    }
}
