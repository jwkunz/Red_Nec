//! Multi-port N-port S/Z/Y network parameter extraction and Touchstone `.sNp` export.

use num_complex::Complex64;
use rayon::prelude::*;
use rednec_core::{export_touchstone_snp, Port, PortKind, Project};
use serde::{Deserialize, Serialize};

use crate::error::SolverError;
use crate::ground::GroundContext;
use crate::linalg::{DenseMatrix, LuFactorization};
use crate::loads::{apply_loads_to_matrix, compute_conductor_loads, compute_segment_loads};
use crate::mom::{assemble_matrix, build_rooftop_bases_with_ground, reconstruct_segment_currents};
use crate::nec4::{
    apply_stepped_radius_junction_correction, compute_sheath_impedances_with_materials,
    compute_slab_impedances,
};

/// Single-frequency N-port network parameters (row-major `N x N` matrices).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SParamPoint {
    pub frequency_mhz: f64,
    pub n_ports: usize,
    pub z0_ohms: Vec<f64>,
    pub y_matrix: Vec<Complex64>,
    pub z_matrix: Vec<Complex64>,
    pub s_matrix: Vec<Complex64>,
}

/// Multi-frequency N-port S/Z/Y extraction result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SParamSweepResult {
    pub port_names: Vec<String>,
    pub n_ports: usize,
    pub z0_ohms: Vec<f64>,
    pub points: Vec<SParamPoint>,
}

impl SParamSweepResult {
    /// Exports the multi-port S-parameter sweep to Touchstone `.sNp` format.
    pub fn to_touchstone(&self, comment: &str) -> String {
        let z0_ref = self.z0_ohms.first().copied().unwrap_or(50.0);
        let data: Vec<(f64, Vec<Complex64>)> = self
            .points
            .iter()
            .map(|p| (p.frequency_mhz, p.s_matrix.clone()))
            .collect();
        export_touchstone_snp(self.n_ports, &data, z0_ref, comment)
    }
}

/// Extracts the full `N x N` Y, Z, and generalized S-parameter matrices at `freq_mhz`.
///
/// Factorizes the MoM impedance matrix once and solves `N` right-hand sides (unit voltage
/// on each port with all other ports short-circuited) to obtain `Y`, then `Z = Y^{-1}` and
/// power-wave `S = (Z_n - I)(Z_n + I)^{-1}` with `Z_n = Z0^{-1/2} Z Z0^{-1/2}`.
pub fn extract_sparameters(project: &Project, freq_mhz: f64) -> Result<SParamPoint, SolverError> {
    if freq_mhz <= 0.0 || !freq_mhz.is_finite() {
        return Err(SolverError::InvalidFrequency(freq_mhz));
    }
    let ports: Vec<Port> = project.effective_ports();
    if ports.is_empty() {
        return Err(SolverError::InvalidConfig(
            "at least one Port is required for S-parameter extraction".to_string(),
        ));
    }

    let soa = project.compile_segments(freq_mhz)?;
    if soa.is_empty() {
        return Err(SolverError::EmptyModel);
    }
    let ground = GroundContext::new(&project.ground, freq_mhz);
    let has_ground = !ground.is_free_space();
    let bases = build_rooftop_bases_with_ground(&soa, has_ground);
    if bases.is_empty() {
        return Err(SolverError::InvalidConfig(
            "model requires at least 2 connected segments or a grounded segment".to_string(),
        ));
    }

    // Resolve port segment indices (and optional negative terminal for differential pairs)
    let mut port_segs: Vec<(usize, Option<usize>)> = Vec::with_capacity(ports.len());
    let mut z0_ohms = Vec::with_capacity(ports.len());
    for p in &ports {
        let pos_idx = soa.resolve_segment_index(p.tag, p.segment).ok_or(
            SolverError::InvalidExcitationSegment {
                tag: p.tag,
                segment: p.segment,
            },
        )?;
        let neg_idx = if p.kind == PortKind::DifferentialPair {
            match (p.neg_tag, p.neg_segment) {
                (Some(nt), Some(ns)) => Some(soa.resolve_segment_index(nt, ns).ok_or(
                    SolverError::InvalidExcitationSegment {
                        tag: nt,
                        segment: ns,
                    },
                )?),
                _ => {
                    return Err(SolverError::InvalidConfig(format!(
                        "differential port '{}' requires neg_tag and neg_segment",
                        p.name
                    )));
                }
            }
        } else {
            None
        };
        port_segs.push((pos_idx, neg_idx));
        z0_ohms.push(p.z0_ohm.max(1e-3));
    }

    let mut z_mat = assemble_matrix(&soa, &bases, freq_mhz, project.extended_kernel, &ground);
    let mut seg_loads = compute_segment_loads(&soa, &project.loads, freq_mhz);
    let cond_loads = compute_conductor_loads(
        &soa,
        &project.conductor_assignments,
        &project.conductor_materials,
        freq_mhz,
    );
    let sheath_loads = compute_sheath_impedances_with_materials(
        &soa,
        &project.sheaths,
        &project.custom_materials,
        &project.ground,
        freq_mhz,
    );
    let slab_loads = compute_slab_impedances(
        &soa,
        &project.dielectric_slabs,
        &project.custom_materials,
        freq_mhz,
    );
    for (((zl, zc), zs), zsl) in seg_loads
        .iter_mut()
        .zip(cond_loads.iter())
        .zip(sheath_loads.iter())
        .zip(slab_loads.iter())
    {
        *zl += *zc + *zs + *zsl;
    }
    apply_loads_to_matrix(&mut z_mat, &bases, &seg_loads);
    apply_stepped_radius_junction_correction(&mut z_mat, &soa, &bases, freq_mhz);

    let lu = LuFactorization::factorize(&z_mat)?;
    let n_ports = ports.len();
    let m_dim = bases.len();

    // Build N unit-voltage right-hand sides (one per port)
    let mut rhss = Vec::with_capacity(n_ports);
    for &(pos_idx, neg_idx) in &port_segs {
        let mut seg_v = vec![Complex64::new(0.0, 0.0); soa.len()];
        if let Some(ni) = neg_idx {
            seg_v[pos_idx] = Complex64::new(0.5, 0.0);
            seg_v[ni] = Complex64::new(-0.5, 0.0);
        } else {
            seg_v[pos_idx] = Complex64::new(1.0, 0.0);
        }
        let mut rhs = vec![Complex64::new(0.0, 0.0); m_dim];
        for (p, bp) in bases.iter().enumerate() {
            let mut val = 0.5 * bp.sign_plus * seg_v[bp.seg_plus];
            if let Some(sm) = bp.seg_minus {
                val += 0.5 * bp.sign_minus * seg_v[sm];
            }
            rhs[p] = val;
        }
        rhss.push(rhs);
    }

    let solutions = lu.solve_many(&rhss);

    // Assemble N x N admittance matrix Y[i, j] = I_i when V_j = 1 and V_{k!=j} = 0
    let mut y_mat = DenseMatrix::zeros(n_ports);
    for (j, basis_sol) in solutions.iter().enumerate() {
        let seg_i = reconstruct_segment_currents(soa.len(), &bases, basis_sol);
        for (i, &(pos_i, neg_i)) in port_segs.iter().enumerate() {
            let cur_i = if let Some(ni) = neg_i {
                0.5 * (seg_i[pos_i] - seg_i[ni])
            } else {
                seg_i[pos_i]
            };
            y_mat.set(i, j, cur_i);
        }
    }

    // Invert Y -> Z
    let z_port = invert_dense(&y_mat)?;

    // Generalized power-wave S-matrix: S = (Z_n - I) * (Z_n + I)^{-1}
    // where Z_n[i, j] = Z[i, j] / sqrt(Z0_i * Z0_j)
    let mut z_plus_i = DenseMatrix::zeros(n_ports);
    let mut z_minus_i = DenseMatrix::zeros(n_ports);
    for i in 0..n_ports {
        for j in 0..n_ports {
            let scale = 1.0 / (z0_ohms[i] * z0_ohms[j]).sqrt();
            let zn = z_port.get(i, j) * scale;
            let eye = if i == j {
                Complex64::new(1.0, 0.0)
            } else {
                Complex64::new(0.0, 0.0)
            };
            z_plus_i.set(i, j, zn + eye);
            z_minus_i.set(i, j, zn - eye);
        }
    }
    let inv_z_plus_i = invert_dense(&z_plus_i)?;
    let s_mat = matmul_dense(&z_minus_i, &inv_z_plus_i);

    Ok(SParamPoint {
        frequency_mhz: freq_mhz,
        n_ports,
        z0_ohms,
        y_matrix: y_mat.data,
        z_matrix: z_port.data,
        s_matrix: s_mat.data,
    })
}

/// Runs a multi-frequency N-port S/Z/Y sweep across `project.frequency` in parallel.
pub fn run_sparam_sweep(project: &Project) -> Result<SParamSweepResult, SolverError> {
    let ports = project.effective_ports();
    if ports.is_empty() {
        return Err(SolverError::InvalidConfig(
            "at least one Port is required for S-parameter sweep".to_string(),
        ));
    }
    let freqs = project.frequency.frequencies_mhz();
    let points: Result<Vec<SParamPoint>, SolverError> = freqs
        .par_iter()
        .map(|&f| extract_sparameters(project, f))
        .collect();
    Ok(SParamSweepResult {
        port_names: ports.iter().map(|p| p.name.clone()).collect(),
        n_ports: ports.len(),
        z0_ohms: ports.iter().map(|p| p.z0_ohm.max(1e-3)).collect(),
        points: points?,
    })
}

fn invert_dense(mat: &DenseMatrix) -> Result<DenseMatrix, SolverError> {
    let n = mat.n;
    let lu = LuFactorization::factorize(mat)?;
    let mut inv = DenseMatrix::zeros(n);
    for col in 0..n {
        let mut e = vec![Complex64::new(0.0, 0.0); n];
        e[col] = Complex64::new(1.0, 0.0);
        let x = lu.solve(&e);
        for (row, &val) in x.iter().enumerate() {
            inv.set(row, col, val);
        }
    }
    Ok(inv)
}

fn matmul_dense(a: &DenseMatrix, b: &DenseMatrix) -> DenseMatrix {
    let n = a.n;
    let mut out = DenseMatrix::zeros(n);
    for i in 0..n {
        for j in 0..n {
            let mut sum = Complex64::new(0.0, 0.0);
            for k in 0..n {
                sum += a.get(i, k) * b.get(k, j);
            }
            out.set(i, j, sum);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rednec_core::{ExprValue, ExprVec3, FrequencySpec, GeometryCommand, PortMode};

    #[test]
    fn two_port_coupled_dipoles_s_matrix_is_reciprocal_and_passive() {
        let mut proj = Project {
            name: "2-Port Array".into(),
            frequency: FrequencySpec {
                start_mhz: 300.0,
                step_mhz: 5.0,
                count: 2,
                multiplicative: false,
            },
            ..Project::default()
        };
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 15,
            start: ExprVec3::new(-0.25, 0.0, "-0.236 * lambda"),
            end: ExprVec3::new(-0.25, 0.0, "0.236 * lambda"),
            radius: ExprValue::expr("0.001 * lambda"),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.geometry.push(GeometryCommand::Wire {
            tag: 2,
            segments: 15,
            start: ExprVec3::new(0.25, 0.0, "-0.236 * lambda"),
            end: ExprVec3::new(0.25, 0.0, "0.236 * lambda"),
            radius: ExprValue::expr("0.001 * lambda"),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.ports.push(Port {
            name: "Port 1".into(),
            kind: PortKind::LumpedDeltaGap,
            tag: 1,
            segment: 8,
            neg_tag: None,
            neg_segment: None,
            mode: PortMode::Driving,
            z0_ohm: 50.0,
            voltage: Complex64::new(1.0, 0.0),
            amplitude: 1.0,
            phase_deg: 0.0,
            load_impedance: Complex64::new(0.0, 0.0),
            load_l_henry: 0.0,
            load_c_farad: 0.0,
        });
        proj.ports.push(Port {
            name: "Port 2".into(),
            kind: PortKind::LumpedDeltaGap,
            tag: 2,
            segment: 8,
            neg_tag: None,
            neg_segment: None,
            mode: PortMode::Absorbing,
            z0_ohm: 50.0,
            voltage: Complex64::new(1.0, 0.0),
            amplitude: 1.0,
            phase_deg: 0.0,
            load_impedance: Complex64::new(0.0, 0.0),
            load_l_henry: 0.0,
            load_c_farad: 0.0,
        });

        let sweep = run_sparam_sweep(&proj).unwrap();
        assert_eq!(sweep.n_ports, 2);
        assert_eq!(sweep.points.len(), 2);
        let p0 = &sweep.points[0];
        let s11 = p0.s_matrix[0];
        let s12 = p0.s_matrix[1];
        let s21 = p0.s_matrix[2];
        let s22 = p0.s_matrix[3];
        // Symmetry and reciprocity
        assert!((s11 - s22).norm() < 1e-6, "s11={s11}, s22={s22}");
        assert!((s12 - s21).norm() < 1e-6, "s12={s12}, s21={s21}");
        // Passivity: |S11|^2 + |S21|^2 <= 1.0 (radiation absorbs remaining power)
        let pwr_sum = s11.norm_sqr() + s21.norm_sqr();
        assert!(pwr_sum < 1.0, "passivity violated: {pwr_sum}");
        assert!(
            s21.norm() > 0.05,
            "expected measurable mutual coupling, got {s21}"
        );

        let touchstone = sweep.to_touchstone("2-Port Array");
        assert!(touchstone.contains("Touchstone S2P"));
        assert!(touchstone.contains("300.000000"));
    }
}
